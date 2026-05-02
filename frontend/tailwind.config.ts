import type { Config } from "tailwindcss";

const config: Config = {
  content: [
    "./src/app/**/*.{ts,tsx}",
    "./src/components/**/*.{ts,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        // Futuristic dark-mode palette
        "neon-green": "#00ff88",
        "neon-red": "#ff003c",
        "deep-space": "#070b14",
        "panel-glass": "rgba(255,255,255,0.05)",
      },
      fontFamily: {
        mono: ["JetBrains Mono", "Fira Code", "monospace"],
      },
    },
  },
  plugins: [require("@tailwindcss/typography")],
};

export default config;
