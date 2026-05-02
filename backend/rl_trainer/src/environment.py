"""
BettingEnv — custom Gymnasium environment for RL strategy optimisation.

State space (per timestep / market event):
    [implied_prob, decimal_odds, liquidity_usd, vwap_delta,
     rest_days, public_pct, current_fake_balance, current_drawdown]

Action space (Discrete 5):
    0 — skip (do not bet)
    1 — bet 1% of fake balance (Kelly minimum)
    2 — bet 3% of fake balance
    3 — bet 5% of fake balance
    4 — bet 10% of fake balance (Kelly aggressive)

Reward function:
    r_t = ΔBalance_t / Balance_0 - λ * max(0, Drawdown_t)
    where λ (risk-aversion coefficient) is configurable and tuned via
    the blackjack mini-game interface on the frontend.
"""

from __future__ import annotations

import numpy as np
import pandas as pd
import gymnasium as gym
from gymnasium import spaces


class BettingEnv(gym.Env):
    metadata = {"render_modes": []}

    # Risk-aversion coefficient λ; higher values penalise drawdown more.
    LAMBDA_DEFAULT = 0.5

    INITIAL_BALANCE = 10_000.0

    def __init__(self, csv_path: str, lam: float = LAMBDA_DEFAULT) -> None:
        super().__init__()
        self.df = pd.read_csv(csv_path)
        self.lam = lam
        self._idx = 0
        self._balance = self.INITIAL_BALANCE
        self._peak_balance = self.INITIAL_BALANCE

        self.observation_space = spaces.Box(
            low=-np.inf, high=np.inf, shape=(8,), dtype=np.float32
        )
        self.action_space = spaces.Discrete(5)

    def _get_obs(self) -> np.ndarray:
        row = self.df.iloc[self._idx]
        drawdown = (self._peak_balance - self._balance) / self._peak_balance
        return np.array(
            [
                row.get("implied_prob", 0.5),
                row.get("decimal_odds", 2.0),
                row.get("liquidity_usd", 0.0),
                row.get("vwap_delta", 0.0),
                row.get("rest_days", 0.0),
                row.get("public_pct", 0.0),
                self._balance / self.INITIAL_BALANCE,
                drawdown,
            ],
            dtype=np.float32,
        )

    STAKE_FRACTIONS = [0.0, 0.01, 0.03, 0.05, 0.10]

    def step(self, action: int):
        row = self.df.iloc[self._idx]
        stake_frac = self.STAKE_FRACTIONS[action]
        stake = self._balance * stake_frac

        # Use historical outcome to grade the bet (1 = win, 0 = loss)
        outcome = int(row.get("outcome", 0))
        odds = float(row.get("decimal_odds", 2.0))
        pnl = stake * (odds - 1) * outcome - stake * (1 - outcome)

        prev_balance = self._balance
        self._balance = max(0.0, self._balance + pnl)
        self._peak_balance = max(self._peak_balance, self._balance)

        drawdown = (self._peak_balance - self._balance) / self._peak_balance
        delta = (self._balance - prev_balance) / self.INITIAL_BALANCE
        reward = delta - self.lam * max(0.0, drawdown)

        self._idx += 1
        terminated = self._idx >= len(self.df) or self._balance <= 0
        return self._get_obs(), reward, terminated, False, {}

    def reset(self, *, seed=None, options=None):
        super().reset(seed=seed)
        self._idx = 0
        self._balance = self.INITIAL_BALANCE
        self._peak_balance = self.INITIAL_BALANCE
        return self._get_obs(), {}
