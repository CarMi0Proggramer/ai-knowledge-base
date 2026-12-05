use clap::{CommandFactory, Parser};
use kb::agents::{Agent, agents_for};
use kb::cli::{Cli, Command, MutatingArgs};
use kb::content::{ContentSource, EmbeddedContent, SkillOrigin};
use kb::context::{AgentKind, Context};
use kb::error::AgentError;
use kb::executor;
use kb::interactive::answers::into_command;
use kb::interactive::{self, WizardOutcome};
use kb::plan::Plan;
use kb::ui::Ui;
use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE_ERROR_CODE: u8 = 2;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Operation {
    Install,
    Uninstall,
}

struct MutatingRun<'a> {
    args: &'a MutatingArgs,
    context: &'a Context,
    ui: &'a Ui,
}

struct AgentPlan {
    agent: AgentKind,
    agent_dir: PathBuf,
    plan: Plan,
}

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
        Command::Install(args) => MutatingRun {
            args,
            context: &context,
            ui,
        }
        .execute(Operation::Install),
        Command::Uninstall(args) => MutatingRun {
            args,
            context: &context,
            ui,
        }
        .execute(Operation::Uninstall),
        command => {
            ui.print(ui.muted(format!("{}: not implemented", command.name())));
            Ok(())
        }
    }
}

impl MutatingRun<'_> {
    fn execute(&self, operation: Operation) -> anyhow::Result<()> {
        let plans = self.plan_per_agent(operation)?;
        if !self.args.dry_run {
            return self.apply(&plans);
        }
        if operation == Operation::Install {
            print_embedded_content(&EmbeddedContent, self.ui)?;
        }
        self.preview(&plans);
        Ok(())
    }

    fn plan_per_agent(&self, operation: Operation) -> anyhow::Result<Vec<AgentPlan>> {
        agents_for(self.args.common.agent)
            .iter()
            .map(|agent| {
                Ok(AgentPlan {
                    agent: agent.kind(),
                    agent_dir: self.context.agent_dir(agent.kind()),
                    plan: self.plan_for(agent.as_ref(), operation)?,
                })
            })
            .collect()
    }

    fn plan_for(&self, agent: &dyn Agent, operation: Operation) -> Result<Plan, AgentError> {
        match operation {
            Operation::Install => agent.plan_install(self.context, &EmbeddedContent),
            Operation::Uninstall => agent.plan_uninstall(self.context),
        }
    }

    fn apply(&self, plans: &[AgentPlan]) -> anyhow::Result<()> {
        for agent_plan in plans {
            executor::validate(&agent_plan.plan)?;
        }
        for agent_plan in plans {
            let report = executor::apply(&agent_plan.plan)?;
            self.ui.print_section_start(agent_plan.agent.title());
            self.ui.print_report(&report);
            self.ui.print_notes(&agent_plan.plan);
            self.ui.print_section_end();
        }
        Ok(())
    }

    fn preview(&self, plans: &[AgentPlan]) {
        for agent_plan in plans {
            self.ui.print_section_start(agent_plan.agent.title());
            self.ui.print(
                self.ui
                    .item(agent_plan.agent.name(), agent_plan.agent_dir.display()),
            );
            self.ui.print_plan(&agent_plan.plan);
            self.ui.print_section_end();
        }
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
    ui.print_section_end();
    Ok(())
}
