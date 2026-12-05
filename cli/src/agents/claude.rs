use super::Agent;
use crate::content::ContentSource;
use crate::context::{AgentKind, Context};
use crate::error::AgentError;
use crate::plan::{Action, Plan};

const STUB: &str = include_str!("../../assets/stub.md");

pub struct ClaudeAgent;

impl Agent for ClaudeAgent {
    fn kind(&self) -> AgentKind {
        AgentKind::Claude
    }

    fn plan_install(
        &self,
        ctx: &Context,
        _content: &dyn ContentSource,
    ) -> Result<Plan, AgentError> {
        let mut plan = Plan::new();
        plan.push(Action::UpsertBlock {
            path: ctx.claude_md_path(),
            body: STUB.trim_end().to_owned(),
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

    const MAX_STUB_LINES: usize = 200;

    fn global_context() -> Context {
        Context::new(ContextParams {
            home: PathBuf::from("/home/demo"),
            project_dir: PathBuf::from("/work/project"),
            scope: Scope::Global,
        })
    }

    #[test]
    fn stub_is_under_200_lines_and_has_no_markers() {
        assert!(STUB.lines().count() < MAX_STUB_LINES);
        assert!(!STUB.contains("kb:start"));
        assert!(!STUB.contains("kb:end"));
    }

    #[test]
    fn plan_install_upserts_stub_into_claude_md() {
        let context = global_context();
        let plan = ClaudeAgent
            .plan_install(&context, &EmbeddedContent)
            .expect("claude install plan");

        assert_eq!(
            plan.actions(),
            [Action::UpsertBlock {
                path: context.claude_md_path(),
                body: STUB.trim_end().to_owned(),
            }]
        );
    }

    #[test]
    fn plan_uninstall_is_not_implemented_yet() {
        let result = ClaudeAgent.plan_uninstall(&global_context());
        assert!(matches!(result, Err(AgentError::NotImplemented { .. })));
    }
}
