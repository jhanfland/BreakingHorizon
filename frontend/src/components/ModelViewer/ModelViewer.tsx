"use client";

/**
 * ModelViewer — 3D visualisation of sparse neural network topology.
 *
 * Active weight connections are rendered as glowing edges; magnitude
 * maps to brightness and tube thickness. Pruned (zeroed) connections
 * are hidden entirely.
 *
 * Uses Three.js TubeGeometry for edges and SphereGeometry for neurons.
 * UnrealBloomPass adds the neon glow aesthetic.
 */

interface LayerSpec {
  neurons: number;
  sparsity: number; // 0–1; proportion of pruned connections
}

interface ModelViewerProps {
  layers: LayerSpec[];
}

export default function ModelViewer({ layers }: ModelViewerProps) {
  // TODO: implement Three.js canvas rendering active weight graph
  return null;
}
