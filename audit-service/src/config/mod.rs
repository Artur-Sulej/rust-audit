use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Settings {
    pub verify_https: bool,
    pub database: DatabaseSettings,
    pub application: ApplicationSettings,
}

#[derive(Debug, Deserialize)]
pub struct ApplicationSettings {
    pub url: String,
    pub port: u16,
}

#[derive(Debug, Deserialize)]
pub struct DatabaseSettings {
    pub url: String,
    pub max_connections: u32,
}

impl Settings {
    pub fn new() -> Result<Self, config::ConfigError> {
        let run_mode = std::env::var("RUN_MODE").unwrap_or_else(|_| "development".into());

        let s = config::Config::builder()
            // Start with defaults or file-based configs if we had them
            // .add_source(config::File::with_name("config/default"))
            // Add environment variables (e.g. AUDIT_DATABASE_URL ...)
            .add_source(config::Environment::with_prefix("AUDIT").separator("__"))
            .build()?;

        s.try_deserialize()
    }
}
