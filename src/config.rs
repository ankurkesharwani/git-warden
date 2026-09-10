use std::{
    env, fs::{self, OpenOptions}, io::{Read, Write}, path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use thiserror::Error;

const GIT_WARDEN_CONFIG_PATH: &str = "GIT_WARDEN_CONFIG_PATH";

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    #[allow(dead_code)]
    pub repositories: Vec<RepositoryConfig>,
    
    #[allow(dead_code)]
    pub is_disabled: bool
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RepositoryConfig {
    pub path: PathBuf,
    pub is_disabled: bool,
    pub disabled_hooks: Vec<String>
}

pub fn load() -> Result<Config, ConfigError> {
    write_default_config_if_not_exist()?;

    Ok(Config {
        repositories: Vec::new(), 
        is_disabled: false,
    })
}

fn get_config_dir_path() -> Result<PathBuf, EnvDirError> {
    Ok(std::env::var(GIT_WARDEN_CONFIG_PATH).map(PathBuf::from)?)
}

fn get_config_file_path() -> Result<PathBuf, EnvDirError> {
    get_config_dir_path().map(|path| path.join("/config.yaml"))
}

fn write_default_config_if_not_exist() -> Result<(), ConfigFileError> {
    let config_file_path = get_config_file_path()?;
    let config_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&config_file_path);

    match config_file {
        Ok(mut file) => {
            let empty_config = Config {
                repositories: Vec::new(),
                is_disabled: false
            };
            let serialised_config = serde_yaml::to_string(&empty_config)?;
            file.write_all(serialised_config.as_bytes())?; // Config is very small so this is fine.
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(source) => {
            return Err(ConfigFileError::IoError(source));
        }
    }

    Ok(())
}

#[derive(Debug, Error)]
pub(crate) enum ConfigError {
    #[error("{0}")]
    EnvDirError(#[from] EnvDirError),

    #[error("{0}")]
    ConfigFileError(#[from] ConfigFileError),
}

#[derive(Debug, Error)]
pub(crate) enum EnvDirError {
    #[error("{0}")]
    IoError(#[from] std::io::Error),

    #[error("{0}")]
    VarError(#[from] std::env::VarError),
}

#[derive(Debug, Error)]
pub(crate) enum ConfigFileError {
    #[error("{0}")]
    IoError(#[from] std::io::Error),

    #[error("Failed to serialize/deserialize config")]
    SerializationError(#[from] serde_yaml::Error),

    #[error("{0}")]
    EnvDirError(#[from] EnvDirError),
}
