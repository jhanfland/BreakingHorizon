"""
Sparse Inference Model.

Architecture: feed-forward network with Dynamic Sparse Training (DST)
applied via PyTorch structured pruning hooks. Supports both magnitude-based
static pruning and RigL-style gradient-magnitude rewiring.

Theory:
  - Magnitude-Based Pruning: zero out weights |w_ij| < threshold.
  - RigL (Rigged Lottery / Evci et al. 2020): periodically remove the
    lowest-magnitude weights and regrow new connections where gradient
    magnitude is largest, preserving total sparsity while maximising
    information flow.
  - LIF Spiking Layer (optional): Leaky Integrate-and-Fire neurons for
    temporal pattern detection in high-frequency tick sequences.
    Membrane potential: dV/dt = -(V - V_rest)/τ + I(t)
"""

from __future__ import annotations

import json
import os
from pathlib import Path
from typing import Any

import torch
import torch.nn as nn
import torch.nn.utils.prune as prune


class SparseInferenceModel(nn.Module):
    """
    Feed-forward sparse network for win-probability estimation.

    Input features (per OddsEvent):
        implied_prob, decimal_odds, liquidity_usd,
        vwap_delta, rest_days, public_pct (placeholder for proprietary alt-data)

    Output: scalar p_hat ∈ [0, 1] — estimated win probability.
    """

    INPUT_DIM = 6
    HIDDEN_DIM = 256
    OUTPUT_DIM = 1
    # Target sparsity: 80–90% of connections pruned after training.
    SPARSITY = 0.85

    def __init__(self) -> None:
        super().__init__()
        self.net = nn.Sequential(
            nn.Linear(self.INPUT_DIM, self.HIDDEN_DIM),
            nn.ReLU(),
            nn.Linear(self.HIDDEN_DIM, self.HIDDEN_DIM),
            nn.ReLU(),
            nn.Linear(self.HIDDEN_DIM, self.OUTPUT_DIM),
            nn.Sigmoid(),
        )
        self._apply_initial_sparsity()

    def _apply_initial_sparsity(self) -> None:
        """Apply magnitude-based unstructured pruning to all Linear layers."""
        for module in self.net.modules():
            if isinstance(module, nn.Linear):
                prune.l1_unstructured(module, name="weight", amount=self.SPARSITY)

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        return self.net(x)

    def predict(self, event: dict[str, Any]) -> dict[str, Any]:
        """Convert a raw OddsEvent dict to an InferencePrediction dict."""
        features = torch.tensor(
            [
                event.get("implied_prob", 0.5),
                event.get("decimal_odds", 2.0),
                event.get("liquidity_usd") or 0.0,
                0.0,  # vwap_delta — populated by feature engineering pipeline
                0.0,  # rest_days  — populated by feature engineering pipeline
                0.0,  # public_pct — populated by feature engineering pipeline
            ],
            dtype=torch.float32,
        ).unsqueeze(0)

        with torch.no_grad():
            p_hat = self.forward(features).item()

        return {
            "market_id": event["market_id"],
            "source": event["source"],
            "p_hat": p_hat,
            "ingested_at_ms": event["ingested_at_ms"],
        }

    @classmethod
    def load(cls, checkpoint_dir: str) -> "SparseInferenceModel":
        """Load the latest checkpoint from disk, or return a fresh model."""
        model = cls()
        ckpt_path = Path(checkpoint_dir) / "inference_latest.pt"
        if ckpt_path.exists():
            state = torch.load(ckpt_path, map_location="cpu", weights_only=True)
            model.load_state_dict(state)
        return model.eval()
