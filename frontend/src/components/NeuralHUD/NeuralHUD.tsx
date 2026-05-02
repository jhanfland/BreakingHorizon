"use client";

/**
 * NeuralHUD — floating heads-up display for live metrics.
 *
 * Renders as an HTML overlay positioned in 3D space via CSS transforms.
 * Responds to mouse movement with a subtle parallax shift using GSAP quickTo.
 *
 * Metrics displayed:
 *   - Fake balance (simulated bankroll)
 *   - Real-time ROI (%)
 *   - Sharpe Ratio
 *   - Active inference latency (ms)
 */

interface NeuralHUDProps {
  fakeBalance: number;
  roi: number;
  sharpe: number;
  latencyMs: number;
}

export default function NeuralHUD({
  fakeBalance,
  roi,
  sharpe,
  latencyMs,
}: NeuralHUDProps) {
  // TODO: implement glassmorphism panel with GSAP mouse-parallax
  return (
    <div className="glass-panel absolute top-6 right-6 p-4 text-xs space-y-1 min-w-[180px]">
      <div className="text-white/40 uppercase tracking-widest mb-2">HUD</div>
      <div>Balance: <span className="text-neon-green">${fakeBalance.toLocaleString()}</span></div>
      <div>ROI: <span className={roi >= 0 ? "text-neon-green" : "text-neon-red"}>{roi.toFixed(2)}%</span></div>
      <div>Sharpe: <span className="text-white">{sharpe.toFixed(3)}</span></div>
      <div>Latency: <span className="text-white">{latencyMs}ms</span></div>
    </div>
  );
}
