# Third-Party Notices

`nsh-miuix` is licensed under the Apache License, Version 2.0. It builds on,
bundles, or references the following open-source projects and assets:

## Miuix (`compose-miuix-ui/miuix`)
- **Version**: `0.9.5-rc08`
- **Source**: https://github.com/compose-miuix-ui/miuix
- **License**: Apache-2.0
- **Usage**: Sole authoritative HyperOS / OS4 design language reference:
  - Light/Dark color palette (`Colors.kt`), typography scale (`TextStyles.kt`),
    spacing/radius/motion conventions (`miuix-ui`, `miuix-preference`,
    `miuix-blur`, `miuix-glass`).
  - Official `miuix-icons-symbol` variable symbol outline table (`920` glyphs,
    continuous `wght` axis `150..700`, decoded by `src/foundation/symbol.rs`
    ported from `SymbolOutline.kt`). Note: per upstream `generate_symbols.py`,
    upstream outlines were extracted from Xiaomi HyperOS variable symbol fonts
    and redistributed inside `compose-miuix-ui/miuix` under Apache-2.0 source
    headers.
  - Official `example/` showcase architecture and responsive desktop/mobile
    adaptive layout (`AdaptiveUtils.kt`, `AppContent.kt`, `MainPage.kt`,
    `IconPage.kt`, `ColorPage.kt`, `TextStylePage.kt`, `SettingsPage.kt`).

## Native Shell (`longbridge/nsh`)
- **Version**: `0.12.0`
- **Source**: https://github.com/longbridge/nsh
- **License**: Apache-2.0
- **Usage**: Core runtime crates (`nsh-core`, `nsh-base`, `nsh-engine`,
  `nsh-testing`), `#[native_module]` architecture, and three-tier design token
  resolution pattern.

## Xiaomi MiSans
- **Assets**: `assets/MiSans-Regular.woff2`, `assets/MiSans-Medium.woff2`, `assets/MiSans-Demibold.woff2`, `assets/MiSans-Bold.woff2` (`400` / `500` / `600` / `700`)
- **Source**: https://hyperos.mi.com/font/en/
- **License**: MiSans Font License
- **Usage**: Bundled full Simplified Chinese & Latin WOFF2 UI font weights providing pure HyperOS typography with zero system fallback.

## QuickJS-NG (`quickjs-ng/quickjs`)
- **Version**: `0.8`
- **Source**: https://github.com/quickjs-ng/quickjs
- **License**: MIT
- **Usage**: Embedded JavaScript runtime inside the NSH engine for TSX apps.

## Taffy (`DioxusLabs/taffy`)
- **Version**: `0.16.1`
- **Source**: https://github.com/DioxusLabs/taffy
- **License**: MIT
- **Usage**: Flexbox and CSS layout engine powering NSH layout passes.

## resvg (`linebender/resvg`)
- **Version**: `0.48.1`
- **Source**: https://github.com/linebender/resvg
- **License**: Apache-2.0 OR MIT
- **Usage**: SVG vector rendering backend used by the NSH graphics pipeline.

## Fontations / skrifa (`googlefonts/fontations`)
- **Version**: `0.44.0`
- **Source**: https://github.com/googlefonts/fontations
- **License**: MIT OR Apache-2.0
- **Usage**: Font shaping, metrics, and glyph table inspection.

## wuff (`nicoburns/wuff`)
- **Version**: `0.2.10`
- **Source**: https://github.com/nicoburns/wuff
- **License**: MIT
- **Usage**: WOFF / WOFF2 font decompression for bundled webfont assets.

## serde & serde_json (`serde-rs/serde`)
- **Version**: `1.0`
- **Source**: https://github.com/serde-rs/serde
- **License**: MIT OR Apache-2.0
- **Usage**: Design token JSON serialization and configuration parsing.

## log (`rust-lang/log`)
- **Version**: `0.4`
- **Source**: https://github.com/rust-lang/log
- **License**: MIT OR Apache-2.0
- **Usage**: Lightweight structured diagnostic logging facade.
