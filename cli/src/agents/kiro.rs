use super::Agent;
use super::shared::{
    InstructionsDiagnosis, SharedDiagnoseParams, SharedInstall, SharedInstallParams,
    UninstallCleanup, expected_stub, finish_diagnosis, finish_uninstall, plan_skills_and_stub,
    plan_skills_removal, read_if_exists, skills_dir,
};
use super::stub::unreplaced_placeholder;
use crate::content::ContentSource;
use crate::context::{AgentKind, Context};
use crate::doctor::{Finding, Findings, OUTDATED_MESSAGE};
use crate::error::AgentError;
use crate::plan::{Action, Plan};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const STEERING_DIR_NAME: &str = "steering";
const STEERING_FILE_NAME: &str = "kb.md";
const STEERING_FRONTMATTER: &str = "---\ninclusion: always\n---\n";
const MANAGED_MARKER_LINE: &str = "<!-- kb:managed -->";
const CUSTOM_AGENTS_NOTE: &str = "Kiro custom agents do not load steering or skills on their own: \
add `file://.kiro/steering/**/*.md` and `skill://.kiro/skills/**/SKILL.md` to their `resources`. \
The default agent needs nothing.";

#[derive(Debug, PartialEq, Eq)]
enum SteeringState {
    Missing,
    Managed,
    Foreign,
}

pub struct KiroAgent;

impl KiroAgent {
    fn steering_path(ctx: &Context) -> PathBuf {
        ctx.kiro_dir()
            .join(STEERING_DIR_NAME)
            .join(STEERING_FILE_NAME)
    }
}

impl Agent for KiroAgent {
    fn kind(&self) -> AgentKind {
        AgentKind::Kiro
    }

    fn plan_install(&self, ctx: &Context, content: &dyn ContentSource) -> Result<Plan, AgentError> {
        let SharedInstall {
            skills_plan: mut plan,
            stub,
        } = plan_skills_and_stub(SharedInstallParams {
            ctx,
            content,
            agent: self.kind(),
        })?;

        let steering_path = Self::steering_path(ctx);
        match inspect_steering(&steering_path)? {
            SteeringState::Missing | SteeringState::Managed => plan.push(Action::WriteFile {
                contents: steering_contents(&stub).into_bytes(),
                path: steering_path,
            }),
            SteeringState::Foreign => plan.note(format!(
                "skipped {}: it exists and was not created by kb",
                steering_path.display()
            )),
        }
        plan.note(CUSTOM_AGENTS_NOTE);
        Ok(plan)
    }

    fn plan_uninstall(&self, ctx: &Context) -> Result<Plan, AgentError> {
        let mut plan = Plan::new();
        let steering_path = Self::steering_path(ctx);
        match inspect_steering(&steering_path)? {
            SteeringState::Managed => plan.push(Action::RemoveFile {
                path: steering_path.clone(),
            }),
            SteeringState::Foreign => plan.note(format!(
                "kept {}: it was not created by kb",
                steering_path.display()
            )),
            SteeringState::Missing => {}
        }
        plan.merge(plan_skills_removal(ctx, self.kind())?);

        let steering_dir = ctx.kiro_dir().join(STEERING_DIR_NAME);
        Ok(finish_uninstall(
            plan,
            UninstallCleanup {
                agent: self.kind(),
                dirs_to_prune: &[steering_dir, skills_dir(ctx, self.kind()), ctx.kiro_dir()],
            },
        ))
    }

    fn diagnose(
        &self,
        ctx: &Context,
        content: &dyn ContentSource,
    ) -> Result<Vec<Finding>, AgentError> {
        let mut findings = Findings::new(self.kind());
        let expected = steering_contents(&expected_stub(ctx, content, self.kind()));
        let installed = diagnose_steering(&Self::steering_path(ctx), &expected, &mut findings)?;
        finish_diagnosis(SharedDiagnoseParams {
            ctx,
            content,
            agent: self.kind(),
            instructions: InstructionsDiagnosis {
                installed,
                findings,
            },
        })
    }
}

fn diagnose_steering(
    path: &Path,
    expected: &str,
    findings: &mut Findings,
) -> Result<bool, AgentError> {
    let Some(bytes) = read_if_exists(path)? else {
        findings.fail(path, "file is missing");
        return Ok(false);
    };
    let text = String::from_utf8_lossy(&bytes);
    let problems_before = findings.problem_count();

    if !text.starts_with(STEERING_FRONTMATTER) {
        findings.fail(
            path,
            "does not start with the `inclusion: always` frontmatter",
        );
    }
    if !text.lines().any(|line| line == MANAGED_MARKER_LINE) {
        findings.fail(path, format!("missing the {MANAGED_MARKER_LINE} line"));
    }
    if let Some(placeholder) = unreplaced_placeholder(&text) {
        findings.fail(path, format!("unreplaced {placeholder}"));
    }
    if findings.problem_count() == problems_before {
        if text == expected {
            findings.ok(path, "steering file present");
        } else {
            findings.warn(path, OUTDATED_MESSAGE);
        }
    }
    Ok(true)
}

fn steering_contents(stub: &str) -> String {
    format!("{STEERING_FRONTMATTER}{MANAGED_MARKER_LINE}\n\n{stub}\n")
}

fn inspect_steering(path: &Path) -> Result<SteeringState, AgentError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(SteeringState::Missing);
        }
        Err(source) => {
            return Err(AgentError::Inspect {
                path: path.to_owned(),
                source,
            });
        }
    };

    let has_marker = String::from_utf8_lossy(&bytes)
        .lines()
        .any(|line| line == MANAGED_MARKER_LINE);
    Ok(if has_marker {
        SteeringState::Managed
    } else {
        SteeringState::Foreign
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn steering_contents_start_with_frontmatter_then_marker() {
        let contents = steering_contents("# Stub");
        assert_eq!(
            contents,
            "---\ninclusion: always\n---\n<!-- kb:managed -->\n\n# Stub\n"
        );
    }

    #[test]
    fn missing_steering_file_is_missing() {
        let directory = TempDir::new().expect("temporary directory");
        let state = inspect_steering(&directory.path().join(STEERING_FILE_NAME));
        assert_eq!(state.expect("inspect"), SteeringState::Missing);
    }

    #[test]
    fn steering_file_with_marker_line_is_managed() {
        let directory = TempDir::new().expect("temporary directory");
        let path = directory.path().join(STEERING_FILE_NAME);
        fs::write(&path, steering_contents("# Old stub")).expect("write steering");
        assert_eq!(
            inspect_steering(&path).expect("inspect"),
            SteeringState::Managed
        );
    }

    #[test]
    fn marker_inside_a_line_does_not_make_it_managed() {
        let directory = TempDir::new().expect("temporary directory");
        let path = directory.path().join(STEERING_FILE_NAME);
        fs::write(&path, format!("text {MANAGED_MARKER_LINE}\n")).expect("write steering");
        assert_eq!(
            inspect_steering(&path).expect("inspect"),
            SteeringState::Foreign
        );
    }

    #[test]
    fn non_utf8_steering_file_is_foreign() {
        let directory = TempDir::new().expect("temporary directory");
        let path = directory.path().join(STEERING_FILE_NAME);
        fs::write(&path, [0xff, 0xfe, 0x00]).expect("write steering");
        assert_eq!(
            inspect_steering(&path).expect("inspect"),
            SteeringState::Foreign
        );
    }

    #[test]
    fn plan_uninstall_without_install_only_notes() {
        let context = Context::new(crate::context::ContextParams {
            home: PathBuf::from("/nonexistent-kb-test-home"),
            project_dir: PathBuf::from("/work/project"),
            scope: crate::context::Scope::Global,
        });
        let plan = KiroAgent
            .plan_uninstall(&context)
            .expect("kiro uninstall plan");
        assert!(plan.actions().is_empty());
        assert_eq!(plan.notes(), ["kiro: nothing installed by kb was found"]);
    }
}
