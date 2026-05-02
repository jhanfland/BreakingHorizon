"""
RL Trainer entry point.

Watches for new CSV trade logs uploaded via the API, loads them into
the BettingEnv gymnasium environment, and runs PPO to optimise the
staking/risk policy.

Updated policy checkpoints are written to MODEL_CHECKPOINT_DIR so the
inference service can hot-reload them.
"""

import os
import time
from pathlib import Path

from environment import BettingEnv
from stable_baselines3 import PPO
from stable_baselines3.common.callbacks import CheckpointCallback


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


if __name__ == "__main__":
    csv_path = os.environ.get("TRADE_LOG_CSV", "/data/trade_log.csv")
    checkpoint_dir = os.environ.get("MODEL_CHECKPOINT_DIR", "/checkpoints")
    train(csv_path, checkpoint_dir)
