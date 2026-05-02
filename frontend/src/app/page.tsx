"use client";

/**
 * Root page — 3D navigation hub.
 *
 * Houses the PhysicsSelector (strategy roulette wheel) and NeuralHUD.
 * Three.js canvas is mounted client-side only to avoid SSR conflicts.
 */
export default function HomePage() {
  return (
    <main className="w-screen h-screen relative">
      {/* TODO: mount <PhysicsSelector /> and <NeuralHUD /> here */}
      <div className="absolute inset-0 flex items-center justify-center text-neon-green opacity-30 text-sm tracking-widest uppercase">
        Breaking Horizon — initialising...
      </div>
    </main>
  );
}
