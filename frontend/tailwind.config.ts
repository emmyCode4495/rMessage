import type { Config } from "tailwindcss";

const config: Config = {
  content: [
    "./app/**/*.{js,ts,jsx,tsx,mdx}",
    "./components/**/*.{js,ts,jsx,tsx,mdx}",
  ],
  theme: {
    extend: {
      colors: {
        surface: {
          DEFAULT: "#0f1117",
          50: "#1a1d27",
          100: "#222632",
          200: "#2c3140",
        },
        accent: {
          DEFAULT: "#5865f2",
          hover: "#4752c4",
        },
      },
    },
  },
  plugins: [],
};

export default config;
