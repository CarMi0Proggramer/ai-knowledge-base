mod claude;
mod kiro;
mod shared;
pub mod stub;

pub use claude::ClaudeAgent;
pub use kiro::KiroAgent;

use crate::cli::AgentArg;
use crate::content::ContentSource;
use crate::context::{AgentKind, Context};
use crate::doctor::Finding;
use crate::error::AgentError;
use crate::plan::Plan;

pub trait Agent {
    fn kind(&self) -> AgentKind;
    fn plan_install(&self, ctx: &Context, content: &dyn ContentSource) -> Result<Plan, AgentError>;
    fn plan_uninstall(&self, ctx: &Context) -> Result<Plan, AgentError>;
    fn diagnose(
        &self,
        ctx: &Context,
        content: &dyn ContentSource,
    ) -> Result<Vec<Finding>, AgentError>;
}

pub fn agents_for(selection: AgentArg) -> Vec<Box<dyn Agent>> {
    selection
        .agents()
        .into_iter()
        .map(|kind| -> Box<dyn Agent> {
            match kind {
                AgentKind::Claude => Box::new(ClaudeAgent),
                AgentKind::Kiro => Box::new(KiroAgent),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds_for(selection: AgentArg) -> Vec<AgentKind> {
        agents_for(selection)
            .iter()
            .map(|agent| agent.kind())
            .collect()
    }

    #[test]
    fn agents_for_claude_returns_only_claude() {
        assert_eq!(kinds_for(AgentArg::Claude), vec![AgentKind::Claude]);
    }

    #[test]
    fn agents_for_kiro_returns_only_kiro() {
        assert_eq!(kinds_for(AgentArg::Kiro), vec![AgentKind::Kiro]);
    }

    #[test]
    fn agents_for_all_returns_claude_then_kiro() {
        assert_eq!(
            kinds_for(AgentArg::All),
            vec![AgentKind::Claude, AgentKind::Kiro]
        );
    }
}
