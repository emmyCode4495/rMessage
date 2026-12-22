import type { Config } from "tailwindcss";

const config: Config = {
  content: [
    "./app/**/*.{js,ts,jsx,tsx,mdx}",
    "./components/**/*.{js,ts,jsx,tsx,mdx}",
  ],
  theme: {
    extend: {
      colors: {
        dc: { rail: "#4f479b", side: "#ffffff", chat: "#ffffff", panel: "#ffffff", input: "#f4f4f8", hover: "#f6f6fa", active: "#e8e8f0", text: "#1f2030", muted: "#6c6e80" },
        surface: {
          DEFAULT: "#0f1117",
          50: "#1a1d27",
          100: "#222632",
          200: "#2c3140",
        },
        accent: {
          DEFAULT: "#4f479b",
          hover: "#3f3880",
        },
      },
    },
  },
  plugins: [],
};

export default config;
