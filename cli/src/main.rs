mod block;
mod cli;
mod content;
mod context;
mod error;
mod interactive;
mod ui;

use crate::cli::{Cli, Command};
use crate::content::{ContentSource, EmbeddedContent, SkillOrigin};
use crate::context::{AgentKind, Context};
use crate::interactive::WizardOutcome;
use crate::interactive::answers::into_command;
use crate::ui::Ui;
use clap::{CommandFactory, Parser};
use std::io::IsTerminal;
use std::process::ExitCode;

const USAGE_ERROR_CODE: u8 = 2;

fn main() -> anyhow::Result<ExitCode> {
    let cli = Cli::parse();
    let ui = Ui::detect();

    match cli.command {
        Some(command) => run_command(&command, &ui).map(|()| ExitCode::SUCCESS),
        None if stdin_and_stdout_are_terminals() => run_wizard(&ui),
        None => {
            ui.print_error(Cli::command().render_help());
            Ok(ExitCode::from(USAGE_ERROR_CODE))
        }
    }
}

fn stdin_and_stdout_are_terminals() -> bool {
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

fn run_wizard(ui: &Ui) -> anyhow::Result<ExitCode> {
    match interactive::run_wizard(ui)? {
        WizardOutcome::Cancelled => Ok(ExitCode::FAILURE),
        WizardOutcome::Completed(answers) => {
            run_command(&into_command(answers), ui)?;
            interactive::finish()?;
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn run_command(command: &Command, ui: &Ui) -> anyhow::Result<()> {
    let common = command.common_args();
    let context = Context::from_env(common.env_overrides())?;

    match command {
        Command::Install(args) if args.dry_run => {
            print_target_dirs(&context, &common.agent.agents(), ui);
            print_embedded_content(&EmbeddedContent, ui)?;
        }
        command => ui.print(ui.muted(format!("{}: not implemented", command.name()))),
    }
    Ok(())
}

fn print_target_dirs(context: &Context, agents: &[AgentKind], ui: &Ui) {
    for agent in agents {
        let label = match agent {
            AgentKind::Claude => "claude",
            AgentKind::Kiro => "kiro",
        };
        ui.print(ui.item(label, context.agent_dir(*agent).display()));
    }
}

fn print_embedded_content(source: &impl ContentSource, ui: &Ui) -> anyhow::Result<()> {
    for skill in source.skills()? {
        let origin = match skill.origin {
            SkillOrigin::Own => "own",
            SkillOrigin::Vendor => "vendor",
        };

        ui.print(ui.item("skill", format!("{} ({origin})", skill.name)));
    }

    ui.print(ui.item("knowledge files", source.knowledge_files().len()));
    Ok(())
}
