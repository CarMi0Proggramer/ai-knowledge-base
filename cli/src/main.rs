mod cli;

use crate::cli::Cli;
use clap::Parser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    println!("{}: no implementado", cli.command.name());
    Ok(())
}
