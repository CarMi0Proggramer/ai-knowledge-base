mod cli;
mod content;
mod context;
mod error;

use crate::cli::{Cli, Command};
use crate::content::{ContentSource, EmbeddedContent, SkillOrigin};
use crate::context::Context;
use clap::Parser;

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let common = cli.command.common_args();
    let context = Context::from_env(common.env_overrides())?;

    match &cli.command {
        Command::Install(args) if args.dry_run => {
            print_target_dirs(&context, &common.agent.agents());
            print_embedded_content(&EmbeddedContent)?;
        }
        command => println!("{}: not implemented", command.name()),
    }
    Ok(())
}

fn print_target_dirs(context: &Context, agents: &[context::AgentKind]) {
    for agent in agents {
        let label = match agent {
            context::AgentKind::Claude => "claude",
            context::AgentKind::Kiro => "kiro",
        };
        println!("{label}: {}", context.agent_dir(*agent).display());
    }
}

fn print_embedded_content(source: &impl ContentSource) -> anyhow::Result<()> {
    for skill in source.skills()? {
        let origin = match skill.origin {
            SkillOrigin::Own => "own",
            SkillOrigin::Vendor => "vendor",
        };

        println!("skill: {} ({origin})", skill.name);
    }

    println!("knowledge files: {}", source.knowledge_files().len());
    Ok(())
}
