use thiserror::Error;

fn main() -> Result<(), RootError> {
    Ok(())
}

#[derive(Debug, Error)]
pub(crate) enum RootError {}
