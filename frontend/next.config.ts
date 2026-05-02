import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  // Enable React strict mode for safer component behaviour
  reactStrictMode: true,

  // Required for `docker compose up` — emits .next/standalone/server.js
  output: "standalone",

  // Three.js and GSAP are client-only; prevent SSR errors
  webpack(config) {
    config.externals = [...(config.externals ?? [])];
    return config;
  },
};

export default nextConfig;
