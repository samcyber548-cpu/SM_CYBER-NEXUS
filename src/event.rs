use anyhow::{Context, Result};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::{
    collections::HashMap,
    fs::{self, OpenOptions},
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Info,
    Notice,
    Warning,
    High,
    Critical,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Actor {
    #[serde(rename = "type")]
    pub actor_type: String,
    pub id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub event_id: String,
    pub timestamp: DateTime<Utc>,
    pub host: String,
    pub source: String,
    pub category: String,
    pub severity: Level,
    pub source_ip: Option<String>,
    pub actor: Actor,
    pub action: String,
    pub target: String,
    pub result: String,
    pub metadata: serde_json::Value,
}

impl Event {
    pub fn new(level: Level, category: &str, source: &str, message: &str) -> Self {
        Self::with_details(
            level,
            category,
            source,
            category,
            "local",
            "success",
            serde_json::json!({ "message": message }),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn with_details(
        level: Level,
        category: &str,
        source: &str,
        action: &str,
        target: &str,
        result: &str,
        metadata: serde_json::Value,
    ) -> Self {
        Self {
            event_id: Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            host: std::env::var("HOSTNAME").unwrap_or_else(|_| "unknown".to_string()),
            source: source.to_string(),
            category: category.to_string(),
            severity: level,
            source_ip: None,
            actor: Actor {
                actor_type: "anonymous".to_string(),
                id: None,
            },
            action: action.to_string(),
            target: target.to_string(),
            result: result.to_string(),
            metadata,
        }
    }

    pub fn description(&self) -> String {
        self.metadata
            .get("message")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(&self.action)
            .to_string()
    }

    fn dedup_key(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}",
            self.source,
            self.action,
            self.target,
            self.source_ip.as_deref().unwrap_or(""),
            self.result
        )
    }
}

pub struct EventProcessor {
    window_seconds: i64,
    seen: HashMap<String, DateTime<Utc>>,
}

impl EventProcessor {
    pub fn new(window_seconds: i64) -> Self {
        Self {
            window_seconds,
            seen: HashMap::new(),
        }
    }

    pub fn process(&mut self, event: &Event) -> bool {
        let key = event.dedup_key();
        let cutoff = event.timestamp - Duration::seconds(self.window_seconds);
        if self
            .seen
            .get(&key)
            .is_some_and(|timestamp| *timestamp >= cutoff)
        {
            return false;
        }
        self.seen.insert(key, event.timestamp);
        true
    }
}

pub struct EventStore {
    backend: EventBackend,
    processor: Mutex<EventProcessor>,
}

enum EventBackend {
    Jsonl(PathBuf),
    Postgres(PgPool),
}

impl EventStore {
    pub fn new(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!("failed to create event directory {}", parent.display())
            })?;
        }
        Ok(Self {
            backend: EventBackend::Jsonl(path),
            processor: Mutex::new(EventProcessor::new(60)),
        })
    }

    pub async fn new_postgres(database_url: &str) -> Result<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(database_url)
            .await
            .context("failed to connect to PostgreSQL event store")?;
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .context("failed to apply PostgreSQL event migrations")?;
        Ok(Self {
            backend: EventBackend::Postgres(pool),
            processor: Mutex::new(EventProcessor::new(60)),
        })
    }

    pub async fn append(&self, event: &Event) -> Result<bool> {
        let should_process = {
            let mut processor = self
                .processor
                .lock()
                .map_err(|_| anyhow::anyhow!("event processor lock is poisoned"))?;
            processor.process(event)
        };
        if !should_process {
            return Ok(false);
        }
        match &self.backend {
            EventBackend::Jsonl(path) => {
                let mut file = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                    .with_context(|| format!("failed to open event log {}", path.display()))?;
                serde_json::to_writer(&mut file, event).context("failed to serialize event")?;
                writeln!(file).context("failed to write event log")?;
            }
            EventBackend::Postgres(pool) => {
                sqlx::query(
                    "INSERT INTO sentinel_events (
                        event_id, timestamp, host, source, category, severity, source_ip,
                        actor_type, actor_id, action, target, result, event_json
                    ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13)
                    ON CONFLICT (event_id) DO NOTHING",
                )
                .bind(Uuid::parse_str(&event.event_id)?)
                .bind(event.timestamp)
                .bind(&event.host)
                .bind(&event.source)
                .bind(&event.category)
                .bind(format!("{:?}", event.severity).to_lowercase())
                .bind(&event.source_ip)
                .bind(&event.actor.actor_type)
                .bind(&event.actor.id)
                .bind(&event.action)
                .bind(&event.target)
                .bind(&event.result)
                .bind(serde_json::to_value(event)?)
                .execute(pool)
                .await
                .context("failed to insert event into PostgreSQL")?;
            }
        }
        Ok(true)
    }

    pub async fn recent(&self, limit: usize) -> Result<Vec<Event>> {
        match &self.backend {
            EventBackend::Jsonl(path) => recent_jsonl(path, limit),
            EventBackend::Postgres(pool) => {
                let values = sqlx::query_scalar::<_, serde_json::Value>(
                    "SELECT event_json FROM sentinel_events
                     ORDER BY timestamp DESC LIMIT $1",
                )
                .bind(limit as i64)
                .fetch_all(pool)
                .await
                .context("failed to read events from PostgreSQL")?;
                values
                    .into_iter()
                    .map(|value| {
                        serde_json::from_value(value).context("invalid event JSON from PostgreSQL")
                    })
                    .collect()
            }
        }
    }

    pub async fn purge_older_than(&self, retention_days: u64) -> Result<usize> {
        match &self.backend {
            EventBackend::Jsonl(path) => purge_jsonl(path, retention_days),
            EventBackend::Postgres(pool) => {
                let cutoff = Utc::now() - Duration::days(retention_days as i64);
                let result = sqlx::query("DELETE FROM sentinel_events WHERE timestamp < $1")
                    .bind(cutoff)
                    .execute(pool)
                    .await
                    .context("failed to purge PostgreSQL events")?;
                Ok(result.rows_affected() as usize)
            }
        }
    }
}

fn recent_jsonl(path: &Path, limit: usize) -> Result<Vec<Event>> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(error)
                .with_context(|| format!("failed to open event log {}", path.display()))
        }
    };

    let mut events = Vec::new();
    for line in BufReader::new(file).lines() {
        let line = line.context("failed to read event log")?;
        let event = serde_json::from_str::<Event>(&line)
            .with_context(|| format!("invalid event JSON in {}", path.display()))?;
        events.push(event);
    }
    events.reverse();
    events.truncate(limit);
    Ok(events)
}

fn purge_jsonl(path: &Path, retention_days: u64) -> Result<usize> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(error) => {
            return Err(error)
                .with_context(|| format!("failed to open event log {}", path.display()))
        }
    };

    let cutoff = Utc::now() - Duration::days(retention_days as i64);
    let mut retained = Vec::new();
    let mut removed = 0;
    for line in BufReader::new(file).lines() {
        let line = line.context("failed to read event log")?;
        let event = serde_json::from_str::<Event>(&line)
            .with_context(|| format!("invalid event JSON in {}", path.display()))?;
        if event.timestamp >= cutoff {
            retained.push(event);
        } else {
            removed += 1;
        }
    }

    let mut output = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)
        .with_context(|| format!("failed to rewrite event log {}", path.display()))?;
    for event in retained {
        serde_json::to_writer(&mut output, &event).context("failed to serialize event")?;
        writeln!(output).context("failed to write event log")?;
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn purges_events_outside_retention_window() {
        let path = std::env::temp_dir().join(format!("sentinel-events-{}.jsonl", Uuid::new_v4()));
        let store = EventStore::new(&path).unwrap();
        let mut old_event = Event::new(Level::Info, "TEST", "LOCAL", "old");
        old_event.timestamp = Utc::now() - Duration::days(8);
        store.append(&old_event).await.unwrap();

        assert_eq!(store.purge_older_than(7).await.unwrap(), 1);
        assert!(store.recent(10).await.unwrap().is_empty());
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn deduplicates_identical_events_within_window() {
        let mut processor = EventProcessor::new(60);
        let event = Event::new(Level::Warning, "SECURITY", "SSH", "failed login");
        assert!(processor.process(&event));
        assert!(!processor.process(&event));
    }

    #[tokio::test]
    async fn appends_after_log_rotation() {
        let path = std::env::temp_dir().join(format!("sentinel-rotate-{}.jsonl", Uuid::new_v4()));
        let store = EventStore::new(&path).unwrap();
        let first = Event::with_details(
            Level::Info,
            "TEST",
            "LOCAL",
            "before_rotation",
            "local",
            "success",
            serde_json::json!({}),
        );
        store.append(&first).await.unwrap();
        fs::write(&path, "").unwrap();
        let second = Event::with_details(
            Level::Info,
            "TEST",
            "LOCAL",
            "after_rotation",
            "local",
            "success",
            serde_json::json!({}),
        );
        store.append(&second).await.unwrap();
        assert_eq!(store.recent(10).await.unwrap().len(), 1);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn event_schema_contains_standard_fields() {
        let event = Event::new(Level::Info, "VPS", "COLLECTOR", "started");
        let json = serde_json::to_value(event).unwrap();
        assert!(json.get("event_id").is_some());
        assert!(json.get("timestamp").is_some());
        assert!(json.get("host").is_some());
        assert!(json.get("source").is_some());
        assert!(json.get("severity").is_some());
        assert!(json.get("actor").is_some());
        assert!(json.get("metadata").is_some());
    }
}
