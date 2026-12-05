use crate::Result;
use std::env;

#[derive(Clone)]
pub struct Environment {
    pub discord_bot_token: String,
    pub sync_global_commands: bool,
    pub database_url: String,
}

impl Environment {
    pub fn load() -> Result<Self> {
        dotenvy::dotenv()?;
        Ok(Self {
            discord_bot_token: env::var("DISCORD_BOT_TOKEN")
                .map_err(|_| "Missing DISCORD_BOT_TOKEN in env values")?,
            sync_global_commands: env::var("SYNC_GLOBAL_COMMANDS")
                .map(|value| value.parse::<bool>().unwrap_or(false))
                .unwrap_or(false),
            database_url: env::var("DATABASE_URL")
                .map_err(|_| "Missing DATABASE_URL in env values")?,
        })
    }
}
