import { unified } from "@astrojs/markdown-remark";
import sitemap from "@astrojs/sitemap";
import { defineConfig } from "astro/config";
import removeHtmlComments from "./src/removeHtmlComments.ts";

export default defineConfig({
  site: "https://cyrano.help",
  // Every page is a folder, `/it/privacy/index.html`, as CloudFront's site
  // request function expects.
  trailingSlash: "always",
  build: { format: "directory" },
  // Quotes and apostrophes stay as written: each language has its own.
  markdown: {
    processor: unified({
      smartypants: false,
      remarkPlugins: [removeHtmlComments],
    }),
  },
  integrations: [
    sitemap({
      i18n: {
        defaultLocale: "en",
        locales: { en: "en", it: "it", lt: "lt" },
      },
    }),
  ],
});
