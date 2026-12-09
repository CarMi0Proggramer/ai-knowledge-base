use super::*;
use crate::cli::{MutatingArgs, ScopeArg};

fn answers(action: WizardAction, mode: WizardMode) -> WizardAnswers {
    WizardAnswers {
        action,
        agents: AgentKind::ALL.to_vec(),
        scope: Scope::Global,
        project_dir: None,
        mode,
    }
}

fn mutating_args(command: Command) -> MutatingArgs {
    match command {
        Command::Install(args) | Command::Uninstall(args) => args,
        Command::Doctor(_) => panic!("expected install or uninstall"),
    }
}

#[test]
fn install_preview_maps_to_install_with_dry_run() {
    let command = into_command(answers(WizardAction::Install, WizardMode::Preview));
    assert_eq!(command.name(), "install");
    assert!(mutating_args(command).dry_run);
}

#[test]
fn install_apply_maps_to_install_without_dry_run() {
    let command = into_command(answers(WizardAction::Install, WizardMode::Apply));
    assert_eq!(command.name(), "install");
    assert!(!mutating_args(command).dry_run);
}

#[test]
fn uninstall_apply_maps_to_uninstall_without_dry_run() {
    let command = into_command(answers(WizardAction::Uninstall, WizardMode::Apply));
    assert_eq!(command.name(), "uninstall");
    assert!(!mutating_args(command).dry_run);
}

#[test]
fn doctor_ignores_mode() {
    let preview = into_command(answers(WizardAction::Doctor, WizardMode::Preview));
    let apply = into_command(answers(WizardAction::Doctor, WizardMode::Apply));
    assert_eq!(preview.name(), "doctor");
    assert_eq!(preview, apply);
}

#[test]
fn all_agents_map_to_agent_all() {
    let command = into_command(answers(WizardAction::Install, WizardMode::Preview));
    assert_eq!(command.common_args().agent, vec![AgentArg::All]);
}

#[test]
fn single_agent_maps_to_that_agent() {
    let mut kiro_only = answers(WizardAction::Install, WizardMode::Preview);
    kiro_only.agents = vec![AgentKind::Kiro];
    let mut claude_only = answers(WizardAction::Install, WizardMode::Preview);
    claude_only.agents = vec![AgentKind::Claude];
    let mut antigravity_only = answers(WizardAction::Install, WizardMode::Preview);
    antigravity_only.agents = vec![AgentKind::Antigravity];

    assert_eq!(
        into_command(kiro_only).common_args().agent,
        vec![AgentArg::Kiro]
    );
    assert_eq!(
        into_command(claude_only).common_args().agent,
        vec![AgentArg::Claude]
    );
    assert_eq!(
        into_command(antigravity_only).common_args().agent,
        vec![AgentArg::Antigravity]
    );
}

#[test]
fn subset_of_agents_preserves_only_selected_agents() {
    let mut subset = answers(WizardAction::Install, WizardMode::Preview);
    subset.agents = vec![AgentKind::Antigravity, AgentKind::Claude];

    assert_eq!(
        into_command(subset).common_args().agent,
        vec![AgentArg::Claude, AgentArg::Antigravity]
    );
}

#[test]
fn project_scope_keeps_the_chosen_directory() {
    let mut project = answers(WizardAction::Install, WizardMode::Preview);
    project.scope = Scope::Project;
    project.project_dir = Some(PathBuf::from("/work/demo"));

    let command = into_command(project);
    assert_eq!(command.common_args().scope, ScopeArg::Project);
    assert_eq!(
        command.common_args().project_dir,
        Some(PathBuf::from("/work/demo"))
    );
}

#[test]
fn global_scope_drops_any_project_directory() {
    let mut global = answers(WizardAction::Install, WizardMode::Preview);
    global.project_dir = Some(PathBuf::from("/work/demo"));

    let command = into_command(global);
    assert_eq!(command.common_args().scope, ScopeArg::Global);
    assert_eq!(command.common_args().project_dir, None);
}
