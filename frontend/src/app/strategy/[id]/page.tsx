"use client";

/**
 * Strategy detail and backtesting view.
 *
 * Renders the DataScrollingView (WebGL scroll-revealed trade log) and
 * exposes the CSV export button.
 */

interface PageProps {
  params: { id: string };
}

export default function StrategyPage({ params }: PageProps) {
  return (
    <main className="w-screen h-screen relative">
      {/* TODO: mount <DataScrollingView strategyId={params.id} /> */}
      <p className="text-white/30 text-xs absolute bottom-4 left-4">
        Strategy: {params.id}
      </p>
    </main>
  );
}
