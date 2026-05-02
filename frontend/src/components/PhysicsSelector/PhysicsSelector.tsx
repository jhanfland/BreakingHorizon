"use client";

/**
 * PhysicsSelector — 3D roulette wheel for strategy selection.
 *
 * Uses @react-three/cannon for rigid-body physics (momentum, bounce,
 * natural deceleration). Each slot represents an AI strategy version.
 * On selection, fires onSelect(strategyId) and the parent triggers
 * a GSAP Flip transition to the strategy detail view.
 *
 * Physics model: each slot is a RigidBody with restitution ~0.3 and
 * friction ~0.8 to produce realistic deceleration without perpetual spin.
 */

interface PhysicsSelectorProps {
  onSelect: (strategyId: string) => void;
}

export default function PhysicsSelector({ onSelect }: PhysicsSelectorProps) {
  // TODO: implement Three.js canvas with @react-three/cannon wheel
  return null;
}
