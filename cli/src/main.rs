use clap::{CommandFactory, Parser};
use kb::agents::agents_for;
use kb::cli::{Cli, Command, MutatingArgs};
use kb::content::{ContentSource, EmbeddedContent, SkillOrigin};
use kb::context::{AgentKind, Context};
use kb::executor;
use kb::interactive::answers::into_command;
use kb::interactive::{self, WizardOutcome};
use kb::plan::Plan;
use kb::ui::Ui;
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
        Command::Install(args) => run_install(args, &context, ui)?,
        command => ui.print(ui.muted(format!("{}: not implemented", command.name()))),
    }
    Ok(())
}

fn run_install(args: &MutatingArgs, context: &Context, ui: &Ui) -> anyhow::Result<()> {
    let plan = plan_install(args, context)?;

    if args.dry_run {
        print_target_dirs(context, &args.common.agent.agents(), ui);
        print_embedded_content(&EmbeddedContent, ui)?;
        ui.print_plan(&plan);
    } else {
        ui.print_report(&executor::apply(&plan)?);
        ui.print_notes(&plan);
    }
    Ok(())
}

fn plan_install(args: &MutatingArgs, context: &Context) -> anyhow::Result<Plan> {
    let mut plan = Plan::new();
    for agent in agents_for(args.common.agent) {
        plan.merge(agent.plan_install(context, &EmbeddedContent)?);
    }
    Ok(plan)
}

fn print_target_dirs(context: &Context, agents: &[AgentKind], ui: &Ui) {
    for agent in agents {
        ui.print(ui.item(agent.name(), context.agent_dir(*agent).display()));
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
