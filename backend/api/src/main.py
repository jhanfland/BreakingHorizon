"""
API Gateway — FastAPI service.

Exposes REST endpoints and a WebSocket stream consumed by the frontend.
Acts as the single entry point; delegates heavy work to ingestion,
inference, and rl_trainer services via Redis.
"""

import os
from contextlib import asynccontextmanager

import redis.asyncio as aioredis
from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware

from routers import balance, odds, strategies, tuner


@asynccontextmanager
async def lifespan(app: FastAPI):
    app.state.redis = await aioredis.from_url(os.environ["REDIS_URL"])
    yield
    await app.state.redis.aclose()


app = FastAPI(title="Breaking Horizon API", version="0.1.0", lifespan=lifespan)

app.add_middleware(
    CORSMiddleware,
    # Restrict to the frontend origin in production via env var
    allow_origins=os.environ.get("CORS_ORIGINS", "http://localhost:3000").split(","),
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

app.include_router(strategies.router, prefix="/strategies", tags=["strategies"])
app.include_router(tuner.router, prefix="/tuner", tags=["tuner"])
app.include_router(odds.router, prefix="/odds", tags=["odds"])
app.include_router(balance.router, prefix="/balance", tags=["balance"])


@app.get("/healthz")
async def healthz():
    return {"status": "ok"}
