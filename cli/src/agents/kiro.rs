use super::Agent;
use crate::content::ContentSource;
use crate::context::{AgentKind, Context};
use crate::error::AgentError;
use crate::plan::Plan;

pub struct KiroAgent;

impl Agent for KiroAgent {
    fn kind(&self) -> AgentKind {
        AgentKind::Kiro
    }

    fn plan_install(
        &self,
        _ctx: &Context,
        _content: &dyn ContentSource,
    ) -> Result<Plan, AgentError> {
        let mut plan = Plan::new();
        plan.note(format!("{}: not implemented", self.kind().name()));
        Ok(plan)
    }

    fn plan_uninstall(&self, _ctx: &Context) -> Result<Plan, AgentError> {
        Err(AgentError::NotImplemented {
            agent: self.kind().name(),
            operation: "uninstall",
        })
    }
}
