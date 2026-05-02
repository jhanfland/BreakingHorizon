"""
RL Trainer entry point.

Watches the `rl:jobs` Redis list for training job requests dispatched by the
API's /tuner endpoint.  When a job arrives it loads the CSV trade log into
the BettingEnv gymnasium environment and runs PPO to optimise the
staking/risk policy.

Updated policy checkpoints are written to MODEL_CHECKPOINT_DIR so the
inference service can hot-reload them.

Job message schema (JSON):
    {"job_id": "<uuid>", "csv_path": "/data/uploads/<uuid>.csv"}
"""

import json
import os
from pathlib import Path

import redis
from environment import BettingEnv
from stable_baselines3 import PPO
from stable_baselines3.common.callbacks import CheckpointCallback

REDIS_JOB_KEY = "rl:jobs"
REDIS_STATUS_KEY = "rl:job_status"


def train(csv_path: str, checkpoint_dir: str, total_timesteps: int = 100_000) -> None:
    env = BettingEnv(csv_path=csv_path)

    checkpoint_callback = CheckpointCallback(
        save_freq=10_000,
        save_path=checkpoint_dir,
        name_prefix="rl_policy",
    )

    model = PPO(
        "MlpPolicy",
        env,
        verbose=1,
        # Entropy coefficient encourages exploration of stake sizes
        ent_coef=0.01,
    )
    model.learn(total_timesteps=total_timesteps, callback=checkpoint_callback)

    latest_path = Path(checkpoint_dir) / "rl_latest.zip"
    model.save(str(latest_path))
    print(f"Training complete. Saved to {latest_path}")


def main() -> None:
    redis_url = os.environ.get("REDIS_URL", "redis://localhost:6379")
    checkpoint_dir = os.environ.get("MODEL_CHECKPOINT_DIR", "/checkpoints")

    r = redis.from_url(redis_url)
    print(f"RL Trainer ready — waiting for jobs on '{REDIS_JOB_KEY}'")

    while True:
        # Block indefinitely until a job appears (timeout=0)
        item = r.blpop(REDIS_JOB_KEY, timeout=0)
        if item is None:
            continue

        _, raw = item
        try:
            job = json.loads(raw)
        except json.JSONDecodeError as exc:
            print(f"Invalid job payload: {exc}")
            continue

        job_id = job.get("job_id", "unknown")
        csv_path = job.get("csv_path", "")

        print(f"Starting training job {job_id} with CSV: {csv_path}")
        r.hset(REDIS_STATUS_KEY, job_id, "running")

        try:
            train(csv_path, checkpoint_dir)
            r.hset(REDIS_STATUS_KEY, job_id, "complete")
            print(f"Job {job_id} complete")
        except Exception as exc:
            r.hset(REDIS_STATUS_KEY, job_id, f"failed: {exc}")
            print(f"Job {job_id} failed: {exc}")


if __name__ == "__main__":
    main()
