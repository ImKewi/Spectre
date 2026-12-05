CREATE TABLE IF NOT EXISTS guilds (
    id BIGINT PRIMARY KEY,
    features TEXT[] NOT NULL DEFAULT '{}',
    whitelisted BOOLEAN NOT NULL DEFAULT FALSE
);

CREATE TABLE IF NOT EXISTS guild_settings (
    guild_id BIGINT REFERENCES guilds(id) ON DELETE CASCADE,
    key TEXT NOT NULL,
    value JSONB,
    PRIMARY KEY (guild_id, key)
);

CREATE TABLE IF NOT EXISTS guild_commands (
    guild_id BIGINT REFERENCES guilds(id) ON DELETE CASCADE,
    internal_command_id TEXT NOT NULL,
    discord_command_id BIGINT NOT NULL,
    PRIMARY KEY(guild_id, internal_command_id)
);
