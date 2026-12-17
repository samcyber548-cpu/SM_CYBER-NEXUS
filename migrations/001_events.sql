CREATE TABLE IF NOT EXISTS sentinel_events (
    event_id UUID PRIMARY KEY,
    timestamp TIMESTAMPTZ NOT NULL,
    host TEXT NOT NULL,
    source TEXT NOT NULL,
    category TEXT NOT NULL,
    severity TEXT NOT NOT NULL,
    source_ip TEXT,
    actor_type TEXT NOT NULL,
    actor_id TEXT,
    action TEXT NOT NULL,
    target TEXT NOT NULL,
    result TEXT NOT NULL,
    event_json JSONB NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_sentinel_events_timestamp
    ON sentinel_events (timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_sentinel_events_source_category
    ON sentinel_events (source, category);
