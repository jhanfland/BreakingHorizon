import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  // Enable React strict mode for safer component behaviour
  reactStrictMode: true,

  // Three.js and GSAP are client-only; prevent SSR errors
  webpack(config) {
    config.externals = [...(config.externals ?? [])];
    return config;
  },
};

export default nextConfig;
