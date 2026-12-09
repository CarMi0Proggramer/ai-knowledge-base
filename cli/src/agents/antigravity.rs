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

const RULES_DIR_NAME: &str = "rules";
const RULE_FILE_NAME: &str = "kb.md";
const RULE_SPEC: ManagedFileSpec = ManagedFileSpec {
    frontmatter: "---\ntrigger: always_on\ndescription: \"Personal engineering conventions and knowledge base index (kb).\"\n---\n",
    missing_frontmatter_message: "does not start with the `trigger: always_on` frontmatter",
    ok_message: "rule file present",
};

pub struct AntigravityAgent;

impl AntigravityAgent {
    fn rule_path(ctx: &Context) -> PathBuf {
        ctx.antigravity_dir()
            .join(RULES_DIR_NAME)
            .join(RULE_FILE_NAME)
    }

    fn dirs_to_prune(ctx: &Context) -> Vec<PathBuf> {
        let mut dirs = vec![
            ctx.antigravity_dir().join(RULES_DIR_NAME),
            skills_dir(ctx, AgentKind::Antigravity),
            ctx.antigravity_dir(),
        ];
        if let Some(global_root) = ctx.antigravity_global_root() {
            dirs.push(global_root);
        }
        dirs
    }
}

impl Agent for AntigravityAgent {
    fn kind(&self) -> AgentKind {
        AgentKind::Antigravity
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

        let rule_path = Self::rule_path(ctx);
        managed_file::plan_install(
            ManagedFileInstall {
                path: &rule_path,
                spec: &RULE_SPEC,
                stub: &stub,
            },
            &mut plan,
        )?;
        Ok(plan)
    }

    fn plan_uninstall(&self, ctx: &Context) -> Result<Plan, AgentError> {
        let mut plan = Plan::new();
        managed_file::plan_uninstall(&Self::rule_path(ctx), &mut plan)?;
        plan.merge(plan_skills_removal(ctx, self.kind())?);

        let dirs_to_prune = Self::dirs_to_prune(ctx);
        Ok(finish_uninstall(
            plan,
            UninstallCleanup {
                agent: self.kind(),
                dirs_to_prune: &dirs_to_prune,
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
                path: &Self::rule_path(ctx),
                spec: &RULE_SPEC,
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
    fn rule_contents_start_with_always_on_frontmatter_then_marker() {
        let contents = managed_file::render_contents(&RULE_SPEC, "# Stub");
        assert_eq!(
            contents,
            "---\ntrigger: always_on\ndescription: \"Personal engineering conventions and knowledge base index (kb).\"\n---\n<!-- kb:managed -->\n\n# Stub\n"
        );
    }

    #[test]
    fn plan_uninstall_without_install_only_notes() {
        let context = Context::new(crate::context::ContextParams {
            home: PathBuf::from("/nonexistent-kb-test-home"),
            project_dir: PathBuf::from("/work/project"),
            scope: crate::context::Scope::Global,
        });
        let plan = AntigravityAgent
            .plan_uninstall(&context)
            .expect("antigravity uninstall plan");
        assert!(plan.actions().is_empty());
        assert_eq!(
            plan.notes(),
            ["antigravity: nothing installed by kb was found"]
        );
    }
}
