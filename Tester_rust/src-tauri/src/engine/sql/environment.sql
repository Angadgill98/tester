CREATE TABLE IF NOT EXISTS environments (
    environment_id TEXT PRIMARY KEY,
    app_id TEXT NOT NULL,
    environment_name TEXT NOT NULL,
    keys_values TEXT NOT NULL DEFAULT '{}'
);