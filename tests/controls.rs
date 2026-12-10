//! Headless interaction, disabled-state, and dark-mode tests for core Miuix
//! controls (`Button`, `IconButton`, `Switch`, `Checkbox`, `RadioGroup`,
//! `TextField`, `Slider`, `ProgressIndicator`, `Badge`, `TabRow`).

use nsh_core::{Size as Viewport, platform::Os, prelude::*};
use nsh_engine::{ColorScheme, EngineConfig, Environment};
use nsh_miuix::{
    BadgeVariant, ButtonVariant, IconName, ProgressVariant, badge, button, card, checkbox,
    horizontal_divider, icon_button, progress_indicator, radio, radio_group, slider, small_title,
    surface, switch, tab, tab_row, text_field,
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
fn ControlsHarness() -> impl IntoElement {
    let clicks = signal(0u32);
    let disabled_clicks = signal(0u32);
    let icon_clicks = signal(0u32);
    let switched = signal(false);
    let disabled_switched = signal(false);
    let checked = signal(false);
    let disabled_checked = signal(false);
    let radio_val = signal(Some(SharedString::from("opt-a")));
    let field_val = signal(SharedString::from(""));
    let slider_val = signal(30.0_f64);
    let tab_val = signal(SharedString::from("overview"));

    surface().child(small_title().text("Controls")).child(
        card()
            .padded(true)
            .child(
                button()
                    .variant(ButtonVariant::Primary)
                    .on_press(move || clicks.update(|n| *n += 1))
                    .child("Save"),
            )
            .child(
                button()
                    .disabled(true)
                    .on_press(move || disabled_clicks.update(|n| *n += 1))
                    .child("Locked"),
            )
            .child(
                icon_button()
                    .icon(IconName::Plus)
                    .accessibility_label("Add Item")
                    .on_press(move || icon_clicks.update(|n| *n += 1)),
            )
            .child(horizontal_divider().inset(16.0))
            .child(
                switch()
                    .checked(switched)
                    .accessibility_label("Main Switch")
                    .on_change(move |v: &bool| switched.set(*v)),
            )
            .child(
                switch()
                    .checked(disabled_switched)
                    .disabled(true)
                    .accessibility_label("Disabled Switch")
                    .on_change(move |v: &bool| disabled_switched.set(*v)),
            )
            .child(
                checkbox()
                    .checked(checked)
                    .on_change(move |v: &bool| checked.set(*v))
                    .child(text("Accept Terms")),
            )
            .child(
                checkbox()
                    .checked(disabled_checked)
                    .disabled(true)
                    .on_change(move |v: &bool| disabled_checked.set(*v))
                    .child(text("Locked Option")),
            )
            .child(
                radio_group()
                    .value(radio_val)
                    .on_change(move |v: &SharedString| radio_val.set(Some(v.clone())))
                    .child(radio().value("opt-a").child(text("Option A")))
                    .child(radio().value("opt-b").child(text("Option B"))),
            )
            .child(
                text_field()
                    .label("Username")
                    .placeholder("Enter name")
                    .value(move || Some(field_val.get()))
                    .on_change(move |v: &SharedString| field_val.set(v.clone())),
            )
            .child(
                slider()
                    .value(move || Some(slider_val.get()))
                    .min(0.0)
                    .max(100.0)
                    .step(10.0)
                    .accessibility_label("Volume")
                    .on_change(move |v: &f64| slider_val.set(*v)),
            )
            .child(progress_indicator().value(65.0))
            .child(progress_indicator().variant(ProgressVariant::Circular))
            .child(badge().variant(BadgeVariant::Primary).text("New"))
            .child(badge().dot(true))
            .child(
                tab_row()
                    .value(tab_val)
                    .on_change(move |v: &SharedString| tab_val.set(v.clone()))
                    .child(tab().value("overview").child("Overview"))
                    .child(tab().value("details").child("Details")),
            )
            .child(text(move || {
                format!(
                    "clicks:{} dis:{} icon:{} sw:{} dsw:{} cb:{} dcb:{} rad:{} txt:{} sl:{} tab:{}",
                    clicks.get(),
                    disabled_clicks.get(),
                    icon_clicks.get(),
                    switched.get(),
                    disabled_switched.get(),
                    checked.get(),
                    disabled_checked.get(),
                    radio_val.get().unwrap_or_default(),
                    field_val.get(),
                    slider_val.get().round() as i64,
                    tab_val.get(),
                )
            })),
    )
}

#[test]
fn buttons_and_disabled_interception() {
    let mut app = start::<ControlsHarness>();
    app.press("text:Save").unwrap();
    let _ = app.press("text:Locked");
    app.press("label:Add Item").unwrap();
    app.wait_for("text:/clicks:1 dis:0 icon:1/").unwrap();
}

#[test]
fn switch_checkbox_and_radio_interactions() {
    let mut app = start::<ControlsHarness>();
    app.press("label:Main Switch").unwrap();
    let _ = app.press("label:Disabled Switch");
    app.press("text:Accept Terms").unwrap();
    let _ = app.press("text:Locked Option");
    app.press("text:Option B").unwrap();
    app.wait_for("text:/sw:true dsw:false cb:true dcb:false rad:opt-b/")
        .unwrap();
}

#[test]
fn text_field_tab_row_and_dark_theme_switch() {
    let mut app = start::<ControlsHarness>();
    app.type_text("label:Username", "miuix").unwrap();
    app.press("text:Details").unwrap();
    app.wait_for("text:/txt:miuix.*tab:details/").unwrap();

    app.set_environment("switch controls to dark", |env| {
        env.color_scheme = ColorScheme::Dark;
    })
    .unwrap();
    assert!(app.shows("Controls"));
    assert!(app.shows("New"));
}
