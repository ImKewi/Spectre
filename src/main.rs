mod commands;
mod data;
mod environment;
mod events;
mod shard;

use std::{collections::HashMap, sync::Arc};

use sqlx::{Pool, Postgres, migrate::Migrator, postgres::PgPool};
use tracing_subscriber::EnvFilter;
use twilight_gateway::{Intents, Shard, ShardId};
use twilight_http::Client;
use twilight_model::id::{Id, marker::ApplicationMarker};
use twilight_standby::Standby;

#[allow(dead_code)]
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[derive(Clone)]
pub struct BotState {
    pub pool: Arc<Pool<Postgres>>,
    pub application_id: Arc<Id<ApplicationMarker>>,
    pub http: Arc<Client>,
    pub standby: Arc<Standby>,
    pub commands: Arc<HashMap<String, String>>,
}

#[tokio::main]
async fn main() -> Result<()> {
    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("[RustLS] (Ring) couldnt install");

    let env = environment::Environment::load()?;
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    // Connect to Database
    let migrator: Migrator = sqlx::migrate!("./src/migrations");
    let pool = PgPool::connect(&env.database_url).await?;
    migrator.run(&pool).await?;
    let pool = Arc::new(pool);

    let intents = Intents::GUILD_MESSAGES | Intents::DIRECT_MESSAGES | Intents::MESSAGE_CONTENT;
    let shard = Shard::new(ShardId::ONE, env.discord_bot_token.clone(), intents);
    let http = Arc::new(Client::new(env.discord_bot_token));
    let standby = Arc::new(Standby::new());

    // Get commands
    let mut built_global_commands = vec![];
    let mut all_global_commands = HashMap::new();
    for (_, command) in commands::GLOBALLY_REGISTERED.iter() {
        if let Some(chat_input) = &command.chat_input {
            all_global_commands.insert(
                format!("chatinput-{}", chat_input.name),
                command.internal_command_id.to_string(),
            );
            built_global_commands.push(chat_input.build(None));
        }
        if let Some(user) = &command.user {
            all_global_commands.insert(
                format!("user-{}", user.name),
                command.internal_command_id.to_string(),
            );
            built_global_commands.push(user.build(None));
        }
        if let Some(message) = &command.message {
            all_global_commands.insert(
                format!("message-{}", message.name),
                command.internal_command_id.to_string(),
            );
            built_global_commands.push(message.build(None));
        }
    }

    let mut all_guild_commands = HashMap::new();
    for (_, command) in commands::GUILD_REGISTERED.iter() {
        if let Some(chat_input) = &command.chat_input {
            all_guild_commands.insert(
                format!("chatinput-{}", chat_input.name),
                command.internal_command_id.to_string(),
            );
        }
        if let Some(user) = &command.user {
            all_guild_commands.insert(
                format!("user-{}", user.name),
                command.internal_command_id.to_string(),
            );
        }
        if let Some(message) = &command.message {
            all_guild_commands.insert(
                format!("message-{}", message.name),
                command.internal_command_id.to_string(),
            );
        }
    }

    let application_id = Arc::new(http.current_user_application().await?.model().await?.id);
    let state = BotState {
        pool: pool,
        application_id: application_id,
        http: http,
        standby: standby,
        commands: Arc::new(all_global_commands),
    };

    // At some point build a better command manager for global commands
    if env.sync_global_commands {
        println!("syncing global commands");
        state
            .http
            .interaction(*state.application_id)
            .set_global_commands(&built_global_commands)
            .await?;
    }

    shard::run(shard, state).await?;
    Ok(())
}
