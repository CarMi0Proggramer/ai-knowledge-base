mod antigravity;
mod claude;
mod kiro;
mod managed_file;
mod shared;
pub mod stub;

pub use antigravity::AntigravityAgent;
pub use claude::ClaudeAgent;
pub use kiro::KiroAgent;

use crate::cli::{AgentArg, resolve_agents};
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

pub fn agents_for(selection: &[AgentArg]) -> Vec<Box<dyn Agent>> {
    resolve_agents(selection)
        .into_iter()
        .map(|kind| -> Box<dyn Agent> {
            match kind {
                AgentKind::Claude => Box::new(ClaudeAgent),
                AgentKind::Kiro => Box::new(KiroAgent),
                AgentKind::Antigravity => Box::new(AntigravityAgent),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds_for(selection: &[AgentArg]) -> Vec<AgentKind> {
        agents_for(selection)
            .iter()
            .map(|agent| agent.kind())
            .collect()
    }

    #[test]
    fn agents_for_single_selection_returns_only_that_agent() {
        assert_eq!(kinds_for(&[AgentArg::Claude]), vec![AgentKind::Claude]);
        assert_eq!(kinds_for(&[AgentArg::Kiro]), vec![AgentKind::Kiro]);
        assert_eq!(
            kinds_for(&[AgentArg::Antigravity]),
            vec![AgentKind::Antigravity]
        );
    }

    #[test]
    fn agents_for_all_returns_every_agent_in_canonical_order() {
        assert_eq!(
            kinds_for(&[AgentArg::All]),
            vec![AgentKind::Claude, AgentKind::Kiro, AgentKind::Antigravity]
        );
    }

    #[test]
    fn agents_for_subset_deduplicates_and_keeps_canonical_order() {
        assert_eq!(
            kinds_for(&[
                AgentArg::Antigravity,
                AgentArg::Claude,
                AgentArg::Antigravity
            ]),
            vec![AgentKind::Claude, AgentKind::Antigravity]
        );
    }

    #[test]
    fn agents_for_selection_with_all_resolves_to_all_without_duplicates() {
        assert_eq!(
            kinds_for(&[AgentArg::Claude, AgentArg::All]),
            vec![AgentKind::Claude, AgentKind::Kiro, AgentKind::Antigravity]
        );
    }
}
