CREATE TABLE IF NOT EXISTS bridge_saves (
    user_id INTEGER PRIMARY KEY,
    pos_x REAL NOT NULL DEFAULT 32.0,
    pos_y REAL NOT NULL DEFAULT 112.0,
    map_id TEXT NOT NULL DEFAULT 'vector_bridge',
    bridge_open INTEGER NOT NULL DEFAULT 0 CHECK (bridge_open IN (0, 1)),
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS player_vectors (
    id INTEGER PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    item_id INTEGER NOT NULL,
    label TEXT NOT NULL,
    x REAL NOT NULL,
    y REAL NOT NULL,
    UNIQUE (user_id, item_id)
);
