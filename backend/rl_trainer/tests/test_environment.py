"""
Unit tests for BettingEnv.

Tests cover:
  - Environment instantiation from a minimal CSV
  - Observation shape matches observation_space
  - Step transitions: win and loss cases update balance correctly
  - Reward penalises drawdown via lambda
  - Episode terminates when balance reaches zero
  - reset() returns the environment to initial state
"""

import io
import os
import sys
import textwrap

import numpy as np
import pytest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "src"))

from environment import BettingEnv


def _make_csv(rows: list[dict]) -> str:
    """Build a minimal trade-log CSV string from a list of row dicts."""
    header = "implied_prob,decimal_odds,liquidity_usd,vwap_delta,rest_days,public_pct,outcome"
    lines = [header]
    for r in rows:
        lines.append(
            f"{r['implied_prob']},{r['decimal_odds']},{r.get('liquidity_usd', 0)},"
            f"{r.get('vwap_delta', 0)},{r.get('rest_days', 0)},{r.get('public_pct', 0)},"
            f"{r['outcome']}"
        )
    return "\n".join(lines)


def _write_csv(tmp_path, rows: list[dict]) -> str:
    p = tmp_path / "trade_log.csv"
    p.write_text(_make_csv(rows))
    return str(p)


# ── Fixtures ──────────────────────────────────────────────────────────────────

@pytest.fixture
def win_row():
    return {"implied_prob": 0.55, "decimal_odds": 2.0, "outcome": 1}


@pytest.fixture
def loss_row():
    return {"implied_prob": 0.55, "decimal_odds": 2.0, "outcome": 0}


@pytest.fixture
def simple_env(tmp_path, win_row, loss_row):
    csv = _write_csv(tmp_path, [win_row] * 5 + [loss_row] * 5)
    return BettingEnv(csv_path=csv)


# ── Tests ─────────────────────────────────────────────────────────────────────

def test_observation_space_shape(simple_env):
    obs, _ = simple_env.reset()
    assert obs.shape == simple_env.observation_space.shape


def test_initial_balance_in_observation(simple_env):
    obs, _ = simple_env.reset()
    # obs[6] = balance / INITIAL_BALANCE; should be 1.0 at reset
    assert abs(obs[6] - 1.0) < 1e-6


def test_win_increases_balance(tmp_path, win_row):
    csv = _write_csv(tmp_path, [win_row])
    env = BettingEnv(csv_path=csv)
    obs, _ = env.reset()
    initial_balance = env._balance
    # Action 2 = bet 3% of balance; decimal_odds=2.0 means net +3%
    obs, reward, terminated, truncated, _ = env.step(2)
    assert env._balance > initial_balance, "Win should increase balance"


def test_loss_decreases_balance(tmp_path, loss_row):
    csv = _write_csv(tmp_path, [loss_row])
    env = BettingEnv(csv_path=csv)
    env.reset()
    initial_balance = env._balance
    obs, reward, terminated, truncated, _ = env.step(2)
    assert env._balance < initial_balance, "Loss should decrease balance"


def test_skip_action_preserves_balance(tmp_path, win_row):
    csv = _write_csv(tmp_path, [win_row])
    env = BettingEnv(csv_path=csv)
    env.reset()
    bal_before = env._balance
    env.step(0)  # action 0 = skip
    assert env._balance == bal_before, "Skip should not change balance"


def test_reward_penalises_drawdown(tmp_path, loss_row):
    """With a high lambda, reward on a loss should be more negative than pnl alone."""
    csv = _write_csv(tmp_path, [loss_row] * 3)
    env_high_lam = BettingEnv(csv_path=csv, lam=2.0)
    env_low_lam  = BettingEnv(csv_path=csv, lam=0.0)
    env_high_lam.reset()
    env_low_lam.reset()
    _, r_high, *_ = env_high_lam.step(3)  # action 3 = bet 5%
    _, r_low, *_  = env_low_lam.step(3)
    assert r_high < r_low, "Higher lambda should produce lower reward on a loss"


def test_episode_terminates_at_end_of_data(tmp_path, win_row):
    csv = _write_csv(tmp_path, [win_row] * 3)
    env = BettingEnv(csv_path=csv)
    env.reset()
    terminated = False
    for _ in range(3):
        _, _, terminated, _, _ = env.step(0)
    assert terminated, "Episode should terminate when all rows are consumed"


def test_episode_terminates_on_ruin(tmp_path, loss_row):
    """Repeated max-stake losses on very long sequence should eventually ruin the bankroll."""
    csv = _write_csv(tmp_path, [loss_row] * 200)
    env = BettingEnv(csv_path=csv)
    env.reset()
    terminated = False
    step = 0
    while not terminated and step < 200:
        _, _, terminated, _, _ = env.step(4)  # action 4 = bet 10%
        step += 1
    assert terminated, "Bankroll should eventually be ruined on repeated max losses"


def test_reset_restores_initial_state(simple_env):
    simple_env.reset()
    simple_env.step(4)
    simple_env.step(4)
    obs, _ = simple_env.reset()
    assert abs(obs[6] - 1.0) < 1e-6, "Balance ratio should be 1.0 after reset"
    assert simple_env._idx == 0
    assert abs(simple_env._balance - BettingEnv.INITIAL_BALANCE) < 1e-6
