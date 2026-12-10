import { defineConfig } from "vitepress";

export default defineConfig({
  lang: "zh-CN",
  description:
    "面向 Native Shell (NSH) 的 Xiaomi HyperOS / Miuix 组件库 — 一套 Rust nshm 同时驱动 TSX 与 Rust 应用",
  themeConfig: {
    outline: {
      level: [2, 3],
      label: "页面导航",
    },
    langMenuLabel: "多语言",
    returnToTopLabel: "回到顶部",
    sidebarMenuLabel: "菜单",
    darkModeSwitchLabel: "主题外观",
    lightModeSwitchTitle: "切换到浅色模式",
    darkModeSwitchTitle: "切换到深色模式",
    skipToContentLabel: "跳转到正文",
    lastUpdated: {
      text: "最后更新于",
    },
    docFooter: {
      prev: "上一页",
      next: "下一页",
    },
    editLink: {
      pattern: "https://github.com/ShintoKosei/nsh-miuix/edit/main/docs/:path",
      text: "在 GitHub 上编辑此页",
    },
    footer: {
      message: "基于 Apache-2.0 许可证开源发布",
      copyright: "版权所有 © 2026 ShintoKosei & nsh-miuix 贡献者",
    },
    nav: [
      { text: "首页", link: "/zh_CN/" },
      {
        text: "指南",
        link: "/zh_CN/guide/getting-started",
        activeMatch: "/zh_CN/guide/",
      },
      {
        text: "组件库",
        link: "/zh_CN/components/",
        activeMatch: "/zh_CN/components/",
      },
      { text: "在线演示", link: "/demo/", target: "_blank" },
      { text: "全平台下载", link: "https://github.com/ShintoKosei/nsh-miuix/releases" },
    ],
    sidebar: {
      "/zh_CN/guide/": [
        {
          text: "入门",
          collapsed: false,
          items: [
            { text: "快速开始", link: "/zh_CN/guide/getting-started" },
            { text: "全平台构建与分发", link: "/zh_CN/guide/multiplatform" },
          ],
        },
        {
          text: "架构与设计系统",
          collapsed: false,
          items: [
            { text: "主题与莫奈动态取色", link: "/zh_CN/guide/theme" },
            { text: "设计令牌 (Tokens)", link: "/zh_CN/guide/tokens" },
            { text: "可变图标与排版", link: "/zh_CN/guide/icons" },
            { text: "物理弹簧动效与光学模糊", link: "/zh_CN/guide/motion" },
            { text: "组件开发规范", link: "/zh_CN/guide/conventions" },
          ],
        },
      ],
      "/zh_CN/components/": [
        {
          text: "总览",
          collapsed: false,
          items: [{ text: "组件总览", link: "/zh_CN/components/" }],
        },
        {
          text: "基础组件",
          collapsed: false,
          items: [
            {
              text: "应用外壳与响应式导航",
              link: "/zh_CN/components/basic/shell",
            },
            {
              text: "按钮与悬浮操作",
              link: "/zh_CN/components/basic/actions",
            },
            {
              text: "输入与选择控件",
              link: "/zh_CN/components/basic/inputs",
            },
            {
              text: "容器、排版与展示",
              link: "/zh_CN/components/basic/display",
            },
            {
              text: "反馈与模态浮层",
              link: "/zh_CN/components/basic/overlays",
            },
          ],
        },
        {
          text: "设置项与级联菜单",
          collapsed: false,
          items: [
            {
              text: "设置行组件家族",
              link: "/zh_CN/components/extended/preferences",
            },
            {
              text: "下拉与高级选择器",
              link: "/zh_CN/components/extended/dropdowns",
            },
            {
              text: "动作菜单与级联子菜单",
              link: "/zh_CN/components/extended/menus",
            },
          ],
        },
        {
          text: "OS4 毛玻璃与光学表面",
          collapsed: false,
          items: [
            {
              text: "OS4 毛玻璃导航与搜索",
              link: "/zh_CN/components/glass/glass-shell",
            },
            {
              text: "光学模糊与流光背景",
              link: "/zh_CN/components/glass/blur",
            },
          ],
        },
      ],
    },
  },
});
