use crate::context::{AgentKind, EnvOverrides, Scope};
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeArg {
    Global,
    Project,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentArg {
    Claude,
    Kiro,
    Antigravity,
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

impl From<Scope> for ScopeArg {
    fn from(scope: Scope) -> ScopeArg {
        match scope {
            Scope::Global => ScopeArg::Global,
            Scope::Project => ScopeArg::Project,
        }
    }
}

impl From<AgentKind> for AgentArg {
    fn from(agent: AgentKind) -> AgentArg {
        match agent {
            AgentKind::Claude => AgentArg::Claude,
            AgentKind::Kiro => AgentArg::Kiro,
            AgentKind::Antigravity => AgentArg::Antigravity,
        }
    }
}

impl AgentArg {
    pub fn agents(self) -> Vec<AgentKind> {
        match self {
            AgentArg::Claude => vec![AgentKind::Claude],
            AgentArg::Kiro => vec![AgentKind::Kiro],
            AgentArg::Antigravity => vec![AgentKind::Antigravity],
            AgentArg::All => AgentKind::ALL.to_vec(),
        }
    }
}

pub fn resolve_agents(selection: &[AgentArg]) -> Vec<AgentKind> {
    if selection.is_empty() || selection.contains(&AgentArg::All) {
        return AgentKind::ALL.to_vec();
    }

    AgentKind::ALL
        .into_iter()
        .filter(|kind| selection.contains(&AgentArg::from(*kind)))
        .collect()
}

#[derive(Args, Debug, PartialEq, Eq)]
pub struct CommonArgs {
    #[arg(long, value_enum, default_value_t = ScopeArg::Global)]
    pub scope: ScopeArg,

    #[arg(
        long,
        value_enum,
        value_delimiter = ',',
        default_values_t = [AgentArg::All]
    )]
    pub agent: Vec<AgentArg>,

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

#[derive(Args, Debug, PartialEq, Eq)]
pub struct MutatingArgs {
    #[command(flatten)]
    pub common: CommonArgs,

    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Subcommand, Debug, PartialEq, Eq)]
pub enum Command {
    Install(MutatingArgs),
    Uninstall(MutatingArgs),
    Doctor(CommonArgs),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandKind {
    Install,
    Uninstall,
    Doctor,
}

pub struct CommandParts {
    pub kind: CommandKind,
    pub common: CommonArgs,
    pub dry_run: bool,
}

impl Command {
    pub fn from_parts(parts: CommandParts) -> Command {
        let CommandParts {
            kind,
            common,
            dry_run,
        } = parts;

        match kind {
            CommandKind::Install => Command::Install(MutatingArgs { common, dry_run }),
            CommandKind::Uninstall => Command::Uninstall(MutatingArgs { common, dry_run }),
            CommandKind::Doctor => Command::Doctor(common),
        }
    }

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
    about = "Install the knowledge base into Claude Code, Kiro CLI and Antigravity"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}
