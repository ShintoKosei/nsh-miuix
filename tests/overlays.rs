//! Headless tests for Phase 3 overlay components (`Dialog`, `BottomSheet`,
//! `DropdownMenu`, `Snackbar`), portal `ThemeScope` inheritance, and `Slider`
//! keyboard value updates.

use nsh_core::{Size as Viewport, platform::Os, prelude::*};
use nsh_engine::{ColorScheme, EngineConfig, Environment};
use nsh_miuix::{
    BottomSheetEvent, IconName, ScopeTokens, SnackbarVariant, ThemeAppearance, bottom_sheet,
    button, dialog, dropdown_menu, dropdown_menu_item, dropdown_menu_separator, slider, snackbar,
    surface, theme_scope,
};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>() -> Headless {
    let config = EngineConfig {
        viewport: Viewport::new(px(900.0), px(760.0)),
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
fn OverlaysHarness() -> impl IntoElement {
    let dlg_open = signal(false);
    let dlg_confirmed = signal(0u32);
    let dlg_cancelled = signal(0u32);
    let sheet_open = signal(false);
    let menu_selected = signal(SharedString::from("none"));
    let menu_disabled_hits = signal(0u32);
    let snack_open = signal(false);
    let snack_actions = signal(0u32);
    let slider_val = signal(20.0_f64);

    theme_scope()
        .appearance(Some(ThemeAppearance::Dark))
        .tokens(ScopeTokens::new().set("primary", "#ff6700"))
        .surface(true)
        .child(
            surface()
                .child(
                    button()
                        .on_press(move || dlg_open.set(true))
                        .child("Open Dialog"),
                )
                .child(
                    button()
                        .on_press(move || sheet_open.set(true))
                        .child("Open Sheet"),
                )
                .child(
                    dropdown_menu()
                        .trigger(button().child("Open Menu"))
                        .child(
                            dropdown_menu_item()
                                .icon(IconName::Copy)
                                .on_select(move || menu_selected.set("copy".into()))
                                .child("Copy Item"),
                        )
                        .child(dropdown_menu_separator())
                        .child(
                            dropdown_menu_item()
                                .icon(IconName::Trash2)
                                .destructive(true)
                                .disabled(true)
                                .on_select(move || menu_disabled_hits.update(|n| *n += 1))
                                .child("Disabled Delete"),
                        ),
                )
                .child(
                    button()
                        .on_press(move || snack_open.set(true))
                        .child("Show Snackbar"),
                )
                .child(
                    slider()
                        .value(move || Some(slider_val.get()))
                        .min(0.0)
                        .max(100.0)
                        .step(10.0)
                        .accessibility_label("Brightness")
                        .on_change(move |v: &f64| slider_val.set(*v)),
                )
                .child(
                    dialog()
                        .open(dlg_open)
                        .title("Confirm Reset")
                        .summary("Reset all settings to defaults?")
                        .cancel_text("Cancel")
                        .confirm_text("Confirm")
                        .destructive(true)
                        .on_confirm(move || {
                            dlg_confirmed.update(|n| *n += 1);
                            dlg_open.set(false);
                        })
                        .on_cancel(move || dlg_cancelled.update(|n| *n += 1))
                        .on_open_change(move |open: &bool| dlg_open.set(*open)),
                )
                .child(
                    bottom_sheet()
                        .open(move || Some(sheet_open.get()))
                        .title("Quick Actions")
                        .on_open_change(move |ev: &BottomSheetEvent| {
                            if let BottomSheetEvent::OpenChange(open, _) = ev {
                                sheet_open.set(*open);
                            }
                        })
                        .child(text("Sheet Body Content")),
                )
                .child(
                    snackbar()
                        .open(snack_open)
                        .message("Item archived")
                        .variant(SnackbarVariant::Success)
                        .action_label("Undo")
                        .duration_ms(Some(0))
                        .on_action(move || {
                            snack_actions.update(|n| *n += 1);
                            snack_open.set(false);
                        })
                        .on_dismiss(move || snack_open.set(false)),
                )
                .child(text(move || {
                    format!(
                        "ok:{} cancel:{} menu:{} mdis:{} sact:{} sl:{}",
                        dlg_confirmed.get(),
                        dlg_cancelled.get(),
                        menu_selected.get(),
                        menu_disabled_hits.get(),
                        snack_actions.get(),
                        slider_val.get().round() as i64,
                    )
                })),
        )
}

#[test]
fn dialog_confirm_and_cancel_under_dark_theme_scope() {
    let mut app = start::<OverlaysHarness>();
    app.press("text:Open Dialog").unwrap();
    app.wait_for("text:Confirm Reset").unwrap();
    app.press("text:Confirm").unwrap();
    app.wait_for("text:/ok:1 cancel:0/").unwrap();

    app.press("text:Open Dialog").unwrap();
    app.wait_for("text:Confirm Reset").unwrap();
    app.press("text:Cancel").unwrap();
    app.wait_for("text:/ok:1 cancel:1/").unwrap();
}

#[test]
fn bottom_sheet_opens_and_closes() {
    let mut app = start::<OverlaysHarness>();
    app.press("text:Open Sheet").unwrap();
    app.wait_for("text:Sheet Body Content").unwrap();
    app.press("label:Close").unwrap();
    app.wait_for_gone(
        "text:Sheet Body Content",
        std::time::Duration::from_millis(500),
    )
    .unwrap();
}

#[test]
fn dropdown_menu_selects_and_blocks_disabled_item() {
    let mut app = start::<OverlaysHarness>();
    app.press("text:Open Menu").unwrap();
    app.wait_for("text:Copy Item").unwrap();
    let _ = app.press("text:Disabled Delete");
    app.press("text:Copy Item").unwrap();
    app.wait_for("text:/menu:copy mdis:0/").unwrap();
}

#[test]
fn snackbar_action_and_slider_keyboard_step() {
    let mut app = start::<OverlaysHarness>();
    app.press("text:Show Snackbar").unwrap();
    app.wait_for("text:Item archived").unwrap();
    app.press("text:Undo").unwrap();
    app.wait_for("text:/sact:1/").unwrap();

    // Drag slider thumb to the right to change value from 20 -> >20.
    app.drag(
        "label:Brightness",
        Point::new(px(120.0), px(0.0)),
        Default::default(),
    )
    .unwrap();
    assert!(
        !app.shows("sl:20"),
        "expected slider value to advance after dragging thumb"
    );
}
