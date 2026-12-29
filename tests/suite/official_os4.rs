//! Headless integration tests for OS4 official additions (`BreadcrumbBar`,
//! `ColorPalette`, floating-label + `maxLength` `TextField`, `RichTooltip`,
//! `BlurSurface`) and live responsive viewport switching (`1280×800` wide
//! `NavigationRail` <-> `393×852` narrow floating `GlassNavigationBar`).

use nsh_core::{Size as Viewport, platform::Os, prelude::*};
use nsh_engine::{ColorScheme, EngineConfig, Environment};
use nsh_miuix::{
    BlurDirection, BlurMode, BottomSheetEvent, BreadcrumbItem, BreadcrumbVariant,
    GlassActionBarItem, IconName, blur_surface, bottom_sheet, breadcrumb_bar, color_palette,
    color_picker,
    components::{
        color_palette::{palette_grid_height, palette_indicator_metrics},
        number_picker::NUMBER_PICKER_ROW_HEIGHT,
    },
    glass_action_bar, icon_button, is_wide_screen, navigation_bar, navigation_bar_item,
    navigation_rail, navigation_rail_item, number_picker, rich_tooltip, scaffold, scroll_area,
    text_field, theme, top_app_bar,
};

fn start_with_size<C: Component<Props = ()>>(w: f32, h: f32) -> crate::TestApp {
    let config = EngineConfig {
        viewport: Viewport::new(px(w), px(h)),
        environment: Environment {
            os: Os::Windows,
            color_scheme: ColorScheme::Light,
            ..Environment::default()
        },
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    let mut app = crate::start_headless(config);
    app.first_render().unwrap();
    app
}

#[component]
fn OfficialComponentsHarness() -> impl IntoElement {
    let crumb_idx = signal(2_i32);
    let crumb_path = signal(SharedString::from("apps"));
    let palette_hex = signal(SharedString::from("#3482ff"));
    let limited = signal(SharedString::default());
    let rich_actions = signal(0_u32);

    let items = vec![
        BreadcrumbItem {
            label: "Internal storage".into(),
            path: Some("/storage".into()),
        },
        BreadcrumbItem {
            label: "DataBackup".into(),
            path: Some("/storage/DataBackup".into()),
        },
        BreadcrumbItem {
            label: "apps".into(),
            path: Some("/storage/DataBackup/apps".into()),
        },
    ];

    scroll_area().child(
        view()
            .p(px(16.0))
            .gap(px(12.0))
            .child(
                breadcrumb_bar()
                    .test_id("capsule-crumbs")
                    .variant(BreadcrumbVariant::Capsule)
                    .items(items.clone())
                    .highlight_index(move || Some(crumb_idx.get()))
                    .on_select(move |ev: &nsh_miuix::BreadcrumbBarEvent| {
                        let nsh_miuix::BreadcrumbBarEvent::Select(idx, path) = ev;
                        crumb_idx.set(*idx);
                        crumb_path.set(path.clone());
                    }),
            )
            .child(
                breadcrumb_bar()
                    .variant(BreadcrumbVariant::Plain)
                    .items(items)
                    .highlight_index(Some(1)),
            )
            .child(
                text_field()
                    .label(Some(SharedString::from("State-based (max 20)")))
                    .max_length(Some(20))
                    .value(move || Some(limited.get()))
                    .on_change(move |v: &SharedString| limited.set(v.clone())),
            )
            .child(
                rich_tooltip()
                    .title(Some(SharedString::from("Rich tooltip")))
                    .text("Supporting details inside rich tooltip.")
                    .action_label(Some(SharedString::from("Got it")))
                    .on_action(move || rich_actions.update(|n| *n += 1))
                    .trigger(
                        icon_button()
                            .icon(IconName::Info)
                            .accessibility_label("Open Rich Tooltip"),
                    ),
            )
            .child(
                color_palette()
                    .value(move || Some(palette_hex.get()))
                    .show_rgba(true)
                    .show_alpha(true)
                    .show_hex(true)
                    .on_change(move |v: &SharedString| palette_hex.set(v.clone())),
            )
            .child(
                blur_surface()
                    .mode(BlurMode::Progressive)
                    .direction(BlurDirection::Top)
                    .blur_radius(24.0)
                    .child(text("Progressive Blur Preview")),
            )
            .child(text(move || {
                format!(
                    "crumb={}:{} len={} rich={} color={}",
                    crumb_idx.get(),
                    crumb_path.get(),
                    limited.get().chars().count(),
                    rich_actions.get(),
                    palette_hex.get()
                )
            })),
    )
}

#[test]
fn breadcrumb_bar_color_palette_textfield_and_rich_tooltip() {
    let mut app = start_with_size::<OfficialComponentsHarness>(960.0, 900.0);
    assert!(app.shows("Progressive Blur Preview"));

    // Select earlier breadcrumb level inside the Capsule BreadcrumbBar
    app.press("id:capsule-crumbs >> text:DataBackup").unwrap();
    app.wait_for("text:/crumb=1:/storage/DataBackup/").unwrap();

    // Verify TextField maxLength=20 rejects overflow past 20 characters
    app.type_text(
        "label:State-based (max 20)",
        "12345678901234567890EXTRA_OVERFLOW",
    )
    .unwrap();
    app.wait_for("text:/len=20/").unwrap();

    // Verify circular Clear button empties the TextField
    app.press("label:Clear").unwrap();
    app.wait_for("text:/len=0/").unwrap();

    // Open RichTooltip and press "Got it"
    app.press("label:Open Rich Tooltip").unwrap();
    app.wait_for("text:Rich tooltip").unwrap();
    app.press("text:Got it").unwrap();
    app.wait_for("text:/rich=1/").unwrap();
}

#[component]
fn ResponsiveShellHarness() -> impl IntoElement {
    let tab = signal(SharedString::from("Home"));

    scaffold()
        .floating_bottom_bar(move || !is_wide_screen())
        .navigation_rail(when(is_wide_screen, move || {
            navigation_rail()
                .test_id("desktop-rail")
                .glass(true)
                .child(
                    navigation_rail_item()
                        .label("Home")
                        .icon(Some(IconName::HomeScreen))
                        .selected(move || tab.get().as_ref() == "Home")
                        .on_press(move || tab.set("Home".into())),
                )
                .child(
                    navigation_rail_item()
                        .label("Settings")
                        .icon(Some(IconName::AppSettings))
                        .selected(move || tab.get().as_ref() == "Settings")
                        .on_press(move || tab.set("Settings".into())),
                )
        }))
        .bottom_bar(when(
            move || !is_wide_screen(),
            move || {
                navigation_bar()
                    .test_id("mobile-glass-bar")
                    .floating(true)
                    .glass(true)
                    .child(
                        navigation_bar_item()
                            .label("Home")
                            .icon(Some(IconName::HomeScreen))
                            .selected(move || tab.get().as_ref() == "Home")
                            .on_press(move || tab.set("Home".into())),
                    )
                    .child(
                        navigation_bar_item()
                            .label("Settings")
                            .icon(Some(IconName::AppSettings))
                            .selected(move || tab.get().as_ref() == "Settings")
                            .on_press(move || tab.set("Settings".into())),
                    )
            },
        ))
        .top_bar(
            top_app_bar()
                .title(move || tab.get())
                .large(move || !is_wide_screen()),
        )
        .child(view().p(px(16.0)).child(text(move || {
            format!(
                "mode={} tab={}",
                if is_wide_screen() { "wide" } else { "compact" },
                tab.get()
            )
        })))
}

#[test]
fn responsive_viewport_switches_navigation_rail_and_glass_navigation_bar() {
    // 1. Desktop wide viewport (1280x800): NavigationRail shown, floating GlassNavigationBar hidden.
    let mut app = start_with_size::<ResponsiveShellHarness>(1280.0, 800.0);
    assert!(app.shows("mode=wide tab=Home"), "expected wide mode");
    assert_eq!(app.screen().count("id:desktop-rail").unwrap(), 1);
    assert_eq!(app.screen().count("id:mobile-glass-bar").unwrap(), 0);

    // 2. Resize live to narrow phone viewport (393x852): switches automatically to GlassNavigationBar.
    app.set_viewport(Viewport::new(px(393.0), px(852.0)))
        .unwrap();
    app.wait_for("text:mode=compact tab=Home").unwrap();
    assert_eq!(app.screen().count("id:desktop-rail").unwrap(), 0);
    assert_eq!(app.screen().count("id:mobile-glass-bar").unwrap(), 1);

    // 3. Switch destination on mobile bar and resize back to desktop (1280x800): preserves tab state.
    app.press("label:Settings").unwrap();
    app.wait_for("text:mode=compact tab=Settings").unwrap();

    app.set_viewport(Viewport::new(px(1280.0), px(800.0)))
        .unwrap();
    app.wait_for("text:mode=wide tab=Settings").unwrap();
    assert_eq!(app.screen().count("id:desktop-rail").unwrap(), 1);
    assert_eq!(app.screen().count("id:mobile-glass-bar").unwrap(), 0);
}

#[component]
fn Rc07AlignmentHarness() -> impl IntoElement {
    let last_action = signal(-1_i32);
    let action_visible = signal(true);
    let show_alt = signal(None::<bool>);
    let sheet_open = signal(false);
    let picked_color = signal(SharedString::from("#3482ff"));

    let actions = vec![
        GlassActionBarItem {
            label: Some("Edit".into()),
            icon: Some(IconName::Edit),
            content_description: Some("Edit item".into()),
            disabled: false,
        },
        GlassActionBarItem {
            label: Some("Delete".into()),
            icon: Some(IconName::Delete),
            content_description: Some("Delete item".into()),
            disabled: false,
        },
    ];

    scaffold()
        .top_bar(
            top_app_bar()
                .title("RC07")
                .show_alternate_buttons(move || show_alt.get())
                .navigation(view().child(text("RegNav")))
                .actions(view().child(text("RegAct")))
                .alternate_actions(view().child(text("AltAct"))),
        )
        .bottom_bar(
            glass_action_bar()
                .items(actions)
                .visible(move || action_visible.get())
                .on_action(move |idx: &usize| last_action.set(*idx as i32)),
        )
        .child(
            view()
                .p(px(16.0))
                .gap(px(8.0))
                .child(text(move || {
                    format!(
                        "action={} np_h={}",
                        last_action.get(),
                        f32::from(theme().length(NUMBER_PICKER_ROW_HEIGHT))
                    )
                }))
                .child(
                    view()
                        .flex_row()
                        .gap(px(8.0))
                        .child(
                            view()
                                .test_id("toggle-alt-off")
                                .on_press(move || show_alt.set(Some(false)))
                                .child(text("AltOff")),
                        )
                        .child(
                            view()
                                .test_id("toggle-alt-auto")
                                .on_press(move || show_alt.set(None))
                                .child(text("AltAuto")),
                        )
                        .child(
                            view()
                                .test_id("toggle-bar-hide")
                                .on_press(move || action_visible.set(false))
                                .child(text("HideBar")),
                        )
                        .child(
                            view()
                                .test_id("toggle-sheet-open")
                                .on_press(move || sheet_open.set(true))
                                .child(text("OpenSheet")),
                        ),
                )
                .child(
                    number_picker()
                        .test_id("np-default")
                        .default_value(5)
                        .min(0)
                        .max(10),
                )
                .child(
                    number_picker()
                        .test_id("np-custom")
                        .default_value(2)
                        .min(0)
                        .max(5)
                        .item_height(Some(50.0)),
                )
                .child(
                    color_picker()
                        .test_id("cp-tap")
                        .value(move || Some(picked_color.get()))
                        .on_change(move |hex: &SharedString| picked_color.set(hex.clone())),
                )
                .child(
                    bottom_sheet()
                        .open(move || Some(sheet_open.get()))
                        .title(Some("Sheet".into()))
                        .on_open_change(move |ev: &BottomSheetEvent| {
                            if let BottomSheetEvent::OpenChange(open, _) = ev {
                                sheet_open.set(*open);
                            }
                        })
                        .child(text("SheetBody")),
                ),
        )
}

#[test]
fn rc07_alignment_glass_action_bar_top_bar_alt_picker_palette_sheet() {
    // 1. Pure geometry checks aligned with v0.9.5-rc07.
    assert_eq!(palette_indicator_metrics(40.0, 40.0), (20.0, 6.0, 2.0));
    let (d_small, s_small, g_small) = palette_indicator_metrics(15.0, 20.0);
    assert!((d_small - 12.0).abs() < 1e-4);
    assert!((s_small - 3.6).abs() < 1e-4);
    assert!((g_small - 1.2).abs() < 1e-4);
    assert_eq!(palette_grid_height(700.0, 13, 7, 180.0), 180.0);
    assert!(palette_grid_height(260.0, 13, 7, 180.0) < 180.0);

    // 2. Headless UI harness for GlassActionBar, TopAppBar alternate slots, NumberPicker, ColorPicker, BottomSheet.
    let mut app = start_with_size::<Rc07AlignmentHarness>(393.0, 852.0);
    assert!(app.shows("action=-1 np_h=42"));
    assert_eq!(app.screen().count("id:glass-action-bar").unwrap(), 1);
    assert_eq!(
        app.screen()
            .count("id:top-app-bar-actions-alternate")
            .unwrap(),
        1
    );

    app.press("label:Edit item").unwrap();
    app.wait_for("text:action=0 np_h=42").unwrap();
    app.press("label:Delete item").unwrap();
    app.wait_for("text:action=1 np_h=42").unwrap();

    // showAlternateButtons=false restores regular actions and hides alternate actions slot.
    app.press("id:toggle-alt-off").unwrap();
    app.wait_for("text:RegAct").unwrap();
    assert_eq!(
        app.screen()
            .count("id:top-app-bar-actions-alternate")
            .unwrap(),
        0
    );

    app.press("id:toggle-alt-auto").unwrap();
    app.wait_for("text:AltAct").unwrap();
    assert_eq!(
        app.screen()
            .count("id:top-app-bar-actions-alternate")
            .unwrap(),
        1
    );

    // Both NumberPicker instances (default 42px and custom 50px) and ColorPicker mount cleanly.
    assert_eq!(app.screen().count("id:np-default").unwrap(), 1);
    assert_eq!(app.screen().count("id:np-custom").unwrap(), 1);
    assert_eq!(app.screen().count("id:cp-tap").unwrap(), 1);

    // BottomSheet opens cleanly when requested.
    app.press("id:toggle-sheet-open").unwrap();
    app.wait_for("text:SheetBody").unwrap();
}
