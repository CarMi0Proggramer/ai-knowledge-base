pub mod answers;

use self::answers::{WizardAction, WizardAnswers, WizardMode};
use crate::context::{AgentKind, Scope};
use crate::ui::Ui;
use crate::ui::theme::KbTheme;
use std::io;
use std::path::PathBuf;

const CANCELLED_MESSAGE: &str = "Cancelled";
const FINISHED_MESSAGE: &str = "Done";

pub enum WizardOutcome {
    Completed(WizardAnswers),
    Cancelled,
}

pub fn run_wizard(ui: &Ui) -> io::Result<WizardOutcome> {
    cliclack::set_theme(KbTheme::new(ui.color_depth()));

    match collect_answers() {
        Ok(answers) => Ok(WizardOutcome::Completed(answers)),
        Err(error) if error.kind() == io::ErrorKind::Interrupted => {
            cliclack::outro_cancel(CANCELLED_MESSAGE)?;
            Ok(WizardOutcome::Cancelled)
        }
        Err(error) => Err(error),
    }
}

pub fn finish() -> io::Result<()> {
    cliclack::outro(FINISHED_MESSAGE)
}

fn collect_answers() -> io::Result<WizardAnswers> {
    cliclack::intro(format!(
        "{} {}",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION")
    ))?;

    let action = ask_action()?;
    let agents = ask_agents()?;
    let scope = ask_scope()?;
    let project_dir = match scope {
        Scope::Project => Some(ask_project_dir()?),
        Scope::Global => None,
    };
    let mode = ask_mode(action)?;

    Ok(WizardAnswers {
        action,
        agents,
        scope,
        project_dir,
        mode,
    })
}

fn ask_action() -> io::Result<WizardAction> {
    cliclack::select("What do you want to do?")
        .item(WizardAction::Install, "Install", "")
        .item(WizardAction::Uninstall, "Uninstall", "")
        .item(WizardAction::Doctor, "Diagnose", "read-only")
        .interact()
}

fn ask_agents() -> io::Result<Vec<AgentKind>> {
    cliclack::multiselect("Which agents?")
        .item(AgentKind::Claude, "Claude Code", "")
        .item(AgentKind::Kiro, "Kiro CLI", "")
        .item(AgentKind::Antigravity, "Antigravity", "")
        .initial_values(AgentKind::ALL.to_vec())
        .required(true)
        .interact()
}

fn ask_scope() -> io::Result<Scope> {
    cliclack::select("Where?")
        .item(Scope::Global, "Global", "your user folder")
        .item(Scope::Project, "Project", "a specific folder")
        .interact()
}

fn ask_project_dir() -> io::Result<PathBuf> {
    let current_dir = std::env::current_dir()?;
    let chosen: String = cliclack::input("Project folder")
        .default_input(&current_dir.to_string_lossy())
        .validate(|input: &String| validate_project_dir(input))
        .interact()?;
    Ok(PathBuf::from(chosen.trim()))
}

fn validate_project_dir(input: &str) -> Result<(), String> {
    let path = PathBuf::from(input.trim());
    if path.is_dir() {
        Ok(())
    } else {
        Err("The folder does not exist or is not a folder".to_string())
    }
}

fn ask_mode(action: WizardAction) -> io::Result<WizardMode> {
    if action == WizardAction::Doctor {
        return Ok(WizardMode::Preview);
    }

    let mode = cliclack::select("How should it run?")
        .item(WizardMode::Preview, "Preview (dry-run)", "writes nothing")
        .item(WizardMode::Apply, "Apply", "")
        .initial_value(WizardMode::Preview)
        .interact()?;

    if action == WizardAction::Uninstall && mode == WizardMode::Apply {
        return confirm_uninstall();
    }

    Ok(mode)
}

fn confirm_uninstall() -> io::Result<WizardMode> {
    let confirmed = cliclack::confirm("This will remove what kb installed. Continue?")
        .initial_value(false)
        .interact()?;

    Ok(if confirmed {
        WizardMode::Apply
    } else {
        WizardMode::Preview
    })
}
