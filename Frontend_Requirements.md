# Frontend Architecture Specification

## Technology Stack

| Package | Version | Purpose |
|---|---|---|
| React | 19 | Component model and state management |
| Next.js | 16 | Full-stack routing, SSR, and API routes |
| Three.js / React Three Fiber | Latest | Interactive 3D scene rendering |
| @react-three/cannon | Latest | Physics simulation (Cannon.js wrapper) |
| GSAP (GreenSock) | 3.x | Timelines, ScrollTrigger, and Flip transitions |
| Tailwind CSS | 4.x | Futuristic dark-mode utility styling |

## 3D UI Components

### 1. PhysicsSelector
A 3D roulette wheel using Cannon.js for physics-based strategy selection.
- Implements realistic momentum, bouncing, and natural deceleration via rigid-body physics.
- Each slot on the wheel represents an AI strategy version.
- On selection, GSAP Flip animates the chosen strategy card into the main detail view.

### 2. DataScrollingView
A scroll-revealed WebGL gallery for backtesting trade logs.
- ScrollTrigger synchronizes Three.js animation progress with DOM scroll position.
- Trade entries fly in from the distance as the user scrolls forward through time.
- Profitable trades glow green (UnrealBloomPass); losing trades trigger a red glitch shader effect.

### 3. NeuralHUD
Floating heads-up display showing live metrics.
- Displays: real-time ROI, Sharpe Ratio, current fake balance, and active inference latency.
- Positioned in 3D space; subtly shifts depth with mouse parallax via GSAP.

### 4. ModelViewer
3D representation of the sparse neural network's active weights and connections.
- Pruned (zeroed) connections are hidden; active weights are rendered as glowing edges.
- Weight magnitude maps to edge brightness and thickness.

### 5. NeuralSlotMachine
Mini-game that doubles as a Neural Architecture Search (NAS) trigger.
- Reels contain model layers (Sparse, Dense, LSTM) and activation functions.
- Pulling the lever samples a random architecture topology and benchmarks it against the fake balance.

### 6. ProbabilisticBlackjack
Mini-game that mirrors live hedging decisions.
- "Data cards" represent injury reports, price spikes, and market signals.
- **Hit** = add a hedge position; **Stand** = maintain current exposure.
- Outcomes feed into the RL reward function's risk-aversion coefficient `λ`.

## Backtesting Visualization

| Element | Behaviour |
|---|---|
| Rolling Data Screen | Trade entries animate toward the viewer proportional to scroll delta |
| Win Indicator | Green neon bloom (UnrealBloomPass) on profitable trades |
| Loss Indicator | Red glitch post-processing effect on losing trades |
| Active Inference Line | Horizontal plane; trades "collide" with it on resolution |
| CSV Export Button | Prominent futuristic button triggers instant download of current trade log |

## Performance Optimisations

1. **Mesh Batching**: Combine static casino geometry into merged BufferGeometry to reduce draw calls.
2. **LOD (Level of Detail)**: Background machines use simplified mesh; GPU cycles prioritised for the active strategy wheel.
3. **Post-Processing**: EffectComposer with UnrealBloomPass for neon glow; glass-morphism panels via custom ShaderMaterial.

## Routing Structure (Next.js App Router)

```
app/
├── layout.tsx          # Root layout, global providers
├── page.tsx            # Landing / 3D navigation hub
├── strategy/
│   └── [id]/
│       └── page.tsx    # Strategy detail and backtesting view
├── tuner/
│   └── page.tsx        # RL CSV upload and hyperparameter tuning
└── api/
    ├── strategy/
    │   └── route.ts    # Strategy CRUD
    └── backtest/
        └── route.ts    # Replay engine proxy
```
