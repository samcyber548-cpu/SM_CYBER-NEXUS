import { readFile } from "fs/promises";
import { Pool } from "pg";

export type SentinelEvent = {
  event_id: string;
  timestamp: string;
  host: string;
  source: string;
  category: string;
  severity: string;
  source_ip?: string;
  actor: { type: string; id?: string };
  action: string;
  target: string;
  result: string;
  metadata: Record<string, unknown>;
};

export async function fetchEvents(limit = 50): Promise<SentinelEvent[]> {
  if (process.env.DATABASE_URL) {
    const pool = new Pool({ connectionString: process.env.DATABASE_URL });
    try {
      const result = await pool.query(
        "SELECT event_json FROM sentinel_events ORDER BY timestamp DESC LIMIT $1",
        [limit],
      );
      return result.rows.map((row) => row.event_json as SentinelEvent);
    } finally {
      await pool.end();
    }
  }

  const path = process.env.EVENT_LOG_PATH || "/var/log/sm-cyber-sentinel/events.jsonl";
  try {
    const content = await readFile(/* turbopackIgnore: true */ path, "utf8");
    return content
      .split("\n")
      .filter(Boolean)
      .map((line) => JSON.parse(line) as SentinelEvent)
      .reverse()
      .slice(0, limit);
  } catch (error) {
    if (
      error instanceof Error &&
      "code" in error &&
      error.code === "ENOENT"
    ) {
      return [];
    }
    throw error;
  }
}
