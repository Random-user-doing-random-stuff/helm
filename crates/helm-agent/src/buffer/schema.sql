CREATE TABLE IF NOT EXISTS pending_metrics (
    seq             INTEGER PRIMARY KEY AUTOINCREMENT,
    ts              INTEGER NOT NULL,        -- unix millis
    cpu_pct         REAL,
    mem_pct         REAL,
    disk_pct        REAL,
    temp_cpu_c      REAL,
    payload_json    TEXT NOT NULL,
    sent_at         INTEGER
);

CREATE INDEX IF NOT EXISTS idx_pending_ts ON pending_metrics(ts);

CREATE TABLE IF NOT EXISTS pending_acks (
    command_id      TEXT PRIMARY KEY,
    state           TEXT NOT NULL,
    at              INTEGER NOT NULL,
    payload_json    TEXT
);

CREATE TABLE IF NOT EXISTS meta (
    key             TEXT PRIMARY KEY,
    value           TEXT NOT NULL
);
