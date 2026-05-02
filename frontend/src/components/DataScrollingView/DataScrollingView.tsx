"use client";

/**
 * DataScrollingView — scroll-revealed WebGL backtesting gallery.
 *
 * GSAP ScrollTrigger synchronises Three.js animation progress with
 * DOM scroll position. Trade entries fly in from the distance as the
 * user scrolls forward through time.
 *
 * Visual encoding:
 *   - Win: green neon bloom via UnrealBloomPass (EffectComposer)
 *   - Loss: red glitch post-processing effect
 *
 * The "active inference line" is a horizontal plane; trades "collide"
 * with it on resolution, triggering the win/loss effect.
 */

interface Trade {
  id: string;
  timestamp: number;
  profit: number;
  stake: number;
  outcome: "win" | "loss";
}

interface DataScrollingViewProps {
  strategyId: string;
  trades: Trade[];
  onExportCSV: () => void;
}

export default function DataScrollingView({
  strategyId,
  trades,
  onExportCSV,
}: DataScrollingViewProps) {
  // TODO: implement Three.js canvas with GSAP ScrollTrigger integration
  return (
    <div className="w-full h-full relative">
      <button
        onClick={onExportCSV}
        className="absolute bottom-6 right-6 glass-panel px-6 py-3 text-neon-green border border-neon-green/40 uppercase tracking-widest text-sm hover:bg-neon-green/10 transition-colors"
      >
        Export CSV
      </button>
    </div>
  );
}
