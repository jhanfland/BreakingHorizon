# Backend Architecture Specification

## Service Architecture

The backend is decomposed into four independently deployable Docker microservices communicating via Redis pub/sub and a shared Postgres database.

```
┌─────────────────────────────────────────────────────────────┐
│                         Clients                             │
│              (Frontend / External Consumers)                │
└──────────────────────┬──────────────────────────────────────┘
                       │ HTTP / WebSocket
┌──────────────────────▼──────────────────────────────────────┐
│                    api  (FastAPI)                           │
│          REST + WebSocket gateway, auth, rate-limit         │
└──────┬───────────────┬────────────────────┬─────────────────┘
       │               │                    │
       ▼               ▼                    ▼
┌──────────┐   ┌───────────────┐   ┌────────────────┐
│ingestion │   │  inference    │   │   rl_trainer   │
│ (Rust)   │   │  (Python /    │   │  (Python /     │
│          │   │   PyTorch)    │   │  Stable-SB3)   │
└────┬─────┘   └──────┬────────┘   └───────┬────────┘
     │                │                    │
     └────────────────┴──────────┬─────────┘
                                 │
                    ┌────────────▼───────────┐
                    │  Redis (cache / pub-sub)│
                    │  Postgres (persistence) │
                    └────────────────────────┘
```

## Services

### ingestion  (Rust)

High-concurrency firehose pulling live odds and prediction-market data.

| Concern | Detail |
|---|---|
| Data Sources | OddsJam API, OpticOdds, Bitquery (Polymarket/Kalshi Kafka streams) |
| Target Latency | < 500ms end-to-end from source event to Redis write |
| Output | Normalised `OddsEvent` structs written to Redis Streams |
| Canonical Spine | Unified serde model reconciling sportsbook/exchange formats |

### inference  (Python — PyTorch)

Custom sparse neural network inference engine.

| Concern | Detail |
|---|---|
| Architecture | Sparse networks trained with RigL (Dynamic Sparse Training) |
| Pruning | PyTorch `torch.nn.utils.prune` hooks; magnitude-based + gradient-based |
| SNN Support | Leaky Integrate-and-Fire (LIF) layers for temporal pattern detection |
| Input | Normalised `OddsEvent` from Redis; feature vector includes VWAP, rest days, public % |
| Output | `InferencePrediction` (win probability `p_hat`, confidence interval) |
| Target Latency | < 50ms per inference call |

### rl_trainer  (Python — Stable Baselines3)

Strategy optimisation via Proximal Policy Optimization (PPO).

| Concern | Detail |
|---|---|
| Framework | Stable Baselines3 `PPO` with custom `gym.Env` wrapping the replay engine |
| State Space | Tabular row per market state: odds, liquidity, injury flags, public % |
| Action Space | Discrete: update stake size, adjust threshold, modify feature weight mask |
| Reward | Sharpe Ratio maximisation with `λ`-weighted drawdown penalty |
| CSV Instrumentation | Accepts uploaded trade-log CSVs to seed environment trajectories |
| Output | Updated policy checkpoint written to shared volume; metrics to Postgres |

### api  (Python — FastAPI)

REST and WebSocket gateway consumed by the frontend.

| Endpoint | Method | Description |
|---|---|---|
| `/strategies` | GET, POST | List and create strategy configs |
| `/strategies/{id}/backtest` | POST | Trigger deterministic replay; streams results via SSE |
| `/tuner/upload` | POST | Accept CSV trade log; enqueue RL training job |
| `/tuner/status` | GET | Poll training job progress |
| `/odds/live` | WS | WebSocket stream of normalised live odds |
| `/balance/fake` | GET, PATCH | Read and update fake balance ledger |

## Data Layer

### Redis
- Stores live `OddsEvent` objects with a configurable TTL.
- Pub/sub channels used for ingestion → inference → api fan-out.
- Stream keys: `odds:live`, `predictions:live`.

### Postgres
- Persistent storage for historical odds, trade logs, strategy configs, and RL checkpoints.
- Schema migrations managed with Alembic (Python services) / sqlx (Rust ingestion).

## DevOps and CI/CD

### GitHub Actions Pipeline

```
push / PR → lint → unit tests → build images → integration tests → push to registry
                                                                  ↓ (main branch only)
                                                          deploy to staging
```

1. **Automated Testing**: Each service has a `tests/` directory; coverage gated at 80%.
2. **Image Tagging**: Immutable tags using `git rev-parse --short HEAD` (commit SHA).
3. **Registry**: Images pushed to a private container registry (e.g., GHCR or Docker Hub private repo).
4. **Automated Rollback**: Deployment health-check polls `/healthz`; reverts to previous image tag on failure within 60 seconds.
5. **Security Scanning**: Trivy image scan step blocks merge on HIGH/CRITICAL CVEs.

## Environment Variables

Each service reads configuration from environment variables injected at runtime (never baked into images).

| Variable | Service | Description |
|---|---|---|
| `ODDSJAM_API_KEY` | ingestion | OddsJam API credential |
| `OPTICOPDDS_API_KEY` | ingestion | OpticOdds credential |
| `BITQUERY_API_KEY` | ingestion | Bitquery Kafka credential |
| `REDIS_URL` | all | Redis connection string |
| `DATABASE_URL` | inference, rl_trainer, api | Postgres DSN |
| `MODEL_CHECKPOINT_DIR` | inference, rl_trainer | Shared volume path for checkpoints |
| `JWT_SECRET` | api | Signing key for auth tokens |
