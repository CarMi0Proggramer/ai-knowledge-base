use crate::cli::{AgentArg, Command, CommandKind, CommandParts, CommonArgs};
use crate::context::{AgentKind, Scope};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WizardAction {
    Install,
    Uninstall,
    Doctor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WizardMode {
    Preview,
    Apply,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WizardAnswers {
    pub action: WizardAction,
    pub agents: Vec<AgentKind>,
    pub scope: Scope,
    pub project_dir: Option<PathBuf>,
    pub mode: WizardMode,
}

pub fn into_command(answers: WizardAnswers) -> Command {
    let project_dir = match answers.scope {
        Scope::Project => answers.project_dir,
        Scope::Global => None,
    };

    Command::from_parts(CommandParts {
        kind: command_kind(answers.action),
        common: CommonArgs {
            scope: answers.scope.into(),
            agent: agent_args(&answers.agents),
            project_dir,
        },
        dry_run: answers.mode == WizardMode::Preview,
    })
}

fn command_kind(action: WizardAction) -> CommandKind {
    match action {
        WizardAction::Install => CommandKind::Install,
        WizardAction::Uninstall => CommandKind::Uninstall,
        WizardAction::Doctor => CommandKind::Doctor,
    }
}

fn agent_args(agents: &[AgentKind]) -> Vec<AgentArg> {
    let all_selected = AgentKind::ALL.iter().all(|kind| agents.contains(kind));
    if agents.is_empty() || all_selected {
        return vec![AgentArg::All];
    }

    AgentKind::ALL
        .into_iter()
        .filter(|kind| agents.contains(kind))
        .map(AgentArg::from)
        .collect()
}

#[cfg(test)]
mod tests;
