# Requirements Documentation

## System Overview

The application is a high-frequency speculative exploitation tool designed to skim profits from live sports betting and prediction markets. It integrates custom sparse neural networks, spiking temporal logic, and reinforcement learning within a dockerized environment.

## Functional Requirements

1. **Discrepancy Detection**: Must monitor and flag price gaps across 100+ bookmakers and decentralized prediction markets (Kalshi, Polymarket).
2. **Identity Capture**: Automatically detect risk-free identities where the sum of "Yes" and "No" contracts is less than $1.00 (i.e., `P(Yes) + P(No) < 1.00`).
3. **Fake Balance Engine**: Internal ledger to track simulated bankroll across multiple concurrent strategy versions.
4. **Strategy Sidebar**: A modular interface to toggle between custom AI architectures and proprietary algorithms.
5. **RL Tuning Interface**: Support for uploading CSV trade logs to update reward weighting and risk thresholds.
6. **Backtesting Fidelity**: Deterministic data replay of historical fixtures with frame-by-frame trade resolution.

### Replay Mechanism Detail

During backtesting, the system retrieves historical lines and player props from the persistent database. As the "rolling data" screen advances, the inference engine evaluates each state:

1. **Signal Generation**: The active sparse neural network generates a win probability `p_hat ∈ [0, 1]`.
2. **Staking Action**: The RL policy determines the optimal stake `f*` based on current fake balance and risk settings.
3. **Resolution**: The system grades the bet using historical outcome data and updates the fake balance.
4. **Feedback Loop**: The resulting trade log (Profit, Drawdown, Latency) is exported as a CSV.

### RL Instrumentation

Users feed the exported CSV back into the "tuning instruments". The agent uses this trajectory data to optimize the policy `π_θ`, adjusting the weights of different predictors—rest days, weather effects, lopsided betting percentages—to maximize future returns.

The reward function incorporates a risk-aversion coefficient `λ` tuned dynamically through the blackjack mini-game interface.

## Performance Requirements

1. **Inference Latency**: Total path from data ingestion to model prediction must be under 500ms.
2. **Refresh Frequency**: Frontend updates must occur every 15–30ms to maintain 60 FPS in 3D scenes.
3. **Uptime**: Data ingestion pipeline must have 99.9% availability to prevent "holes" in live data capture.

## Clean Commenting Standards

- All model code must include headers defining the mathematical theory (e.g., RigL vs. SET).
- Inline documentation must explain why specific feature engineering choices were made (e.g., VWAP conversion rationale).
