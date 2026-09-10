use clap::Parser;
use thiserror::Error;

mod config;
mod cli;

fn main() -> Result<(), RootError> {
    let config = config::load();

    let _cli = cli::Cli::parse();
    Ok(())
}

#[derive(Debug, Error)]
pub(crate) enum RootError {}
