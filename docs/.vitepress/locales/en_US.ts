import { defineConfig } from "vitepress";

export default defineConfig({
  lang: "en-US",
  description:
    "Xiaomi HyperOS / Miuix UI component library for Native Shell (NSH) — one Rust nshm for TSX & Rust",
  themeConfig: {
    outline: {
      level: [2, 3],
      label: "On this page",
    },
    editLink: {
      pattern: "https://github.com/ShintoKosei/nsh-miuix/edit/main/docs/:path",
      text: "Edit this page on GitHub",
    },
    footer: {
      message: "Released under the Apache-2.0 License",
      copyright: "Copyright © 2026 ShintoKosei & nsh-miuix contributors",
    },
    nav: [
      { text: "Home", link: "/" },
      { text: "Guide", link: "/guide/getting-started", activeMatch: "/guide/" },
      {
        text: "Components",
        link: "/components/",
        activeMatch: "/components/",
      },
      { text: "Live Demo", link: "/demo/", target: "_blank" },
      { text: "Downloads", link: "https://github.com/ShintoKosei/nsh-miuix/releases" },
    ],
    sidebar: {
      "/guide/": [
        {
          text: "Introduction",
          collapsed: false,
          items: [
            { text: "Getting Started", link: "/guide/getting-started" },
            {
              text: "Multi-Platform Packaging",
              link: "/guide/multiplatform",
            },
          ],
        },
        {
          text: "Architecture & Design",
          collapsed: false,
          items: [
            { text: "Theme & Monet System", link: "/guide/theme" },
            { text: "Design Tokens", link: "/guide/tokens" },
            { text: "Icons & Typography", link: "/guide/icons" },
            { text: "Physics Motion & Blur", link: "/guide/motion" },
            { text: "Component Conventions", link: "/guide/conventions" },
          ],
        },
      ],
      "/components/": [
        {
          text: "Overview",
          collapsed: false,
          items: [{ text: "Component Index", link: "/components/" }],
        },
        {
          text: "Basic Components",
          collapsed: false,
          items: [
            {
              text: "Shell & Navigation",
              link: "/components/basic/shell",
            },
            {
              text: "Actions & Buttons",
              link: "/components/basic/actions",
            },
            {
              text: "Inputs & Selection",
              link: "/components/basic/inputs",
            },
            {
              text: "Containers & Display",
              link: "/components/basic/display",
            },
            {
              text: "Feedback & Overlays",
              link: "/components/basic/overlays",
            },
          ],
        },
        {
          text: "Preferences & Menus",
          collapsed: false,
          items: [
            {
              text: "Preference Rows",
              link: "/components/extended/preferences",
            },
            {
              text: "Dropdowns & Spinners",
              link: "/components/extended/dropdowns",
            },
            {
              text: "Cascading Menus",
              link: "/components/extended/menus",
            },
          ],
        },
        {
          text: "OS4 Glass & Blur",
          collapsed: false,
          items: [
            {
              text: "Glass Shell & Overlays",
              link: "/components/glass/glass-shell",
            },
            {
              text: "Blur & Aurora Surfaces",
              link: "/components/glass/blur",
            },
          ],
        },
      ],
    },
  },
});
