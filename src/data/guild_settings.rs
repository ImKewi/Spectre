use serde::{Serialize, de::DeserializeOwned};
use sqlx::{Pool, Postgres, Row};

use crate::Result;

#[derive(Serialize)]
pub struct GuildSettings {
    pub manager_users: Vec<i64>,
    pub manager_roles: Vec<i64>,
}

impl Default for GuildSettings {
    fn default() -> Self {
        Self {
            manager_roles: vec![],
            manager_users: vec![],
        }
    }
}

impl GuildSettings {
    #[allow(dead_code)]
    pub async fn fetch(pool: &Pool<Postgres>, guild_id: i64) -> Result<Self> {
        let rows = sqlx::query("SELECT key, value FROM guild_settings WHERE guild_id = $1")
            .bind(guild_id)
            .fetch_all(pool)
            .await?;

        let mut item = Self::default();

        for row in rows {
            let key: String = row.try_get("key")?;
            let value: serde_json::Value = row.try_get("value")?;
            match key.as_str() {
                "manager_users" => item.manager_users = serde_json::from_value::<Vec<i64>>(value)?,
                "manager_roles" => item.manager_roles = serde_json::from_value::<Vec<i64>>(value)?,
                _ => return Err("Not a key".into()),
            }
        }

        Ok(item)
    }

    #[allow(dead_code)]
    pub fn get(&self, key: &str) -> Option<serde_json::Value> {
        serde_json::to_value(self).ok()?.get(key).cloned()
    }

    #[allow(dead_code)]
    pub fn get_with_kind<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        let value = serde_json::to_value(self).ok()?.get(key)?.clone();
        serde_json::from_value(value).ok()
    }
}
