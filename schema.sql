CREATE TABLE IF NOT EXISTS high_score (
    source_ip TEXT PRIMARY KEY,
    score INTEGER NOT NULL CHECK(score >= 0),
    duration_seconds INTEGER NOT NULL CHECK(duration_seconds >= 0),
    updated_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS high_score_rank
  ON high_score(score DESC, duration_seconds DESC, updated_at DESC, source_ip);
