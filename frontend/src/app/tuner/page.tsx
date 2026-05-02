"use client";

/**
 * RL CSV upload and hyperparameter tuning interface.
 *
 * Accepts a trade-log CSV exported from the backtesting view and
 * dispatches it to the rl_trainer service via the API gateway.
 */
export default function TunerPage() {
  return (
    <main className="w-screen h-screen p-8">
      {/* TODO: mount <TunerUploadForm /> and <HyperparameterPanel /> */}
      <h1 className="text-neon-green text-2xl tracking-widest uppercase mb-4">
        Strategy Tuner
      </h1>
    </main>
  );
}
