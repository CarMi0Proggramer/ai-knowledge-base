use clap::{CommandFactory, Parser};
use kb::agents::{Agent, agents_for};
use kb::cli::{Cli, Command, CommonArgs, MutatingArgs};
use kb::content::{ContentSource, EmbeddedContent, SkillOrigin};
use kb::context::{AgentKind, Context};
use kb::doctor;
use kb::error::AgentError;
use kb::executor;
use kb::interactive::answers::into_command;
use kb::interactive::{self, WizardOutcome};
use kb::plan::Plan;
use kb::ui::Ui;
use kb::ui::doctor_view::render_report;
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

fn main() -> ExitCode {
    let cli = Cli::parse();
    let ui = Ui::detect();

    match run(cli, &ui) {
        Ok(exit_code) => exit_code,
        Err(error) => {
            ui.print_error(format!("error: {error:#}"));
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli, ui: &Ui) -> anyhow::Result<ExitCode> {
    match cli.command {
        Some(command) => run_command(&command, ui),
        None if stdin_and_stdout_are_terminals() => run_wizard(ui),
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
            let exit_code = run_command(&into_command(answers), ui)?;
            interactive::finish()?;
            Ok(exit_code)
        }
    }
}

fn run_command(command: &Command, ui: &Ui) -> anyhow::Result<ExitCode> {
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
        Command::Doctor(args) => run_doctor(args, &context, ui),
    }
}

fn run_doctor(args: &CommonArgs, context: &Context, ui: &Ui) -> anyhow::Result<ExitCode> {
    let mut findings = Vec::new();
    for agent in agents_for(&args.agent) {
        findings.extend(agent.diagnose(context, &EmbeddedContent)?);
    }
    ui.print(render_report(ui, &findings));
    Ok(doctor::exit_code(&findings))
}

impl MutatingRun<'_> {
    fn execute(&self, operation: Operation) -> anyhow::Result<ExitCode> {
        let plans = self.plan_per_agent(operation)?;
        if !self.args.dry_run {
            self.apply(&plans)?;
            return Ok(ExitCode::SUCCESS);
        }
        if operation == Operation::Install {
            print_embedded_content(&EmbeddedContent, self.ui)?;
        }
        self.preview(&plans);
        Ok(ExitCode::SUCCESS)
    }

    fn plan_per_agent(&self, operation: Operation) -> anyhow::Result<Vec<AgentPlan>> {
        agents_for(&self.args.common.agent)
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
