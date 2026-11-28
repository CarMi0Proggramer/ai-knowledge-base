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

#[derive(Args, Debug)]
pub struct CommonArgs {
    #[arg(long, value_enum, default_value_t = ScopeArg::Global)]
    pub scope: ScopeArg,

    #[arg(long, value_enum, default_value_t = AgentArg::All)]
    pub agent: AgentArg,

    #[arg(long)]
    pub project_dir: Option<PathBuf>,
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
