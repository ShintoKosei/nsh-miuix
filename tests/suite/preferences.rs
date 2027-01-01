//! Headless interaction tests for the Miuix Preferences family:
//! `BasicComponent`, `ArrowPreference`, `SwitchPreference`,
//! `CheckboxPreference`, `RadioButtonPreference`, `DropdownPreference`, and
//! `SliderPreference`.

use nsh_core::{Size as Viewport, platform::Os, prelude::*};
use nsh_engine::{ColorScheme, EngineConfig, Environment};
use nsh_miuix::{
    SelectItem, SelectValue, arrow_preference, basic_component, card, checkbox_preference,
    dropdown_preference, horizontal_divider, radio_button_preference, slider_preference,
    small_title, surface, switch_preference, text_field_preference,
};

fn start<C: Component<Props = ()>>() -> crate::TestApp {
    let config = EngineConfig {
        viewport: Viewport::new(px(900.0), px(760.0)),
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
fn PreferencesHarness() -> impl IntoElement {
    let basic_hits = signal(0u32);
    let arrow_hits = signal(0u32);
    let wifi = signal(false);
    let locked_sw = signal(false);
    let sync = signal(false);
    let locked_cb = signal(false);
    let radio_choice = signal(SharedString::from("light"));
    let theme_preset = signal(Some(SharedString::from("blue")));
    let radius_val = signal(16.0_f64);
    let device_name = signal(SharedString::from("Xiaomi 15"));
    let submitted_name = signal(SharedString::default());

    let items = vec![
        SelectItem::new("blue", "HyperOS Blue"),
        SelectItem::new("orange", "Mi Orange"),
        SelectItem::new("green", "Emerald"),
    ];

    surface()
        .child(small_title().text("Preferences"))
        .child(
            card()
                .child(
                    basic_component()
                        .title("Account")
                        .summary("Manage profile")
                        .on_press(move || basic_hits.update(|n| *n += 1)),
                )
                .child(horizontal_divider().inset(16.0))
                .child(
                    arrow_preference()
                        .title("About")
                        .end_text("v0.1.0")
                        .on_press(move || arrow_hits.update(|n| *n += 1)),
                )
                .child(horizontal_divider().inset(16.0))
                .child(
                    switch_preference()
                        .title("Wi-Fi")
                        .summary("Connect automatically")
                        .checked(wifi)
                        .on_change(move |v: &bool| wifi.set(*v)),
                )
                .child(
                    switch_preference()
                        .title("Locked Switch Row")
                        .checked(locked_sw)
                        .disabled(true)
                        .on_change(move |v: &bool| locked_sw.set(*v)),
                )
                .child(horizontal_divider().inset(16.0))
                .child(
                    checkbox_preference()
                        .title("Auto Sync")
                        .summary("Sync settings in background")
                        .checked(sync)
                        .on_change(move |v: &bool| sync.set(*v)),
                )
                .child(
                    checkbox_preference()
                        .title("Locked Checkbox Row")
                        .checked(locked_cb)
                        .disabled(true)
                        .on_change(move |v: &bool| locked_cb.set(*v)),
                )
                .child(horizontal_divider().inset(16.0))
                .child(
                    radio_button_preference()
                        .title("Light Theme")
                        .selected(move || radio_choice.get() == "light")
                        .on_select(move || radio_choice.set("light".into())),
                )
                .child(
                    radio_button_preference()
                        .title("Dark Theme")
                        .selected(move || radio_choice.get() == "dark")
                        .on_select(move || radio_choice.set("dark".into())),
                )
                .child(horizontal_divider().inset(16.0))
                .child(
                    dropdown_preference()
                        .title("Accent Color")
                        .items(items)
                        .value(move || SelectValue::Controlled(theme_preset.get()))
                        .on_change(move |v: &Option<SharedString>| theme_preset.set(v.clone())),
                )
                .child(horizontal_divider().inset(16.0))
                .child(
                    slider_preference()
                        .title("Corner Radius")
                        .value(move || Some(radius_val.get()))
                        .min(0.0)
                        .max(24.0)
                        .step(2.0)
                        .on_change(move |v: &f64| radius_val.set(*v)),
                )
                .child(horizontal_divider().inset(16.0))
                .child(
                    text_field_preference()
                        .title("Device Name")
                        .placeholder(Some(SharedString::from("Enter name")))
                        .value(move || Some(device_name.get()))
                        .max_length(Some(16))
                        .on_change(move |v: &SharedString| device_name.set(v.clone()))
                        .on_submit(move |v: &SharedString| submitted_name.set(v.clone())),
                ),
        )
        .child(text(move || {
            format!(
                "basic:{} arrow:{} wifi:{} lsw:{} sync:{} lcb:{} rad:{} preset:{} r:{} dev:{} sub:{}",
                basic_hits.get(),
                arrow_hits.get(),
                wifi.get(),
                locked_sw.get(),
                sync.get(),
                locked_cb.get(),
                radio_choice.get(),
                theme_preset.get().unwrap_or_default(),
                radius_val.get().round() as i64,
                device_name.get(),
                submitted_name.get(),
            )
        }))
}

#[test]
fn full_row_press_toggles_preferences_and_respects_disabled() {
    let mut app = start::<PreferencesHarness>();
    app.press("text:Account").unwrap();
    app.press("text:About").unwrap();
    // Press anywhere on the SwitchPreference / CheckboxPreference title text.
    app.press("text:Wi-Fi").unwrap();
    let _ = app.press("text:Locked Switch Row");
    app.press("text:Auto Sync").unwrap();
    let _ = app.press("text:Locked Checkbox Row");
    app.press("text:Dark Theme").unwrap();
    app.wait_for("text:/basic:1 arrow:1 wifi:true lsw:false sync:true lcb:false rad:dark/")
        .unwrap();
}

#[test]
fn dropdown_preference_selects_option_and_dark_theme_renders() {
    let mut app = start::<PreferencesHarness>();
    app.press("label:Accent Color").unwrap();
    app.press("text:Mi Orange").unwrap();
    app.wait_for("text:/preset:orange/").unwrap();

    app.set_environment("switch preferences to dark", |env| {
        env.color_scheme = ColorScheme::Dark;
    })
    .unwrap();
    assert!(app.shows("Preferences"));
    assert!(app.shows("Mi Orange"));
}

#[test]
fn text_field_preference_edits_and_clamps_max_length() {
    let mut app = start::<PreferencesHarness>();
    assert!(app.shows("Device Name"));
    app.type_text("id:text-field-pref-input", "0123456789ABCDEF_OVERFLOW")
        .unwrap();
    app.wait_for("text:/dev:Xiaomi 150123456/").unwrap();
}
