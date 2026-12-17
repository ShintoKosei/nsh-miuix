---
layout: home

hero:
  name: nsh-miuix
  text: 面向 Native Shell 的 HyperOS 组件库
  tagline: 纯安全 Rust 编写的 nshm 原生模块，一套实现同时驱动 TSX 与 Rust 应用 —— 遵循 Xiaomi HyperOS 4 与 compose-miuix-ui/miuix 设计规范原生实现。
  image:
    src: /logo.png
    alt: nsh-miuix Logo
  actions:
    - theme: brand
      text: 快速开始
      link: /zh_CN/guide/getting-started
    - theme: alt
      text: 在线交互演示
      link: /demo/
      target: _blank
    - theme: alt
      text: 组件总览
      link: /zh_CN/components/
    - theme: alt
      text: GitHub
      link: https://github.com/ShintoKosei/nsh-miuix

features:
  - icon: ⚡
    title: 一套 Rust 核心，TSX 与 Rust 双栈共享
    details: 基于 NSH 0.10 #[native_module("nsh-miuix")] 分片注册表 —— 为 TSX 自动生成完整 TypeScript .d.ts 声明，同时为纯 Rust 应用提供零开销构建器 API。
  - icon: 🫧
    title: 原生 OS4 毛玻璃与光学渐进模糊
    details: 硬件级离屏高斯模糊、多切片渐进模糊、斜向高光内描边，以及展开侧栏 ⇄ 顶部居中胶囊跨空间一体形变导航。
  - icon: 🎨
    title: 三层设计令牌与莫奈动态取色
    details: 完整 53 项 Miuix 亮/暗语义色彩、子树级 ThemeScope 覆写，支持 8 种种子色 × 10 种调色板风格 × Spec2021/2025/2026 柔和感知色板。
  - icon: 🧭
    title: 580 枚可变字重图标 & 全平台原生打包
    details: 内置官方 miuix-icons-symbol 矢量轮廓（连续字重 wght 150..700），一键编译 Windows、Linux、macOS、iOS、Android 与 Web Wasm。
---
