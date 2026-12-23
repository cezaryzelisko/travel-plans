use std::env;

pub struct Config {
    pub database_url: String,
    pub api_address: String,
}

impl Config {
    const DATABASE_URL_KEY: &'static str = "DATABASE_URL";
    const API_ADDRESS_KEY: &'static str = "API_ADDRESS";

    pub fn from_env() -> Result<Self, ConfigError> {
        let database_url = Self::read_env_var(Self::DATABASE_URL_KEY)?;
        let api_address = Self::read_env_var(Self::API_ADDRESS_KEY)?;

        Ok(Config {
            database_url,
            api_address,
        })
    }

    fn read_env_var(var: &'static str) -> Result<String, ConfigError> {
        env::var(var).map_err(|e| ConfigError::new(var, e))
    }
}

#[derive(Debug, thiserror::Error)]
#[error("cannot read config {name}")]
pub struct ConfigError {
    name: &'static str,
    #[source]
    source: env::VarError,
}

impl ConfigError {
    fn new(name: &'static str, source: env::VarError) -> Self {
        Self { name, source }
    }
}
