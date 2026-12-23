import { fileURLToPath, URL } from "node:url";
import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
import tailwindcss from "@tailwindcss/vite";
import { dialogsPlugin } from "@anfo/vite-dialogs-plugin";

export default defineConfig({
  plugins: [
    vue(),
    tailwindcss(),
    dialogsPlugin({ dir: fileURLToPath(new URL("./src/dialogs", import.meta.url)) }),
  ],
  resolve: {
    alias: {
      "@": fileURLToPath(new URL("./src", import.meta.url)),
    },
  },
  clearScreen: false,
  server: { port: 1420, strictPort: true, host: "127.0.0.1" },
  envPrefix: ["VITE_", "TAURI_"],
  build: { target: "es2021", sourcemap: false },
  test: { environment: "jsdom", include: ["src/**/*.test.ts"] },
});
