import { rmSync } from "node:fs";
import { defineConfig, type Plugin } from "vite";
import vue from "@vitejs/plugin-vue";
import i18n from "./scripts/i18n-vite.mjs";

/** Bản phát hành công khai không kèm dữ liệu PoE2DB (giấy phép chưa rõ): scripts\build.ps1 -Release. */
const noPoe2db: Plugin = {
  name: "no-poe2db",
  apply: "build",
  closeBundle() {
    if (process.env.VPOE2_RELEASE) rmSync("dist/atlas", { recursive: true, force: true });
  },
};

export default defineConfig({
  plugins: [i18n(), vue(), noPoe2db],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
});
