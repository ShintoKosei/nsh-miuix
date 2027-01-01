//! Token resolution, light/dark appearance switching, `ThemeScope` override,
//! `themes/default.json` freshness, and minimal container (`Surface`, `Card`,
//! `Icon`) headless verification.
//!
//! Run `NSH_MIUIX_WRITE=1 cargo test --test integration tokens` to regenerate `themes/default.json`.

use std::path::{Path, PathBuf};

use nsh_core::{Color, Size as Viewport, platform::Os, prelude::*};
use nsh_engine::{ColorScheme, EngineConfig, Environment};
use nsh_miuix::{
    CardVariant, IconName, Icons, ScopeTokens, ThemeAppearance, card,
    components::card::{CARD_BACKGROUND, CARD_RADIUS},
    icon, surface,
    theme::{
        default_theme_json, registry, resolve_color_in, resolve_number_in,
        seeds::RADIUS,
        semantic::{
            ON_SURFACE_VARIANT_SUMMARY, PRIMARY, RING, SLIDER_BACKGROUND, SURFACE, WINDOW_DIMMING,
        },
    },
    theme_scope,
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn writing() -> bool {
    std::env::var_os("NSH_MIUIX_WRITE").is_some()
}

fn default_app_tokens() -> nsh_core::element::Tokens {
    nsh_base::Theme::default().into_tokens()
}

fn rgba_bytes(c: Hsla) -> [u8; 4] {
    Color::from(c).0.to_be_bytes()
}

#[test]
fn default_theme_json_is_current_and_uses_rgba_for_alpha() {
    let generated = default_theme_json();
    let path = root().join("themes/default.json");
    if writing() {
        std::fs::write(&path, &generated).unwrap();
    } else {
        let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
        assert_eq!(
            on_disk,
            generated,
            "{} is out of date: run `NSH_MIUIX_WRITE=1 cargo test --test tokens`",
            path.display()
        );
    }

    // Verify valid JSON and ensure no 8-digit hex alpha strings slipped in.
    let parsed: serde_json::Value = serde_json::from_str(&generated).expect("valid JSON");
    for section in ["light", "dark"] {
        let map = parsed["cssVars"][section]
            .as_object()
            .expect("section object");
        for (k, v) in map {
            let s = v.as_str().expect("string value");
            assert!(
                !(s.starts_with('#') && s.len() == 9),
                "token `{k}` in `{section}` uses 8-digit hex `{s}`; use rgba(r, g, b, a) instead"
            );
        }
    }
    assert_eq!(
        parsed["cssVars"]["light"]["on-surface-variant-summary"],
        "rgba(0, 0, 0, 0.6)"
    );
    assert_eq!(
        parsed["cssVars"]["dark"]["on-surface-variant-summary"],
        "rgba(255, 255, 255, 0.5)"
    );
    assert_eq!(
        parsed["cssVars"]["dark"]["window-dimming"],
        "rgba(0, 0, 0, 0.6)"
    );
    assert!(parsed["cssVars"]["theme"].get("radius").is_some());
    assert!(parsed["cssVars"]["light"].get("primary").is_some());
    assert!(parsed["cssVars"]["light"].get("surface").is_some());
    assert!(parsed["cssVars"]["dark"].get("primary").is_some());
    assert!(parsed["cssVars"]["dark"].get("surface").is_some());
    assert!(
        parsed["cssVars"]["light"]
            .get("button-primary-bg")
            .is_none(),
        "themes/default.json must not shadow Tier-3 component tokens"
    );
    assert!(
        parsed["cssVars"]["light"].get("switch-track-off").is_none(),
        "themes/default.json must not shadow Tier-3 component tokens"
    );
    let (_loaded, ignored) =
        nsh_base::Theme::from_json_lenient(&generated).expect("nsh-base parses default theme");
    assert!(
        ignored.is_empty(),
        "themes/default.json must load cleanly in nsh-base 0.12 with zero ignored tokens: {ignored:?}"
    );
    assert!(!registry().is_empty());
}

#[test]
fn miuix_alpha_colors_parse_with_exact_channels() {
    let app = default_app_tokens();
    let summary = resolve_color_in(&app, &[], true, ON_SURFACE_VARIANT_SUMMARY);
    let [lr, lg, lb, la] = rgba_bytes(summary.light);
    assert_eq!((lr, lg, lb), (0, 0, 0));
    assert!(la.abs_diff(153) <= 1, "expected ~0.6 alpha, got {la}");

    let [dr, dg, db, da] = rgba_bytes(summary.dark);
    assert_eq!((dr, dg, db), (255, 255, 255));
    assert!(da.abs_diff(128) <= 1, "expected ~0.5 alpha, got {da}");

    let dimming = resolve_color_in(&app, &[], true, WINDOW_DIMMING);
    assert!(rgba_bytes(dimming.light)[3].abs_diff(77) <= 1);
    assert!(rgba_bytes(dimming.dark)[3].abs_diff(153) <= 1);

    let slider_bg = resolve_color_in(&app, &[], true, SLIDER_BACKGROUND);
    assert!(rgba_bytes(slider_bg.light)[3].abs_diff(15) <= 1);
    assert!(rgba_bytes(slider_bg.dark)[3].abs_diff(38) <= 1);
}

#[test]
fn token_resolution_order_and_derived_scope_override() {
    let app = default_app_tokens();

    // 1. Default Miuix values win over unmodified `nsh-base` neutral defaults.
    let primary = resolve_color_in(&app, &[], true, PRIMARY);
    assert_eq!(rgba_bytes(primary.light), [0x34, 0x82, 0xff, 0xff]);
    assert_eq!(rgba_bytes(primary.dark), [0x27, 0x7a, 0xf7, 0xff]);
    assert_eq!(resolve_number_in(&app, &[], true, RADIUS), 16.0);
    assert_eq!(resolve_number_in(&app, &[], true, CARD_RADIUS), 16.0);

    // 2. Scope overrides both direct and derived tokens (`ring` follows `primary`, `card-radius` follows `radius`).
    let scope = ScopeTokens::new()
        .set("primary", "#ff6700")
        .set("radius", "12px");
    let scoped_ring = resolve_color_in(&app, &[(scope.clone(), None)], true, RING);
    assert_eq!(rgba_bytes(scoped_ring.light), [0xff, 0x67, 0x00, 0xff]);
    assert_eq!(rgba_bytes(scoped_ring.dark), [0xff, 0x67, 0x00, 0xff]);
    assert_eq!(
        resolve_number_in(&app, &[(scope.clone(), None)], true, CARD_RADIUS),
        12.0
    );

    // 3. Forced appearance pins both light and dark channels to that appearance.
    let forced_dark = resolve_color_in(
        &app,
        &[(ScopeTokens::new(), Some(ThemeAppearance::Dark))],
        true,
        SURFACE,
    );
    assert_eq!(rgba_bytes(forced_dark.light), [0x00, 0x00, 0x00, 0xff]);
    assert_eq!(rgba_bytes(forced_dark.dark), [0x00, 0x00, 0x00, 0xff]);

    let forced_light = resolve_color_in(
        &app,
        &[(ScopeTokens::new(), Some(ThemeAppearance::Light))],
        true,
        CARD_BACKGROUND,
    );
    assert_eq!(rgba_bytes(forced_light.light), [0xff, 0xff, 0xff, 0xff]);
    assert_eq!(rgba_bytes(forced_light.dark), [0xff, 0xff, 0xff, 0xff]);
}

#[test]
fn icon_names_export_matches_official_symbols() {
    let names = Icons::names();
    assert_eq!(names.len(), 920);
    assert!(names.iter().any(|n| n.as_ref() == "HomeFill"));
    assert!(names.iter().any(|n| n.as_ref() == "Settings"));
    assert!(names.iter().any(|n| n.as_ref() == "Next"));
    assert!(names.iter().any(|n| n.as_ref() == "Sidebar"));
}

#[component]
fn SmokeApp() -> impl IntoElement {
    let dark_mode = signal(false);
    surface()
        .child(
            card()
                .padded(true)
                .child(text("Miuix Surface & Card"))
                .child(icon().name(IconName::Settings)),
        )
        .child(
            theme_scope()
                .appearance(move || {
                    Some(if dark_mode.get() {
                        ThemeAppearance::Dark
                    } else {
                        ThemeAppearance::Light
                    })
                })
                .tokens(ScopeTokens::new().set("primary", "#ff6700"))
                .surface(true)
                .child(
                    card()
                        .variant(CardVariant::Primary)
                        .padded(true)
                        .child(text(move || {
                            if dark_mode.get() {
                                "Scoped Dark"
                            } else {
                                "Scoped Light"
                            }
                        })),
                ),
        )
        .child(
            nsh_base::button()
                .on_press(move |_: &_| dark_mode.update(|v| *v = !*v))
                .child(text("Toggle Scope")),
        )
}

#[test]
fn headless_surface_card_and_theme_scope_switch() {
    let config = EngineConfig {
        viewport: Viewport::new(px(900.0), px(700.0)),
        environment: Environment {
            os: Os::Windows,
            color_scheme: ColorScheme::Light,
            ..Environment::default()
        },
        ..EngineConfig::new(nsh_testing::windowed_root::<SmokeApp>())
    };
    let mut app = crate::start_headless(config);
    app.first_render().unwrap();
    assert!(app.shows("Miuix Surface & Card"));
    assert!(app.shows("Scoped Light"));

    // Toggle ThemeScope appearance reactively.
    app.press("text:Toggle Scope").unwrap();
    app.wait_for("text:Scoped Dark").unwrap();

    // Switch host environment to Dark and ensure live re-render stays healthy.
    app.set_environment("switch host to dark", |env| {
        env.color_scheme = ColorScheme::Dark;
    })
    .unwrap();
    assert!(app.shows("Scoped Dark"));
}

#[component]
fn RootProjectionApp() -> impl IntoElement {
    let mut initial = nsh_base::Theme::default().into_tokens();
    let warning = AdaptiveColor::new(
        Hsla::from(Color::parse("#ffaa00").unwrap()),
        Hsla::from(Color::parse("#cc8800").unwrap()),
    );
    initial.set_color("warning", warning);
    nsh_core::prelude::set_tokens(initial);

    let mounted = signal(false);
    let monet = signal(false);
    let snap = signal(String::new());
    let take_snapshot = move |_: &_| {
        let t = nsh_core::element::tokens();
        let fmt = |c: Option<AdaptiveColor>| match c {
            Some(c) => {
                let [lr, lg, lb, la] = rgba_bytes(c.light);
                let [dr, dg, db, da] = rgba_bytes(c.dark);
                format!("#{lr:02x}{lg:02x}{lb:02x}{la:02x}/#{dr:02x}{dg:02x}{db:02x}{da:02x}")
            }
            None => "none".into(),
        };
        let s = format!(
            "primary={} surface={} radius={} warning={}",
            fmt(t.color("primary")),
            t.color("surface").is_some(),
            t.number("radius").unwrap_or(-1.0),
            fmt(t.color("warning")),
        );
        snap.set(s);
    };
    view()
        .child(
            nsh_base::button()
                .on_press(move |_: &_| mounted.set(true))
                .child(text("Mount")),
        )
        .child(when(
            move || mounted.get(),
            move || {
                theme_scope()
                    .monet_enabled(move || monet.get())
                    .monet_key_color(5)
                    .surface(true)
                    .child(
                        nsh_base::button()
                            .on_press(move |_: &_| monet.update(|v| *v = !*v))
                            .child(text(
                                move || {
                                    if monet.get() { "Monet On" } else { "Monet Off" }
                                },
                            )),
                    )
                    .child(
                        nsh_base::button()
                            .on_press(take_snapshot)
                            .child(text("Snapshot")),
                    )
                    .child(text(move || snap.get()))
            },
        ))
}

#[test]
fn root_theme_scope_projects_semantic_tokens_without_feedback_loop() {
    let config = EngineConfig {
        viewport: Viewport::new(px(900.0), px(700.0)),
        environment: Environment {
            os: Os::Windows,
            color_scheme: ColorScheme::Light,
            ..Environment::default()
        },
        ..EngineConfig::new(nsh_testing::windowed_root::<RootProjectionApp>())
    };
    let mut app = crate::start_headless(config);
    app.first_render().unwrap();

    // Mount ThemeScope in a subsequent turn so `Action::Tokens(initial)` has flushed.
    app.press("text:Mount").unwrap();
    app.wait_for("text:Monet Off").unwrap();

    let default_snap =
        "primary=#3482ffff/#277af7ff surface=true radius=16 warning=#ffaa00ff/#cc8800ff";

    // 1. Semantic tokens projected onto global tokens without theme.json, and custom app token preserved.
    app.press("text:Snapshot").unwrap();
    app.wait_for(&format!("text:{default_snap}")).unwrap();

    // 2. Enabling Monet updates global primary token.
    app.press("text:Monet Off").unwrap();
    app.wait_for("text:Monet On").unwrap();
    app.press("text:Snapshot").unwrap();
    assert!(
        !app.shows(default_snap),
        "Monet should update global primary token"
    );

    // 3. Disabling Monet cleanly reverts to original Miuix default (no feedback loop).
    app.press("text:Monet On").unwrap();
    app.wait_for("text:Monet Off").unwrap();
    app.press("text:Snapshot").unwrap();
    app.wait_for(&format!("text:{default_snap}")).unwrap();
}
