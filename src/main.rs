use clap::Parser;
use thiserror::Error;

mod cli;

fn main() -> Result<(), RootError> {
    let _cli = cli::Cli::parse();
    Ok(())
}

#[derive(Debug, Error)]
pub(crate) enum RootError {}
