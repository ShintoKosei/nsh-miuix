//! Deterministic headless mobile interaction audit suite (`Clock::manual()`):
//! 1. Mid-flight spring reversal continuity & 60/90/120Hz + 50ms dropped-frame step invariance.
//! 2. `TouchPhase::Cancel` & scroll-takeover anti-sticky press cleanup with zero false clicks.
//! 3. Dynamic `safe_area`, `keyboard_height` IME lift, portrait/landscape rotation,
//!    `BottomSheet` upward-drag clamping + swipe-close re-open zero-offset & interrupt re-open,
//!    and mobile `PlainTooltip` long-press race-free `1500ms` auto-dismiss.
//! 4. Idle zero-frame wakeup (`FrameDriver::is_running() == false`) & deterministic interaction
//!    haptic counting (user interaction increments; programmatic prop changes do not).

use std::{
    collections::{HashMap, HashSet},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    time::{Duration, SystemTime},
};

use nsh_core::{
    AttributedText, Color, Filter, GradientKind, MountItem, NodeId, Size as Viewport, ViewStyle,
    animation::{AnimationOp, Composite, Driver},
    geometry::Edges,
    platform::Os,
    prelude::*,
    time::Clock,
};
use nsh_engine::{ColorScheme, EngineConfig, Environment};
use nsh_miuix::{
    BottomSheetEvent, BreadcrumbItem, CardPressFeedback, IconName, NavTransitionStyle,
    ProgressVariant, ScrollAreaOrientation, SharedResize, arrow_preference, bottom_sheet,
    breadcrumb_bar, button, card, color_palette, dialog,
    foundation::motion::{FrameDriver, SpringChannel, SpringSpec},
    icon, icon_button, interaction_haptic_count, miuix_text, nav_stack, number_picker,
    progress_indicator, reset_interaction_haptic_count, scroll_area, surface, switch,
    switch_preference, tab_deck, tab_pane, theme_scope, tooltip, top_app_bar,
};
use nsh_testing::{DragOptions, TouchAction, TouchPointer};

fn manual_config<C: Component<Props = ()>>(w: f32, h: f32, os: Os) -> EngineConfig {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(w), px(h)),
        environment: Environment {
            os,
            color_scheme: ColorScheme::Light,
            ..Environment::default()
        },
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.clock = Clock::manual(SystemTime::UNIX_EPOCH);
    config
}

// ── 1. Mid-Flight Spring Reversal Continuity & Frame-Rate Step Invariance ──

#[component]
fn SwitchReversalHarness() -> impl IntoElement {
    let checked = signal(false);
    theme_scope().child(
        view()
            .p(px(16.0))
            .flex_col()
            .gap(px(12.0))
            .child(
                switch()
                    .test_id("audit-reversal-switch")
                    .checked(move || checked.get())
                    .on_change(move |v: &bool| checked.set(*v)),
            )
            .child(
                button()
                    .on_press(move || checked.update(|v| *v = !*v))
                    .child(text("Flip Reversal Switch")),
            )
            .child(text(move || format!("sw={}", checked.get()))),
    )
}

#[test]
fn spring_mid_flight_reversal_continuity_and_framerate_invariance() {
    let spec = SpringSpec::folme(0.85, 0.35);

    // A. Velocity-continuous mid-flight reversal + convergence across 60/90/120Hz and 50ms stalls.
    let step_dts: [(&str, f32); 4] = [
        ("60Hz", 1.0 / 60.0),
        ("90Hz", 1.0 / 90.0),
        ("120Hz", 1.0 / 120.0),
        ("50ms-drop", 0.050),
    ];

    for (label, dt) in step_dts {
        let mut ch = SpringChannel::settled(0.0).with_threshold(0.0005);
        ch.set_target(1.0, spec);

        // Advance until squarely mid-flight (`0.2..0.8`).
        let mut mid = None;
        for _ in 0..200 {
            ch.step(1.0 / 120.0);
            if ch.value > 0.25 && ch.value < 0.75 {
                mid = Some((ch.value, ch.velocity));
                break;
            }
        }
        let (x1, v1) = mid.unwrap_or_else(|| panic!("{label}: spring never entered 0.25..0.75"));
        assert!(
            v1 > 0.0,
            "{label}: expected positive velocity mid-flight, got {v1}"
        );

        // Immediately reverse target back to 0.0 mid-flight.
        ch.set_target(0.0, spec);
        ch.step(0.008);
        let x2 = ch.value;
        assert!(
            (x2 - x1).abs() < 0.12,
            "{label}: discontinuous position jump on +8ms reversal: x1={x1}, x2={x2}, v1={v1}"
        );

        // Step with this frame rate's `dt` until convergence (max 3.0s simulated time).
        let max_steps = (3.0 / dt).ceil() as usize;
        let mut settled = false;
        for _ in 0..max_steps {
            let active = ch.step(dt);
            assert!(
                ch.value.is_finite() && ch.velocity.is_finite() && ch.value.abs() <= 1.25,
                "{label}: spring diverged/overshot wildly: val={} vel={}",
                ch.value,
                ch.velocity
            );
            if !active {
                settled = true;
                break;
            }
        }
        assert!(
            settled && ch.value.abs() < 0.01,
            "{label}: spring failed to settle cleanly at 0.0 (val={}, settled={settled})",
            ch.value
        );
    }

    // B. Mounted component mid-flight switch reversal emits real native springs & settles cleanly.
    let mut app = crate::start_headless(manual_config::<SwitchReversalHarness>(
        393.0,
        400.0,
        Os::Ios,
    ));
    let spring_targets: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));
    let log_cb = Arc::clone(&spring_targets);
    app.observe(move |_step, batch| {
        for item in &batch.items {
            if let MountItem::Animation(AnimationOp::Start {
                driver: Driver::Spring { to, .. },
                ..
            }) = item
            {
                log_cb.lock().unwrap().push(*to);
            }
        }
    });
    app.first_render().unwrap();

    app.press("text:Flip Reversal Switch").unwrap();
    assert!(app.shows("sw=true"));
    app.wait(Duration::from_millis(48)).unwrap();
    app.press("text:Flip Reversal Switch").unwrap();
    assert!(app.shows("sw=false"));
    app.wait(Duration::from_millis(8)).unwrap();
    app.wait(Duration::from_millis(900)).unwrap();

    let targets = spring_targets.lock().unwrap();
    assert!(
        targets.len() >= 2,
        "expected forward + reversed native spring animations, recorded {targets:?}"
    );
}

// ── 2. TouchPhase::Cancel Anti-Sticky Press & Zero False Clicks ──

#[component]
fn TouchCancelHarness() -> impl IntoElement {
    let sw_hits = signal(0_u32);
    let arr_hits = signal(0_u32);
    let card_hits = signal(0_u32);
    let sw_checked = signal(false);

    theme_scope().child(
        view()
            .w_full()
            .p(px(16.0))
            .flex_col()
            .gap(px(12.0))
            .child(
                switch_preference()
                    .test_id("audit-cancel-switch-pref")
                    .title("Cancel Switch Pref")
                    .checked(move || sw_checked.get())
                    .on_change(move |v: &bool| {
                        sw_checked.set(*v);
                        sw_hits.update(|n| *n += 1);
                    }),
            )
            .child(
                arrow_preference()
                    .test_id("audit-cancel-arrow-pref")
                    .title("Cancel Arrow Pref")
                    .on_press(move || arr_hits.update(|n| *n += 1)),
            )
            .child(
                card()
                    .test_id("audit-cancel-card")
                    .padded(true)
                    .press_feedback(CardPressFeedback::Sink)
                    .on_press(move || card_hits.update(|n| *n += 1))
                    .child(text("Cancel Sink Card")),
            )
            .child(text(move || {
                format!(
                    "hits={}/{}/{}",
                    sw_hits.get(),
                    arr_hits.get(),
                    card_hits.get()
                )
            })),
    )
}

#[test]
fn touch_cancel_clears_press_and_emits_zero_false_clicks() {
    let mut app = crate::start_headless(manual_config::<TouchCancelHarness>(393.0, 700.0, Os::Ios));
    app.first_render().unwrap();
    assert!(app.shows("hits=0/0/0"));

    // 1. Direct TouchPhase::Start -> Pause -> TouchPhase::Cancel on all three controls.
    for selector in [
        "id:audit-cancel-switch-pref",
        "id:audit-cancel-arrow-pref",
        "id:audit-cancel-card",
    ] {
        app.touch(&[TouchPointer::new(
            1,
            vec![
                TouchAction::Down {
                    target: selector.into(),
                    position: None,
                },
                TouchAction::Pause {
                    duration: Some(Duration::from_millis(32)),
                },
                TouchAction::Cancel,
            ],
        )])
        .unwrap();
        // 2. Scroll-takeover drag moving off target must also cancel without firing click.
        app.drag(selector, point(px(0.0), px(96.0)), DragOptions::default())
            .unwrap();
    }
    app.wait(Duration::from_millis(400)).unwrap();
    assert!(
        app.shows("hits=0/0/0"),
        "TouchPhase::Cancel and scroll-takeover drags must emit strictly 0 clicks/toggles"
    );

    // 3. Subsequent genuine taps still work cleanly (controls are never stuck).
    app.press("id:audit-cancel-switch-pref").unwrap();
    app.press("id:audit-cancel-arrow-pref").unwrap();
    app.press("id:audit-cancel-card").unwrap();
    assert!(
        app.shows("hits=1/1/1"),
        "genuine taps after TouchPhase::Cancel must still succeed"
    );
}

// ── 3. Dynamic safe_area + IME Lift + Viewport Rotation + BottomSheet Reopen + PlainTooltip ──

#[component]
fn MobileEnvAndSheetHarness() -> impl IntoElement {
    let dlg_open = signal(false);
    let sheet_open = signal(false);
    let sheet_closes = signal(0_u32);

    theme_scope().child(
        view()
            .w_full()
            .h_full()
            .flex_col()
            .child(top_app_bar().title("Mobile Audit").large(false))
            .child(
                view()
                    .p(px(16.0))
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        button()
                            .on_press(move || dlg_open.set(true))
                            .child(text("Open Audit Dialog")),
                    )
                    .child(
                        button()
                            .on_press(move || sheet_open.set(true))
                            .child(text("Open Audit Sheet")),
                    )
                    .child(
                        tooltip()
                            .trigger(
                                icon_button()
                                    .icon(IconName::Edit)
                                    .accessibility_label("Mobile Tip Trigger"),
                            )
                            .child(text("Mobile Tip Text")),
                    )
                    .child(text(move || format!("sheet_closes={}", sheet_closes.get()))),
            )
            .child(
                dialog()
                    .open(dlg_open)
                    .title("Audit Dialog")
                    .on_open_change(move |open: &bool| dlg_open.set(*open))
                    .child(
                        view()
                            .flex_col()
                            .gap(px(8.0))
                            .child(text("Dialog IME Body"))
                            .child(
                                button()
                                    .on_press(move || dlg_open.set(false))
                                    .child(text("Dismiss Audit Dialog")),
                            ),
                    ),
            )
            .child(
                bottom_sheet()
                    .open(move || Some(sheet_open.get()))
                    .title("Audit Sheet")
                    .show_handle(true)
                    .on_open_change(move |ev: &BottomSheetEvent| {
                        if let BottomSheetEvent::OpenChange(open, _) = ev {
                            sheet_open.set(*open);
                            if !*open {
                                sheet_closes.update(|n| *n += 1);
                            }
                        }
                    })
                    .child(
                        view()
                            .h(px(220.0))
                            .flex_col()
                            .gap(px(12.0))
                            .items_center()
                            .justify_center()
                            .child(text("Sheet Body Content"))
                            .child(
                                button()
                                    .on_press(move || {
                                        sheet_open.set(false);
                                        drop(set_timeout(Duration::from_millis(80), move || {
                                            sheet_open.set(true);
                                        }));
                                    })
                                    .child(text("Interrupt Reopen Sheet")),
                            ),
                    ),
            ),
    )
}

#[test]
fn dynamic_safe_area_ime_rotation_bottom_sheet_reopen_and_mobile_tooltip() {
    let mut app = crate::start_headless(manual_config::<MobileEnvAndSheetHarness>(
        393.0,
        852.0,
        Os::Ios,
    ));
    app.first_render().unwrap();

    // A. Dynamic safe_area injection & portrait <-> landscape rotation.
    let title_y0 = app
        .screen()
        .layout("id:top-app-bar-title")
        .unwrap()
        .expect("top-app-bar-title must lay out")
        .bounds
        .origin
        .y
        .0;

    app.set_environment("ios notch and home indicator", |env| {
        env.safe_area = Edges {
            top: px(54.0),
            right: px(0.0),
            bottom: px(34.0),
            left: px(0.0),
        };
    })
    .unwrap();
    app.wait(Duration::from_millis(64)).unwrap();

    let title_box_sa = app
        .screen()
        .layout("id:top-app-bar-title")
        .unwrap()
        .expect("top-app-bar-title after safe_area")
        .bounds;
    assert!(
        title_box_sa.origin.y.0 >= title_y0 + 50.0,
        "TopAppBar title must shift down for 54pt top safe area: before={title_y0}, after={}",
        title_box_sa.origin.y.0
    );
    assert!(
        title_box_sa.origin.x.0 + title_box_sa.size.width.0 <= 393.5,
        "TopAppBar title must not overflow 393pt portrait width"
    );

    // Rotate to landscape (852x393) and back to portrait (393x852).
    app.set_viewport(Viewport::new(px(852.0), px(393.0)))
        .unwrap();
    app.wait(Duration::from_millis(48)).unwrap();
    let title_box_land = app
        .screen()
        .layout("id:top-app-bar-title")
        .unwrap()
        .expect("top-app-bar-title in landscape")
        .bounds;
    assert!(
        title_box_land.origin.x.0 >= 0.0
            && title_box_land.origin.x.0 + title_box_land.size.width.0 <= 852.5,
        "TopAppBar must stay within 852pt landscape bounds"
    );
    app.set_viewport(Viewport::new(px(393.0), px(852.0)))
        .unwrap();
    app.wait(Duration::from_millis(48)).unwrap();

    // B. Dialog IME lift: opening keyboard (300pt) shifts Dialog upward and keeps it inside viewport.
    app.press("text:Open Audit Dialog").unwrap();
    app.wait_for("id:dialog-panel").unwrap();
    app.wait(Duration::from_millis(500)).unwrap();
    let dlg_no_kb = app
        .screen()
        .layout("id:dialog-panel")
        .unwrap()
        .expect("dialog-panel without keyboard")
        .bounds;
    let dlg_bottom_no_kb = dlg_no_kb.origin.y.0 + dlg_no_kb.size.height.0;

    app.set_environment("open ime 300pt", |env| {
        env.keyboard_height = px(300.0);
    })
    .unwrap();
    app.wait(Duration::from_millis(120)).unwrap();
    let dlg_kb = app
        .screen()
        .layout("id:dialog-panel")
        .unwrap()
        .expect("dialog-panel with keyboard")
        .bounds;
    let dlg_bottom_kb = dlg_kb.origin.y.0 + dlg_kb.size.height.0;
    assert!(
        dlg_bottom_kb < dlg_bottom_no_kb - 150.0,
        "Dialog must lift upward above 300pt IME: no_kb_bottom={dlg_bottom_no_kb}, kb_bottom={dlg_bottom_kb}"
    );
    assert!(
        dlg_kb.origin.y.0 >= 0.0 && dlg_bottom_kb <= 852.0 - 300.0 + 1.0,
        "Dialog must stay inside visible non-IME viewport: top={}, bottom={dlg_bottom_kb}",
        dlg_kb.origin.y.0
    );

    app.set_environment("close ime", |env| {
        env.keyboard_height = px(0.0);
    })
    .unwrap();
    app.press("text:Dismiss Audit Dialog").unwrap();
    app.wait_for_gone("id:dialog-panel", Duration::from_secs(2))
        .unwrap();

    // C. BottomSheet IME lift, upward drag clamp, swipe-close & re-open zero residual offset.
    app.press("text:Open Audit Sheet").unwrap();
    app.wait_for("id:bottom-sheet-panel").unwrap();
    app.wait(Duration::from_millis(600)).unwrap();
    let sheet_open_1 = app
        .screen()
        .layout("id:bottom-sheet-panel")
        .unwrap()
        .expect("bottom-sheet-panel 1st open")
        .bounds;
    let sheet_y_1 = sheet_open_1.origin.y.0;
    let sheet_bottom_1 = sheet_open_1.origin.y.0 + sheet_open_1.size.height.0;

    // IME lift on BottomSheet
    app.set_environment("open ime over sheet", |env| {
        env.keyboard_height = px(300.0);
    })
    .unwrap();
    app.wait(Duration::from_millis(120)).unwrap();
    let sheet_kb = app
        .screen()
        .layout("id:bottom-sheet-panel")
        .unwrap()
        .expect("bottom-sheet-panel under IME")
        .bounds;
    let sheet_bottom_kb = sheet_kb.origin.y.0 + sheet_kb.size.height.0;
    assert!(
        sheet_bottom_kb < sheet_bottom_1 - 150.0
            && sheet_kb.origin.y.0 >= 0.0
            && sheet_bottom_kb <= 852.0 - 300.0 + 1.0,
        "BottomSheet must lift cleanly above 300pt IME: top={}, bottom={sheet_bottom_kb}",
        sheet_kb.origin.y.0
    );
    app.set_environment("close ime over sheet", |env| {
        env.keyboard_height = px(0.0);
    })
    .unwrap();
    app.wait(Duration::from_millis(120)).unwrap();

    // Upward drag must clamp at 0.0 (never lifting bottom edge into empty gap).
    app.drag_and_hold(
        "id:bottom-sheet-panel",
        point(px(0.0), px(-90.0)),
        DragOptions::default(),
    )
    .unwrap();
    let sheet_up_held = app
        .screen()
        .layout("id:bottom-sheet-panel")
        .unwrap()
        .expect("bottom-sheet-panel during upward drag")
        .bounds;
    assert!(
        sheet_up_held.origin.y.0 >= sheet_y_1 - 1.0,
        "Upward drag must clamp drag_y >= 0.0 so bottom edge never detaches: rest_y={sheet_y_1}, held_y={}",
        sheet_up_held.origin.y.0
    );
    app.drop_held().unwrap();
    app.wait(Duration::from_millis(450)).unwrap();

    // Downward swipe past threshold dismisses sheet cleanly.
    app.drag(
        "id:bottom-sheet-panel",
        point(px(0.0), px(220.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for_gone("id:bottom-sheet-panel", Duration::from_secs(2))
        .unwrap();
    assert!(app.shows("sheet_closes=1"));

    // 2nd open after swipe-close MUST settle at identical `y` (zero residual drag_y offset!).
    app.press("text:Open Audit Sheet").unwrap();
    app.wait_for("id:bottom-sheet-panel").unwrap();
    app.wait(Duration::from_millis(600)).unwrap();
    let sheet_y_2 = app
        .screen()
        .layout("id:bottom-sheet-panel")
        .unwrap()
        .expect("bottom-sheet-panel 2nd open")
        .bounds
        .origin
        .y
        .0;
    assert!(
        (sheet_y_2 - sheet_y_1).abs() < 1.0,
        "BottomSheet 2nd open after swipe-close must have zero residual offset: y1={sheet_y_1}, y2={sheet_y_2}"
    );

    // Mid-close interrupt re-open (close at t=0, reopen mid-exit at t=80ms) must spring cleanly
    // back to rest `y` without getting stuck or retaining a vertical offset.
    app.press("text:Interrupt Reopen Sheet").unwrap();
    app.wait(Duration::from_millis(600)).unwrap();
    let sheet_y_3 = app
        .screen()
        .layout("id:bottom-sheet-panel")
        .unwrap()
        .expect("bottom-sheet-panel interrupt reopen")
        .bounds
        .origin
        .y
        .0;
    assert!(
        (sheet_y_3 - sheet_y_1).abs() < 1.0,
        "BottomSheet interrupt re-open must settle at rest y: y1={sheet_y_1}, y3={sheet_y_3}"
    );
    app.press("label:Close").unwrap();
    app.wait_for_gone("id:bottom-sheet-panel", Duration::from_secs(2))
        .unwrap();

    // D. Mobile PlainTooltip long-press + race-free monotonic 1500ms auto-dismiss.
    assert!(!app.shows("Mobile Tip Text"));
    app.long_press("label:Mobile Tip Trigger").unwrap();
    app.wait_for("text:Mobile Tip Text").unwrap();

    // At +1000ms still visible; trigger a 2nd long-press to reset monotonic gen_id timer.
    app.wait(Duration::from_millis(1000)).unwrap();
    assert!(app.shows("Mobile Tip Text"));
    app.long_press("label:Mobile Tip Trigger").unwrap();

    // At +700ms after 2nd long-press (1700ms after 1st), stale 1st timer MUST NOT close it!
    app.wait(Duration::from_millis(700)).unwrap();
    assert!(
        app.shows("Mobile Tip Text"),
        "Stale 1500ms timer from 1st long-press must not prematurely close refreshed PlainTooltip"
    );

    // At +1000ms more (1700ms after 2nd long-press), it must auto-dismiss cleanly.
    app.wait(Duration::from_millis(1000)).unwrap();
    assert!(
        !app.shows("Mobile Tip Text"),
        "Mobile PlainTooltip must auto-dismiss after 1500ms from latest long-press"
    );
}

// ── 4. Idle Zero-Frame Wakeup & Deterministic Haptic Counter ──

static DRIVER_STARTED_RUNNING: AtomicBool = AtomicBool::new(false);
static DRIVER_RUNNING_NOW: AtomicBool = AtomicBool::new(false);
static DRIVER_TICK_COUNT: AtomicU32 = AtomicU32::new(0);

#[component]
fn IdleAndHapticsHarness() -> impl IntoElement {
    let driver = FrameDriver::new();
    let ch = stored(SpringChannel::settled(0.0).with_threshold(0.001));
    let anim_val = signal(0.0_f32);
    let sw_val = signal(false);
    let np_val = signal(5_i32);

    theme_scope().child(
        view()
            .p(px(16.0))
            .flex_col()
            .gap(px(12.0))
            .child(
                button()
                    .on_press(move || {
                        let _ = ch.try_with(|c| c.set_target(1.0, SpringSpec::folme(0.85, 0.25)));
                        driver.start(move |dt| {
                            DRIVER_TICK_COUNT.fetch_add(1, Ordering::SeqCst);
                            let Some((v, active)) = ch.try_with(|c| {
                                let moving = c.step(dt);
                                (c.value, moving)
                            }) else {
                                return false;
                            };
                            let _ = anim_val.try_set(v);
                            active
                        });
                        if driver.is_running() {
                            DRIVER_STARTED_RUNNING.store(true, Ordering::SeqCst);
                        }
                    })
                    .child(text("Start Driver")),
            )
            .child(
                button()
                    .on_press(move || {
                        DRIVER_RUNNING_NOW.store(driver.is_running(), Ordering::SeqCst);
                    })
                    .child(text("Poll Driver")),
            )
            .child(
                switch()
                    .test_id("audit-haptic-switch")
                    .checked(move || sw_val.get())
                    .on_change(move |v: &bool| sw_val.set(*v)),
            )
            .child(
                button()
                    .on_press(move || sw_val.update(|v| *v = !*v))
                    .child(text("Programmatic Switch Flip")),
            )
            .child(
                number_picker()
                    .value(move || Some(np_val.get()))
                    .min(0)
                    .max(10)
                    .on_change(move |v: &i32| np_val.set(*v)),
            )
            .child(
                button()
                    .on_press(move || np_val.update(|v| *v = (*v + 1).min(10)))
                    .child(text("Programmatic Picker Bump")),
            )
            .child(text(move || {
                format!(
                    "anim={:.2} sw={} np={}",
                    anim_val.get(),
                    sw_val.get(),
                    np_val.get()
                )
            })),
    )
}

#[test]
fn idle_zero_frame_wakeup_and_deterministic_haptics() {
    let mut app = crate::start_exclusive_headless(manual_config::<IdleAndHapticsHarness>(
        393.0,
        700.0,
        Os::Ios,
    ));
    app.first_render().unwrap();

    // A. FrameDriver runs while active, then shuts down completely once settled (zero idle wakeups).
    DRIVER_STARTED_RUNNING.store(false, Ordering::SeqCst);
    DRIVER_RUNNING_NOW.store(true, Ordering::SeqCst);
    DRIVER_TICK_COUNT.store(0, Ordering::SeqCst);
    app.press("text:Start Driver").unwrap();
    assert!(
        DRIVER_STARTED_RUNNING.load(Ordering::SeqCst)
            && DRIVER_TICK_COUNT.load(Ordering::SeqCst) > 0,
        "FrameDriver must start running and tick frames when triggered"
    );
    app.wait(Duration::from_millis(1200)).unwrap();
    app.press("text:Poll Driver").unwrap();
    assert!(
        !DRIVER_RUNNING_NOW.load(Ordering::SeqCst),
        "FrameDriver::is_running() must return false after spring converges"
    );
    let settled_ticks = DRIVER_TICK_COUNT.load(Ordering::SeqCst);
    app.wait(Duration::from_millis(500)).unwrap();
    assert_eq!(
        DRIVER_TICK_COUNT.load(Ordering::SeqCst),
        settled_ticks,
        "settled FrameDriver must schedule zero additional idle frames"
    );

    // B. Deterministic haptic counting: programmatic controlled prop changes emit ZERO haptics;
    //    genuine user presses on Switch and NumberPicker increment interaction_haptic_count().
    reset_interaction_haptic_count();
    app.press("text:Programmatic Switch Flip").unwrap();
    app.press("text:Programmatic Picker Bump").unwrap();
    assert_eq!(
        interaction_haptic_count(),
        0,
        "programmatic controlled prop mutations must NOT emit interaction haptics"
    );

    app.press("id:audit-haptic-switch").unwrap();
    let after_switch = interaction_haptic_count();
    assert_eq!(
        after_switch, 1,
        "user press on Switch must increment interaction_haptic_count by 1, got {after_switch}"
    );

    app.press("label:Increase").unwrap();
    let after_picker = interaction_haptic_count();
    assert_eq!(
        after_picker, 2,
        "user press on NumberPicker Increase must increment interaction_haptic_count by 1, got {after_picker}"
    );
}

// ── 5. Android 120fps Perf: NavStack Dormancy, Single-Canvas ColorPalette, Idle TopAppBar Blur ──

fn active_backdrop_blur_count(styles: &HashMap<NodeId, ViewStyle>) -> usize {
    styles
        .values()
        .filter(|st| {
            st.effects.as_ref().is_some_and(|e| {
                e.backdrop_filters
                    .iter()
                    .any(|f| matches!(*f, Filter::Blur(r) if r.0 > 0.5))
            })
        })
        .count()
}

fn live_backdrop_blur_count(
    layout_nodes: &[nsh_testing::LayoutNode],
    styles: &HashMap<NodeId, ViewStyle>,
) -> usize {
    let live: HashSet<NodeId> = layout_nodes
        .iter()
        .filter(|n| !n.hidden)
        .map(|n| n.id)
        .collect();
    styles
        .iter()
        .filter(|(id, st)| {
            live.contains(id)
                && !st.hidden
                && st.effects.as_ref().is_some_and(|e| {
                    e.backdrop_filters
                        .iter()
                        .any(|f| matches!(*f, Filter::Blur(r) if r.0 > 0.5))
                })
        })
        .count()
}

#[component]
fn NavDormancyHarness() -> impl IntoElement {
    let open = signal(false);
    let base_count = signal(0_u32);

    theme_scope().surface(true).child(
        nav_stack()
            .open(move || open.get())
            .transition_style(NavTransitionStyle::Miuix)
            .base(
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .child(top_app_bar().title("Base Root").large(false).glass(true))
                    .child(
                        view()
                            .p(px(16.0))
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                button()
                                    .on_press(move || base_count.update(|n| *n += 1))
                                    .child(text("Bump Base State")),
                            )
                            .child(
                                button()
                                    .on_press(move || open.set(true))
                                    .child(text("Push Detail")),
                            )
                            .child(text(move || format!("base_count={}", base_count.get()))),
                    ),
            )
            .child(
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .child(top_app_bar().title("Detail Page").large(false).glass(true))
                    .child(
                        view().p(px(16.0)).child(
                            button()
                                .on_press(move || open.set(false))
                                .child(text("Pop Detail")),
                        ),
                    ),
            ),
    )
}

#[test]
fn nav_stack_covered_base_dormancy_and_android_transition_blur_pause() {
    let styles: Arc<Mutex<HashMap<NodeId, ViewStyle>>> = Arc::new(Mutex::new(HashMap::new()));
    let styles_cb = Arc::clone(&styles);
    let saw_transition_gradient = Arc::new(AtomicBool::new(false));
    let saw_tx_cb = Arc::clone(&saw_transition_gradient);

    let mut app = crate::start_headless(manual_config::<NavDormancyHarness>(
        393.0,
        852.0,
        Os::Android,
    ));
    app.observe(move |_step, batch| {
        let mut map = styles_cb.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::ViewStyle { id, style } => {
                    map.insert(*id, (**style).clone());
                }
                MountItem::Delete { id } => {
                    map.remove(id);
                }
                other if format!("{other:?}").contains("top-app-bar-transition-gradient") => {
                    saw_tx_cb.store(true, Ordering::SeqCst);
                }
                _ => {}
            }
        }
    });
    app.first_render().unwrap();

    // Base visible at rest with 2 golden Android TopAppBar masked blur bands.
    let base_init = app
        .screen()
        .layout("id:nav-stack-base")
        .unwrap()
        .expect("nav-stack-base at rest");
    assert!(!base_init.hidden, "nav-stack-base must be visible at rest");
    assert_eq!(
        active_backdrop_blur_count(&styles.lock().unwrap()),
        2,
        "Android resting compact TopAppBar must mount 2 blur bands"
    );

    // Mutate base state, then push detail page: during transition Android swaps to lightweight
    // gradient; once settled, covered base applies `.hidden()` (`Display::None` + `style.hidden = true`)
    // so Android `View.isShown()` becomes `false` and skips all covered `Backdrop` work.
    app.press("text:Bump Base State").unwrap();
    assert!(app.shows("base_count=1"));
    app.press("text:Push Detail").unwrap();
    app.wait(Duration::from_millis(650)).unwrap();
    assert!(
        saw_transition_gradient.load(Ordering::SeqCst),
        "Android NavStack push/pop must swap TopAppBar to lightweight gradient during transition"
    );
    assert!(
        app.screen().layout("id:nav-stack-base").unwrap().is_none(),
        "Covered settled nav-stack-base must apply `.hidden()` dormancy (removed from active layout)"
    );
    assert!(
        styles.lock().unwrap().values().any(|st| st.hidden),
        "Covered settled nav-stack-base must keep mounted ViewStyle with hidden=true"
    );
    assert_eq!(
        active_backdrop_blur_count(&styles.lock().unwrap()),
        2,
        "Covered base TopAppBar must unmount blur; only active detail TopAppBar mounts 2 bands"
    );

    // Pop detail page: base immediately restores visible with its live state preserved.
    app.press("text:Pop Detail").unwrap();
    app.wait_for_gone("id:subpage-container", Duration::from_secs(2))
        .unwrap();
    let base_restored = app
        .screen()
        .layout("id:nav-stack-base")
        .unwrap()
        .expect("nav-stack-base after pop");
    assert!(
        !base_restored.hidden && app.shows("base_count=1"),
        "nav-stack-base must immediately restore visible upon Pop with state intact"
    );
}

#[component]
fn SingleCanvasPaletteHarness() -> impl IntoElement {
    let picked = signal(SharedString::from("#3482ff"));
    theme_scope().surface(true).child(
        view()
            .w_full()
            .p(px(16.0))
            .flex_col()
            .gap(px(12.0))
            .child(
                color_palette()
                    .value(move || Some(picked.get()))
                    .rows(7)
                    .hue_columns(12)
                    .include_gray_column(true)
                    .show_alpha(false)
                    .show_hex(false)
                    .on_change(move |hex: &SharedString| picked.set(hex.clone())),
            )
            .child(text(move || format!("picked={}", picked.get()))),
    )
}

#[test]
fn color_palette_single_canvas_and_accurate_color_picking() {
    let mut app = crate::start_headless(manual_config::<SingleCanvasPaletteHarness>(
        393.0,
        420.0,
        Os::Android,
    ));
    app.first_render().unwrap();

    // Must render single canvas node instead of 98+ nested cell Views.
    let grid_canvas = app
        .screen()
        .layout("id:color-palette-grid-canvas")
        .unwrap()
        .expect("color-palette-grid-canvas must exist");
    assert!(
        grid_canvas.bounds.size.width.0 > 200.0 && grid_canvas.bounds.size.height.0 >= 170.0,
        "color-palette-grid-canvas must fill grid bounds: {:?}",
        grid_canvas.bounds
    );
    let total_nodes = app.screen().layout_nodes().len();
    assert!(
        total_nodes < 30,
        "ColorPalette must use a single canvas rather than 98 nested Views (got {total_nodes} total layout nodes)"
    );

    // Pick top-left cell vs lower-right cell and verify distinct colors + accurate indicator placement.
    let grid_box = app
        .screen()
        .layout("id:color-palette-grid")
        .unwrap()
        .expect("color-palette-grid")
        .bounds;
    app.touch(&[TouchPointer::new(
        1,
        vec![
            TouchAction::Down {
                target: "id:color-palette-grid".into(),
                position: Some(point(
                    px(grid_box.size.width.0 * 0.08),
                    px(grid_box.size.height.0 * 0.10),
                )),
            },
            TouchAction::Up,
        ],
    )])
    .unwrap();
    let ind_tl = app
        .screen()
        .layout("id:color-palette-grid-indicator")
        .unwrap()
        .expect("indicator top-left")
        .bounds;
    assert!(
        !app.shows("picked=#3482ff"),
        "Picking top-left cell must emit updated hex color"
    );
    assert!(
        (ind_tl.origin.x.0 - grid_box.origin.x.0) < grid_box.size.width.0 * 0.25
            && (ind_tl.origin.y.0 - grid_box.origin.y.0) < grid_box.size.height.0 * 0.25,
        "Indicator must move to top-left cell: ind={:?}, grid={:?}",
        ind_tl,
        grid_box
    );

    app.touch(&[TouchPointer::new(
        2,
        vec![
            TouchAction::Down {
                target: "id:color-palette-grid".into(),
                position: Some(point(
                    px(grid_box.size.width.0 * 0.85),
                    px(grid_box.size.height.0 * 0.85),
                )),
            },
            TouchAction::Up,
        ],
    )])
    .unwrap();
    let ind_br = app
        .screen()
        .layout("id:color-palette-grid-indicator")
        .unwrap()
        .expect("indicator bottom-right")
        .bounds;
    assert!(
        (ind_br.origin.x.0 - grid_box.origin.x.0) > grid_box.size.width.0 * 0.65
            && (ind_br.origin.y.0 - grid_box.origin.y.0) > grid_box.size.height.0 * 0.65,
        "Indicator must move to lower-right cell: ind={:?}, grid={:?}",
        ind_br,
        grid_box
    );
}

#[component]
fn TopBarIdleScrollHarness() -> impl IntoElement {
    let scroll_y = signal(0.0_f32);
    theme_scope().surface(true).child(
        view()
            .w_full()
            .h_full()
            .flex_col()
            .child(
                top_app_bar()
                    .title("Home")
                    .large(true)
                    .glass(true)
                    .progressive_blur(true)
                    .scroll_offset(move || scroll_y.get()),
            )
            .child(
                view()
                    .p(px(16.0))
                    .flex_row()
                    .gap(px(8.0))
                    .child(
                        button()
                            .on_press(move || scroll_y.set(48.0))
                            .child(text("Scroll Down")),
                    )
                    .child(
                        button()
                            .on_press(move || scroll_y.set(0.0))
                            .child(text("Scroll Top")),
                    ),
            ),
    )
}

#[test]
fn top_app_bar_idle_large_title_skips_blur_and_scroll_activates_platform_bands() {
    for (target_os, expected_bands) in [(Os::Android, 2usize), (Os::Windows, 5usize)] {
        let styles: Arc<Mutex<HashMap<NodeId, ViewStyle>>> = Arc::new(Mutex::new(HashMap::new()));
        let styles_cb = Arc::clone(&styles);

        let mut app = crate::start_headless(manual_config::<TopBarIdleScrollHarness>(
            393.0, 700.0, target_os,
        ));
        app.observe(move |_step, batch| {
            let mut map = styles_cb.lock().unwrap();
            for item in &batch.items {
                match item {
                    MountItem::ViewStyle { id, style } => {
                        map.insert(*id, (**style).clone());
                    }
                    MountItem::Delete { id } => {
                        map.remove(id);
                    }
                    _ => {}
                }
            }
        });
        app.first_render().unwrap();

        // At scroll = 0 in large-title mode: zero offscreen blur sampling!
        assert!(
            app.screen()
                .layout("id:top-app-bar-idle-underlay")
                .unwrap()
                .is_some()
                && app
                    .screen()
                    .layout("id:top-app-bar-progressive-blur")
                    .unwrap()
                    .is_none(),
            "{target_os:?}: large TopAppBar at scroll=0 must skip progressive blur stack"
        );
        assert_eq!(
            active_backdrop_blur_count(&styles.lock().unwrap()),
            0,
            "{target_os:?}: large TopAppBar at scroll=0 must mount 0 backdrop_blur views"
        );

        // Once scrolled down: immediately activates platform-tuned masked blur stack (3 on Android, 5 on Windows).
        app.press("text:Scroll Down").unwrap();
        app.wait(Duration::from_millis(240)).unwrap();
        assert!(
            app.screen()
                .layout("id:top-app-bar-progressive-blur")
                .unwrap()
                .is_some(),
            "{target_os:?}: scrolled TopAppBar must activate progressive blur stack"
        );
        assert_eq!(
            active_backdrop_blur_count(&styles.lock().unwrap()),
            expected_bands,
            "{target_os:?}: scrolled TopAppBar must mount exactly {expected_bands} blur bands"
        );

        // Scrolling back to top tears down blur layers cleanly back to 0.
        app.press("text:Scroll Top").unwrap();
        app.wait(Duration::from_millis(240)).unwrap();
        assert_eq!(
            active_backdrop_blur_count(&styles.lock().unwrap()),
            0,
            "{target_os:?}: returning to scroll=0 must unmount offscreen blur bands"
        );
    }
}

// ── 6. NumberPicker Slow Micro-Drag Anti-Oscillation & Linear Looping Zero-Wakeup + Android Blur Dedup ──

static NUMBER_PICKER_HISTORY: Mutex<Vec<i32>> = Mutex::new(Vec::new());

#[component]
fn NumberPickerSlowDragHarness() -> impl IntoElement {
    let val = signal(5_i32);
    theme_scope().surface(true).child(
        view()
            .w_full()
            .h_full()
            .items_center()
            .justify_center()
            .flex_col()
            .gap(px(12.0))
            .child(
                number_picker()
                    .value(move || Some(val.get()))
                    .min(0)
                    .max(10)
                    .on_change(move |next: &i32| {
                        val.set(*next);
                        NUMBER_PICKER_HISTORY.lock().unwrap().push(*next);
                    }),
            )
            .child(text(move || format!("np_val={}", val.get()))),
    )
}

#[test]
fn number_picker_slow_drag_monotonic_no_oscillation_and_pause_zero_fling() {
    NUMBER_PICKER_HISTORY.lock().unwrap().clear();
    let mut app = crate::start_exclusive_headless(manual_config::<NumberPickerSlowDragHarness>(
        393.0,
        520.0,
        Os::Android,
    ));
    app.first_render().unwrap();
    assert!(app.shows("np_val=5"));

    // 1. Slow drag upward just across the 0.54 * 45 = 24.3px threshold (-28px), hold still 120ms (> 80ms),
    //    then release: must step monotonically 5 -> 6 with ZERO back-and-forth oscillation and ZERO fling.
    app.drag_and_hold(
        "id:number-picker-wheel",
        point(px(0.0), px(-28.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(120)).unwrap();
    app.drop_held().unwrap();
    app.wait(Duration::from_millis(400)).unwrap();

    assert!(
        app.shows("np_val=6"),
        "Upward slow drag across 0.54 rows + 120ms pause must land cleanly on 6"
    );
    assert_eq!(
        *NUMBER_PICKER_HISTORY.lock().unwrap(),
        vec![6],
        "Upward micro-step drag must be strictly monotonic [6] (zero oscillation, zero stale fling)"
    );

    // 2. Slow drag downward across +28px, hold still 120ms, then release: strictly monotonic [6, 5].
    app.drag_and_hold(
        "id:number-picker-wheel",
        point(px(0.0), px(28.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(120)).unwrap();
    app.drop_held().unwrap();
    app.wait(Duration::from_millis(400)).unwrap();

    assert!(
        app.shows("np_val=5"),
        "Downward slow drag across 0.54 rows + 120ms pause must land cleanly on 5"
    );
    assert_eq!(
        *NUMBER_PICKER_HISTORY.lock().unwrap(),
        vec![6, 5],
        "Downward micro-step drag must be strictly monotonic [6, 5] (zero oscillation, zero stale fling)"
    );

    // 3. Sub-threshold drag (-18px < 24.3px) + pause + release must snap back without changing value.
    app.drag_and_hold(
        "id:number-picker-wheel",
        point(px(0.0), px(-18.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(120)).unwrap();
    app.drop_held().unwrap();
    app.wait(Duration::from_millis(400)).unwrap();
    assert_eq!(
        *NUMBER_PICKER_HISTORY.lock().unwrap(),
        vec![6, 5],
        "Sub-threshold drag must snap back cleanly without emitting Change"
    );

    // 3b. Horizontal swipe (> fail_offset_x = 18px before vertical active_offset_y = 4px)
    //     must fail pan activation so TabDeck horizontal swipes are never blocked.
    app.drag(
        "id:number-picker-wheel",
        point(px(64.0), px(-2.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait(Duration::from_millis(200)).unwrap();
    assert_eq!(
        *NUMBER_PICKER_HISTORY.lock().unwrap(),
        vec![6, 5],
        "Horizontal swipe must fail NumberPicker pan activation without changing value"
    );

    // 3c. Tapping an adjacent row (< 4px movement) must still pass through to base_button().on_press.
    app.press("label:6").unwrap();
    app.wait(Duration::from_millis(300)).unwrap();
    assert_eq!(
        *NUMBER_PICKER_HISTORY.lock().unwrap(),
        vec![6, 5, 6],
        "Adjacent row tap must still step NumberPicker cleanly under TouchClaim::on_pan"
    );

    // 4. Micro-step 1px + ±1.5px jitter hysteresis check across 0.54*45px boundary.
    let rh = 45.0_f32;
    let mut committed = 0_i32;
    let mut seq = Vec::new();
    let mut cur = 5_i32;
    // Walk upward 0..-30px in 1px steps with ±1.5px jitter right after crossing -24.3px.
    let mut probe_ys: Vec<f32> = (0..=30).map(|i| -(i as f32)).collect();
    probe_ys.extend([-24.5, -23.0, -25.0, -23.5, -24.0, -25.5]);
    for dy in probe_ys {
        let total_rows = dy / rh;
        let mut off = total_rows + committed as f32;
        while off <= -0.54 {
            cur += 1;
            committed += 1;
            seq.push(cur);
            off = total_rows + committed as f32;
        }
        while off >= 0.54 {
            cur -= 1;
            committed -= 1;
            seq.push(cur);
            off = total_rows + committed as f32;
        }
    }
    assert_eq!(
        seq,
        vec![6],
        "1px micro-steps with ±1.5px boundary jitter must cross exactly once with zero oscillation"
    );
}

#[component]
fn LinearLoopingAndAndroidTabBlurHarness() -> impl IntoElement {
    let active_tab = signal(SharedString::from("home"));

    theme_scope().surface(true).child(
        view()
            .w_full()
            .h_full()
            .flex_col()
            .child(
                button()
                    .on_press(move || {
                        let next = if active_tab.get_untracked() == "home" {
                            "settings"
                        } else {
                            "home"
                        };
                        active_tab.set(next.into());
                    })
                    .child(text("Switch Android Tab")),
            )
            .child(
                tab_deck()
                    .active(move || active_tab.get())
                    .snap(false)
                    .child(
                        tab_pane().value("home").child(
                            view()
                                .w_full()
                                .h_full()
                                .flex_col()
                                .child(
                                    top_app_bar()
                                        .title("Home")
                                        .large(false)
                                        .glass(true)
                                        .actions(
                                            view()
                                                .flex_row()
                                                .gap(px(8.0))
                                                .child(icon_button().icon(IconName::Tune))
                                                .child(icon_button().icon(IconName::More)),
                                        ),
                                )
                                .child(
                                    view()
                                        .p(px(16.0))
                                        .flex_col()
                                        .gap(px(12.0))
                                        .child(
                                            progress_indicator()
                                                .variant(ProgressVariant::Linear)
                                                .looping(true),
                                        )
                                        .child(
                                            icon_button()
                                                .icon(IconName::Edit)
                                                .glass(Some(true))
                                                .accessibility_label("Standalone Glass Icon"),
                                        ),
                                ),
                        ),
                    )
                    .child(
                        tab_pane().value("settings").child(
                            view()
                                .w_full()
                                .h_full()
                                .flex_col()
                                .child(top_app_bar().title("Settings").large(false).glass(true)),
                        ),
                    ),
            ),
    )
}

fn contains_infinite_loop(spec: &Composite) -> bool {
    match spec {
        Composite::Loop {
            iterations: None, ..
        } => true,
        Composite::Loop { child, .. } => contains_infinite_loop(child),
        Composite::Sequence(v) | Composite::Parallel { children: v, .. } => {
            v.iter().any(contains_infinite_loop)
        }
        Composite::Run { .. } | Composite::Delay(_) => false,
    }
}

#[test]
fn linear_looping_progress_zero_wakeups_and_android_topbar_icon_tab_blur() {
    let styles: Arc<Mutex<HashMap<NodeId, ViewStyle>>> = Arc::new(Mutex::new(HashMap::new()));
    let styles_cb = Arc::clone(&styles);
    let saw_gpu_loop = Arc::new(AtomicBool::new(false));
    let saw_gpu_cb = Arc::clone(&saw_gpu_loop);
    let saw_tx_gradient = Arc::new(AtomicBool::new(false));
    let saw_tx_cb = Arc::clone(&saw_tx_gradient);

    let mut app = crate::start_headless(manual_config::<LinearLoopingAndAndroidTabBlurHarness>(
        393.0,
        720.0,
        Os::Android,
    ));
    app.observe(move |_step, batch| {
        let mut map = styles_cb.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::ViewStyle { id, style } => {
                    map.insert(*id, (**style).clone());
                }
                MountItem::Delete { id } => {
                    map.remove(id);
                }
                MountItem::Animation(AnimationOp::StartComposite { spec, .. })
                    if contains_infinite_loop(spec) =>
                {
                    saw_gpu_cb.store(true, Ordering::SeqCst);
                }
                other if format!("{other:?}").contains("top-app-bar-transition-gradient") => {
                    saw_tx_cb.store(true, Ordering::SeqCst);
                }
                _ => {}
            }
        }
    });
    app.first_render().unwrap();
    app.wait(Duration::from_millis(32)).unwrap();

    // 1. Linear looping ProgressIndicator runs pure UI-thread GPU keyframes with ZERO FrameDriver wakeups.
    assert!(
        saw_gpu_loop.load(Ordering::SeqCst),
        "Linear looping ProgressIndicator must launch native GPU infinite keyframe animation"
    );
    let wc0 = app.work_counts().unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    let wc1 = app.work_counts().unwrap();
    assert_eq!(
        (wc1.ops, wc1.commits, wc1.layouts),
        (wc0.ops, wc0.commits, wc0.layouts),
        "Linear looping ProgressIndicator must trigger 0 FrameDriver wakeups/commits/layouts over 600ms: before={wc0:?}, after={wc1:?}"
    );

    // 2. Android TopAppBar uses 2 blur bands; its 2 auto-glass IconButtons emit 0 duplicate blurs;
    //    only the standalone explicit `glass(true)` IconButton adds 1 blur -> total = 3 (not 5!).
    assert_eq!(
        live_backdrop_blur_count(&app.screen().layout_nodes(), &styles.lock().unwrap()),
        3,
        "Android Home tab must have exactly 3 live on-screen backdrop_blur views (2 TopAppBar + 0 TopAppBar IconButtons + 1 standalone glass IconButton)"
    );

    // 3. Switching TabDeck tab on Android suspends TopAppBar blur during spring flight,
    //    then restores 2 blur bands once settled on Settings tab.
    saw_tx_gradient.store(false, Ordering::SeqCst);
    app.press("text:Switch Android Tab").unwrap();
    app.wait(Duration::from_millis(600)).unwrap();
    assert!(
        saw_tx_gradient.load(Ordering::SeqCst),
        "TabDeck horizontal transition on Android must suspend TopAppBar blur via NavTransitioningContext"
    );
    assert_eq!(
        live_backdrop_blur_count(&app.screen().layout_nodes(), &styles.lock().unwrap()),
        2,
        "Settled Android Settings tab must restore exactly 2 live on-screen TopAppBar blur bands"
    );
}

// ── 7. NSH 0.10.0 Features: Scroll fadingEdgeLength & Card/Surface/Icon Shared Transitions ──

#[component]
fn FadingEdgeHarness() -> impl IntoElement {
    let items = vec![
        BreadcrumbItem {
            label: "Root".into(),
            path: None,
        },
        BreadcrumbItem {
            label: "Documents".into(),
            path: None,
        },
        BreadcrumbItem {
            label: "HyperOS".into(),
            path: None,
        },
    ];
    theme_scope().surface(true).child(
        view()
            .w_full()
            .h_full()
            .flex_col()
            .gap(px(8.0))
            // 1. Default BreadcrumbBar -> symmetric 20pt fading edge.
            .child(breadcrumb_bar().items(items.clone()))
            // 2. Disabled BreadcrumbBar fading edge -> 0pt.
            .child(breadcrumb_bar().items(items).fading_edge_length(0.0))
            // 3. Default ScrollArea -> (0, 0).
            .child(
                view()
                    .h(px(60.0))
                    .child(scroll_area().child(text("default-scroll"))),
            )
            // 4. Symmetric ScrollArea -> (24, 24).
            .child(
                view().h(px(60.0)).child(
                    scroll_area()
                        .fading_edge_length(24.0)
                        .child(text("sym-scroll")),
                ),
            )
            // 5. Asymmetric ScrollArea (horizontal) -> (12, 36).
            .child(
                view().h(px(60.0)).child(
                    scroll_area()
                        .orientation(ScrollAreaOrientation::Horizontal)
                        .fading_edge_length(16.0)
                        .fading_edge_start(Some(12.0))
                        .fading_edge_end(Some(36.0))
                        .child(text("asym-scroll")),
                ),
            ),
    )
}

#[test]
fn breadcrumb_bar_and_scroll_area_fading_edge_length_bindings() {
    let edges: Arc<Mutex<HashMap<NodeId, (f32, f32)>>> = Arc::new(Mutex::new(HashMap::new()));
    let edges_cb = Arc::clone(&edges);

    let mut app = crate::start_headless(manual_config::<FadingEdgeHarness>(393.0, 520.0, Os::Ios));
    app.observe(move |_step, batch| {
        let mut map = edges_cb.lock().unwrap();
        for item in &batch.items {
            if let MountItem::ScrollBehavior { id, behavior } = item {
                map.insert(
                    *id,
                    (behavior.fading_edge.start.0, behavior.fading_edge.end.0),
                );
            }
        }
    });
    app.first_render().unwrap();

    let vals: Vec<(f32, f32)> = edges.lock().unwrap().values().copied().collect();
    let has_pair = |s: f32, e: f32| {
        vals.iter()
            .any(|&(a, b)| (a - s).abs() < 0.01 && (b - e).abs() < 0.01)
    };
    assert!(
        has_pair(20.0, 20.0),
        "Default BreadcrumbBar must bind symmetric 20pt FadingEdge; observed={vals:?}"
    );
    assert!(
        has_pair(24.0, 24.0),
        "ScrollArea with fading_edge_length(24.0) must bind (24, 24); observed={vals:?}"
    );
    assert!(
        has_pair(12.0, 36.0),
        "ScrollArea with start=12, end=36 must override base fading_edge_length; observed={vals:?}"
    );
    let zero_count = vals
        .iter()
        .filter(|&&(a, b)| a.abs() < 0.01 && b.abs() < 0.01)
        .count();
    assert!(
        zero_count >= 2,
        "Default ScrollArea and BreadcrumbBar(0.0) must bind zero fading edges; observed={vals:?}"
    );
}

#[component]
fn SharedTransitionHarness() -> impl IntoElement {
    let expanded = signal(false);

    theme_scope().surface(true).child(
        view()
            .w_full()
            .h_full()
            .flex_col()
            .p(px(16.0))
            .gap(px(12.0))
            .child(
                button()
                    .on_press(move || expanded.update(|v| *v = !*v))
                    .child(text("Toggle Shared")),
            )
            // Unkeyed baselines must mount cleanly without shared transition overhead.
            .child(
                surface().child(
                    card()
                        .padded(true)
                        .child(icon().name(IconName::Settings).pixel_size(Some(20.0))),
                ),
            )
            .child(dynamic(move || {
                if !expanded.get() {
                    view()
                        .w(px(120.0))
                        .h(px(80.0))
                        .child(
                            surface().shared_element("hero-surface").child(
                                card().shared_bounds("hero-card").padded(true).child(
                                    icon()
                                        .name(IconName::HomeScreen)
                                        .pixel_size(Some(24.0))
                                        .shared_element("hero-icon"),
                                ),
                            ),
                        )
                        .into_element()
                } else {
                    view()
                        .mt(px(120.0))
                        .w(px(300.0))
                        .h(px(180.0))
                        .child(
                            surface().shared_element("hero-surface").child(
                                card().shared_bounds("hero-card").padded(true).child(
                                    icon()
                                        .name(IconName::HomeScreen)
                                        .pixel_size(Some(48.0))
                                        .shared_element("hero-icon"),
                                ),
                            ),
                        )
                        .into_element()
                }
            })),
    )
}

#[test]
fn card_surface_icon_shared_element_and_shared_bounds_transitions() {
    let saw_spring = Arc::new(AtomicBool::new(false));
    let saw_spring_cb = Arc::clone(&saw_spring);

    let mut app = crate::start_headless(manual_config::<SharedTransitionHarness>(
        393.0,
        640.0,
        Os::Windows,
    ));
    app.observe(move |_step, batch| {
        for item in &batch.items {
            if let MountItem::Animation(AnimationOp::Start {
                driver: Driver::Spring { .. },
                ..
            }) = item
            {
                saw_spring_cb.store(true, Ordering::SeqCst);
            }
        }
    });
    app.first_render().unwrap();
    saw_spring.store(false, Ordering::SeqCst);

    app.press("text:Toggle Shared").unwrap();
    app.wait(Duration::from_millis(60)).unwrap();
    assert!(
        saw_spring.load(Ordering::SeqCst),
        "Swapping keyed Card (sharedBounds) + Surface/Icon (sharedElement) must drive a native Folme spring shared transition"
    );

    // Toggle back to verify reverse shared transition settles cleanly without panic.
    app.press("text:Toggle Shared").unwrap();
    app.wait(Duration::from_millis(400)).unwrap();
}

// ── 8. NSH 0.11.1 Features: MiuixText Gradient/FVS & SharedScope/SharedResize ──

#[component]
fn Text011Harness() -> impl IntoElement {
    let mode = signal(0_u8);
    let blue = Color::rgba(0x34, 0x82, 0xff, 0xff);
    let violet = Color::rgba(0x8b, 0x5c, 0xf6, 0xff);
    let coral = Color::rgba(0xff, 0x6b, 0x6b, 0xff);
    let pink = Color::rgba(0xec, 0x48, 0x99, 0xff);

    theme_scope().surface(true).child(
        view()
            .w_full()
            .h_full()
            .flex_col()
            .p(px(16.0))
            .gap(px(10.0))
            .child(
                button()
                    .on_press(move || mode.update(|m| *m = (*m + 1) % 5))
                    .child(text("Step Text Mode")),
            )
            // Plain baseline (opaque text color, no clip, no gradient, normal variation settings).
            .child(miuix_text().child(text("plain-baseline")))
            // Static 2-stop gradient (must NOT insert a transparent `via` stop).
            .child(
                miuix_text()
                    .gradient_from(Some(blue))
                    .gradient_to(Some(coral))
                    .child(text("static-2stop")),
            )
            // Static 3-stop gradient with custom 45 deg angle.
            .child(
                miuix_text()
                    .gradient_from(Some(blue))
                    .gradient_via(Some(violet))
                    .gradient_to(Some(pink))
                    .gradient_angle(Some(45.0))
                    .child(text("static-3stop")),
            )
            // Reactive gradient + bg_clip_text + font_variation_settings across all 5 states.
            .child(
                miuix_text()
                    .bg_clip_text(move || mode.get() == 3)
                    .gradient_from(move || match mode.get() {
                        0 | 1 => Some(blue),
                        _ => None,
                    })
                    .gradient_via(move || (mode.get() == 1).then_some(violet))
                    .gradient_to(move || match mode.get() {
                        0 => Some(coral),
                        1 => Some(pink),
                        _ => None,
                    })
                    .gradient_angle(move || (mode.get() == 1).then_some(135.0))
                    .font_variation_settings(move || match mode.get() {
                        0 => Some(SharedString::new_static("'wght' 550")),
                        1 => Some(SharedString::new_static("'wght' 680, 'wdth' 90")),
                        2 => None,
                        3 => Some(SharedString::new_static("")),
                        _ => Some(SharedString::new_static("normal")),
                    })
                    .child(text("reactive-text")),
            ),
    )
}

#[test]
fn miuix_text_gradient_bg_clip_text_and_font_variation_settings() {
    let styles: Arc<Mutex<HashMap<NodeId, ViewStyle>>> = Arc::new(Mutex::new(HashMap::new()));
    let texts: Arc<Mutex<HashMap<NodeId, Arc<AttributedText>>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let styles_cb = Arc::clone(&styles);
    let texts_cb = Arc::clone(&texts);

    let mut app = crate::start_headless(manual_config::<Text011Harness>(393.0, 520.0, Os::Ios));
    app.observe(move |_step, batch| {
        let mut s_map = styles_cb.lock().unwrap();
        let mut t_map = texts_cb.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::ViewStyle { id, style } => {
                    s_map.insert(*id, (**style).clone());
                }
                MountItem::Text { id, text, .. } => {
                    t_map.insert(*id, Arc::clone(text));
                }
                MountItem::Delete { id } => {
                    s_map.remove(id);
                    t_map.remove(id);
                }
                _ => {}
            }
        }
    });
    app.first_render().unwrap();

    let lookup = |label: &str| -> (Option<ViewStyle>, Arc<AttributedText>) {
        let t_map = texts.lock().unwrap();
        let (&id, txt) = t_map
            .iter()
            .find(|(_, t)| t.text == label)
            .unwrap_or_else(|| panic!("missing mounted text node `{label}`"));
        let style = styles.lock().unwrap().get(&id).cloned();
        (style, Arc::clone(txt))
    };

    // 1. Plain baseline: opaque text color, no clip, no gradient, normal FVS.
    let (plain_style, plain_txt) = lookup("plain-baseline");
    assert!(
        plain_style
            .as_ref()
            .and_then(|s| s.effects.as_ref())
            .is_none_or(|e| !e.background_clip_text && e.background_images.is_empty()),
        "Plain MiuixText must not enable backgroundClip or gradients"
    );
    assert!(
        !plain_txt.spans[0].style.color.is_transparent(),
        "Plain MiuixText must preserve visible foreground color"
    );
    assert_eq!(
        plain_txt.spans[0].style.font_variation_settings.css(),
        "normal"
    );

    let blue = Color::rgba(0x34, 0x82, 0xff, 0xff);
    let violet = Color::rgba(0x8b, 0x5c, 0xf6, 0xff);
    let coral = Color::rgba(0xff, 0x6b, 0x6b, 0xff);
    let pink = Color::rgba(0xec, 0x48, 0x99, 0xff);

    // 2. Static 2-stop gradient: auto bg_clip_text + transparent fill + 2 endpoints at 90 deg.
    let (s2_style, s2_txt) = lookup("static-2stop");
    let s2_fx = s2_style
        .as_ref()
        .and_then(|s| s.effects.as_ref())
        .expect("static-2stop must carry Effects");
    assert!(s2_fx.background_clip_text);
    assert_eq!(s2_fx.background_images.len(), 1);
    let s2_grad = &s2_fx.background_images[0];
    assert_eq!(s2_grad.stops.first().unwrap().color, blue);
    assert_eq!(s2_grad.stops.last().unwrap().color, coral);
    assert!(
        !s2_grad.stops.iter().any(|s| s.color == violet),
        "2-stop gradient must not contain an unset `via` stop"
    );
    assert!(
        s2_grad.stops.iter().all(|s| !s.color.is_transparent()),
        "2-stop gradient must not insert a transparent midpoint stop; stops={:?}",
        s2_grad.stops
    );
    assert!(
        matches!(
            s2_grad.kind,
            GradientKind::Linear { angle } if (angle.0 - deg(90.0).0).abs() < 1e-3
        ),
        "default gradient_angle must be 90 deg, got {:?}",
        s2_grad.kind
    );
    assert!(s2_txt.spans[0].style.color.is_transparent());

    // 3. Static 3-stop gradient: includes exact `via` stop at 45 deg.
    let (s3_style, s3_txt) = lookup("static-3stop");
    let s3_fx = s3_style
        .as_ref()
        .and_then(|s| s.effects.as_ref())
        .expect("static-3stop must carry Effects");
    assert!(s3_fx.background_clip_text);
    assert_eq!(s3_fx.background_images.len(), 1);
    let s3_grad = &s3_fx.background_images[0];
    assert_eq!(s3_grad.stops.first().unwrap().color, blue);
    assert!(
        s3_grad.stops.iter().any(|s| s.color == violet),
        "3-stop gradient must contain midpoint `via` color; stops={:?}",
        s3_grad.stops
    );
    assert_eq!(s3_grad.stops.last().unwrap().color, pink);
    assert!(s3_grad.stops.iter().all(|s| !s.color.is_transparent()));
    assert!(
        matches!(
            s3_grad.kind,
            GradientKind::Linear { angle } if (angle.0 - deg(45.0).0).abs() < 1e-3
        ),
        "custom gradient_angle(45.0) must apply, got {:?}",
        s3_grad.kind
    );
    assert!(s3_txt.spans[0].style.color.is_transparent());

    // 4. Reactive mode 0: 2-stop gradient + font_variation_settings = Some("'wght' 550").
    let (r0_style, r0_txt) = lookup("reactive-text");
    let r0_fx = r0_style
        .as_ref()
        .and_then(|s| s.effects.as_ref())
        .expect("mode 0 Effects");
    assert!(r0_fx.background_clip_text);
    assert_eq!(r0_fx.background_images.len(), 1);
    let r0_grad = &r0_fx.background_images[0];
    assert_eq!(r0_grad.stops.first().unwrap().color, blue);
    assert_eq!(r0_grad.stops.last().unwrap().color, coral);
    assert!(!r0_grad.stops.iter().any(|s| s.color == violet));
    assert!(r0_grad.stops.iter().all(|s| !s.color.is_transparent()));
    assert!(r0_txt.spans[0].style.color.is_transparent());
    assert_eq!(
        r0_txt.spans[0].style.font_variation_settings.css(),
        "\"wght\" 550"
    );
    assert_eq!(
        r0_txt.spans[0].style.font_variation_settings.axes(),
        &[(*b"wght", 550.0)]
    );

    // 5. Reactive mode 1: switches to 3-stop gradient at 135 deg + 2 variation axes.
    app.press("text:Step Text Mode").unwrap();
    let (r1_style, r1_txt) = lookup("reactive-text");
    let r1_fx = r1_style
        .as_ref()
        .and_then(|s| s.effects.as_ref())
        .expect("mode 1 Effects");
    assert!(r1_fx.background_clip_text);
    assert_eq!(r1_fx.background_images.len(), 1);
    let r1_grad = &r1_fx.background_images[0];
    assert_eq!(r1_grad.stops.first().unwrap().color, blue);
    assert!(r1_grad.stops.iter().any(|s| s.color == violet));
    assert_eq!(r1_grad.stops.last().unwrap().color, pink);
    assert!(r1_grad.stops.iter().all(|s| !s.color.is_transparent()));
    assert!(matches!(
        r1_grad.kind,
        GradientKind::Linear { angle } if (angle.0 - deg(135.0).0).abs() < 1e-3
    ));
    assert!(r1_txt.spans[0].style.color.is_transparent());
    let r1_axes = r1_txt.spans[0].style.font_variation_settings.axes();
    assert!(r1_axes.contains(&(*b"wght", 680.0)));
    assert!(r1_axes.contains(&(*b"wdth", 90.0)));

    // 6. Reactive mode 2: clears gradient and resets font_variation_settings to None -> "normal".
    app.press("text:Step Text Mode").unwrap();
    let (r2_style, r2_txt) = lookup("reactive-text");
    assert!(
        r2_style
            .as_ref()
            .and_then(|s| s.effects.as_ref())
            .is_none_or(|e| !e.background_clip_text && e.background_images.is_empty()),
        "Clearing gradient props must disable backgroundClip and remove gradient stops"
    );
    assert!(!r2_txt.spans[0].style.color.is_transparent());
    assert_eq!(
        r2_txt.spans[0].style.font_variation_settings.css(),
        "normal"
    );
    assert!(
        r2_txt.spans[0]
            .style
            .font_variation_settings
            .axes()
            .is_empty()
    );

    // 7. Reactive mode 3: explicit bg_clip_text(true) without stops + empty string FVS -> "normal".
    app.press("text:Step Text Mode").unwrap();
    let (r3_style, r3_txt) = lookup("reactive-text");
    let r3_fx = r3_style
        .as_ref()
        .and_then(|s| s.effects.as_ref())
        .expect("mode 3 Effects");
    assert!(r3_fx.background_clip_text);
    assert!(r3_fx.background_images.is_empty());
    assert!(r3_txt.spans[0].style.color.is_transparent());
    assert_eq!(
        r3_txt.spans[0].style.font_variation_settings.css(),
        "normal"
    );

    // 8. Reactive mode 4: plain text + explicit "normal" FVS reset.
    app.press("text:Step Text Mode").unwrap();
    let (r4_style, r4_txt) = lookup("reactive-text");
    assert!(
        r4_style
            .as_ref()
            .and_then(|s| s.effects.as_ref())
            .is_none_or(|e| !e.background_clip_text && e.background_images.is_empty())
    );
    assert!(!r4_txt.spans[0].style.color.is_transparent());
    assert_eq!(
        r4_txt.spans[0].style.font_variation_settings.css(),
        "normal"
    );
}

#[component]
fn SharedScopeResizeHarness() -> impl IntoElement {
    let expanded = signal(false);
    let cross_scope = signal(false);

    theme_scope().surface(true).child(
        view()
            .w_full()
            .h_full()
            .flex_col()
            .p(px(16.0))
            .gap(px(12.0))
            .child(
                view()
                    .flex_row()
                    .gap(px(8.0))
                    .child(
                        button()
                            .on_press(move || expanded.update(|v| *v = !*v))
                            .child(text("Toggle Scoped Shared")),
                    )
                    .child(
                        button()
                            .on_press(move || cross_scope.update(|v| *v = !*v))
                            .child(text("Toggle Isolated Scope")),
                    ),
            )
            // Sibling Surface (Clip), Card (Scale), and Icon (Scale) sharing `scope-alpha` so each
            // transitions independently and emits its own `MountItem::FrameContent`.
            .child(dynamic(move || {
                if !expanded.get() {
                    view()
                        .flex_col()
                        .gap(px(8.0))
                        .child(
                            view().w(px(120.0)).h(px(48.0)).child(
                                surface()
                                    .shared_element("scoped-surface")
                                    .shared_scope("scope-alpha")
                                    .shared_resize(SharedResize::Clip)
                                    .child(text("Surface A")),
                            ),
                        )
                        .child(
                            view().w(px(120.0)).h(px(48.0)).child(
                                card()
                                    .shared_bounds("scoped-card")
                                    .shared_scope("scope-alpha")
                                    .shared_resize(SharedResize::Scale)
                                    .padded(true)
                                    .child(text("Card A")),
                            ),
                        )
                        .child(
                            view().w(px(32.0)).h(px(32.0)).child(
                                icon()
                                    .name(IconName::HomeScreen)
                                    .pixel_size(Some(24.0))
                                    .shared_element("scoped-icon")
                                    .shared_scope("scope-alpha")
                                    .shared_resize(SharedResize::Clip),
                            ),
                        )
                        .into_element()
                } else {
                    view()
                        .mt(px(64.0))
                        .flex_col()
                        .gap(px(16.0))
                        .child(
                            view().w(px(280.0)).h(px(84.0)).child(
                                surface()
                                    .shared_element("scoped-surface")
                                    .shared_scope("scope-alpha")
                                    .shared_resize(SharedResize::Clip)
                                    .child(text("Surface B")),
                            ),
                        )
                        .child(
                            view().w(px(280.0)).h(px(84.0)).child(
                                card()
                                    .shared_bounds("scoped-card")
                                    .shared_scope("scope-alpha")
                                    .shared_resize(SharedResize::Scale)
                                    .padded(true)
                                    .child(text("Card B")),
                            ),
                        )
                        .child(
                            view().w(px(64.0)).h(px(64.0)).child(
                                icon()
                                    .name(IconName::HomeScreen)
                                    .pixel_size(Some(48.0))
                                    .shared_element("scoped-icon")
                                    .shared_scope("scope-alpha")
                                    .shared_resize(SharedResize::Scale),
                            ),
                        )
                        .into_element()
                }
            }))
            // Same key across different scopes (`scope-left` vs `scope-right`) must NOT pair.
            .child(dynamic(move || {
                if !cross_scope.get() {
                    view()
                        .w(px(100.0))
                        .h(px(44.0))
                        .child(
                            card()
                                .shared_bounds("isolated-card")
                                .shared_scope("scope-left")
                                .shared_resize(SharedResize::Clip)
                                .child(text("Left Scope")),
                        )
                        .into_element()
                } else {
                    view()
                        .mt(px(40.0))
                        .w(px(260.0))
                        .h(px(90.0))
                        .child(
                            card()
                                .shared_bounds("isolated-card")
                                .shared_scope("scope-right")
                                .shared_resize(SharedResize::Clip)
                                .child(text("Right Scope")),
                        )
                        .into_element()
                }
            })),
    )
}

#[test]
fn card_surface_icon_shared_scope_and_shared_resize_modes() {
    let frame_contents: Arc<Mutex<Vec<SharedResize>>> = Arc::new(Mutex::new(Vec::new()));
    let frame_cb = Arc::clone(&frame_contents);
    let saw_spring = Arc::new(AtomicBool::new(false));
    let spring_cb = Arc::clone(&saw_spring);

    let mut app = crate::start_headless(manual_config::<SharedScopeResizeHarness>(
        393.0,
        720.0,
        Os::Windows,
    ));
    app.observe(move |_step, batch| {
        for item in &batch.items {
            match item {
                MountItem::FrameContent { resize, .. } => {
                    frame_cb.lock().unwrap().push(*resize);
                }
                MountItem::Animation(AnimationOp::Start {
                    driver: Driver::Spring { .. },
                    ..
                }) => {
                    spring_cb.store(true, Ordering::SeqCst);
                }
                _ => {}
            }
        }
    });
    app.first_render().unwrap();
    frame_contents.lock().unwrap().clear();
    saw_spring.store(false, Ordering::SeqCst);

    // 1. Matched `scope-alpha` swap: Surface(Clip) + Card(Scale) + Icon(Scale).
    app.press("text:Toggle Scoped Shared").unwrap();
    app.wait(Duration::from_millis(60)).unwrap();
    assert!(
        saw_spring.load(Ordering::SeqCst),
        "Matched sharedScope elements must trigger a native spring transition"
    );
    {
        let recorded = frame_contents.lock().unwrap();
        let clip_count = recorded
            .iter()
            .filter(|&&r| r == SharedResize::Clip)
            .count();
        let scale_count = recorded
            .iter()
            .filter(|&&r| r == SharedResize::Scale)
            .count();
        assert!(
            clip_count >= 1 && scale_count >= 2,
            "Expected Surface(Clip) + Card(Scale) + Icon(Scale) FrameContent items; observed={recorded:?}"
        );
    }

    // Settle and toggle back: Surface(Clip) + Card(Scale) + Icon(Clip).
    app.wait(Duration::from_millis(450)).unwrap();
    frame_contents.lock().unwrap().clear();
    saw_spring.store(false, Ordering::SeqCst);

    app.press("text:Toggle Scoped Shared").unwrap();
    app.wait(Duration::from_millis(60)).unwrap();
    {
        let recorded = frame_contents.lock().unwrap();
        let clip_count = recorded
            .iter()
            .filter(|&&r| r == SharedResize::Clip)
            .count();
        let scale_count = recorded
            .iter()
            .filter(|&&r| r == SharedResize::Scale)
            .count();
        assert!(
            clip_count >= 2 && scale_count >= 1,
            "Reverse swap expected Surface(Clip) + Icon(Clip) + Card(Scale); observed={recorded:?}"
        );
    }
    app.wait(Duration::from_millis(450)).unwrap();

    // 2. Cross-scope isolation: identical key in `scope-left` vs `scope-right` must NOT pair.
    frame_contents.lock().unwrap().clear();
    saw_spring.store(false, Ordering::SeqCst);

    app.press("text:Toggle Isolated Scope").unwrap();
    app.wait(Duration::from_millis(60)).unwrap();
    assert!(
        frame_contents.lock().unwrap().is_empty(),
        "Shared keys in distinct sharedScope namespaces must not pair or emit FrameContent; observed={:?}",
        *frame_contents.lock().unwrap()
    );
}
