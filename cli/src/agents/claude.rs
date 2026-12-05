use super::Agent;
use super::stub::render_stub;
use crate::content::ContentSource;
use crate::context::{AgentKind, Context};
use crate::error::AgentError;
use crate::plan::{Action, Plan};
use crate::skills::{SkillInstallParams, plan_skills_install, references_dir};

const SKILLS_DIR_NAME: &str = "skills";

pub struct ClaudeAgent;

impl Agent for ClaudeAgent {
    fn kind(&self) -> AgentKind {
        AgentKind::Claude
    }

    fn plan_install(&self, ctx: &Context, content: &dyn ContentSource) -> Result<Plan, AgentError> {
        let skills_dir = ctx.claude_dir().join(SKILLS_DIR_NAME);
        let written_references_dir = ctx.path_for_instructions(&references_dir(&skills_dir));
        let knowledge = content.knowledge_files();

        let mut plan = plan_skills_install(SkillInstallParams {
            skills_dir: &skills_dir,
            written_references_dir: &written_references_dir,
            skills: &content.skills()?,
            knowledge: &knowledge,
        })?;
        plan.push(Action::UpsertBlock {
            path: ctx.claude_md_path(),
            body: render_stub(&written_references_dir, &knowledge),
        });
        Ok(plan)
    }

    fn plan_uninstall(&self, _ctx: &Context) -> Result<Plan, AgentError> {
        Err(AgentError::NotImplemented {
            agent: self.kind().name(),
            operation: "uninstall",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::EmbeddedContent;
    use crate::context::{ContextParams, Scope};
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

        let skills_dir = context.claude_dir().join(SKILLS_DIR_NAME);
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
        let skills_dir = context.claude_dir().join(SKILLS_DIR_NAME);
        let copies: Vec<&Action> = plan
            .actions()
            .iter()
            .filter(|action| matches!(action, Action::CopyDir { to, .. } if to.starts_with(&skills_dir)))
            .collect();
        assert_eq!(copies.len(), skill_count);
    }

    #[test]
    fn plan_uninstall_is_not_implemented_yet() {
        let result = ClaudeAgent.plan_uninstall(&global_context());
        assert!(matches!(result, Err(AgentError::NotImplemented { .. })));
    }
}
