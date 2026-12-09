use super::Agent;
use super::managed_file::{self, ManagedFileDiagnosis, ManagedFileInstall, ManagedFileSpec};
use super::shared::{
    InstructionsDiagnosis, SharedDiagnoseParams, SharedInstall, SharedInstallParams,
    UninstallCleanup, expected_stub, finish_diagnosis, finish_uninstall, plan_skills_and_stub,
    plan_skills_removal, skills_dir,
};
use crate::content::ContentSource;
use crate::context::{AgentKind, Context};
use crate::doctor::{Finding, Findings};
use crate::error::AgentError;
use crate::plan::Plan;
use std::path::PathBuf;

const STEERING_DIR_NAME: &str = "steering";
const STEERING_FILE_NAME: &str = "kb.md";
const STEERING_SPEC: ManagedFileSpec = ManagedFileSpec {
    frontmatter: "---\ninclusion: always\n---\n",
    missing_frontmatter_message: "does not start with the `inclusion: always` frontmatter",
    ok_message: "steering file present",
};
const CUSTOM_AGENTS_NOTE: &str = "Kiro custom agents do not load steering or skills on their own: \
add `file://.kiro/steering/**/*.md` and `skill://.kiro/skills/**/SKILL.md` to their `resources`. \
The default agent needs nothing.";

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
        managed_file::plan_install(
            ManagedFileInstall {
                path: &steering_path,
                spec: &STEERING_SPEC,
                stub: &stub,
            },
            &mut plan,
        )?;
        plan.note(CUSTOM_AGENTS_NOTE);
        Ok(plan)
    }

    fn plan_uninstall(&self, ctx: &Context) -> Result<Plan, AgentError> {
        let mut plan = Plan::new();
        managed_file::plan_uninstall(&Self::steering_path(ctx), &mut plan)?;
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
        let expected = expected_stub(ctx, content, self.kind());
        let installed = managed_file::diagnose(
            ManagedFileDiagnosis {
                path: &Self::steering_path(ctx),
                spec: &STEERING_SPEC,
                expected_stub: &expected,
            },
            &mut findings,
        )?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steering_contents_start_with_frontmatter_then_marker() {
        let contents = managed_file::render_contents(&STEERING_SPEC, "# Stub");
        assert_eq!(
            contents,
            "---\ninclusion: always\n---\n<!-- kb:managed -->\n\n# Stub\n"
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
