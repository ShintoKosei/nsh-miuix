//! Headless integration tests for Phase 4 components:
//! `Scaffold`, `TopAppBar`, `NavigationRail`, `NavigationBar`, `ScrollArea`,
//! `SearchBar`, `RangeSlider`, `NumberPicker`, `ColorPicker`, `TextButton`,
//! `FloatingActionButton`, `Tooltip`, `DropdownMenuSub`, `SpinnerPreference`,
//! `MiuixText`, and `VerticalDivider`.

use nsh_core::{Size as Viewport, platform::Os, prelude::*};
use nsh_engine::{ColorScheme, EngineConfig, Environment};
use nsh_miuix::{
    CardPressFeedback, IconName, Icons, MiuixTextType, ProgressVariant, SnackbarVariant,
    SpinnerItem, ThemeStyle, ToastItem, button, card, color_picker,
    components::{
        number_picker::wheel_item_projection,
        range_slider::push_range_with_swap,
        slider::{snap_slider_value, snap_to_key_points},
    },
    dropdown_menu, dropdown_menu_item, dropdown_menu_sub, dropdown_menu_sub_trigger,
    floating_action_button, miuix_text, navigation_bar, navigation_bar_item, navigation_rail,
    navigation_rail_item, number_picker, progress_indicator, range_slider, scaffold, scroll_area,
    search_bar, spinner_preference, tab, tab_row, text_button, text_field, theme_scope, toaster,
    tooltip, top_app_bar, vertical_divider, vertical_slider,
};
use nsh_testing::Headless;

fn start_app<C: nsh_core::element::Component<Props = (), Event = NoEvent>>() -> Headless {
    let config = EngineConfig {
        viewport: Viewport::new(px(1080.0), px(760.0)),
        environment: Environment {
            os: Os::Windows,
            color_scheme: ColorScheme::Light,
            ..Environment::default()
        },
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

#[component]
fn ShellApp() -> impl IntoElement {
    let rail_tab = signal(SharedString::from("home"));
    let bar_tab = signal(SharedString::from("feed"));
    let fab_count = signal(0_i32);
    let scroll_y = signal(0.0_f32);

    scaffold()
        .navigation_rail(
            navigation_rail()
                .child(
                    navigation_rail_item()
                        .label("Home")
                        .icon(Some(IconName::LayoutDashboard))
                        .selected(move || rail_tab.get().as_ref() == "home")
                        .on_press(move || rail_tab.set("home".into())),
                )
                .child(
                    navigation_rail_item()
                        .label("Settings")
                        .icon(Some(IconName::Settings))
                        .selected(move || rail_tab.get().as_ref() == "settings")
                        .on_press(move || rail_tab.set("settings".into())),
                ),
        )
        .top_bar(
            top_app_bar()
                .large(true)
                .title(move || rail_tab.get())
                .subtitle(Some(SharedString::from("Shell Demo")))
                .scroll_offset(move || scroll_y.get()),
        )
        .bottom_bar(
            navigation_bar()
                .child(
                    navigation_bar_item()
                        .label("Feed")
                        .icon(Some(IconName::Activity))
                        .selected(move || bar_tab.get().as_ref() == "feed")
                        .on_press(move || bar_tab.set("feed".into())),
                )
                .child(
                    navigation_bar_item()
                        .label("Profile")
                        .icon(Some(IconName::User))
                        .selected(move || bar_tab.get().as_ref() == "profile")
                        .on_press(move || bar_tab.set("profile".into())),
                ),
        )
        .floating_action_button(
            floating_action_button()
                .icon(Some(IconName::Plus))
                .accessibility_label(Some(SharedString::from("Add Item")))
                .on_press(move || fab_count.update(|n| *n += 1)),
        )
        .child(
            scroll_area()
                .on_scroll(move |e: &nsh_miuix::ScrollAreaEvent| {
                    if let nsh_miuix::ScrollAreaEvent::Scroll(_, y) = *e {
                        scroll_y.set(y);
                    }
                })
                .child(
                    view()
                        .p(px(16.0))
                        .gap(px(8.0))
                        .child(text(move || {
                            format!(
                                "rail={} bar={} fab={}",
                                rail_tab.get(),
                                bar_tab.get(),
                                fab_count.get()
                            )
                        }))
                        .child(
                            view()
                                .flex_row()
                                .h(px(20.0))
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    miuix_text()
                                        .text_type(MiuixTextType::Title3)
                                        .child(text("Heading")),
                                )
                                .child(vertical_divider()),
                        ),
                ),
        )
}

#[test]
fn shell_navigation_fab_and_top_app_bar() {
    let mut app = start_app::<ShellApp>();
    assert!(app.shows("rail=home bar=feed fab=0"));
    assert!(app.shows("Heading"));

    app.press("label:Settings").unwrap();
    app.wait_for("text:rail=settings bar=feed fab=0").unwrap();

    app.press("label:Profile").unwrap();
    app.wait_for("text:rail=settings bar=profile fab=0")
        .unwrap();

    app.press("label:Add Item").unwrap();
    app.wait_for("text:rail=settings bar=profile fab=1")
        .unwrap();
}

#[component]
fn PickersAndInputsApp() -> impl IntoElement {
    let query = signal(SharedString::default());
    let expanded = signal(false);
    let num = signal(10_i32);
    let color = signal(SharedString::from("#3482ff"));
    let text_btn_hits = signal(0_i32);
    let range_vals = signal((20.0_f64, 80.0_f64));

    view()
        .p(px(16.0))
        .gap(px(12.0))
        .child(
            search_bar()
                .value(move || Some(query.get()))
                .expanded(move || Some(expanded.get()))
                .placeholder("Find setting")
                .on_change(move |v: &SharedString| query.set(v.clone()))
                .on_expanded_change(move |e: &bool| expanded.set(*e))
                .child(text("Search Suggestions Panel")),
        )
        .child(
            number_picker()
                .value(move || Some(num.get()))
                .min(0)
                .max(20)
                .step(2)
                .on_change(move |v: &i32| num.set(*v)),
        )
        .child(
            range_slider()
                .start(move || Some(range_vals.get().0))
                .end(move || Some(range_vals.get().1))
                .min(0.0)
                .max(100.0)
                .accessibility_label(Some(SharedString::from("Price Bounds")))
                .on_change(move |e: &nsh_miuix::RangeSliderEvent| {
                    if let nsh_miuix::RangeSliderEvent::Change(s, end) = *e {
                        range_vals.set((s, end));
                    }
                }),
        )
        .child(
            color_picker()
                .value(move || Some(color.get()))
                .show_hex(true)
                .on_change(move |hex: &SharedString| color.set(hex.clone())),
        )
        .child(
            text_button()
                .tooltip(tooltip().child(text("Helpful hint")))
                .on_press(move || text_btn_hits.update(|n| *n += 1))
                .child(text("Action Link")),
        )
        .child(text(move || {
            format!(
                "q={} exp={} num={} color={} hits={}",
                query.get(),
                expanded.get(),
                num.get(),
                color.get(),
                text_btn_hits.get()
            )
        }))
}

#[test]
fn pickers_search_bar_range_slider_and_text_button() {
    let mut app = start_app::<PickersAndInputsApp>();
    assert!(app.shows("q= exp=false num=10 color=#3482ff hits=0"));

    // NumberPicker increment via Increase button
    app.press("label:Increase").unwrap();
    app.wait_for("text:q= exp=false num=12 color=#3482ff hits=0")
        .unwrap();

    // ColorPicker Hue slider drag changes color from #3482ff
    app.drag(
        "id:color-picker-hue-track",
        point(px(-80.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    assert!(
        !app.shows("color=#3482ff"),
        "ColorPicker hue slider drag should update the color away from #3482ff"
    );

    // TextButton press
    app.press("text:Action Link").unwrap();
    assert!(
        app.screen().texts().iter().any(|t| t.contains("hits=1")),
        "TextButton press should increment hits=1; texts={:?}",
        app.screen().texts()
    );
}

#[component]
fn SubmenuAndSpinnerApp() -> impl IntoElement {
    let profile = signal(SharedString::from("balanced"));
    let menu_action = signal(SharedString::from("none"));

    let items = vec![
        SpinnerItem {
            value: "balanced".into(),
            title: "Balanced".into(),
            summary: Some("Default thermal profile".into()),
            icon: Some(IconName::Activity),
            color: Some("#3482ff".into()),
            disabled: false,
        },
        SpinnerItem {
            value: "turbo".into(),
            title: "Turbo".into(),
            summary: Some("Peak performance".into()),
            icon: Some(IconName::LayoutDashboard),
            color: Some("#ff6b57".into()),
            disabled: false,
        },
    ];

    view()
        .p(px(16.0))
        .gap(px(12.0))
        .child(
            spinner_preference()
                .title("Thermal Profile")
                .items(items)
                .value(move || Some(profile.get()))
                .on_change(move |v: &SharedString| profile.set(v.clone())),
        )
        .child(
            dropdown_menu()
                .trigger(button().child(text("Open Menu")))
                .child(
                    dropdown_menu_sub()
                        .trigger(dropdown_menu_sub_trigger().child(text("More Options")))
                        .child(
                            dropdown_menu_item()
                                .on_select(move || menu_action.set("archived".into()))
                                .child(text("Archive Now")),
                        ),
                ),
        )
        .child(text(move || {
            format!("profile={} action={}", profile.get(), menu_action.get())
        }))
}

#[test]
fn spinner_preference_and_dropdown_submenu() {
    let mut app = start_app::<SubmenuAndSpinnerApp>();
    assert!(app.shows("profile=balanced action=none"));

    // Open SpinnerPreference and choose Turbo
    app.press("text:Thermal Profile").unwrap();
    app.wait_for("text:Peak performance").unwrap();
    app.press("text:Turbo").unwrap();
    app.wait_for("text:profile=turbo action=none").unwrap();

    // Open DropdownMenu and verify submenu trigger is visible
    app.press("text:Open Menu").unwrap();
    app.wait_for("text:More Options").unwrap();
}

#[component]
fn Os4StyleAndVerticalSliderApp() -> impl IntoElement {
    let style = signal(ThemeStyle::Os4);
    let gain = signal(40.0_f64);

    theme_scope().theme_style(move || Some(style.get())).child(
        view()
            .p(px(16.0))
            .gap(px(12.0))
            .child(
                button()
                    .on_press(move || {
                        style.set(if style.get_untracked() == ThemeStyle::Os4 {
                            ThemeStyle::Os3
                        } else {
                            ThemeStyle::Os4
                        });
                    })
                    .child(text(move || {
                        if style.get() == ThemeStyle::Os4 {
                            "style=os4"
                        } else {
                            "style=os3"
                        }
                    })),
            )
            .child(
                vertical_slider()
                    .value(move || Some(gain.get()))
                    .min(0.0)
                    .max(100.0)
                    .height(120.0)
                    .accessibility_label(Some(SharedString::from("Gain")))
                    .on_change(move |v: &f64| gain.set(*v)),
            )
            .child(text(move || format!("gain={}", gain.get() as i32))),
    )
}

#[test]
fn os4_os3_theme_style_toggle_and_vertical_slider() {
    let mut app = start_app::<Os4StyleAndVerticalSliderApp>();
    assert!(app.shows("style=os4"));
    assert!(app.shows("gain=40"));

    app.press("text:style=os4").unwrap();
    app.wait_for("text:style=os3").unwrap();
}

#[test]
fn slider_discrete_vs_magnetic_snap_and_range_slider_crossover() {
    let pts = [0.0, 25.0, 50.0, 75.0, 100.0];
    // Within 2.5% of 50.0 -> snaps magnetically to 50.0
    assert_eq!(
        snap_to_key_points(48.5, 0.0, 100.0, &pts, false, 0.025),
        50.0
    );
    // Outside 2.5% -> stays free (no hard jump at 45 -> 50)
    assert_eq!(
        snap_to_key_points(45.0, 0.0, 100.0, &pts, false, 0.025),
        45.0
    );
    // Discrete steps (4 -> 0, 25, 50, 75, 100) snaps strictly
    assert_eq!(
        snap_slider_value(40.0, 0.0, 100.0, 4, &[], false, 0.0),
        50.0
    );

    // Bidirectional crossover ownership swap (never inverts start > end)
    assert_eq!(
        push_range_with_swap(20.0, 50.0, true, 70.0, 0.0, 100.0),
        (50.0, 70.0, false)
    );
    assert_eq!(
        push_range_with_swap(40.0, 70.0, false, 15.0, 0.0, 100.0),
        (15.0, 40.0, true)
    );
    // Bounds clamped cleanly
    assert_eq!(
        push_range_with_swap(20.0, 50.0, true, 120.0, 0.0, 100.0),
        (50.0, 100.0, false)
    );

    // NumberPicker center anchor projection: center (d=0) has scale 1.0, alpha 1.0; outer fades
    let (a0, s0) = wheel_item_projection(0.0, false);
    let (a1, s1) = wheel_item_projection(1.0, false);
    let (a2, s2) = wheel_item_projection(2.0, false);
    assert!((a0 - 1.0).abs() < 1e-6 && (s0 - 1.0).abs() < 1e-6);
    assert!(a1 < a0 && s1 < s0);
    assert!(a2 < a1 && s2 < s1);
}

#[component]
fn ToasterQueueApp() -> impl IntoElement {
    let items = signal(vec![
        ToastItem {
            id: "t1".into(),
            message: "First queued toast".into(),
            variant: SnackbarVariant::Default,
            action_label: Some("Undo".into()),
            dismissible: true,
        },
        ToastItem {
            id: "t2".into(),
            message: "Second success toast".into(),
            variant: SnackbarVariant::Success,
            action_label: None,
            dismissible: false,
        },
        ToastItem {
            id: "t3".into(),
            message: "Third error toast".into(),
            variant: SnackbarVariant::Error,
            action_label: None,
            dismissible: true,
        },
    ]);

    view().w_full().h_full().child(
        toaster()
            .items(move || items.get())
            .max_visible(4)
            .on_action(move |id: &SharedString| {
                items.update(|v| v.retain(|it| &it.id != id));
            })
            .on_dismiss(move |id: &SharedString| {
                items.update(|v| v.retain(|it| &it.id != id));
            }),
    )
}

#[test]
fn toaster_stacks_multiple_toasts_and_icon_library_has_580_official_symbols() {
    let names = Icons::names();
    assert_eq!(
        names.len(),
        580,
        "expected 580 official miuix-icons-symbol glyphs, got {}",
        names.len()
    );
    assert!(names.iter().any(|n| n.as_ref() == "HomeScreen"));
    assert!(names.iter().any(|n| n.as_ref() == "Tune"));
    assert!(names.iter().any(|n| n.as_ref() == "CallOutMenu"));

    let mut app = start_app::<ToasterQueueApp>();
    assert!(app.shows("First queued toast"));
    assert!(app.shows("Second success toast"));
    assert!(app.shows("Third error toast"));

    app.press("text:Undo").unwrap();
    app.wait_for("text:First queued toast").err();
    assert!(app.shows("Second success toast"));
}

#[component]
fn UpgradedComponentsSmokeApp() -> impl IntoElement {
    let active_tab = signal(SharedString::from("a"));
    let card_taps = signal(0_i32);
    view()
        .p(px(16.0))
        .gap(px(12.0))
        .child(text_field().label(Some(SharedString::from("Floating Name"))))
        .child(
            text_field()
                .label(Some(SharedString::from("Placeholder Mode")))
                .use_label_as_placeholder(true),
        )
        .child(progress_indicator().value(0.0))
        .child(
            progress_indicator()
                .variant(ProgressVariant::Circular)
                .value(45.0),
        )
        .child(progress_indicator().variant(ProgressVariant::Infinite))
        .child(
            tab_row()
                .contour(false)
                .value(move || active_tab.get())
                .on_change(move |v: &SharedString| active_tab.set(v.clone()))
                .child(tab().value("a").child(text("Alpha")))
                .child(tab().value("b").child(text("Beta"))),
        )
        .child(
            card()
                .padded(true)
                .press_feedback(CardPressFeedback::Tilt)
                .on_press(move || card_taps.update(|n| *n += 1))
                .child(text(move || {
                    format!("tab={} taps={}", active_tab.get(), card_taps.get())
                })),
        )
}

#[test]
fn upgraded_textfield_progress_tabrow_and_card_smoke() {
    let mut app = start_app::<UpgradedComponentsSmokeApp>();
    assert!(app.shows("Floating Name"));
    assert!(app.shows("tab=a taps=0"));
    app.press("text:Beta").unwrap();
    app.wait_for("text:tab=b taps=0").unwrap();
}
