use super::Agent;
use super::shared::{
    InstructionsDiagnosis, SharedDiagnoseParams, SharedInstall, SharedInstallParams,
    UninstallCleanup, expected_stub, finish_diagnosis, finish_uninstall, plan_skills_and_stub,
    plan_skills_removal, read_if_exists, skills_dir,
};
use super::stub::unreplaced_placeholder;
use crate::block::{self, BlockError};
use crate::content::ContentSource;
use crate::context::{AgentKind, Context};
use crate::doctor::{Finding, Findings, OUTDATED_MESSAGE};
use crate::error::AgentError;
use crate::executor::backup_path;
use crate::plan::{Action, Plan};
use std::fs;
use std::path::Path;

pub struct ClaudeAgent;

impl Agent for ClaudeAgent {
    fn kind(&self) -> AgentKind {
        AgentKind::Claude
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
        plan.push(Action::UpsertBlock {
            path: ctx.claude_md_path(),
            body: stub,
        });
        Ok(plan)
    }

    fn plan_uninstall(&self, ctx: &Context) -> Result<Plan, AgentError> {
        let mut plan = plan_skills_removal(ctx, self.kind())?;
        let claude_md = ctx.claude_md_path();
        if may_hold_kb_block(&claude_md)? {
            plan.push(Action::RemoveBlock {
                path: claude_md.clone(),
            });
        }

        let backup = backup_path(&claude_md)?;
        if fs::symlink_metadata(&backup).is_ok() {
            plan.note(format!("kept backup {}", backup.display()));
        }
        Ok(finish_uninstall(
            plan,
            UninstallCleanup {
                agent: self.kind(),
                dirs_to_prune: &[skills_dir(ctx, self.kind()), ctx.claude_dir()],
            },
        ))
    }

    fn diagnose(
        &self,
        ctx: &Context,
        content: &dyn ContentSource,
    ) -> Result<Vec<Finding>, AgentError> {
        let mut findings = Findings::new(self.kind());
        let stub = expected_stub(ctx, content, self.kind());
        let installed = diagnose_claude_md(&ctx.claude_md_path(), &stub, &mut findings)?;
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

fn may_hold_kb_block(path: &Path) -> Result<bool, AgentError> {
    let Some(bytes) = read_if_exists(path)? else {
        return Ok(false);
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(false);
    };
    Ok(!matches!(block::find_block(&text), Ok(None)))
}

fn diagnose_claude_md(
    path: &Path,
    stub: &str,
    findings: &mut Findings,
) -> Result<bool, AgentError> {
    let Some(bytes) = read_if_exists(path)? else {
        findings.fail(path, "file is missing");
        return Ok(false);
    };
    let Ok(text) = String::from_utf8(bytes) else {
        findings.fail(path, "not valid UTF-8");
        return Ok(true);
    };

    match block::find_block(&text) {
        Ok(None) => {
            findings.fail(path, "no kb block");
            return Ok(false);
        }
        Err(BlockError::DuplicateBlock) => findings.fail(path, "more than one kb block"),
        Err(error) => findings.fail(path, format!("corrupt kb block: {error}")),
        Ok(Some(span)) => {
            let installed_block = &text[span.start_byte..span.end_byte];
            if let Some(placeholder) = unreplaced_placeholder(installed_block) {
                findings.fail(path, format!("unreplaced {placeholder} in the kb block"));
            } else if installed_block.trim_end() != block::render_block(stub).trim_end() {
                findings.warn(path, OUTDATED_MESSAGE);
            } else {
                findings.ok(path, "kb block present");
            }
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::stub::render_stub;
    use crate::content::EmbeddedContent;
    use crate::context::{ContextParams, Scope};
    use crate::skills::references_dir;
    use std::path::PathBuf;

    fn global_context() -> Context {
        Context::new(ContextParams {
            home: PathBuf::from("/nonexistent-kb-test-home"),
            project_dir: PathBuf::from("/work/project"),
            scope: Scope::Global,
        })
    }

    #[test]
    fn plan_install_ends_with_rendered_stub_in_claude_md() {
        let context = global_context();
        let plan = ClaudeAgent
            .plan_install(&context, &EmbeddedContent)
            .expect("claude install plan");

        let skills_dir = context.claude_dir().join("skills");
        let expected_body = render_stub(
            &references_dir(&skills_dir),
            &EmbeddedContent.knowledge_files(),
        );
        assert_eq!(
            plan.actions().last(),
            Some(&Action::UpsertBlock {
                path: context.claude_md_path(),
                body: expected_body,
            })
        );
    }

    #[test]
    fn plan_install_copies_every_skill_into_claude_skills_dir() {
        let context = global_context();
        let plan = ClaudeAgent
            .plan_install(&context, &EmbeddedContent)
            .expect("claude install plan");

        let skill_count = EmbeddedContent.skills().expect("skills").len();
        let skills_dir = context.claude_dir().join("skills");
        let copies: Vec<&Action> = plan
            .actions()
            .iter()
            .filter(|action| matches!(action, Action::CopyDir { to, .. } if to.starts_with(&skills_dir)))
            .collect();
        assert_eq!(copies.len(), skill_count);
    }

    #[test]
    fn plan_uninstall_without_install_only_notes() {
        let plan = ClaudeAgent
            .plan_uninstall(&global_context())
            .expect("claude uninstall plan");
        assert!(plan.actions().is_empty());
        assert_eq!(plan.notes(), ["claude: nothing installed by kb was found"]);
    }

    #[test]
    fn file_without_block_does_not_hold_kb_block() {
        let directory = tempfile::TempDir::new().expect("temporary directory");
        let path = directory.path().join("CLAUDE.md");
        fs::write(&path, "# Mine\n").expect("write CLAUDE.md");
        assert!(!may_hold_kb_block(&path).expect("inspect"));
    }

    #[test]
    fn corrupt_block_is_kept_in_the_plan_for_the_executor_to_reject() {
        let directory = tempfile::TempDir::new().expect("temporary directory");
        let path = directory.path().join("CLAUDE.md");
        fs::write(&path, "<!-- kb:start -->\nno end\n").expect("write CLAUDE.md");
        assert!(may_hold_kb_block(&path).expect("inspect"));
    }
}
