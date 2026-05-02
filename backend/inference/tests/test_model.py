"""
Unit tests for the SparseInferenceModel.

Tests cover:
  - Model instantiation and forward pass shape
  - Sparsity is applied (weight tensors have zeros)
  - predict() returns a valid probability
  - Missing optional fields in OddsEvent are handled gracefully
"""

import pytest
import sys
import os

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "src"))

import torch
from model import SparseInferenceModel


@pytest.fixture
def model() -> SparseInferenceModel:
    return SparseInferenceModel()


def test_forward_output_shape(model: SparseInferenceModel) -> None:
    x = torch.rand(1, SparseInferenceModel.INPUT_DIM)
    out = model(x)
    assert out.shape == (1, 1), "Output should be shape (1, 1)"


def test_forward_output_in_unit_interval(model: SparseInferenceModel) -> None:
    x = torch.rand(8, SparseInferenceModel.INPUT_DIM)
    out = model(x)
    assert (out >= 0).all() and (out <= 1).all(), "Sigmoid output must be in [0, 1]"


def test_sparsity_applied(model: SparseInferenceModel) -> None:
    """After pruning, at least SPARSITY fraction of weights should be zero."""
    total, zeros = 0, 0
    for name, param in model.named_parameters():
        if "weight" in name:
            total += param.numel()
            zeros += (param == 0).sum().item()
    if total > 0:
        actual_sparsity = zeros / total
        assert actual_sparsity >= SparseInferenceModel.SPARSITY * 0.9, (
            f"Expected ~{SparseInferenceModel.SPARSITY:.0%} sparsity, got {actual_sparsity:.2%}"
        )


def test_predict_returns_valid_probability(model: SparseInferenceModel) -> None:
    event = {
        "market_id": "basketball_nba:abc:h2h:Lakers",
        "source": "the_odds_api:fanduel",
        "implied_prob": 0.55,
        "decimal_odds": 1.82,
        "liquidity_usd": 10000.0,
        "ingested_at_ms": 1_700_000_000_000,
    }
    result = model.predict(event)
    assert "p_hat" in result
    assert 0.0 <= result["p_hat"] <= 1.0
    assert result["market_id"] == event["market_id"]
    assert result["source"] == event["source"]


def test_predict_handles_missing_optional_fields(model: SparseInferenceModel) -> None:
    """liquidity_usd is optional; predict() should not raise."""
    event = {
        "market_id": "polymarket:xyz:Yes",
        "source": "polymarket",
        "implied_prob": 0.7,
        "decimal_odds": 1.43,
        "ingested_at_ms": 0,
        # liquidity_usd intentionally absent
    }
    result = model.predict(event)
    assert 0.0 <= result["p_hat"] <= 1.0


def test_predict_is_deterministic(model: SparseInferenceModel) -> None:
    """Same input should produce identical output (eval mode, no dropout)."""
    event = {
        "market_id": "kalshi:KXECON-1:yes",
        "source": "kalshi",
        "implied_prob": 0.4,
        "decimal_odds": 2.5,
        "liquidity_usd": None,
        "ingested_at_ms": 0,
    }
    r1 = model.predict(event)
    r2 = model.predict(event)
    assert r1["p_hat"] == r2["p_hat"], "Inference must be deterministic in eval mode"
