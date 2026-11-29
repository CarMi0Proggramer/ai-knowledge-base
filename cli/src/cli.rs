use crate::context::{AgentKind, EnvOverrides, Scope};
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum ScopeArg {
    Global,
    Project,
}

#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum AgentArg {
    Claude,
    Kiro,
    All,
}

impl From<ScopeArg> for Scope {
    fn from(scope: ScopeArg) -> Scope {
        match scope {
            ScopeArg::Global => Scope::Global,
            ScopeArg::Project => Scope::Project,
        }
    }
}

impl AgentArg {
    pub fn agents(self) -> Vec<AgentKind> {
        match self {
            AgentArg::Claude => vec![AgentKind::Claude],
            AgentArg::Kiro => vec![AgentKind::Kiro],
            AgentArg::All => vec![AgentKind::Claude, AgentKind::Kiro],
        }
    }
}

#[derive(Args, Debug)]
pub struct CommonArgs {
    #[arg(long, value_enum, default_value_t = ScopeArg::Global)]
    pub scope: ScopeArg,

    #[arg(long, value_enum, default_value_t = AgentArg::All)]
    pub agent: AgentArg,

    #[arg(long)]
    pub project_dir: Option<PathBuf>,
}

impl CommonArgs {
    pub fn env_overrides(&self) -> EnvOverrides {
        EnvOverrides {
            scope: self.scope.into(),
            project_dir: self.project_dir.clone(),
        }
    }
}

#[derive(Args, Debug)]
pub struct MutatingArgs {
    #[command(flatten)]
    pub common: CommonArgs,

    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    Install(MutatingArgs),
    Uninstall(MutatingArgs),
    Doctor(CommonArgs),
}

impl Command {
    pub fn name(&self) -> &'static str {
        match self {
            Command::Install(_) => "install",
            Command::Uninstall(_) => "uninstall",
            Command::Doctor(_) => "doctor",
        }
    }

    pub fn common_args(&self) -> &CommonArgs {
        match self {
            Command::Install(args) | Command::Uninstall(args) => &args.common,
            Command::Doctor(args) => args,
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "kb",
    version,
    about = "Install the knowledge base into Claude Code and Kiro CLI"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}
