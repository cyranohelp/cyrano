import react from "@vitejs/plugin-react";
import { playwright } from "@vitest/browser-playwright";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react()],
  // The stylesheet takes the fonts from the repository's assets.
  server: { port: 5174, strictPort: true, fs: { allow: ["../.."] } },
  build: {
    // No inline scripts, styles or fonts: the content security policy
    // forbids them.
    assetsInlineLimit: 0,
  },
  test: {
    projects: [
      {
        extends: true,
        test: {
          name: "unit",
          include: ["src/**/*.test.ts"],
          setupFiles: ["src/testing/initSupportWasmInNode.ts"],
        },
      },
      {
        extends: true,
        test: {
          name: "browser",
          include: ["src/**/*.browser.test.tsx"],
          setupFiles: ["src/testing/initSupportWasmInBrowser.ts"],
          // Not Vitest's default port of browser tests, which the back
          // office's take when `pnpm test` runs both packages at once.
          api: { port: 23316, strictPort: true },
          browser: {
            enabled: true,
            // The remote support sessions' tests connect two peers in the page: their
            // candidates carry plain addresses, as mDNS names do not resolve
            // in every sandbox.
            provider: playwright({
              launchOptions: {
                args: ["--disable-features=WebRtcHideLocalIpsWithMdns"],
              },
            }),
            headless: true,
            instances: [{ browser: "chromium" }],
          },
        },
      },
    ],
  },
});
