## Summary / 变更摘要

<!-- Describe what this PR changes and why. / 请简述本次变更的内容与背景。 -->

## Affected Areas / 涉及模块

- [ ] Components (`src/components/**`)
- [ ] Foundation & Motion (`src/foundation/**`)
- [ ] Theme & Tokens (`src/theme/**`, `themes/**`)
- [ ] Gallery App (`gallery/**`)
- [ ] Docs (`docs/**`, `*.md`)
- [ ] CI / Build / Governance (`.github/**`, `.cargo/**`)

## Target Platforms Verified / 已验证平台

- [ ] Windows (Direct2D / Win32)
- [ ] macOS (AppKit)
- [ ] Linux (GTK 4)
- [ ] iOS (UIKit)
- [ ] Android (Native APK)
- [ ] Web (WebAssembly)

## Self-Check / 自检清单

- [ ] `cargo fmt --all -- --check` & `cargo clippy --all-targets -- -D warnings` pass with zero warnings
- [ ] `cargo test` passes (single-binary `tests/integration.rs`, no weakened assertions)
- [ ] Visual & motion parity checked against upstream `compose-miuix-ui/miuix` (if UI changed)
- [ ] `gallery` (`nsh check` & `nsh test`) and `docs` (`bun run docs:build`) pass (if touched)
