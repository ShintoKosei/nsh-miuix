//! Headless regression tests for `nsh-miuix v0.1.1`:
//! 1. `BgEffectSurface` OS2 & OS3 dark mode under `<ThemeScope appearance="dark">` (host Light)
//!    plus instant live Light <-> Dark refresh even with `dynamic = false` and dark anchor points.
//! 2. `safe_area()` inset clearance across `TopAppBar`, `ScrollArea`, and docked/floating `NavigationBar`.
//! 3. Nested `NavStack` + `GlassSearchOverlay` + `SearchBar` strict LIFO Android Back press,
//!    Android 14+ predictive back (`BackProgressEvent`), and zero-listener pass-through at root.

use std::{
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};

use nsh_core::{
    BackPhase, BackProgressEvent, EventKind, MountItem, PanEdge, ROOT_ID, Size as Viewport,
    animation::AnimationOp, geometry::Edges, platform::Os, prelude::*, time::Clock,
};
use nsh_engine::{ColorScheme, EngineConfig, Environment};
use nsh_miuix::{
    BgEffectVariant, IconName, ThemeAppearance, bg_effect_surface, button, glass_search_overlay,
    icon_button, nav_stack, navigation_bar, navigation_bar_item, scaffold, scroll_area,
    scroll_sync, search_bar, tab, tab_deck, tab_pane, tab_row, theme_scope, top_app_bar,
};
use nsh_testing::Headless;

fn relative_luminance(rgba: u32) -> f32 {
    let r = ((rgba >> 24) & 0xff) as f32 / 255.0;
    let g = ((rgba >> 16) & 0xff) as f32 / 255.0;
    let b = ((rgba >> 8) & 0xff) as f32 / 255.0;
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

// =========================================================================
// 1. BgEffectSurface dark mode & live ThemeScope appearance switching
// =========================================================================

#[component]
fn BgEffectDarkHarness() -> impl IntoElement {
    let is_dark = signal(true);
    let is_os2 = signal(false);

    theme_scope()
        .appearance(move || {
            if is_dark.get() {
                Some(ThemeAppearance::Dark)
            } else {
                Some(ThemeAppearance::Light)
            }
        })
        .surface(true)
        .child(
            view()
                .w_full()
                .h_full()
                .flex_col()
                .child(
                    bg_effect_surface()
                        .variant(move || {
                            if is_os2.get() {
                                BgEffectVariant::Os2
                            } else {
                                BgEffectVariant::Os3
                            }
                        })
                        .dynamic(false)
                        .child(
                            view()
                                .w(px(640.0))
                                .h(px(400.0))
                                .flex_row()
                                .gap(px(8.0))
                                .p(px(12.0))
                                .child(
                                    button()
                                        .test_id("toggle-appearance")
                                        .on_press(move || is_dark.update(|d| *d = !*d))
                                        .child(text("Toggle Appearance")),
                                )
                                .child(
                                    button()
                                        .test_id("toggle-variant")
                                        .on_press(move || is_os2.update(|v| *v = !*v))
                                        .child(text("Toggle Variant")),
                                ),
                        ),
                )
                .child(text(move || {
                    format!(
                        "mode={} variant={}",
                        if is_dark.get() { "dark" } else { "light" },
                        if is_os2.get() { "os2" } else { "os3" }
                    )
                })),
        )
}

#[test]
fn bg_effect_dark_theme_scope_and_live_toggle() {
    let config = EngineConfig {
        viewport: Viewport::new(px(900.0), px(640.0)),
        // Deliberately use a Light host OS so `<ThemeScope appearance="dark">` must win!
        environment: Environment {
            os: Os::Windows,
            color_scheme: ColorScheme::Light,
            ..Environment::default()
        },
        ..EngineConfig::new(nsh_testing::windowed_root::<BgEffectDarkHarness>())
    };
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app.wait_for("text:mode=dark variant=os3").unwrap();

    // 1. OS3 Dark under Light host -> deep dark base (luminance << 0.15)
    let os3_dark_bg = app
        .screen()
        .view_style("id:bg-effect-root")
        .unwrap()
        .unwrap()
        .background_color
        .expect("bg-effect-root must have a background color");
    assert!(
        relative_luminance(os3_dark_bg) < 0.15,
        "OS3 dark base must be dark, got #{os3_dark_bg:08x} (lum={:.3})",
        relative_luminance(os3_dark_bg)
    );

    // 2. Switch to OS2 Dark (static dynamic=false) -> still deep dark, capture blob-0 X
    app.press("id:toggle-variant").unwrap();
    app.wait_for("text:mode=dark variant=os2").unwrap();
    let os2_dark_bg = app
        .screen()
        .view_style("id:bg-effect-root")
        .unwrap()
        .unwrap()
        .background_color
        .unwrap();
    assert!(
        relative_luminance(os2_dark_bg) < 0.15,
        "OS2 dark base must be dark, got #{os2_dark_bg:08x}"
    );
    let blob0_dark_x = app
        .screen()
        .layout("id:bg-effect-blob-0")
        .unwrap()
        .unwrap()
        .bounds
        .origin
        .x
        .0;

    // 3. Switch to OS2 Light (static dynamic=false) -> immediately flips bright + shifts OS2 anchor points!
    app.press("id:toggle-appearance").unwrap();
    app.wait_for("text:mode=light variant=os2").unwrap();
    let os2_light_bg = app
        .screen()
        .view_style("id:bg-effect-root")
        .unwrap()
        .unwrap()
        .background_color
        .unwrap();
    assert!(
        relative_luminance(os2_light_bg) > 0.85,
        "OS2 light base must be bright, got #{os2_light_bg:08x}"
    );
    let blob0_light_x = app
        .screen()
        .layout("id:bg-effect-blob-0")
        .unwrap()
        .unwrap()
        .bounds
        .origin
        .x
        .0;
    assert!(
        (blob0_light_x - blob0_dark_x).abs() > 30.0,
        "OS2 light vs dark must use distinct BgEffectConfig anchor points: dark_x={blob0_dark_x}, light_x={blob0_light_x}"
    );

    // 4. Switch back to Dark + OS3 -> immediately restores dark base
    app.press("id:toggle-appearance").unwrap();
    app.press("id:toggle-variant").unwrap();
    app.wait_for("text:mode=dark variant=os3").unwrap();
    let os3_dark_again = app
        .screen()
        .view_style("id:bg-effect-root")
        .unwrap()
        .unwrap()
        .background_color
        .unwrap();
    assert!(
        relative_luminance(os3_dark_again) < 0.15,
        "OS3 dark base must refresh immediately back to dark, got #{os3_dark_again:08x}"
    );
}

// =========================================================================
// 2. Android / iOS notch & gesture-bar safe_area() clearance
// =========================================================================

#[component]
fn SafeAreaHarness() -> impl IntoElement {
    let floating_bar = signal(true);

    scaffold()
        .overlay_top_bar(true)
        .floating_bottom_bar(move || floating_bar.get())
        .bottom_bar(
            navigation_bar()
                .test_id("safe-nav-bar")
                .floating(move || floating_bar.get())
                .glass(true)
                .child(
                    navigation_bar_item()
                        .label("Home")
                        .icon(Some(IconName::HomeScreen))
                        .selected(true),
                )
                .child(
                    navigation_bar_item()
                        .label("Settings")
                        .icon(Some(IconName::AppSettings))
                        .selected(false),
                ),
        )
        .child(
            scroll_sync()
                .child(
                    scroll_area().top_inset(56.0).bottom_inset(92.0).child(
                        view().test_id("first-card").w_full().p(px(16.0)).child(
                            button()
                                .test_id("toggle-floating-bar")
                                .on_press(move || floating_bar.update(|f| *f = !*f))
                                .child(text("Toggle Floating Bar")),
                        ),
                    ),
                )
                .child(
                    view()
                        .absolute()
                        .top(px(0.0))
                        .left(px(0.0))
                        .right(px(0.0))
                        .child(
                            top_app_bar()
                                .title("Notch Safe")
                                .glass(true)
                                .navigation(
                                    icon_button()
                                        .test_id("top-nav-btn")
                                        .icon(IconName::ChevronBackward)
                                        .accessibility_label("Back"),
                                )
                                .actions(
                                    icon_button()
                                        .test_id("top-act-btn")
                                        .icon(IconName::More)
                                        .accessibility_label("More"),
                                ),
                        ),
                ),
        )
}

#[test]
fn safe_area_top_app_bar_scroll_area_and_navigation_bar() {
    let safe = Edges {
        top: px(44.0),
        right: px(0.0),
        bottom: px(34.0),
        left: px(0.0),
    };
    let config = EngineConfig {
        viewport: Viewport::new(px(393.0), px(852.0)),
        environment: Environment {
            os: Os::Android,
            color_scheme: ColorScheme::Light,
            safe_area: safe,
            ..Environment::default()
        },
        ..EngineConfig::new(nsh_testing::windowed_root::<SafeAreaHarness>())
    };
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app.wait_for("id:top-nav-btn").unwrap();

    // 1. TopAppBar interactive buttons clear the 44pt status-bar/cutout safe area
    let nav_btn = app.screen().layout("id:top-nav-btn").unwrap().unwrap();
    let act_btn = app.screen().layout("id:top-act-btn").unwrap().unwrap();
    assert!(
        nav_btn.bounds.origin.y.0 >= 44.0,
        "TopAppBar leading button must clear safe_area.top=44, got y={}",
        nav_btn.bounds.origin.y.0
    );
    assert!(
        act_btn.bounds.origin.y.0 >= 44.0,
        "TopAppBar action button must clear safe_area.top=44, got y={}",
        act_btn.bounds.origin.y.0
    );

    // 2. ScrollArea with overlay top_inset=56 adds safe_area.top=44 -> first card starts >= 100pt
    let first_card = app.screen().layout("id:first-card").unwrap().unwrap();
    assert!(
        first_card.bounds.origin.y.0 >= 99.0,
        "ScrollArea overlay top_inset must include safe_area.top=44, got y={}",
        first_card.bounds.origin.y.0
    );

    // 3. Floating NavigationBar bottom margin is 20 + safe_area.bottom(34) = 54pt
    let floating_capsule = app
        .screen()
        .layout("id:glass-nav-bar-capsule")
        .unwrap()
        .unwrap();
    let floating_bottom_edge =
        floating_capsule.bounds.origin.y.0 + floating_capsule.bounds.size.height.0;
    assert!(
        floating_bottom_edge <= 852.0 - 52.0,
        "Floating NavigationBar must clear 20 + safe_area.bottom(34) = 54pt, got bottom={floating_bottom_edge}"
    );

    // 4. Docked NavigationBar keeps interactive capsule clear of safe_area.bottom(34) while bar extends to bottom
    app.press("id:toggle-floating-bar").unwrap();
    let _ = app.settle();
    let docked_bar = app.screen().layout("id:safe-nav-bar").unwrap().unwrap();
    let docked_capsule = app
        .screen()
        .layout("id:glass-nav-bar-capsule")
        .unwrap()
        .unwrap();
    let docked_bar_bottom = docked_bar.bounds.origin.y.0 + docked_bar.bounds.size.height.0;
    let docked_row_bottom = docked_capsule.bounds.origin.y.0 + docked_capsule.bounds.size.height.0;
    assert!(
        docked_bar_bottom >= 851.0,
        "Docked NavigationBar background must extend to physical bottom edge, got {docked_bar_bottom}"
    );
    assert!(
        docked_row_bottom <= 852.0 - 33.0,
        "Docked NavigationBar items must clear safe_area.bottom=34, got bottom={docked_row_bottom}"
    );
}

// =========================================================================
// 3. Nested NavStack + SearchBar + GlassSearchOverlay LIFO Back & Predictive Back
// =========================================================================

#[component]
fn NestedBackHarness() -> impl IntoElement {
    let outer_open = signal(false);
    let inner_open = signal(false);
    let search_overlay_open = signal(false);
    let inline_search_expanded = signal(false);

    let root_page = view()
        .w_full()
        .h_full()
        .p(px(16.0))
        .gap(px(8.0))
        .flex_col()
        .child(
            button()
                .test_id("open-outer")
                .on_press(move || outer_open.set(true))
                .child(text("Open Outer")),
        )
        .child(text(move || {
            format!(
                "state:outer={} inner={} overlay={} inline={}",
                outer_open.get(),
                inner_open.get(),
                search_overlay_open.get(),
                inline_search_expanded.get()
            )
        }));

    let outer_page = view()
        .w_full()
        .h_full()
        .p(px(16.0))
        .gap(px(8.0))
        .flex_col()
        .child(
            search_bar()
                .expanded(move || Some(inline_search_expanded.get()))
                .on_expanded_change(move |v: &bool| inline_search_expanded.set(*v)),
        )
        .child(
            button()
                .test_id("open-inline")
                .on_press(move || inline_search_expanded.set(true))
                .child(text("Expand Inline Search")),
        )
        .child(
            button()
                .test_id("open-inner")
                .on_press(move || inner_open.set(true))
                .child(text("Open Inner")),
        );

    let inner_page = view()
        .relative()
        .w_full()
        .h_full()
        .p(px(16.0))
        .gap(px(8.0))
        .flex_col()
        .child(
            button()
                .test_id("open-search-overlay")
                .on_press(move || search_overlay_open.set(true))
                .child(text("Open Search Overlay")),
        )
        .child(
            glass_search_overlay()
                .open(move || search_overlay_open.get())
                .on_open_change(move |v: &bool| search_overlay_open.set(*v))
                .child(text("Overlay Results")),
        );

    nav_stack()
        .open(move || outer_open.get())
        .on_swipe_back(move || outer_open.set(false))
        .base(root_page)
        .child(
            nav_stack()
                .open(move || inner_open.get())
                .on_swipe_back(move || inner_open.set(false))
                .base(outer_page)
                .child(inner_page),
        )
}

#[test]
fn nested_nav_stack_and_search_lifo_back_and_predictive_back() {
    let config = EngineConfig {
        viewport: Viewport::new(px(420.0), px(800.0)),
        environment: Environment {
            os: Os::Android,
            color_scheme: ColorScheme::Light,
            reduce_motion: true,
            ..Environment::default()
        },
        ..EngineConfig::new(nsh_testing::windowed_root::<NestedBackHarness>())
    };
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app.wait_for("text:state:outer=false inner=false overlay=false inline=false")
        .unwrap();

    // At root with everything closed, Android Back must NOT be intercepted so the app exits cleanly.
    assert!(
        app.back().is_err(),
        "At root with no active NavStack or search, Back must fall through to platform exit"
    );

    // Push Outer -> Inner -> GlassSearchOverlay
    app.press("id:open-outer").unwrap();
    app.wait_for("id:open-inner").unwrap();
    app.press("id:open-inner").unwrap();
    app.wait_for("id:open-search-overlay").unwrap();
    app.press("id:open-search-overlay").unwrap();
    app.wait_for("id:glass-search-overlay-root").unwrap();

    // 1. Back dismisses GlassSearchOverlay FIRST (inner & outer stay open)
    app.back().unwrap();
    app.wait_for_gone("id:glass-search-overlay-root", Duration::from_millis(500))
        .unwrap();
    assert!(app.shows("Open Search Overlay"));

    // 2. Android 14+ predictive back gesture Start -> Move -> Cancel keeps Inner open
    app.engine().control().dispatch_event(
        ROOT_ID,
        EventKind::BackProgress,
        BackProgressEvent::new(BackPhase::Start, percentage(0.0), Some(PanEdge::Left)).payload(),
    );
    app.engine().control().dispatch_event(
        ROOT_ID,
        EventKind::BackProgress,
        BackProgressEvent::new(BackPhase::Move, percentage(0.42), Some(PanEdge::Left)).payload(),
    );
    app.engine().control().dispatch_event(
        ROOT_ID,
        EventKind::BackProgress,
        BackProgressEvent::new(BackPhase::Cancel, percentage(0.42), Some(PanEdge::Left)).payload(),
    );
    let _ = app.settle();
    assert!(
        app.shows("Open Search Overlay"),
        "Cancelled predictive back gesture must keep inner page open"
    );

    // 3. Predictive back Start -> Move -> End -> BackPress commits Inner pop (Outer stays open)
    app.engine().control().dispatch_event(
        ROOT_ID,
        EventKind::BackProgress,
        BackProgressEvent::new(BackPhase::Start, percentage(0.0), Some(PanEdge::Left)).payload(),
    );
    app.engine().control().dispatch_event(
        ROOT_ID,
        EventKind::BackProgress,
        BackProgressEvent::new(BackPhase::Move, percentage(0.60), Some(PanEdge::Left)).payload(),
    );
    app.engine().control().dispatch_event(
        ROOT_ID,
        EventKind::BackProgress,
        BackProgressEvent::new(BackPhase::End, percentage(0.60), Some(PanEdge::Left)).payload(),
    );
    app.back().unwrap();
    app.wait_for_gone("id:open-search-overlay", Duration::from_millis(500))
        .unwrap();
    assert!(app.shows("Open Inner"));

    // 4. Expand inline SearchBar on Outer -> Back collapses SearchBar BEFORE popping Outer
    app.press("id:open-inline").unwrap();
    app.wait_for("text:Cancel").unwrap();
    app.back().unwrap();
    app.wait_for_gone("text:Cancel", Duration::from_millis(500))
        .unwrap();
    assert!(app.shows("Open Inner"));

    // 5. Back now pops Outer back to Root
    app.back().unwrap();
    app.wait_for_gone("id:open-inner", Duration::from_millis(500))
        .unwrap();
    app.wait_for("text:state:outer=false inner=false overlay=false inline=false")
        .unwrap();

    // 6. Back at Root again must NOT be intercepted!
    assert!(
        app.back().is_err(),
        "After unwinding all layers back to root, Back must release cleanly to platform"
    );
}

// =========================================================================
// 4. TabRow adaptive equal-width vs narrow centered scroll & TabPane transparency
// =========================================================================

#[component]
fn TabRowAdaptiveHarness() -> impl IntoElement {
    let selected = signal(SharedString::from("c1"));
    let container_w = signal(800.0_f32);

    view()
        .w_full()
        .h_full()
        .p(px(16.0))
        .gap(px(12.0))
        .flex_col()
        .child(
            view().flex_row().gap(px(8.0)).child(
                button()
                    .test_id("shrink-tab-row")
                    .on_press(move || container_w.set(280.0))
                    .child(text("Shrink 280")),
            ),
        )
        .child(
            view().w(move || px(container_w.get())).child(
                tab_row()
                    .contour(true)
                    .value(move || selected.get())
                    .on_change(move |v: &SharedString| selected.set(v.clone()))
                    .child(tab().value("c1").child("Tab 1"))
                    .child(tab().value("c2").child("Tab 2"))
                    .child(tab().value("c3").child("Tab 3"))
                    .child(tab().value("c4").child("Tab 4"))
                    .child(tab().value("c5").child("Tab 5"))
                    .child(tab().value("c6").child("Tab 6")),
            ),
        )
        .child(
            view().w(px(320.0)).h(px(32.0)).child(
                tab_deck()
                    .active(move || selected.get())
                    .snap(true)
                    .child(tab_pane().value("c1").child(text("Embedded A"))),
            ),
        )
        .child(
            view().w(px(320.0)).h(px(32.0)).child(
                tab_deck()
                    .active("root")
                    .opaque_surface(true)
                    .snap(true)
                    .child(tab_pane().value("root").child(text("Opaque Root"))),
            ),
        )
}

#[test]
fn tab_row_adaptive_equal_width_narrow_centering_and_transparent_tab_pane() {
    let config = EngineConfig {
        viewport: Viewport::new(px(900.0), px(500.0)),
        environment: Environment {
            os: Os::Windows,
            color_scheme: ColorScheme::Light,
            reduce_motion: true,
            ..Environment::default()
        },
        ..EngineConfig::new(nsh_testing::windowed_root::<TabRowAdaptiveHarness>())
    };
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app.wait_for("text:Tab 1").unwrap();

    // 1. Default embedded TabPane is transparent; explicit `opaque_surface` TabPane is opaque
    let embedded_bg = app
        .screen()
        .view_style("id:tab-pane-c1")
        .unwrap()
        .unwrap()
        .background_color;
    assert!(
        embedded_bg.is_none(),
        "Default embedded TabPane must be transparent, got {embedded_bg:?}"
    );
    let opaque_bg = app
        .screen()
        .view_style("id:tab-pane-root")
        .unwrap()
        .unwrap()
        .background_color;
    assert!(
        opaque_bg.is_some(),
        "TabDeck(opaque_surface=true) TabPane must fill SURFACE background"
    );

    // 2. Wide 800px track: all 6 Contour tabs equally fill 100% width (> 120px each)
    let vp_wide = app
        .screen()
        .layout("id:tab-row-viewport")
        .unwrap()
        .unwrap()
        .bounds;
    let mut wide_widths = Vec::new();
    for i in 1..=6 {
        let b = app
            .screen()
            .layout(&format!("text:Tab {i}"))
            .unwrap()
            .unwrap()
            .bounds;
        // Parent `base_tab` width equals adaptive tab width; verify tab centers span full viewport
        wide_widths.push(b.origin.x.0);
    }
    let step_wide = wide_widths[1] - wide_widths[0];
    assert!(
        step_wide > 125.0,
        "Wide 800px Contour TabRow must expand 6 tabs equally (>120px width + 5px gap), got step={step_wide:.2} (vp_w={:.2})",
        vp_wide.size.width.0
    );
    let track_wide = app
        .screen()
        .layout("id:tab-row-track")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        (track_wide.size.width.0 - vp_wide.size.width.0).abs() <= 2.0,
        "Wide TabRow track must fill 100% viewport width without overflow: track={:.2} vp={:.2}",
        track_wide.size.width.0,
        vp_wide.size.width.0
    );

    // 3. Narrow 280px track (inner 270px < 6*62 + 5*5 = 397px): tabs clamp at 62px and auto-center on Tab 4
    app.press("id:shrink-tab-row").unwrap();
    let _ = app.settle();
    let vp_narrow = app
        .screen()
        .layout("id:tab-row-viewport")
        .unwrap()
        .unwrap()
        .bounds;
    let track_narrow = app
        .screen()
        .layout("id:tab-row-track")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        track_narrow.size.width.0 >= 395.0 && track_narrow.size.width.0 <= 399.0,
        "Narrow 6-tab Contour track must hold 6*62 + 5*5 = 397px, got {:.2}",
        track_narrow.size.width.0
    );

    // Press Tab 4 -> track scrolls automatically so Tab 4 centers inside the 270px viewport
    app.press("text:Tab 4").unwrap();
    let _ = app.settle();
    let track_after_t4 = app
        .screen()
        .layout("id:tab-row-track")
        .unwrap()
        .unwrap()
        .bounds;
    let scrolled_x = vp_narrow.origin.x.0 - track_after_t4.origin.x.0;
    // Expected center scroll for index 3: 3 * 67 + 31 - 270 / 2 = 232 - 135 = 97px
    assert!(
        (scrolled_x - 97.0).abs() <= 4.0,
        "Selecting Tab 4 in narrow TabRow must center it (~97px scroll), got scrolled_x={scrolled_x:.2}"
    );

    // 4. Horizontal pointer drag rightward past Tab 1 scrolls to 0 and rebounds cleanly from overscroll
    app.drag(
        "id:tab-row-viewport",
        point(px(180.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    let _ = app.settle();
    let track_after_right = app
        .screen()
        .layout("id:tab-row-track")
        .unwrap()
        .unwrap()
        .bounds;
    let scrolled_right = vp_narrow.origin.x.0 - track_after_right.origin.x.0;
    assert!(
        scrolled_right.abs() <= 2.0,
        "Dragging right past Tab 1 must rebound to scroll_x=0, got {scrolled_right:.2}"
    );

    // Drag leftward past Tab 6 scrolls to max_scroll (~127px) and rebounds cleanly
    app.drag(
        "id:tab-row-viewport",
        point(px(-220.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    let _ = app.settle();
    let track_after_left = app
        .screen()
        .layout("id:tab-row-track")
        .unwrap()
        .unwrap()
        .bounds;
    let scrolled_left = vp_narrow.origin.x.0 - track_after_left.origin.x.0;
    assert!(
        (scrolled_left - 127.0).abs() <= 4.0,
        "Dragging left past Tab 6 must rebound to max_scroll (~127px), got {scrolled_left:.2}"
    );
}

// =========================================================================
// 5. GlassNavigationBar trailing Search contraction preserves pill spring
//    & PressDown immediately launches liquid flight (`GlassNavigationBar.kt`)
// =========================================================================

#[component]
fn GlassNavBarTrailingSpringHarness() -> impl IntoElement {
    let tab = signal(0_usize);
    let show_search = computed(move || matches!(tab.get(), 1 | 2));

    theme_scope().child(
        view().w_full().h_full().p(px(16.0)).justify_end().child(
            navigation_bar()
                .floating(true)
                .glass(true)
                .show_trailing_action(move || show_search.get())
                .trailing_action(
                    icon_button()
                        .icon(IconName::Search)
                        .accessibility_label("Search"),
                )
                .child(
                    navigation_bar_item()
                        .label("Home")
                        .icon(IconName::HomeScreen)
                        .selected(move || tab.get() == 0)
                        .on_press(move || tab.set(0)),
                )
                .child(
                    navigation_bar_item()
                        .label("Add")
                        .icon(IconName::Add)
                        .selected(move || tab.get() == 1)
                        .on_press(move || tab.set(1)),
                )
                .child(
                    navigation_bar_item()
                        .label("Image")
                        .icon(IconName::Photos)
                        .selected(move || tab.get() == 2)
                        .on_press(move || tab.set(2)),
                )
                .child(
                    navigation_bar_item()
                        .label("Settings")
                        .icon(IconName::AppSettings)
                        .selected(move || tab.get() == 3)
                        .on_press(move || tab.set(3)),
                ),
        ),
    )
}

#[test]
fn navigation_bar_trailing_search_preserves_pill_spring_and_press_down_launches_liquid_flight() {
    let config = EngineConfig {
        viewport: Viewport::new(px(420.0), px(240.0)),
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        environment: Environment {
            os: Os::Windows,
            color_scheme: ColorScheme::Light,
            reduce_motion: false,
            ..Environment::default()
        },
        ..EngineConfig::new(nsh_testing::windowed_root::<GlassNavBarTrailingSpringHarness>())
    };
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app.wait_for("id:glass-nav-bar-indicator").unwrap();
    app.run_for(Duration::from_millis(120)).unwrap();

    let ind_id = app.screen().id("id:glass-nav-bar-indicator").unwrap();
    let cap_box0 = app
        .screen()
        .layout("id:glass-nav-bar-capsule")
        .unwrap()
        .unwrap()
        .bounds;
    let ind_box0 = app
        .screen()
        .layout("id:glass-nav-bar-indicator")
        .unwrap()
        .unwrap()
        .bounds;

    // Track GPU `cap_left_tx`/`cap_right_tx` frames and layout `MountItem::Frame` mutations.
    let gpu_frames: Arc<Mutex<Vec<(f32, f32)>>> = Arc::new(Mutex::new(Vec::new()));
    let ind_relayouts: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));
    let gpu_cb = Arc::clone(&gpu_frames);
    let relayout_cb = Arc::clone(&ind_relayouts);
    app.observe(move |_step, batch| {
        let mut sets: Vec<f32> = Vec::new();
        for item in &batch.items {
            match item {
                MountItem::Frame { id, .. } if *id == ind_id => {
                    *relayout_cb.lock().unwrap() += 1;
                }
                MountItem::Animation(AnimationOp::Set { value, .. }) => {
                    sets.push(*value);
                }
                _ => {}
            }
        }
        if sets.len() >= 5 {
            gpu_cb.lock().unwrap().push((sets[0], sets[1] + 24.0));
        }
    });

    // 1. PressDown on "Add" (hold without releasing yet) MUST immediately launch liquid pill flight
    app.drag_and_hold(
        "label:Add",
        point(px(0.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    app.run_for(Duration::from_millis(120)).unwrap();
    let press_down_frames = gpu_frames.lock().unwrap().clone();
    assert!(
        press_down_frames.len() >= 3,
        "PressDown on an unselected tab must immediately launch liquid spring frames before release (got {})",
        press_down_frames.len()
    );
    let max_right_on_down = press_down_frames
        .iter()
        .map(|&(_, r)| r)
        .fold(0.0_f32, f32::max);
    let init_local_r = (ind_box0.origin.x.0 - cap_box0.origin.x.0) + ind_box0.size.width.0;
    assert!(
        max_right_on_down > init_local_r + 12.0,
        "PressDown on Add must immediately stretch pill rightward before release: init_r={init_local_r:.1}, max_r={max_right_on_down:.1}"
    );
    app.drop_held().unwrap();
    app.run_for(Duration::from_millis(450)).unwrap();

    // 2. Click "Settings" (hides trailing Search -> capsule widens smoothly frame-by-frame)
    //    and then click "Add" (shows trailing Search -> capsule shrinks smoothly frame-by-frame):
    //    bar_w changes MUST NOT snap/kill the active pill spring!
    gpu_frames.lock().unwrap().clear();
    *ind_relayouts.lock().unwrap() = 0;

    app.press("label:Settings").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    let widen_frames = gpu_frames.lock().unwrap().clone();
    assert!(
        widen_frames.len() >= 8,
        "Switching Add -> Settings while trailing Search collapses must animate smoothly (>=8 GPU frames, got {})",
        widen_frames.len()
    );

    gpu_frames.lock().unwrap().clear();
    *ind_relayouts.lock().unwrap() = 0;
    app.press("label:Add").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();

    let shrink_frames = gpu_frames.lock().unwrap().clone();
    let relayouts = *ind_relayouts.lock().unwrap();
    assert!(
        shrink_frames.len() >= 8,
        "Switching Settings -> Add while trailing Search expands must NOT snap/kill pill spring (>=8 GPU frames, got {})",
        shrink_frames.len()
    );
    assert!(
        relayouts <= 2,
        "Pill indicator must avoid mid-flight Taffy relayouts during search contraction (got {relayouts})"
    );
    let cap_box_shrunk = app
        .screen()
        .layout("id:glass-nav-bar-capsule")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        cap_box_shrunk.size.width.0 < cap_box0.size.width.0 - 40.0,
        "Trailing Search icon must visibly contract capsule width: before={:.1} after={:.1}",
        cap_box0.size.width.0,
        cap_box_shrunk.size.width.0
    );
    let ind_box_final = app
        .screen()
        .layout("id:glass-nav-bar-indicator")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        ind_box_final.origin.x.0 > cap_box_shrunk.origin.x.0 + 40.0
            && (ind_box_final.origin.x.0 + ind_box_final.size.width.0)
                < (cap_box_shrunk.origin.x.0 + cap_box_shrunk.size.width.0 - 40.0),
        "Settled indicator must align cleanly on the contracted Add slot: ind={:?} cap={:?}",
        ind_box_final,
        cap_box_shrunk
    );
}

// =========================================================================
// 6. Mobile 5-tab right-to-left NavigationBar drag + TabDeck HorizontalLockGuard
// =========================================================================

#[component]
fn MobileNavBarAndTabDeckHarness() -> impl IntoElement {
    let tab = signal(SharedString::from("settings"));

    theme_scope().child(
        scaffold()
            .floating_bottom_bar(true)
            .bottom_bar(
                navigation_bar()
                    .floating(true)
                    .glass(true)
                    .child(
                        navigation_bar_item()
                            .label("Home")
                            .icon(IconName::HomeScreen)
                            .selected(move || tab.get() == "home")
                            .on_press(move || tab.set("home".into())),
                    )
                    .child(
                        navigation_bar_item()
                            .label("Icon")
                            .icon(IconName::Photos)
                            .selected(move || tab.get() == "icon")
                            .on_press(move || tab.set("icon".into())),
                    )
                    .child(
                        navigation_bar_item()
                            .label("Color")
                            .icon(IconName::DecorationMaintenance)
                            .selected(move || tab.get() == "color")
                            .on_press(move || tab.set("color".into())),
                    )
                    .child(
                        navigation_bar_item()
                            .label("TextStyle")
                            .icon(IconName::Book)
                            .selected(move || tab.get() == "textstyle")
                            .on_press(move || tab.set("textstyle".into())),
                    )
                    .child(
                        navigation_bar_item()
                            .label("Settings")
                            .icon(IconName::AppSettings)
                            .selected(move || tab.get() == "settings")
                            .on_press(move || tab.set("settings".into())),
                    ),
            )
            .child(
                tab_deck()
                    .active(move || tab.get())
                    .opaque_surface(true)
                    .user_scroll(true)
                    .on_change(move |v: &SharedString| tab.set(v.clone()))
                    .child(tab_pane().value("home").child(text("Pane Home")))
                    .child(tab_pane().value("icon").child(text("Pane Icon")))
                    .child(tab_pane().value("color").child(text("Pane Color")))
                    .child(tab_pane().value("textstyle").child(text("Pane TextStyle")))
                    .child(tab_pane().value("settings").child(text("Pane Settings"))),
            ),
    )
}

#[test]
fn mobile_navigation_bar_right_to_left_drag_never_snaps_home_or_swipes_tab_deck() {
    let config = EngineConfig {
        viewport: Viewport::new(px(393.0), px(852.0)),
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        environment: Environment {
            os: Os::Web,
            color_scheme: ColorScheme::Light,
            reduce_motion: false,
            ..Environment::default()
        },
        ..EngineConfig::new(nsh_testing::windowed_root::<MobileNavBarAndTabDeckHarness>())
    };
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app.wait_for("id:glass-nav-bar-indicator").unwrap();
    app.run_for(Duration::from_millis(120)).unwrap();

    let cap_box = app
        .screen()
        .layout("id:glass-nav-bar-capsule")
        .unwrap()
        .unwrap()
        .bounds;
    let init_ind = app
        .screen()
        .layout("id:glass-nav-bar-indicator")
        .unwrap()
        .unwrap()
        .bounds;
    let init_local_x = init_ind.origin.x.0 - cap_box.origin.x.0;
    assert!(
        init_local_x > 220.0,
        "Initial settled indicator must be on rightmost Settings slot: init_local_x={init_local_x:.1}"
    );

    let left_samples: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));
    let left_cb = Arc::clone(&left_samples);
    app.observe(move |_step, batch| {
        let mut sets: Vec<f32> = Vec::new();
        for item in &batch.items {
            if let MountItem::Animation(AnimationOp::Set { value, .. }) = item {
                sets.push(*value);
            }
        }
        if sets.len() >= 5 {
            left_cb.lock().unwrap().push(sets[0]);
        }
    });

    // Drag left from Settings to Color (~ -140px): must NOT jump to Home (x ~ 3px) and must NOT swipe TabDeck!
    let settings_box = app
        .screen()
        .layout("label:Settings")
        .unwrap()
        .unwrap()
        .bounds;
    let color_box = app.screen().layout("label:Color").unwrap().unwrap().bounds;
    let dx = (color_box.origin.x.0 + color_box.size.width.0 * 0.5)
        - (settings_box.origin.x.0 + settings_box.size.width.0 * 0.5);
    assert!(
        dx < -100.0,
        "Settings -> Color dx must be leftward: {dx:.1}"
    );

    app.drag_and_hold(
        "label:Settings",
        point(px(dx), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    app.run_for(Duration::from_millis(160)).unwrap();

    // Background TabDeck must still show Settings while dragging (HorizontalLockGuard active)
    assert!(
        app.shows("Pane Settings"),
        "Dragging NavigationBar must lock out TabDeck background swiping"
    );
    let mid_lefts = left_samples.lock().unwrap().clone();
    assert!(
        !mid_lefts.is_empty(),
        "Dragging left must emit GPU pill motion frames"
    );
    let min_x_during_drag = mid_lefts.iter().copied().fold(f32::MAX, f32::min);
    assert!(
        min_x_during_drag > 60.0,
        "Right-to-left drag from Settings -> Color must NEVER snap down to Home (x ~ 3px): min_x={min_x_during_drag:.1}, samples={mid_lefts:?}"
    );

    // Release over Color -> commits Color (NOT Home!)
    app.drop_held().unwrap();
    app.run_for(Duration::from_millis(450)).unwrap();
    assert!(
        app.shows("Pane Color"),
        "Releasing over Color must switch TabDeck to Pane Color, texts={:?}",
        app.screen().texts()
    );
    let final_ind = app
        .screen()
        .layout("id:glass-nav-bar-indicator")
        .unwrap()
        .unwrap()
        .bounds;
    let final_local_x = final_ind.origin.x.0 - cap_box.origin.x.0;
    assert!(
        (final_local_x - 135.0).abs() < 35.0,
        "Settled indicator must rest in middle Color slot (~135px), got {final_local_x:.1}"
    );
}
