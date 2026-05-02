-- Breaking Horizon — Postgres schema
-- Mounted to /docker-entrypoint-initdb.d/ so Postgres runs this on first boot.
-- Safe to re-run: all statements use IF NOT EXISTS / CREATE OR REPLACE.

-- Enable pgcrypto for gen_random_uuid()
CREATE EXTENSION IF NOT EXISTS pgcrypto;

-- ── Strategies ──────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS strategies (
    id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    name        TEXT        NOT NULL,
    config      JSONB       NOT NULL DEFAULT '{}',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ── Tuner jobs ───────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS tuner_jobs (
    id           UUID        PRIMARY KEY,
    strategy_id  UUID        REFERENCES strategies(id) ON DELETE SET NULL,
    csv_path     TEXT,
    status       TEXT        NOT NULL DEFAULT 'queued',
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at TIMESTAMPTZ
);

-- ── Balance ledger (audit trail) ─────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS balance_events (
    id          BIGSERIAL   PRIMARY KEY,
    delta       NUMERIC     NOT NULL,
    reason      TEXT,
    balance_after NUMERIC   NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Seed initial fake balance row so GET /balance always finds a record
INSERT INTO balance_events (delta, reason, balance_after)
VALUES (10000.00, 'initial_seed', 10000.00)
ON CONFLICT DO NOTHING;
