import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: {
    target: "safari17",
    rollupOptions: { input: { settings: "index.html", hud: "hud.html" } },
  },
});
