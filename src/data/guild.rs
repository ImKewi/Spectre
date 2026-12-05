use crate::Result;
use sqlx::{FromRow, Pool, Postgres};

#[derive(Debug, FromRow)]
pub struct GuildModel {
    #[allow(dead_code)]
    pub id: i64,
    #[allow(dead_code)]
    pub features: Vec<String>,
    #[allow(dead_code)]
    pub whitelisted: bool,
}

pub async fn fetch_guild(pool: &Pool<Postgres>, guild_id: i64) -> Result<GuildModel> {
    Ok(sqlx::query_as::<_, GuildModel>("INSERT INTO guilds (id) VALUES ($1) ON CONFLICT (id) DO UPDATE SET id = EXCLUDED.id RETURNING *")
    .bind(guild_id)
    .fetch_one(pool)
    .await?)
}
