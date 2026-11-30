import { defineConfig } from "vitepress";
import { sikshyaaGrammar } from "./sikshyaa.tmLanguage";

// https://vitepress.dev/reference/site-config
export default defineConfig({
  title: "Sikshyaa",
  description:
    "An offline video library for schools, with a small language for reading video file names.",
  base: "/desktop/",
  cleanUrls: true,
  lastUpdated: true,

  markdown: {
    // Highlight ```sikshyaa blocks with our own grammar.
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    languages: [sikshyaaGrammar as any],
  },

  themeConfig: {
    nav: [
      { text: "Guide", link: "/guide/getting-started" },
      { text: "Pattern language", link: "/language/" },
      { text: "CLI", link: "/reference/cli" },
      { text: "Development", link: "/development/architecture" },
    ],

    sidebar: {
      "/guide/": [
        {
          text: "Guide",
          items: [
            { text: "Getting started", link: "/guide/getting-started" },
            { text: "Watching lessons", link: "/guide/students" },
            { text: "For teachers", link: "/guide/teachers" },
            { text: "Naming DLC videos", link: "/guide/naming-videos" },
            { text: "Troubleshooting", link: "/guide/troubleshooting" },
          ],
        },
      ],
      "/language/": [
        {
          text: "Pattern language",
          items: [
            { text: "Overview & tutorial", link: "/language/" },
            { text: "Fields", link: "/language/fields" },
            { text: "Match templates", link: "/language/templates" },
            { text: "Rules: let, warn, reject", link: "/language/rules" },
            { text: "Expressions", link: "/language/expressions" },
            { text: "Functions", link: "/language/functions" },
            { text: "Errors & messages", link: "/language/errors" },
          ],
        },
        {
          text: "Examples",
          items: [
            { text: "Cookbook", link: "/language/cookbook" },
            { text: "The DLC preset", link: "/language/dlc-preset" },
          ],
        },
        {
          text: "Reference",
          items: [{ text: "Grammar", link: "/language/grammar" }],
        },
      ],
      "/reference/": [
        {
          text: "Reference",
          items: [{ text: "sikshyaa-check CLI", link: "/reference/cli" }],
        },
      ],
      "/development/": [
        {
          text: "Development",
          items: [
            { text: "Architecture", link: "/development/architecture" },
            { text: "Working on Sikshyaa", link: "/development/contributing" },
            { text: "Design system", link: "/development/design" },
          ],
        },
      ],
    },

    search: { provider: "local" },

    socialLinks: [
      { icon: "github", link: "https://github.com/sikshyaa/desktop" },
    ],
  },
});
