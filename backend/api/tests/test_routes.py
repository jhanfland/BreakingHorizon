"""
API route tests using FastAPI's TestClient.

Tests cover:
  - GET /healthz returns 200
  - GET /strategies returns a list
  - GET /balance/fake returns a balance dict
  - PATCH /balance/fake updates the balance
  - POST /tuner/upload accepts a CSV file and returns a job_id
"""

import io
import pytest
from fastapi.testclient import TestClient

import sys, os
sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "src"))

# Patch Redis before importing main so the lifespan doesn't try to connect
import unittest.mock as mock

# Provide a dummy REDIS_URL and DATABASE_URL so the app can import cleanly
os.environ.setdefault("REDIS_URL", "redis://localhost:6379")
os.environ.setdefault("DATABASE_URL", "postgresql://bh:test@localhost/breaking_horizon")
os.environ.setdefault("JWT_SECRET", "test-secret")

# Mock redis.asyncio.from_url before main is imported
_fake_redis = mock.AsyncMock()
_fake_redis.aclose = mock.AsyncMock()

with mock.patch("redis.asyncio.from_url", return_value=_fake_redis):
    from main import app


@pytest.fixture
def client():
    with TestClient(app, raise_server_exceptions=True) as c:
        yield c


# ── /healthz ──────────────────────────────────────────────────────────────────

def test_healthz(client):
    resp = client.get("/healthz")
    assert resp.status_code == 200
    assert resp.json() == {"status": "ok"}


# ── /strategies ───────────────────────────────────────────────────────────────

def test_list_strategies_returns_list(client):
    resp = client.get("/strategies/")
    assert resp.status_code == 200
    assert isinstance(resp.json(), list)


def test_create_strategy_returns_id(client):
    resp = client.post("/strategies/", json={"name": "test_strategy", "sparsity": 0.85})
    assert resp.status_code == 200
    data = resp.json()
    assert "id" in data
    assert data["name"] == "test_strategy"


# ── /balance ──────────────────────────────────────────────────────────────────

def test_get_fake_balance(client):
    resp = client.get("/balance/fake")
    assert resp.status_code == 200
    data = resp.json()
    assert "balance" in data
    assert isinstance(data["balance"], (int, float))


def test_patch_fake_balance(client):
    resp = client.patch("/balance/fake", json={"balance": 25000.0})
    assert resp.status_code == 200
    assert resp.json()["balance"] == 25000.0

    # Verify the change persisted
    resp2 = client.get("/balance/fake")
    assert resp2.json()["balance"] == 25000.0


# ── /tuner ────────────────────────────────────────────────────────────────────

def test_tuner_upload_accepts_csv(client):
    csv_content = (
        "implied_prob,decimal_odds,outcome\n"
        "0.55,1.82,1\n"
        "0.60,1.67,0\n"
    )
    resp = client.post(
        "/tuner/upload",
        files={"file": ("trade_log.csv", io.BytesIO(csv_content.encode()), "text/csv")},
    )
    assert resp.status_code == 200
    data = resp.json()
    assert "job_id" in data
    assert data["status"] == "queued"


def test_tuner_status_unknown_job(client):
    resp = client.get("/tuner/status/nonexistent-job-id")
    assert resp.status_code == 200
    assert resp.json()["status"] == "unknown"
