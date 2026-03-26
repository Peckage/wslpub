mod cli;
mod commands;
mod config;
mod models;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Publish {
            port,
            distro,
            host_ip,
        } => commands::publish::run(port, distro, host_ip),
        Commands::Remove { port } => commands::remove::run(port),
        Commands::List => commands::list::run(),
        Commands::Refresh => commands::refresh::run(),
    }
}
