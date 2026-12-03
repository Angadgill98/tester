CREATE TABLE IF NOT EXISTS sequences (
    sequence_id TEXT PRIMARY KEY,
    app_id TEXT NOT NULL,
    sequence_name TEXT NOT NULL,
    actions TEXT NOT NULL DEFAULT '[]',
    root_sequences TEXT NOT NULL DEFAULT '{}',
    sub_sequences TEXT NOT NULL DEFAULT '{}',
    next TEXT
);