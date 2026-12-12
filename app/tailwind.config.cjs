/** @type {import('tailwindcss').Config} */
module.exports = {
  darkMode: ["class"],
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        border: "hsl(var(--border))",
        input: "hsl(var(--input))",
        ring: "hsl(var(--ring))",
        background: "hsl(var(--background))",
        foreground: "hsl(var(--foreground))",
        primary: {
          DEFAULT: "hsl(var(--primary))",
          foreground: "hsl(var(--primary-foreground))",
        },
        secondary: {
          DEFAULT: "hsl(var(--secondary))",
          foreground: "hsl(var(--secondary-foreground))",
        },
        muted: {
          DEFAULT: "hsl(var(--muted))",
          foreground: "hsl(var(--muted-foreground))",
        },
        accent: {
          DEFAULT: "hsl(var(--accent))",
          foreground: "hsl(var(--accent-foreground))",
        },
        destructive: {
          DEFAULT: "hsl(var(--destructive))",
          foreground: "hsl(var(--destructive-foreground))",
        },
        card: {
          DEFAULT: "hsl(var(--card))",
          foreground: "hsl(var(--card-foreground))",
        },
      },
      borderRadius: {
        lg: "var(--radius)",
        md: "calc(var(--radius) - 2px)",
        sm: "calc(var(--radius) - 4px)",
      },
      keyframes: {
        "fade-in": {
          from: { opacity: "0", transform: "translateY(4px)" },
          to: { opacity: "1", transform: "translateY(0)" },
        },
        "progress-slide": {
          "0%": { transform: "translateX(-120%)" },
          "100%": { transform: "translateX(420%)" },
        },
        "boot-bob": {
          "0%, 100%": { transform: "translateY(0)" },
          "50%": { transform: "translateY(-8px)" },
        },
        "boot-float": {
          "0%, 100%": { transform: "translateY(0)", opacity: "0.35" },
          "50%": { transform: "translateY(-12px)", opacity: "1" },
        },
        "boot-glow": {
          "0%, 100%": { opacity: "0.25", transform: "scale(0.95)" },
          "50%": { opacity: "0.6", transform: "scale(1.08)" },
        },
        "boot-progress": {
          "0%": { transform: "translateX(-120%)" },
          "100%": { transform: "translateX(420%)" },
        },
        "boot-in": {
          from: { opacity: "0" },
          to: { opacity: "1" },
        },
        "boot-out": {
          from: { opacity: "1", transform: "scale(1)" },
          to: { opacity: "0", transform: "scale(1.02)", filter: "blur(2px)" },
        },
        "boot-pulse": {
          "0%, 100%": { opacity: "0.3", transform: "scaleY(0.7)" },
          "50%": { opacity: "1", transform: "scaleY(1)" },
        },
      },
      animation: {
        "fade-in": "fade-in 0.18s ease-out",
        "progress-slide": "progress-slide 1.4s ease-in-out infinite",
        "boot-bob": "boot-bob 1.1s ease-in-out infinite",
        "boot-float": "boot-float 1.8s ease-in-out infinite",
        "boot-glow": "boot-glow 1.6s ease-in-out infinite",
        "boot-progress": "boot-progress 1.3s ease-in-out infinite",
        "boot-in": "boot-in 0.25s ease-out",
        "boot-out": "boot-out 0.32s ease-in forwards",
        "boot-pulse": "boot-pulse 1s ease-in-out infinite",
      },
    },
  },
  plugins: [],
};
