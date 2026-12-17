//! Process-level headless motion tests verifying that `nsh-miuix` animations run
//! on real `nsh-core` 0.8.1 native physics (`AnimatedValue`, `Spring`, `Presence`,
//! `LayoutTransition`, `View::follow`, and infinite `Composite::Loop` keyframes)
//! — not static instant cuts.

use std::{
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};

use nsh_core::{
    MountItem, Size as Viewport,
    animation::{AnimationOp, Composite, Driver, Graph},
    platform::Os,
    prelude::*,
    time::Clock,
};
use nsh_engine::{ColorScheme, EngineConfig, Environment};
use nsh_miuix::{
    BadgeVariant, COLOR_SLIDER_THUMB_SIZE, CardPressFeedback, CardShape, DropdownGroup,
    DropdownPreferenceEvent, FabPosition, FloatingToolbarOrientation, FloatingToolbarPosition,
    GlassNavItem, IconName, MorphTriggerEvent, NavTransitionStyle, PagerGestureMode,
    ProgressVariant, SelectItem, SelectValue, SnackbarVariant, SpinnerGroup, SpinnerItem,
    SpinnerMode, SpinnerPreferenceEvent, TabRowVariant, ToastItem, arrow_preference, badge,
    basic_component, bg_effect_frame_count, bg_effect_surface, bottom_sheet, button, card,
    checkbox, collapsible, color_palette, color_picker, color_slider_thumb_center,
    color_slider_value_at, dialog, dropdown_menu, dropdown_menu_item, dropdown_menu_separator,
    dropdown_menu_sub, dropdown_menu_sub_trigger, dropdown_preference, floating_action_button,
    floating_toolbar,
    foundation::motion::{SpringChannel, SpringSpec, TimingChannel},
    glass_navigation_rail, icon_button, morph_overlay, morph_trigger, nav_stack, navigation_bar,
    navigation_bar_item, navigation_rail, navigation_rail_item, number_picker, overscroll_damped,
    progress_indicator, reset_scroll_end_haptic_count, rich_tooltip, scaffold, scroll_area,
    scroll_end_haptic_count, scroll_sync, search_bar, slider, spinner_preference, switch,
    switch_preference, tab, tab_deck, tab_pane, tab_row, text_field, theme, theme_scope, toaster,
    top_app_bar, top_navigation_capsule,
};
use nsh_testing::Headless;

#[derive(Default)]
struct RecordedBatch {
    springs: Vec<(f32, f32)>, // (stiffness, to)
    timings: Vec<(f32, f32)>, // (duration_ms, to)
    infinite_loops: usize,
    layout_anims: usize,
    deletes: usize,
    raw_ops: Vec<AnimationOp>,
    item_debugs: Vec<String>,
}

fn start_with_observer<C: Component<Props = ()>>(
    w: f32,
    h: f32,
) -> (crate::TestApp, Arc<Mutex<Vec<RecordedBatch>>>) {
    start_with_observer_mode::<C>(w, h, false)
}

fn start_exclusive_with_observer<C: Component<Props = ()>>(
    w: f32,
    h: f32,
) -> (crate::TestApp, Arc<Mutex<Vec<RecordedBatch>>>) {
    start_with_observer_mode::<C>(w, h, true)
}

fn start_with_observer_mode<C: Component<Props = ()>>(
    w: f32,
    h: f32,
    exclusive: bool,
) -> (crate::TestApp, Arc<Mutex<Vec<RecordedBatch>>>) {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(w), px(h)),
        environment: Environment {
            os: Os::Windows,
            color_scheme: ColorScheme::Light,
            ..Environment::default()
        },
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.clock = Clock::manual(SystemTime::UNIX_EPOCH);
    let mut app = if exclusive {
        crate::start_exclusive_headless(config)
    } else {
        crate::start_headless(config)
    };

    let log: Arc<Mutex<Vec<RecordedBatch>>> = Arc::new(Mutex::new(Vec::new()));
    let log_cb = Arc::clone(&log);
    app.observe(move |_step, batch| {
        let mut rec = RecordedBatch::default();
        for item in &batch.items {
            match item {
                MountItem::Animation(op) => {
                    rec.raw_ops.push(op.clone());
                    match op {
                        AnimationOp::Start {
                            driver: Driver::Spring { stiffness, to, .. },
                            ..
                        } => rec.springs.push((*stiffness, *to)),
                        AnimationOp::Start {
                            driver:
                                Driver::Timing {
                                    duration_ms, to, ..
                                },
                            ..
                        } => rec.timings.push((*duration_ms, *to)),
                        AnimationOp::StartComposite { spec, .. } => {
                            if contains_infinite_loop(spec) {
                                rec.infinite_loops += 1;
                            } else {
                                rec.springs.push((0.0, 1.0));
                            }
                        }
                        _ => {}
                    }
                }
                MountItem::LayoutAnimation(_) => rec.layout_anims += 1,
                MountItem::Delete { .. } => rec.deletes += 1,
                other => rec.item_debugs.push(format!("{other:?}")),
            }
        }
        log_cb.lock().unwrap().push(rec);
    });

    app.first_render().unwrap();
    (app, log)
}

fn assert_exit_survived_before_delete(batches: &[RecordedBatch], label: &str) {
    let first_exit = batches
        .iter()
        .position(|b| {
            b.springs.iter().any(|(_, to)| *to == 0.0)
                || b.timings.iter().any(|(ms, to)| *ms >= 80.0 && *to == 0.0)
        })
        .unwrap_or_else(|| panic!("{label}: expected exit animation to 0.0"));
    let first_del = batches
        .iter()
        .position(|b| b.deletes > 0)
        .unwrap_or_else(|| panic!("{label}: expected exiting subtree to unmount after animation"));
    assert!(
        first_exit < first_del,
        "{label}: exiting view deleted in batch {first_del} before/with exit animation batch {first_exit}"
    );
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

// ── 1. Presence Exit Survival: NavStack, TabDeck, Dialog, Collapsible, SearchBar, Toaster ──

#[component]
fn PresenceHarness() -> impl IntoElement {
    let pushed = signal(false);
    let active_tab = signal(SharedString::from("home"));
    let dlg_open = signal(false);
    let collapsed_open = signal(true);
    let search_expanded = signal(false);
    let toasts = signal(Vec::<ToastItem>::new());

    let deck = tab_deck()
        .active(move || active_tab.get())
        .child(
            tab_pane().value("home").child(
                view()
                    .flex_col()
                    .gap(px(8.0))
                    .p(px(12.0))
                    .child(text("Base Home Content"))
                    .child(
                        button()
                            .on_press(move || pushed.set(true))
                            .child(text("Push Subpage")),
                    )
                    .child(
                        button()
                            .on_press(move || active_tab.set("settings".into()))
                            .child(text("Switch Tab")),
                    )
                    .child(
                        button()
                            .on_press(move || dlg_open.set(true))
                            .child(text("Open Modal")),
                    )
                    .child(
                        button()
                            .on_press(move || collapsed_open.update(|v| *v = !*v))
                            .child(text("Toggle Panel")),
                    )
                    .child(
                        collapsible().open(move || collapsed_open.get()).child(
                            view()
                                .test_id("collapsible-body")
                                .child(text("Expandable Details")),
                        ),
                    )
                    .child(
                        search_bar()
                            .expanded(move || Some(search_expanded.get()))
                            .on_expanded_change(move |e: &bool| search_expanded.set(*e))
                            .child(view().test_id("search-suggestions").child(text("Result A"))),
                    )
                    .child(
                        button()
                            .on_press(move || search_expanded.set(true))
                            .child(text("Expand Search")),
                    )
                    .child(
                        button()
                            .on_press(move || {
                                toasts.set(vec![ToastItem {
                                    id: "t1".into(),
                                    message: "Queued Notice".into(),
                                    dismissible: true,
                                    ..Default::default()
                                }]);
                            })
                            .child(text("Push Toast")),
                    ),
            ),
        )
        .child(
            tab_pane()
                .value("settings")
                .child(view().p(px(12.0)).child(text("Settings Tab Content"))),
        );

    view()
        .w_full()
        .h_full()
        .flex_col()
        .child(
            nav_stack().open(move || pushed.get()).base(deck).child(
                view()
                    .p(px(16.0))
                    .gap(px(12.0))
                    .child(text("Secondary Detail Page"))
                    .child(
                        button()
                            .on_press(move || pushed.set(false))
                            .child(text("Pop Subpage")),
                    ),
            ),
        )
        .child(
            dialog()
                .open(move || dlg_open.get())
                .title(Some(SharedString::from("Confirm Motion")))
                .cancel_text(Some(SharedString::from("Cancel")))
                .on_open_change(move |o: &bool| dlg_open.set(*o)),
        )
        .child(
            toaster()
                .items(move || toasts.get())
                .on_dismiss(move |id: &SharedString| {
                    toasts.update(|list| list.retain(|it| &it.id != id));
                }),
        )
}

#[test]
fn presence_keeps_exiting_nodes_alive_through_exit_animation_across_components() {
    let (mut app, log) = start_with_observer::<PresenceHarness>(1024.0, 800.0);

    // 1. NavStack Push -> dual-layer springs (subpage slide + base parallax + scrim)
    log.lock().unwrap().clear();
    app.press("text:Push Subpage").unwrap();
    app.wait_for("text:Secondary Detail Page").unwrap();
    {
        let batches = log.lock().unwrap();
        let spring_count: usize = batches.iter().map(|b| b.springs.len()).sum();
        assert!(
            spring_count >= 3,
            "NavStack Push must drive subpage slide + base parallax + scrim springs, got {spring_count}"
        );
    }

    // NavStack Pop -> first commit emits exit springs WITHOUT deleting the subpage in the same batch!
    log.lock().unwrap().clear();
    app.press("text:Pop Subpage").unwrap();
    app.wait_for("text:Base Home Content").unwrap();
    {
        let batches = log.lock().unwrap();
        let first_exit_idx = batches
            .iter()
            .position(|b| !b.springs.is_empty())
            .expect("NavStack Pop must emit exit springs");
        let first_delete_idx = batches
            .iter()
            .position(|b| b.deletes > 0)
            .expect("NavStack Pop must eventually unmount exiting subpage");
        assert!(
            first_exit_idx < first_delete_idx,
            "NavStack subpage was deleted in batch {first_delete_idx} before/with exit spring batch {first_exit_idx}!"
        );
    }

    // 2. Dialog Open & Close -> Presence keeps Dialog mounted during 200ms exit timing
    app.press("text:Open Modal").unwrap();
    app.wait_for("text:Confirm Motion").unwrap();
    log.lock().unwrap().clear();
    app.press("text:Cancel").unwrap();
    {
        let batches = log.lock().unwrap();
        let first_exit_timing = batches
            .iter()
            .position(|b| b.timings.iter().any(|(ms, to)| *ms >= 100.0 && *to == 0.0))
            .expect("Dialog close must emit exit timing animation");
        let first_delete = batches
            .iter()
            .position(|b| b.deletes > 0)
            .expect("Dialog must unmount after exit animation finishes");
        assert!(
            first_exit_timing < first_delete,
            "Dialog unmounted before exit timing animation started ({first_exit_timing} vs {first_delete})"
        );
    }

    // 3. Collapsible collapse -> emits LayoutAnimation + exit spring before deleting body
    log.lock().unwrap().clear();
    app.press("text:Toggle Panel").unwrap();
    {
        let batches = log.lock().unwrap();
        let has_layout = batches.iter().any(|b| b.layout_anims > 0);
        let first_exit = batches
            .iter()
            .position(|b| b.springs.iter().any(|(_, to)| *to == 0.0))
            .expect("Collapsible close must emit spring to 0.0");
        let first_del = batches
            .iter()
            .position(|b| b.deletes > 0)
            .expect("Collapsible must unmount after spring finishes");
        assert!(has_layout, "Collapsible must emit LayoutAnimation");
        assert!(
            first_exit < first_del,
            "Collapsible deleted before exit spring ({first_exit} vs {first_del})"
        );
    }

    // 4. SearchBar expand & Cancel -> Cancel button & results animate smoothly via Presence
    app.press("text:Expand Search").unwrap();
    app.wait_for("text:Cancel").unwrap();
    log.lock().unwrap().clear();
    app.press("text:Cancel").unwrap();
    {
        let batches = log.lock().unwrap();
        let has_layout = batches.iter().any(|b| b.layout_anims > 0);
        let first_exit = batches
            .iter()
            .position(|b| b.springs.iter().any(|(_, to)| *to == 0.0))
            .expect("SearchBar Cancel must emit spring exit");
        let first_del = batches
            .iter()
            .position(|b| b.deletes > 0)
            .expect("SearchBar Cancel must unmount after exit spring");
        assert!(has_layout, "SearchBar Cancel must animate layout expansion");
        assert!(
            first_exit < first_del,
            "SearchBar deleted Cancel/results before exit animation"
        );
    }

    // 5. Toaster push & dismiss -> Presence keeps toast alive through exit animation + LayoutAnimation
    app.press("text:Push Toast").unwrap();
    app.wait_for("text:Queued Notice").unwrap();
    log.lock().unwrap().clear();
    app.press("label:Dismiss").unwrap();
    {
        let batches = log.lock().unwrap();
        let first_exit = batches
            .iter()
            .position(|b| b.springs.iter().any(|(_, to)| *to == 0.0))
            .expect("Toaster dismiss must run exit spring animation");
        let first_del = batches
            .iter()
            .position(|b| b.deletes > 0)
            .expect("Toaster must unmount dismissed toast after exit animation");
        assert!(
            first_exit < first_del,
            "Toaster deleted toast before exit animation ({first_exit} vs {first_del})"
        );
    }

    // 6. TabDeck directional crossfade -> exiting Home tab stays alive while Settings enters
    log.lock().unwrap().clear();
    app.press("text:Switch Tab").unwrap();
    app.wait_for("text:Settings Tab Content").unwrap();
    {
        let batches = log.lock().unwrap();
        let first_fade = batches
            .iter()
            .position(|b| !b.timings.is_empty() || !b.springs.is_empty())
            .expect("TabDeck switch must emit crossfade + spring animations");
        let first_del = batches
            .iter()
            .position(|b| b.deletes > 0)
            .expect("Exited TabPane must unmount after crossfade completes");
        assert!(
            first_fade < first_del,
            "TabDeck unmounted previous tab before crossfade ({first_fade} vs {first_del})"
        );
    }
}

// ── 2. Continuous Frame Progression: InfiniteProgressIndicator & Indeterminate Linear ──

#[component]
fn ProgressHarness() -> impl IntoElement {
    view()
        .w(px(320.0))
        .p(px(16.0))
        .gap(px(16.0))
        .child(progress_indicator().variant(ProgressVariant::Infinite))
        .child(
            progress_indicator()
                .variant(ProgressVariant::Linear)
                .indeterminate(true),
        )
}

#[test]
fn progress_indicators_run_continuous_infinite_loops_that_advance_every_frame() {
    let (mut app, log) = start_with_observer::<ProgressHarness>(400.0, 240.0);

    // Collect every AnimationOp emitted during mount and replay them on a real `nsh_core::animation::Graph`
    // to verify exact frame-by-frame angle & shuttle position progression!
    let ops: Vec<AnimationOp> = log
        .lock()
        .unwrap()
        .iter()
        .flat_map(|b| b.raw_ops.clone())
        .collect();
    let infinite_count: usize = log.lock().unwrap().iter().map(|b| b.infinite_loops).sum();
    assert!(
        infinite_count >= 3,
        "Expected infinite loops for InfiniteProgressIndicator orbit + dual Linear shuttles, got {infinite_count}"
    );

    let mut graph = Graph::default();
    let mut finished = Vec::new();
    let mut loop_nodes = Vec::new();
    for op in &ops {
        if let AnimationOp::StartComposite { spec, .. } = op
            && contains_infinite_loop(spec)
        {
            collect_run_nodes(spec, &mut loop_nodes);
        }
        graph.apply(op.clone(), &mut finished);
    }
    assert!(
        !loop_nodes.is_empty(),
        "Infinite composite loops must animate concrete value nodes"
    );

    // Step 0.0s -> 0.2s -> 0.4s (800ms orbit period => ~0° -> 90° -> 180°)
    let _ = graph.tick(0.0, &mut finished);
    let v0: Vec<f32> = loop_nodes
        .iter()
        .map(|&n| graph.value(n).unwrap_or(0.0))
        .collect();
    let _ = graph.tick(0.2, &mut finished);
    let v200: Vec<f32> = loop_nodes
        .iter()
        .map(|&n| graph.value(n).unwrap_or(0.0))
        .collect();
    let _ = graph.tick(0.4, &mut finished);
    let v400: Vec<f32> = loop_nodes
        .iter()
        .map(|&n| graph.value(n).unwrap_or(0.0))
        .collect();

    assert_ne!(
        v0, v200,
        "Infinite progress values did not advance after 200ms: {v0:?}"
    );
    assert_ne!(
        v200, v400,
        "Infinite progress values stalled between 200ms and 400ms: {v200:?}"
    );

    // Verify at least one orbiting node reached ~90° at 200ms and ~180° at 400ms (800ms period).
    let has_orbit_90 = v200.iter().any(|&v| (v - 90.0).abs() < 5.0);
    let has_orbit_180 = v400.iter().any(|&v| (v - 180.0).abs() < 5.0);
    assert!(
        has_orbit_90 && has_orbit_180,
        "InfiniteProgressIndicator orbit must sweep 0°->90°->180° across 0/200/400ms; got v200={v200:?}, v400={v400:?}"
    );

    // Also advance headless clock directly to ensure zero panics on live tick.
    app.run_for(Duration::from_millis(250)).unwrap();
}

fn collect_run_nodes(spec: &Composite, out: &mut Vec<u32>) {
    match spec {
        Composite::Run { node, .. } => {
            if !out.contains(node) {
                out.push(*node);
            }
        }
        Composite::Loop { child, .. } => collect_run_nodes(child, out),
        Composite::Sequence(v) | Composite::Parallel { children: v, .. } => {
            for c in v {
                collect_run_nodes(c, out);
            }
        }
        Composite::Delay(_) => {}
    }
}

// ── 3. Controls, Physical Wheel, Magnetic Slider, Rail Collapse, TabRow Follow, TopAppBar ──

#[component]
fn ControlsMotionHarness() -> impl IntoElement {
    let sw = signal(false);
    let cb = signal(false);
    let picker = signal(5_i32);
    let sl = signal(0.0_f64);
    let tab_val = signal(SharedString::from("a"));
    let rail_collapsed = signal(false);
    let scroll_y = signal(0.0_f32);
    let nav_idx = signal(0_u32);
    let tf_val = signal(SharedString::default());
    let sink_hits = signal(0_u32);

    view()
        .w_full()
        .h_full()
        .flex_row()
        .child(
            navigation_rail()
                .collapsed(move || rail_collapsed.get())
                .glass(true)
                .child(
                    navigation_rail_item()
                        .label("One")
                        .icon(Some(IconName::HomeScreen))
                        .selected(move || nav_idx.get() == 0)
                        .on_press(move || nav_idx.set(0)),
                )
                .child(
                    navigation_rail_item()
                        .label("Two")
                        .icon(Some(IconName::AppSettings))
                        .selected(move || nav_idx.get() == 1)
                        .on_press(move || nav_idx.set(1)),
                ),
        )
        .child(
            view()
                .flex_1()
                .flex_col()
                .gap(px(10.0))
                .p(px(12.0))
                .child(
                    top_app_bar()
                        .title("Motion")
                        .large(true)
                        .scroll_offset(move || scroll_y.get()),
                )
                .child(
                    view()
                        .flex_row()
                        .gap(px(8.0))
                        .child(
                            switch()
                                .checked(move || sw.get())
                                .accessibility_label("Motion Switch")
                                .on_change(move |v: &bool| sw.set(*v)),
                        )
                        .child(
                            checkbox()
                                .checked(move || cb.get())
                                .accessibility_label("Motion Checkbox")
                                .on_change(move |v: &bool| cb.set(*v)),
                        )
                        .child(
                            button()
                                .on_press(move || rail_collapsed.update(|v| *v = !*v))
                                .child(text("Collapse Rail")),
                        )
                        .child(
                            button()
                                .on_press(move || scroll_y.set(42.0))
                                .child(text("Scroll Header")),
                        )
                        .child(
                            button()
                                .on_press(move || sl.set(50.0))
                                .child(text("Snap Slider")),
                        ),
                )
                .child(
                    tab_row()
                        .value(move || tab_val.get())
                        .on_change(move |v: &SharedString| tab_val.set(v.clone()))
                        .child(tab().value("a").child(text("Alpha")))
                        .child(tab().value("b").child(text("Beta"))),
                )
                .child(
                    text_field()
                        .label(Some(SharedString::from("Floating Title")))
                        .value(move || Some(tf_val.get()))
                        .on_change(move |v: &SharedString| tf_val.set(v.clone())),
                )
                .child(
                    slider()
                        .value(move || Some(sl.get()))
                        .min(0.0)
                        .max(100.0)
                        .key_points(vec![0.0, 25.0, 50.0, 75.0, 100.0])
                        .show_key_points(true)
                        .accessibility_label("Magnet Slider")
                        .on_change(move |v: &f64| sl.set(*v)),
                )
                .child(
                    view()
                        .flex_row()
                        .gap(px(12.0))
                        .child(
                            number_picker()
                                .value(move || Some(picker.get()))
                                .min(0)
                                .max(12)
                                .on_change(move |v: &i32| picker.set(*v)),
                        )
                        .child(
                            card()
                                .padded(true)
                                .press_feedback(CardPressFeedback::Tilt)
                                .on_press(move || sink_hits.update(|n| *n += 1))
                                .child(text(move || format!("Tilt Card {}", sink_hits.get()))),
                        ),
                )
                .child(
                    navigation_bar()
                        .floating(true)
                        .glass(true)
                        .child(
                            navigation_bar_item()
                                .label("NavA")
                                .icon(Some(IconName::HomeScreen))
                                .selected(move || nav_idx.get() == 0)
                                .on_press(move || nav_idx.set(0)),
                        )
                        .child(
                            navigation_bar_item()
                                .label("NavB")
                                .icon(Some(IconName::Photos))
                                .selected(move || nav_idx.get() == 1)
                                .on_press(move || nav_idx.set(1)),
                        ),
                ),
        )
}

#[test]
fn native_springs_fire_for_switch_checkbox_slider_picker_rail_tab_textfield_topappbar_and_tilt() {
    let (mut app, log) = start_with_observer::<ControlsMotionHarness>(1100.0, 860.0);

    // 1. Switch toggle emits `folmeSpring(0.60, 0.346)` (~329.8 stiffness) + track color spring
    log.lock().unwrap().clear();
    app.press("label:Motion Switch").unwrap();
    {
        let batches = log.lock().unwrap();
        let has_switch_spring = batches
            .iter()
            .flat_map(|b| &b.springs)
            .any(|(k, to)| (*k - 329.76).abs() < 5.0 && (*to - 1.0).abs() < 0.01);
        assert!(
            has_switch_spring,
            "Switch must animate thumb with folmeSpring(0.60, 0.346)"
        );
    }

    // 2. Checkbox toggle emits circle pulse + Presence checkmark spring
    log.lock().unwrap().clear();
    app.press("label:Motion Checkbox").unwrap();
    {
        let batches = log.lock().unwrap();
        let has_mark_spring = batches.iter().any(|b| !b.springs.is_empty());
        assert!(
            has_mark_spring,
            "Checkbox toggle must drive native spring animations"
        );
    }

    // 3. NumberPicker step emits `wheel_snap` (`spring(1.0, 400.0)`) settling to 0.0
    log.lock().unwrap().clear();
    app.press("label:Increase").unwrap();
    {
        let batches = log.lock().unwrap();
        let has_wheel_spring = batches
            .iter()
            .flat_map(|b| &b.springs)
            .any(|(k, to)| (*k - 400.0).abs() < 1.0 && to.abs() < 0.01);
        assert!(
            has_wheel_spring,
            "NumberPicker must settle continuous drum offset with spring(1.0, 400.0)"
        );
    }

    // 4. Slider magnetic/tap jump emits `slider_settle` (`spring(0.96, 322.0)`)
    log.lock().unwrap().clear();
    app.press("text:Snap Slider").unwrap();
    {
        let batches = log.lock().unwrap();
        let has_slider_spring = batches
            .iter()
            .flat_map(|b| &b.springs)
            .any(|(k, _)| (*k - 322.0).abs() < 1.0);
        assert!(
            has_slider_spring,
            "Slider snap jump must glide with spring(0.96, 322.0)"
        );
    }

    // 5. NavigationRail collapse emits LayoutAnimation + `folmeSpring(1.0, 0.35)` (~322.27)
    log.lock().unwrap().clear();
    app.press("text:Collapse Rail").unwrap();
    {
        let batches = log.lock().unwrap();
        let has_layout = batches.iter().any(|b| b.layout_anims > 0);
        let has_rail_spring = batches
            .iter()
            .flat_map(|b| &b.springs)
            .any(|(k, _)| (*k - 322.27).abs() < 5.0);
        assert!(
            has_layout && has_rail_spring,
            "NavigationRail collapse must animate layout width + label spring"
        );
    }

    // 6. TabRow switch emits `.follow()` LayoutAnimation + liquid pill stretch
    log.lock().unwrap().clear();
    app.press("text:Beta").unwrap();
    {
        let batches = log.lock().unwrap();
        let has_follow_layout = batches.iter().any(|b| b.layout_anims > 0);
        assert!(
            has_follow_layout,
            "TabRow indicator must slide via View::follow LayoutAnimation"
        );
    }

    // 7. GlassNavigationBar switch emits `.follow()` LayoutAnimation + liquid capsule stretch
    log.lock().unwrap().clear();
    app.press("label:NavB").unwrap();
    {
        let batches = log.lock().unwrap();
        let has_follow_layout = batches.iter().any(|b| b.layout_anims > 0);
        assert!(
            has_follow_layout,
            "GlassNavigationBar pill must slide via View::follow LayoutAnimation"
        );
    }

    // 8. TopAppBar scroll offset emits damped spring follow + 1/3 small-title enter spring
    log.lock().unwrap().clear();
    app.press("text:Scroll Header").unwrap();
    {
        let batches = log.lock().unwrap();
        let spring_count: usize = batches.iter().map(|b| b.springs.len()).sum();
        assert!(
            spring_count >= 2,
            "TopAppBar scroll must drive damped collapse spring + independent small-title spring, got {spring_count}"
        );
    }

    // 9. TextField input triggers floating-label spring (`spring(1.0, 1500.0)`)
    log.lock().unwrap().clear();
    app.type_text("label:Floating Title", "Hi").unwrap();
    {
        let batches = log.lock().unwrap();
        let has_tf_spring = batches
            .iter()
            .flat_map(|b| &b.springs)
            .any(|(k, _)| (*k - 1500.0).abs() < 1.0);
        assert!(
            has_tf_spring,
            "TextField floating label must animate with spring(1.0, 1500.0)"
        );
    }

    // 10. Tilt Card press emits `press_tilt` (`spring(0.60, 400.0)`) and registers click
    log.lock().unwrap().clear();
    app.press("text:Tilt Card 0").unwrap();
    app.wait_for("text:Tilt Card 1").unwrap();
    {
        let batches = log.lock().unwrap();
        let has_tilt_spring = batches
            .iter()
            .flat_map(|b| &b.springs)
            .any(|(k, _)| (*k - 400.0).abs() < 1.0);
        assert!(
            has_tilt_spring,
            "Tilt Card must drive quadrant tilt with spring(0.60, 400.0)"
        );
    }
}

// ── 4. Phase 7: In-Place Cascading Menu, Top Floating Glass Capsule, MorphOverlay & OverScroll ──

#[component]
fn Phase7Harness() -> impl IntoElement {
    let sidebar_hidden = signal(false);
    let active_tab = signal(SharedString::from("home"));
    let view_mode = signal(SharedString::from("group"));
    let morph_open = signal(false);
    let anchor = signal((40.0_f32, 120.0_f32, 80.0_f32, 72.0_f32));

    scaffold()
        .show_navigation_rail(move || !sidebar_hidden.get())
        .show_top_capsule(move || sidebar_hidden.get())
        .show_bottom_bar(false)
        .navigation_rail(
            navigation_rail()
                .glass(true)
                .header(
                    icon_button()
                        .icon(Some(IconName::SidebarCollapse))
                        .accessibility_label(Some("Toggle Sidebar".into()))
                        .on_press(move || sidebar_hidden.set(true)),
                )
                .child(
                    navigation_rail_item()
                        .label("Home")
                        .icon(Some(IconName::HomeScreen))
                        .selected(move || active_tab.get().as_str() == "home")
                        .on_press(move || active_tab.set("home".into())),
                )
                .child(
                    navigation_rail_item()
                        .label("Icon")
                        .icon(Some(IconName::Photos))
                        .selected(move || active_tab.get().as_str() == "icon")
                        .on_press(move || active_tab.set("icon".into())),
                ),
        )
        .top_capsule(
            top_navigation_capsule()
                .leading(
                    icon_button()
                        .icon(Some(IconName::SidebarExpand))
                        .accessibility_label(Some("Show Sidebar".into()))
                        .on_press(move || sidebar_hidden.set(false)),
                )
                .child(
                    navigation_rail_item()
                        .label("CapsuleHome")
                        .selected(move || active_tab.get().as_str() == "home")
                        .on_press(move || active_tab.set("home".into())),
                )
                .child(
                    navigation_rail_item()
                        .label("CapsuleIcon")
                        .selected(move || active_tab.get().as_str() == "icon")
                        .on_press(move || active_tab.set("icon".into())),
                ),
        )
        .child(
            scroll_sync()
                .child(
                    top_app_bar()
                        .title("Phase7")
                        .hide_title(move || sidebar_hidden.get())
                        .actions(
                            dropdown_menu()
                                .align(Align::End)
                                .trigger(
                                    icon_button()
                                        .icon(Some(IconName::Tune))
                                        .accessibility_label(Some("Options".into())),
                                )
                                .child(
                                    dropdown_menu_item()
                                        .checked(Some(true))
                                        .child(text("Sort by capture date")),
                                )
                                .child(dropdown_menu_separator())
                                .child(
                                    dropdown_menu_sub()
                                        .trigger(
                                            dropdown_menu_sub_trigger().child(text("View mode")),
                                        )
                                        .child(
                                            dropdown_menu_item()
                                                .checked(move || {
                                                    Some(view_mode.get().as_str() == "group")
                                                })
                                                .on_select(move || view_mode.set("group".into()))
                                                .child(text("Group by date")),
                                        )
                                        .child(
                                            dropdown_menu_item()
                                                .checked(move || {
                                                    Some(view_mode.get().as_str() == "compact")
                                                })
                                                .on_select(move || view_mode.set("compact".into()))
                                                .child(text("Compact")),
                                        ),
                                ),
                        ),
                )
                .child(
                    scroll_area().child(
                        view()
                            .w_full()
                            .p(px(16.0))
                            .gap(px(12.0))
                            .child(text(move || {
                                format!("tab={} mode={}", active_tab.get(), view_mode.get())
                            }))
                            .child(
                                morph_trigger()
                                    .accessibility_label(Some("SampleIcon".into()))
                                    .on_press(move |ev: &MorphTriggerEvent| {
                                        if let MorphTriggerEvent::Press(x, y, w, h) = ev {
                                            anchor.set((*x, *y, *w, *h));
                                            morph_open.set(true);
                                        }
                                    })
                                    .child(view().p(px(12.0)).child(text("SampleIcon"))),
                            ),
                    ),
                )
                .child(
                    morph_overlay()
                        .open(move || morph_open.get())
                        .origin_x(move || anchor.get().0)
                        .origin_y(move || anchor.get().1)
                        .origin_width(move || anchor.get().2)
                        .origin_height(move || anchor.get().3)
                        .title(Some("SampleIcon Detail".into()))
                        .on_open_change(move |open: &bool| morph_open.set(*open))
                        .child(
                            button()
                                .on_press(move || morph_open.set(false))
                                .child(text("Close")),
                        ),
                ),
        )
}

#[test]
fn phase7_cascading_menu_top_capsule_and_morph_overlay() {
    let (mut app, log) = start_with_observer::<Phase7Harness>(1200.0, 800.0);

    // 1. Top-right IconButton opens Options menu and cascades View mode in-place
    log.lock().unwrap().clear();
    app.press("label:Options").unwrap();
    app.wait_for("text:Sort by capture date").unwrap();
    app.wait_for("text:View mode").unwrap();

    log.lock().unwrap().clear();
    app.press("text:View mode").unwrap();
    app.wait_for("text:Compact").unwrap();
    {
        let batches = log.lock().unwrap();
        assert!(
            batches.iter().any(|b| !b.springs.is_empty())
                && batches
                    .iter()
                    .any(|b| b.item_debugs.iter().any(|s| s.contains("Blur("))),
            "In-place cascading submenu must drive smooth spring height + element blur on the same frosted panel"
        );
    }
    app.press("text:Compact").unwrap();
    app.wait_for("text:tab=home mode=compact").unwrap();

    // 2. Hiding desktop sidebar slides rail out and drops down centered TopNavigationCapsule
    log.lock().unwrap().clear();
    app.press("label:Toggle Sidebar").unwrap();
    app.wait_for("label:Show Sidebar").unwrap();
    assert_exit_survived_before_delete(&log.lock().unwrap(), "Sidebar -> TopNavigationCapsule");

    // Switching tabs inside TopNavigationCapsule updates active destination
    app.press("label:CapsuleIcon").unwrap();
    app.wait_for("text:tab=icon mode=compact").unwrap();

    // Clicking Show Sidebar retracts TopNavigationCapsule and restores floating sidebar
    log.lock().unwrap().clear();
    app.press("label:Show Sidebar").unwrap();
    app.wait_for("label:Toggle Sidebar").unwrap();
    assert_exit_survived_before_delete(&log.lock().unwrap(), "TopNavigationCapsule -> Sidebar");

    // 3. MorphTrigger opens MorphOverlay and closing keeps card alive for return morph
    log.lock().unwrap().clear();
    app.press("label:SampleIcon").unwrap();
    app.wait_for("text:SampleIcon Detail").unwrap();
    {
        let batches = log.lock().unwrap();
        let spring_count: usize = batches.iter().map(|b| b.springs.len()).sum();
        assert!(
            spring_count >= 5,
            "MorphOverlay open must animate tx/ty/sx/sy/opacity springs, got {spring_count}"
        );
    }

    log.lock().unwrap().clear();
    app.press("text:Close").unwrap();
    assert_exit_survived_before_delete(&log.lock().unwrap(), "MorphOverlay reverse anchor morph");
}

#[test]
fn phase7_overscroll_cubic_damping_and_scroll_sync() {
    // Verify exact `OverScroll.kt:234-237` cubic formula: `damped(raw, range) = sign * (x - x² + x³/3) * range`
    assert_eq!(overscroll_damped(0.0, 900.0), 0.0);
    let max_pos = overscroll_damped(900.0, 900.0);
    assert!(
        (max_pos - 300.0).abs() < 0.01,
        "Max overscroll displacement must equal range / 3 (300.0), got {max_pos}"
    );
    let max_neg = overscroll_damped(-900.0, 900.0);
    assert!(
        (max_neg + 300.0).abs() < 0.01,
        "Negative overscroll must be antisymmetric (-300.0), got {max_neg}"
    );
    let mid = overscroll_damped(450.0, 900.0);
    assert!(
        mid > 0.0 && mid < max_pos,
        "Overscroll damping must grow monotonically: 0 < {mid} < {max_pos}"
    );
    // Clamping past range never exceeds range / 3
    let beyond = overscroll_damped(5000.0, 900.0);
    assert!((beyond - 300.0).abs() < 0.01);
}

// ── 5. Phase 8 Regression Suite: TabRow Labels, Submenu Reopen, Color Slider Bounds & Sidebar Slot ──

#[component]
fn Phase8RegressionHarness() -> impl IntoElement {
    let tab_val = signal(SharedString::from("t1"));
    let color_hex = signal(SharedString::from("#ff000000"));
    let sidebar_hidden = signal(false);
    let deck_tab = signal(SharedString::from("p1"));
    let mode = signal(SharedString::from("group"));

    scaffold()
        .show_navigation_rail(move || !sidebar_hidden.get())
        .show_top_capsule(move || sidebar_hidden.get())
        .show_bottom_bar(false)
        .navigation_rail(
            navigation_rail().glass(true).header(
                icon_button()
                    .icon(Some(IconName::SidebarCollapse))
                    .accessibility_label(Some("Hide Rail".into()))
                    .on_press(move || sidebar_hidden.set(true)),
            ),
        )
        .top_capsule(
            top_navigation_capsule().leading(
                icon_button()
                    .icon(Some(IconName::SidebarExpand))
                    .accessibility_label(Some("Restore Rail".into()))
                    .on_press(move || sidebar_hidden.set(false)),
            ),
        )
        .child(
            tab_deck()
                .active(move || deck_tab.get())
                .snap(move || !sidebar_hidden.get())
                .child(
                    tab_pane().value("p1").child(
                        view()
                            .w_full()
                            .p(px(16.0))
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                tab_row()
                                    .value(move || tab_val.get())
                                    .on_change(move |v: &SharedString| tab_val.set(v.clone()))
                                    .child(tab().value("t1").child(text("Tab Alpha")))
                                    .child(tab().value("t2").child(text("Tab Beta"))),
                            )
                            .child(
                                dropdown_menu()
                                    .align(Align::End)
                                    .trigger(
                                        button()
                                            .accessibility_label(Some("CascadeTrigger".into()))
                                            .child(text("CascadeTrigger")),
                                    )
                                    .child(dropdown_menu_item().child(text("Primary Item")))
                                    .child(
                                        dropdown_menu_sub()
                                            .trigger(
                                                dropdown_menu_sub_trigger()
                                                    .child(text("View mode")),
                                            )
                                            .child(
                                                dropdown_menu_item()
                                                    .close_on_select(false)
                                                    .on_select(move || mode.set("group".into()))
                                                    .child(text("Group by date")),
                                            )
                                            .child(
                                                dropdown_menu_item()
                                                    .close_on_select(true)
                                                    .on_select(move || mode.set("compact".into()))
                                                    .child(text("Compact")),
                                            ),
                                    ),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .gap(px(8.0))
                                    .child(
                                        button()
                                            .on_press(move || color_hex.set("#000000ff".into()))
                                            .child(text("Set Black Full")),
                                    )
                                    .child(
                                        button()
                                            .on_press(move || color_hex.set("#ffffffff".into()))
                                            .child(text("Set White Full")),
                                    )
                                    .child(
                                        button()
                                            .on_press(move || deck_tab.set("p2".into()))
                                            .child(text("Go P2")),
                                    ),
                            )
                            .child(
                                color_palette()
                                    .value(move || Some(color_hex.get()))
                                    .show_alpha(true)
                                    .show_hex(false),
                            )
                            .child(
                                color_picker()
                                    .value(move || Some(color_hex.get()))
                                    .show_preview(false)
                                    .show_alpha(true),
                            )
                            .child(text(move || {
                                format!("tab={} mode={}", tab_val.get(), mode.get())
                            })),
                    ),
                )
                .child(tab_pane().value("p2").child(text("Pane Two"))),
        )
}

fn assert_thumb_inside_track(app: &Headless, track_id: &str, thumb_id: &str, label: &str) {
    let track = app
        .screen()
        .layout(&format!("id:{track_id}"))
        .unwrap()
        .unwrap_or_else(|| panic!("{label}: missing track {track_id}"));
    let thumb = app
        .screen()
        .layout(&format!("id:{thumb_id}"))
        .unwrap()
        .unwrap_or_else(|| panic!("{label}: missing thumb {thumb_id}"));
    assert!(!thumb.hidden, "{label}: thumb {thumb_id} must be visible");
    assert!(
        !thumb.clipped,
        "{label}: thumb {thumb_id} was clipped by parent track! track={:?} thumb={:?}",
        track.bounds, thumb.bounds
    );
    let r = track.bounds.size.height.0 * 0.5;
    let t_left = track.bounds.origin.x.0;
    let t_right = t_left + track.bounds.size.width.0;
    let th_left = thumb.bounds.origin.x.0;
    let th_right = th_left + thumb.bounds.size.width.0;
    let th_cx = (th_left + th_right) * 0.5;
    assert!(
        th_left >= t_left - 0.5 && th_right <= t_right + 0.5,
        "{label}: thumb [{th_left}, {th_right}] escaped track [{t_left}, {t_right}]"
    );
    assert!(
        th_cx >= t_left + r - 0.5 && th_cx <= t_right - r + 0.5,
        "{label}: thumb center {th_cx} escaped semicircular bounds [{}, {}]",
        t_left + r,
        t_right - r
    );
}

#[test]
fn phase8_tabrow_labels_submenu_cascade_color_slider_bounds_and_sidebar_slot() {
    // 1. Exact capsule slider math (`ColorPicker.kt:1680-1736`)
    let w = 300.0_f32;
    let h = 26.0_f32;
    let r = h * 0.5;
    let cx0 = color_slider_thumb_center(0.0, w, h);
    let cx1 = color_slider_thumb_center(1.0, w, h);
    assert!(
        (cx0 - r).abs() < 1e-4,
        "cx at 0% must equal R={r}, got {cx0}"
    );
    assert!(
        (cx1 - (w - r)).abs() < 1e-4,
        "cx at 100% must equal W-R={}, got {cx1}",
        w - r
    );
    assert!(cx0 - COLOR_SLIDER_THUMB_SIZE * 0.5 >= 0.0);
    assert!(cx1 + COLOR_SLIDER_THUMB_SIZE * 0.5 <= w);
    assert!((color_slider_value_at(cx0, w, h) - 0.0).abs() < 1e-4);
    assert!((color_slider_value_at(cx1, w, h) - 1.0).abs() < 1e-4);
    assert!((color_slider_value_at(0.0, w, h) - 0.0).abs() < 1e-4);
    assert!((color_slider_value_at(w, w, h) - 1.0).abs() < 1e-4);

    let (mut app, log) = start_with_observer::<Phase8RegressionHarness>(1200.0, 900.0);

    // 2. TabRow tab labels must be rendered, visible, and non-zero size
    assert!(app.shows("Tab Alpha"));
    assert!(app.shows("Tab Beta"));
    let tab_alpha = app.screen().layout("text:Tab Alpha").unwrap().unwrap();
    assert!(!tab_alpha.hidden && tab_alpha.bounds.size.width.0 > 10.0);
    app.press("text:Tab Beta").unwrap();
    app.wait_for("text:tab=t2 mode=group").unwrap();

    // 3. ColorPalette & ColorPicker thumbs stay strictly inside [R, W - R] at 0% AND 100%
    // Initial `#ff000000`: Hue=0%, Sat=100%, Val=100%, Alpha=0%
    assert_thumb_inside_track(
        &app,
        "color-palette-alpha-track",
        "color-palette-alpha-thumb",
        "palette alpha 0%",
    );
    assert_thumb_inside_track(
        &app,
        "color-picker-hue-track",
        "color-picker-hue-thumb",
        "picker hue 0%",
    );
    assert_thumb_inside_track(
        &app,
        "color-picker-saturation-track",
        "color-picker-saturation-thumb",
        "picker sat 100%",
    );
    assert_thumb_inside_track(
        &app,
        "color-picker-brightness-track",
        "color-picker-brightness-thumb",
        "picker val 100%",
    );
    assert_thumb_inside_track(
        &app,
        "color-picker-alpha-track",
        "color-picker-alpha-thumb",
        "picker alpha 0%",
    );

    // `#000000ff`: Sat=0%, Val=0%, Alpha=100%
    app.press("text:Set Black Full").unwrap();
    assert_thumb_inside_track(
        &app,
        "color-palette-alpha-track",
        "color-palette-alpha-thumb",
        "palette alpha 100%",
    );
    assert_thumb_inside_track(
        &app,
        "color-picker-saturation-track",
        "color-picker-saturation-thumb",
        "picker sat 0%",
    );
    assert_thumb_inside_track(
        &app,
        "color-picker-brightness-track",
        "color-picker-brightness-thumb",
        "picker val 0%",
    );
    assert_thumb_inside_track(
        &app,
        "color-picker-alpha-track",
        "color-picker-alpha-thumb",
        "picker alpha 100%",
    );

    // `#ffffffff`: Sat=0%, Val=100%, Alpha=100%
    app.press("text:Set White Full").unwrap();
    assert_thumb_inside_track(
        &app,
        "color-picker-saturation-track",
        "color-picker-saturation-thumb",
        "white sat 0%",
    );
    assert_thumb_inside_track(
        &app,
        "color-picker-brightness-track",
        "color-picker-brightness-thumb",
        "white val 100%",
    );

    // 4. DropdownMenuSub cascades cleanly (open -> collapse -> reopen) with visible non-empty child rows
    app.press("label:CascadeTrigger").unwrap();
    app.wait_for("text:View mode").unwrap();
    app.press("text:View mode").unwrap();
    app.wait_for("text:Group by date").unwrap();
    let compact_box = app.screen().layout("text:Compact").unwrap().unwrap();
    assert!(
        !compact_box.hidden
            && compact_box.bounds.size.width.0 > 10.0
            && compact_box.bounds.size.height.0 > 8.0,
        "Expanded DropdownMenuSub row must have non-zero visible bounds: {:?}",
        compact_box
    );
    // Collapse back to main menu, then reopen submenu to ensure persistent `ElKind::Children` never blanks out
    app.press("text:View mode").unwrap();
    app.wait_for("text:Primary Item").unwrap();
    app.press("text:View mode").unwrap();
    app.wait_for("text:Compact").unwrap();
    app.press("text:Compact").unwrap();
    app.wait_for("text:tab=t2 mode=compact").unwrap();

    // 5. Scaffold sidebar collapse shrinks rail slot smoothly via LayoutAnimation (no 1-frame snap jump)
    let slot_before = app
        .screen()
        .layout("id:scaffold-rail-slot")
        .unwrap()
        .unwrap();
    assert!(
        slot_before.bounds.size.width.0 > 200.0,
        "Expanded rail slot must be >200px, got {:?}",
        slot_before.bounds
    );
    log.lock().unwrap().clear();
    app.press("label:Hide Rail").unwrap();
    app.wait_for("label:Restore Rail").unwrap();
    {
        let batches = log.lock().unwrap();
        assert!(
            batches.iter().any(|b| b.layout_anims > 0),
            "Sidebar collapse must emit LayoutAnimation on scaffold shell"
        );
    }
    assert_exit_survived_before_delete(&log.lock().unwrap(), "Phase8 rail exit");
    // Collapsed slot shrinks to 0px (either zero-width layout or omitted from visible layout nodes)
    let slot_after_w = app
        .screen()
        .layout("id:scaffold-rail-slot")
        .unwrap()
        .map(|l| l.bounds.size.width.0)
        .unwrap_or(0.0);
    assert!(
        slot_after_w < 1.0,
        "Collapsed rail slot target width must be 0px, got {slot_after_w}"
    );

    // 6. With sidebar collapsed (`snap == false`), TabDeck runs HorizontalPager spring slide
    log.lock().unwrap().clear();
    app.press("text:Go P2").unwrap();
    app.wait_for("text:Pane Two").unwrap();
    {
        let batches = log.lock().unwrap();
        let has_pager_spring = batches
            .iter()
            .flat_map(|b| &b.springs)
            .any(|(k, _)| (*k - 322.2).abs() < 2.0);
        assert!(
            has_pager_spring,
            "TabDeck in collapsed/mobile mode must slide via PagerNavigationSpringSpec (k=322.2)"
        );
    }
    assert_exit_survived_before_delete(&log.lock().unwrap(), "Phase8 TabDeck pager slide");

    // 7. Restoring sidebar retracts TopNavigationCapsule via Presence exit
    log.lock().unwrap().clear();
    app.press("label:Restore Rail").unwrap();
    app.wait_for("label:Hide Rail").unwrap();
    assert_exit_survived_before_delete(&log.lock().unwrap(), "Phase8 TopNavigationCapsule exit");
}

// ── 6. Stage 3 Regression Suite: Post-Scroll ColorPalette, TabRow Drag-Scrub, RichTooltip Hover,
//       Right-Pane Dialog Centering & First-Toast Snackbar Entrance ──

#[component]
fn Stage3RegressionHarness() -> impl IntoElement {
    let palette_hex = signal(SharedString::from("#3482ff"));
    let tab_val = signal(SharedString::from("alpha"));
    let tab_changes = signal(0_u32);
    let tooltip_actions = signal(0_u32);
    let dialog_open = signal(false);
    let toasts = signal(Vec::<ToastItem>::new());

    scaffold()
        .show_navigation_rail(true)
        .show_top_capsule(false)
        .show_bottom_bar(false)
        .navigation_rail(
            navigation_rail().glass(true).child(
                navigation_rail_item()
                    .label("Home")
                    .icon(Some(IconName::Desktop))
                    .selected(true),
            ),
        )
        .snackbar(toaster().items(move || toasts.get()))
        .child(
            view()
                .w_full()
                .h_full()
                .flex_col()
                .child(
                    view()
                        .w_full()
                        .p(px(16.0))
                        .flex_col()
                        .gap(px(12.0))
                        .child(
                            tab_row()
                                .variant(Some(TabRowVariant::GlassSegmented))
                                .value(move || tab_val.get())
                                .on_change(move |v: &SharedString| {
                                    tab_val.set(v.clone());
                                    tab_changes.update(|n| *n += 1);
                                })
                                .child(tab().value("alpha").child(text("Alpha")))
                                .child(tab().value("beta").child(text("Beta")))
                                .child(tab().value("gamma").child(text("Gamma"))),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(12.0))
                                .child(
                                    rich_tooltip()
                                        .title(Some("Rich tooltip".into()))
                                        .text("Supporting details inside bubble.")
                                        .action_label(Some("Got it".into()))
                                        .on_action(move || tooltip_actions.update(|n| *n += 1))
                                        .trigger(
                                            icon_button().icon(IconName::Info).accessibility_label(
                                                Some("Rich Tooltip Trigger".into()),
                                            ),
                                        ),
                                )
                                .child(
                                    button()
                                        .on_press(move || dialog_open.set(true))
                                        .child(text("Open Pane Dialog")),
                                )
                                .child(
                                    button()
                                        .on_press(move || {
                                            toasts.set(vec![ToastItem {
                                                id: "t1".into(),
                                                message: "First toast spring".into(),
                                                ..ToastItem::default()
                                            }]);
                                        })
                                        .child(text("Push First Toast")),
                                )
                                .child(
                                    button()
                                        .accessibility_label(Some("Hover Away Target".into()))
                                        .child(text("Away")),
                                ),
                        )
                        .child(
                            view()
                                .flex_row()
                                .gap(px(8.0))
                                .child(text(move || format!("pal={}", palette_hex.get())))
                                .child(text(move || {
                                    format!("tab={} ch={}", tab_val.get(), tab_changes.get())
                                }))
                                .child(text(move || format!("tip={}", tooltip_actions.get()))),
                        ),
                )
                .child(
                    scroll_area().test_id("stage3-scroll").child(
                        view()
                            .w_full()
                            .p(px(16.0))
                            .flex_col()
                            .gap(px(16.0))
                            .child(view().w_full().h(px(520.0)).child(text("Scroll Spacer")))
                            .child(
                                color_palette()
                                    .value(move || Some(palette_hex.get()))
                                    .show_alpha(true)
                                    .show_hex(false)
                                    .on_change(move |h: &SharedString| {
                                        palette_hex.set(h.clone());
                                    }),
                            )
                            .child(view().w_full().h(px(200.0))),
                    ),
                )
                .child(
                    dialog()
                        .open(move || dialog_open.get())
                        .center_in_content(true)
                        .large_screen(true)
                        .title(Some("Pane Centered Dialog".into()))
                        .confirm_text(Some("Close".into()))
                        .on_confirm(move || dialog_open.set(false))
                        .on_open_change(move |open: &bool| {
                            dialog_open.set(*open);
                        }),
                ),
        )
}

#[test]
fn stage3_color_palette_scroll_tabrow_drag_tooltip_hover_and_pane_centering() {
    let (mut app, log) = start_with_observer::<Stage3RegressionHarness>(1280.0, 800.0);

    // 1. TabRow continuous horizontal drag-scrub: NO Change mid-drag, commits on drop, cancel snaps back
    let alpha_box = app.screen().layout("text:Alpha").unwrap().unwrap().bounds;
    let gamma_box = app.screen().layout("text:Gamma").unwrap().unwrap().bounds;
    let dx_to_gamma = (gamma_box.origin.x.0 + gamma_box.size.width.0 * 0.5)
        - (alpha_box.origin.x.0 + alpha_box.size.width.0 * 0.5);
    app.drag_and_hold(
        "text:Alpha",
        point(px(dx_to_gamma), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    assert!(
        app.shows("tab=alpha ch=0"),
        "TabRow must NOT emit Change mid-drag; texts={:?}",
        app.screen().texts()
    );
    app.drop_held().unwrap();
    app.wait_for("text:tab=gamma ch=1").unwrap();

    // Small drag staying inside Gamma snaps back without emitting Change
    app.drag(
        "text:Gamma",
        point(px(10.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    assert!(
        app.shows("tab=gamma ch=1"),
        "Short drag staying inside active tab must snap back without emitting Change"
    );

    // 2. RichTooltip desktop hover open (0ms) + hover into bubble + click "Got it" + hover-out close
    app.hover("label:Rich Tooltip Trigger").unwrap();
    app.wait_for("text:Rich tooltip").unwrap();
    app.wait_for("text:Got it").unwrap();
    // Moving mouse onto the bubble keeps it open past the 200ms hover-out grace timer
    app.hover("text:Got it").unwrap();
    app.wait(Duration::from_millis(260)).unwrap();
    assert!(
        app.shows("Rich tooltip"),
        "RichTooltip must stay open while pointer hovers inside bubble"
    );
    app.press("text:Got it").unwrap();
    app.wait_for("text:tip=1").unwrap();
    app.wait_for_gone("text:Rich tooltip", Duration::from_millis(600))
        .unwrap();

    // Hover open again, then move pointer away -> auto-closes after grace delay
    app.hover("label:Rich Tooltip Trigger").unwrap();
    app.wait_for("text:Rich tooltip").unwrap();
    app.hover("label:Hover Away Target").unwrap();
    app.wait(Duration::from_millis(320)).unwrap();
    app.wait_for_gone("text:Rich tooltip", Duration::from_millis(600))
        .unwrap();

    // 3. ColorPalette click accuracy AFTER scrolling ScrollArea down (non-(0,0) lower-right hit)
    app.scroll("id:stage3-scroll", px(460.0)).unwrap();
    let grid_box = app
        .screen()
        .layout("id:color-palette-grid")
        .unwrap()
        .expect("color-palette-grid must be laid out after scroll")
        .bounds;
    let tap_x = grid_box.size.width.0 * 0.78;
    let tap_y = grid_box.size.height.0 * 0.78;
    app.touch(&[nsh_testing::TouchPointer::new(
        1,
        vec![
            nsh_testing::TouchAction::Down {
                target: "id:color-palette-grid".into(),
                position: Some(point(px(tap_x), px(tap_y))),
            },
            nsh_testing::TouchAction::Up,
        ],
    )])
    .unwrap();
    let ind_box = app
        .screen()
        .layout("id:color-palette-grid-indicator")
        .unwrap()
        .expect("color-palette-grid-indicator must exist")
        .bounds;
    let ind_rel_x = (ind_box.origin.x.0 + ind_box.size.width.0 * 0.5) - grid_box.origin.x.0;
    let ind_rel_y = (ind_box.origin.y.0 + ind_box.size.height.0 * 0.5) - grid_box.origin.y.0;
    assert!(
        ind_rel_x > grid_box.size.width.0 * 0.6 && ind_rel_y > grid_box.size.height.0 * 0.6,
        "Post-scroll ColorPalette tap at ({tap_x}, {tap_y}) snapped wrong! indicator rel=({ind_rel_x}, {ind_rel_y}) in grid {}x{}",
        grid_box.size.width.0,
        grid_box.size.height.0
    );
    assert!(
        !app.shows("pal=#3482ff"),
        "Post-scroll ColorPalette click must update selected hex away from #3482ff"
    );

    // 4. ALL Dialogs (including `center_in_content = true` / `(O)` mode) cover & center across the FULL window
    let pane_box = app
        .screen()
        .layout("id:scaffold-main-content")
        .unwrap()
        .expect("scaffold-main-content must exist")
        .bounds;
    assert!(
        pane_box.origin.x.0 > 200.0,
        "Sidebar must offset main pane > 200px, got {:?}",
        pane_box
    );
    app.press("text:Open Pane Dialog").unwrap();
    app.wait_for("text:Pane Centered Dialog").unwrap();
    let backdrop_box = app
        .screen()
        .layout("id:dialog-backdrop")
        .unwrap()
        .expect("dialog-backdrop must exist")
        .bounds;
    assert!(
        (backdrop_box.size.width.0 - 1280.0).abs() <= 2.0,
        "Dialog backdrop must span full 1280px window width, got {:?}",
        backdrop_box
    );
    let dlg_box = app
        .screen()
        .layout("id:dialog-panel")
        .unwrap()
        .expect("dialog-panel must exist")
        .bounds;
    let dlg_cx = dlg_box.origin.x.0 + dlg_box.size.width.0 * 0.5;
    assert!(
        (dlg_cx - 640.0).abs() <= 2.5,
        "Dialog center X ({dlg_cx}) must align with full-window center 640"
    );
    app.press("text:Close").unwrap();
    app.wait_for_gone("text:Pane Centered Dialog", Duration::from_millis(600))
        .unwrap();

    // 5. Snackbar / Toaster 1st-toast entrance spring + full right-pane alignment
    log.lock().unwrap().clear();
    app.press("text:Push First Toast").unwrap();
    app.wait_for("text:First toast spring").unwrap();
    {
        let batches = log.lock().unwrap();
        let has_snack_spring = batches
            .iter()
            .flat_map(|b| &b.springs)
            .any(|(k, to)| (*k - 400.0).abs() < 2.0 && (*to - 1.0).abs() < 0.01);
        assert!(
            has_snack_spring,
            "1st toast into empty Toaster must animate entrance spring (k=400.0 -> 1.0)"
        );
    }
    let toast_box = app
        .screen()
        .layout("id:snackbar-toast")
        .unwrap()
        .expect("snackbar-toast must exist")
        .bounds;
    assert!(
        toast_box.origin.x.0 >= pane_box.origin.x.0 - 1.0
            && toast_box.size.width.0 >= pane_box.size.width.0 - 40.0,
        "Snackbar toast must span full right pane width ({:?}), got {:?}",
        pane_box,
        toast_box
    );
}

// ── 7. Deep Internals Regression: Grouped Dropdown/Spinner Dividers, Spinner Dialog,
//       OverlayDropdownPopup Non-Dialog Anchoring & Zero-Staircase Sidebar Collapse ──

#[component]
fn DeepInternalsHarness() -> impl IntoElement {
    let show_rail = signal(true);
    let active_nav = signal(0_u32);
    let dd_g = signal((
        SharedString::from("a1"),
        SharedString::from("b1"),
        SharedString::from("c1"),
    ));
    let spin_g = signal((
        SharedString::from("red"),
        SharedString::from("blue"),
        SharedString::from("red"),
    ));
    let spin_dlg_val = signal(SharedString::from("red"));
    let popup_sort = signal(SharedString::from("Name"));

    let base_spinner_items = vec![
        SpinnerItem {
            value: "red".into(),
            title: "Option 1".into(),
            summary: Some("Red".into()),
            icon: None,
            color: Some("#ff5b29".into()),
            disabled: false,
        },
        SpinnerItem {
            value: "green".into(),
            title: "Option 2".into(),
            summary: Some("Green".into()),
            icon: None,
            color: Some("#36d167".into()),
            disabled: false,
        },
        SpinnerItem {
            value: "blue".into(),
            title: "Option 3".into(),
            summary: Some("Blue".into()),
            icon: None,
            color: Some("#3482ff".into()),
            disabled: false,
        },
        SpinnerItem {
            value: "yellow".into(),
            title: "Option 4".into(),
            summary: Some("Yellow".into()),
            icon: None,
            color: Some("#ffb21d".into()),
            disabled: false,
        },
    ];
    let dlg_spinner_items = base_spinner_items.clone();

    scaffold()
        .show_navigation_rail(move || show_rail.get())
        .show_top_capsule(move || !show_rail.get())
        .show_bottom_bar(false)
        .navigation_rail(
            navigation_rail()
                .glass(true)
                .header(
                    icon_button()
                        .icon(Some(IconName::SidebarCollapse))
                        .accessibility_label("Hide Sidebar")
                        .on_press(move || show_rail.set(false)),
                )
                .child(
                    navigation_rail_item()
                        .test_id("rail-item-0")
                        .label("Home")
                        .icon(Some(IconName::HomeScreen))
                        .selected(move || active_nav.get() == 0)
                        .on_press(move || active_nav.set(0)),
                )
                .child(
                    navigation_rail_item()
                        .test_id("rail-item-1")
                        .label("Icon")
                        .icon(Some(IconName::Photos))
                        .selected(move || active_nav.get() == 1)
                        .on_press(move || active_nav.set(1)),
                )
                .child(
                    navigation_rail_item()
                        .test_id("rail-item-2")
                        .label("Color")
                        .icon(Some(IconName::DecorationMaintenance))
                        .selected(move || active_nav.get() == 2)
                        .on_press(move || active_nav.set(2)),
                )
                .child(
                    navigation_rail_item()
                        .test_id("rail-item-3")
                        .label("TextStyle")
                        .icon(Some(IconName::Book))
                        .selected(move || active_nav.get() == 3)
                        .on_press(move || active_nav.set(3)),
                )
                .child(
                    navigation_rail_item()
                        .test_id("rail-item-4")
                        .label("Settings")
                        .icon(Some(IconName::AppSettings))
                        .selected(move || active_nav.get() == 4)
                        .on_press(move || active_nav.set(4)),
                ),
        )
        .top_capsule(
            top_navigation_capsule()
                .leading(
                    icon_button()
                        .icon(Some(IconName::SidebarExpand))
                        .accessibility_label("Restore Sidebar")
                        .on_press(move || show_rail.set(true)),
                )
                .child(
                    navigation_rail_item()
                        .label("Home")
                        .selected(true)
                        .on_press(|| {}),
                ),
        )
        .child(
            view()
                .w_full()
                .h_full()
                .p(px(20.0))
                .flex_col()
                .gap(px(12.0))
                .child(
                    dropdown_preference()
                        .title("Grouped DropdownPref (O)")
                        .collapse_on_selection(Some(false))
                        .groups(move || {
                            let (g0, g1, g2) = dd_g.get();
                            vec![
                                DropdownGroup {
                                    items: vec![
                                        SelectItem::new("a1", "Option A-1"),
                                        SelectItem::new("a2", "Option A-2"),
                                    ],
                                    selected: Some(g0),
                                },
                                DropdownGroup {
                                    items: vec![
                                        SelectItem::new("b1", "Option B-1"),
                                        SelectItem::new("b2", "Option B-2"),
                                        SelectItem::new("b3", "Option B-3"),
                                    ],
                                    selected: Some(g1),
                                },
                                DropdownGroup {
                                    items: vec![
                                        SelectItem::new("c1", "Option C-1"),
                                        SelectItem::new("c2", "Option C-2").disabled(true),
                                    ],
                                    selected: Some(g2),
                                },
                            ]
                        })
                        .on_change_group(move |ev: &DropdownPreferenceEvent| {
                            if let DropdownPreferenceEvent::ChangeGroup(gi, val) = ev {
                                dd_g.update(|t| match *gi {
                                    0 => t.0 = val.clone(),
                                    1 => t.1 = val.clone(),
                                    2 => t.2 = val.clone(),
                                    _ => {}
                                });
                            }
                        }),
                )
                .child(
                    spinner_preference()
                        .title("Grouped SpinnerPref (O)")
                        .collapse_on_selection(Some(false))
                        .groups(move || {
                            let (g0, g1, g2) = spin_g.get();
                            vec![
                                SpinnerGroup {
                                    items: base_spinner_items[0..2].to_vec(),
                                    selected: Some(g0),
                                },
                                SpinnerGroup {
                                    items: base_spinner_items[2..4].to_vec(),
                                    selected: Some(g1),
                                },
                                SpinnerGroup {
                                    items: base_spinner_items.clone(),
                                    selected: Some(g2),
                                },
                            ]
                        })
                        .on_change_group(move |ev: &SpinnerPreferenceEvent| {
                            if let SpinnerPreferenceEvent::ChangeGroup(gi, val) = ev {
                                spin_g.update(|t| match *gi {
                                    0 => t.0 = val.clone(),
                                    1 => t.1 = val.clone(),
                                    2 => t.2 = val.clone(),
                                    _ => {}
                                });
                            }
                        }),
                )
                .child(
                    spinner_preference()
                        .title("Spinner Dialog Row")
                        .summary(Some("As Dialog (O)".into()))
                        .mode(SpinnerMode::Dialog)
                        .center_in_content(true)
                        .dialog_button_text("OK")
                        .collapse_on_selection(Some(false))
                        .items(dlg_spinner_items)
                        .value(move || Some(spin_dlg_val.get()))
                        .on_change(move |v: &SharedString| spin_dlg_val.set(v.clone())),
                )
                .child(
                    dropdown_preference()
                        .title("OverlayDropdownPopup")
                        .summary(move || Some(format!("Sort by {}", popup_sort.get()).into()))
                        .show_value(false)
                        .items(vec![
                            SelectItem::new("Name", "Name"),
                            SelectItem::new("Date", "Date"),
                            SelectItem::new("Size", "Size"),
                        ])
                        .value(move || SelectValue::Controlled(Some(popup_sort.get())))
                        .on_change(move |v: &Option<SharedString>| {
                            if let Some(s) = v {
                                popup_sort.set(s.clone());
                            }
                        }),
                )
                .child(text(move || {
                    let (a, b, c) = dd_g.get();
                    let (sa, sb, sc) = spin_g.get();
                    format!(
                        "dd={a}/{b}/{c} sg={sa}/{sb}/{sc} sd={} pop={}",
                        spin_dlg_val.get(),
                        popup_sort.get()
                    )
                })),
        )
}

#[test]
fn deep_internals_grouped_dividers_spinner_dialog_popup_and_zero_staircase_rail() {
    let (mut app, _log) = start_with_observer::<DeepInternalsHarness>(1280.0, 800.0);

    // 1. Grouped DropdownPreference: `HorizontalDivider` between groups, ZERO "Group A" header,
    //    independent per-group selection without closing
    app.press("text:Grouped DropdownPref (O)").unwrap();
    app.wait_for("text:Option A-2").unwrap();
    let dd_divs = app.screen().count("id:dropdown-group-divider").unwrap();
    assert!(
        dd_divs >= 2,
        "Grouped DropdownPreference must render >=2 HorizontalDividers between 3 groups, got {dd_divs}"
    );
    assert!(
        !app.shows("Group A") && !app.shows("Group B"),
        "Grouped DropdownPreference must NOT render invented Group A/B text headers"
    );
    app.press("text:Option A-2").unwrap();
    app.press("text:Option B-3").unwrap();
    app.wait_for("text:dd=a2/b3/c1 sg=red/blue/red sd=red pop=Name")
        .unwrap();
    // Dismiss popup before next check via backdrop press (`nsh-testing 0.10` enforces real hit-test occlusion)
    app.press("id:glass-popup-backdrop").unwrap();
    app.wait_for_gone("text:Option A-2", Duration::from_millis(600))
        .unwrap();

    // 2. Grouped SpinnerPreference: `HorizontalDivider` between groups + independent selection
    app.press("text:Grouped SpinnerPref (O)").unwrap();
    app.wait_for("text:Green").unwrap();
    let sp_divs = app.screen().count("id:spinner-group-divider").unwrap();
    assert!(
        sp_divs >= 2,
        "Grouped SpinnerPreference must render >=2 HorizontalDividers between 3 groups, got {sp_divs}"
    );
    app.press("text:Green >> nth=0").unwrap();
    app.press("text:Yellow >> nth=0").unwrap();
    app.wait_for("text:dd=a2/b3/c1 sg=green/yellow/red sd=red pop=Name")
        .unwrap();
    app.press("id:glass-popup-backdrop").unwrap();
    app.wait_for_gone("text:Green", Duration::from_millis(600))
        .unwrap();

    // 3. SpinnerPreference Dialog mode: LEFT color swatch, RIGHT checkmark, light-gray secondary "OK"
    app.press("text:Spinner Dialog Row").unwrap();
    app.wait_for("id:dialog-panel").unwrap();
    app.wait_for("id:dialog-confirm-secondary").unwrap();
    assert!(
        app.screen()
            .layout("id:dialog-confirm-primary")
            .unwrap()
            .is_none(),
        "Spinner Dialog must use light-gray secondary confirm button (not primary blue)"
    );
    let swatches = app.screen().count("id:spinner-dialog-swatch").unwrap();
    let checks = app.screen().count("id:spinner-dialog-check").unwrap();
    assert_eq!(
        swatches, 4,
        "All 4 spinner dialog rows must render color swatches"
    );
    assert_eq!(
        checks, 4,
        "All 4 spinner dialog rows must render right checkmark slots"
    );
    let first_swatch = app
        .screen()
        .layout("id:spinner-dialog-swatch >> nth=0")
        .unwrap()
        .expect("spinner-dialog-swatch layout")
        .bounds;
    let first_check = app
        .screen()
        .layout("id:spinner-dialog-check >> nth=0")
        .unwrap()
        .expect("spinner-dialog-check layout")
        .bounds;
    let first_title = app
        .screen()
        .layout("text:Option 1 >> nth=0")
        .unwrap()
        .expect("Option 1 title layout")
        .bounds;
    assert!(
        first_swatch.origin.x.0 < first_title.origin.x.0,
        "Spinner Dialog swatch ({:?}) must sit to the LEFT of title ({:?})",
        first_swatch,
        first_title
    );
    assert!(
        first_check.origin.x.0 > first_title.origin.x.0,
        "Spinner Dialog checkmark ({:?}) must sit to the RIGHT of title ({:?})",
        first_check,
        first_title
    );
    app.press("id:dialog-confirm-secondary").unwrap();
    app.wait_for_gone("id:dialog-panel", Duration::from_millis(600))
        .unwrap();

    // 4. OverlayDropdownPopup: opens right-anchored non-Dialog popup (NO `dialog-panel`), closes on select
    app.press("text:OverlayDropdownPopup").unwrap();
    app.wait_for("text:Date").unwrap();
    assert!(
        app.screen().layout("id:dialog-panel").unwrap().is_none(),
        "OverlayDropdownPopup must open a compact anchored popup, NEVER a Dialog"
    );
    app.press("text:Date").unwrap();
    app.wait_for("text:Sort by Date").unwrap();
    app.wait_for_gone("text:Size", Duration::from_millis(600))
        .unwrap();

    // 5. Sidebar collapse zero-staircase: all 5 NavigationRailItem bounds keep identical X & width
    let initial_xs: Vec<(f32, f32)> = (0..5)
        .map(|i| {
            let sel = format!("id:rail-item-{i}");
            let b = app.screen().layout(&sel).unwrap().unwrap().bounds;
            (b.origin.x.0, b.size.width.0)
        })
        .collect();
    for i in 1..5 {
        assert!(
            (initial_xs[i].0 - initial_xs[0].0).abs() < 0.5
                && (initial_xs[i].1 - initial_xs[0].1).abs() < 0.5,
            "Initial rail items must align vertically without drift: {initial_xs:?}"
        );
    }
    app.press("label:Hide Sidebar").unwrap();
    // Advance briefly so exit animation starts while rail is still mounted in Presence
    app.run_for(Duration::from_millis(60)).unwrap();
    let mid_xs: Vec<(f32, f32)> = (0..5)
        .filter_map(|i| {
            let sel = format!("id:rail-item-{i}");
            app.screen()
                .layout(&sel)
                .unwrap()
                .map(|l| (l.bounds.origin.x.0, l.bounds.size.width.0))
        })
        .collect();
    if mid_xs.len() == 5 {
        for i in 1..5 {
            assert!(
                (mid_xs[i].0 - mid_xs[0].0).abs() < 0.5 && (mid_xs[i].1 - mid_xs[0].1).abs() < 0.5,
                "Rail items drifted into a diagonal staircase during collapse! mid={mid_xs:?}"
            );
        }
        assert!(
            (mid_xs[0].1 - initial_xs[0].1).abs() < 0.5,
            "Rail item width squished during collapse ({} -> {})",
            initial_xs[0].1,
            mid_xs[0].1
        );
    }
    app.wait_for("label:Restore Sidebar").unwrap();
}

// ── 8. Phase 9 Regression Suite: OverlayDialog Zero-Jump Exit, Floating Rail Z-Order,
//       In-Card Nested Submenu Switch, Click-Only Home TabRow & 3 NavTransitionStyles ──

#[component]
fn Phase9Harness() -> impl IntoElement {
    let dialog_kind = signal(Option::<SharedString>::None);
    let nav_open = signal(false);
    let nav_style = signal(NavTransitionStyle::Aosp);
    let home_tab = signal(SharedString::from("t1"));
    let filter_mode = signal(SharedString::from("all"));
    let spin_val = signal(SharedString::from("red"));

    scaffold()
        .show_navigation_rail(true)
        .floating_navigation_rail(true)
        .show_top_capsule(false)
        .show_bottom_bar(false)
        .navigation_rail(
            navigation_rail().glass(true).child(
                navigation_rail_item()
                    .label("Home")
                    .icon(Some(IconName::HomeScreen))
                    .selected(true),
            ),
        )
        .child(
            nav_stack()
                .open(move || nav_open.get())
                .transition_style(move || nav_style.get())
                .enable_corner_clip(true)
                .enable_dim(true)
                .base(
                    scroll_sync().child(top_app_bar().title("Phase9")).child(
                        scroll_area().child(
                            view()
                                .w_full()
                                .p(px(16.0))
                                .flex_col()
                                .gap(px(12.0))
                                .child(
                                    button()
                                        .on_press(move || dialog_kind.set(Some("overlay".into())))
                                        .child(text("Open OverlayDialog")),
                                )
                                .child(
                                    button()
                                        .on_press(move || {
                                            nav_style.set(NavTransitionStyle::Aosp);
                                            nav_open.set(true);
                                        })
                                        .child(text("Push AOSP")),
                                )
                                .child(
                                    button()
                                        .on_press(move || {
                                            nav_style.set(NavTransitionStyle::Expansion);
                                            nav_open.set(true);
                                        })
                                        .child(text("Push Expansion")),
                                )
                                .child(
                                    tab_row()
                                        .variant(Some(TabRowVariant::Contour))
                                        .value(move || home_tab.get())
                                        .on_change(move |v: &SharedString| home_tab.set(v.clone()))
                                        .child(tab().value("t1").child(text("ClickTab1")))
                                        .child(tab().value("t2").child(text("ClickTab2"))),
                                )
                                .child(
                                    dropdown_menu()
                                        .align(Align::End)
                                        .trigger(
                                            button()
                                                .accessibility_label("NestedMenu")
                                                .child(text("NestedMenu")),
                                        )
                                        .child(dropdown_menu_item().child(text("Top Parent Item")))
                                        .child(
                                            dropdown_menu_sub()
                                                .trigger(
                                                    dropdown_menu_sub_trigger()
                                                        .child(text("View mode")),
                                                )
                                                .child(
                                                    dropdown_menu_item()
                                                        .child(text("Group by date")),
                                                ),
                                        )
                                        .child(
                                            dropdown_menu_sub()
                                                .trigger(
                                                    dropdown_menu_sub_trigger()
                                                        .child(text("Filter")),
                                                )
                                                .child(
                                                    dropdown_menu_item()
                                                        .on_select(move || {
                                                            filter_mode.set("camera".into())
                                                        })
                                                        .child(text("Camera album")),
                                                ),
                                        ),
                                )
                                .child(
                                    spinner_preference()
                                        .title("SpinnerPref (O)")
                                        .summary(Some("As Dialog (O)".into()))
                                        .mode(SpinnerMode::Dialog)
                                        .center_in_content(true)
                                        .dialog_button_text("OK")
                                        .items(vec![
                                            SpinnerItem {
                                                value: "red".into(),
                                                title: "Option 1".into(),
                                                summary: Some("Red".into()),
                                                icon: None,
                                                color: Some("#ff5b29".into()),
                                                disabled: false,
                                            },
                                            SpinnerItem {
                                                value: "blue".into(),
                                                title: "Option 2".into(),
                                                summary: Some("Blue".into()),
                                                icon: None,
                                                color: Some("#3482ff".into()),
                                                disabled: false,
                                            },
                                        ])
                                        .value(move || Some(spin_val.get()))
                                        .on_change(move |v: &SharedString| spin_val.set(v.clone())),
                                )
                                .child(text(move || {
                                    format!("ht={} fm={}", home_tab.get(), filter_mode.get())
                                })),
                        ),
                    ),
                )
                .child(
                    view().w_full().h_full().p(px(24.0)).child(
                        button()
                            .on_press(move || nav_open.set(false))
                            .child(text("Pop Phase9")),
                    ),
                ),
        )
        .child(
            // Deliberately flips `center_in_content` to `false` on the SAME frame `open` becomes
            // `false` (reproducing the exact `DialogSubpage` bug where closing jumped -131px left!).
            dialog()
                .open(move || dialog_kind.get().is_some())
                .center_in_content(move || dialog_kind.get().as_deref() == Some("overlay"))
                .large_screen(true)
                .title(Some("Overlay Zero Jump".into()))
                .cancel_text(Some("Cancel".into()))
                .on_open_change(move |o: &bool| {
                    if !*o {
                        dialog_kind.set(None);
                    }
                }),
        )
}

#[test]
fn phase9_overlay_dialog_zero_jump_nested_submenu_switch_click_only_tabrow_and_3_nav_styles() {
    let (mut app, log) = start_with_observer::<Phase9Harness>(1280.0, 800.0);

    // 1. OverlayDialog centers in FULL window and exits cleanly without horizontal jump
    app.press("text:Open OverlayDialog").unwrap();
    app.wait_for("text:Overlay Zero Jump").unwrap();
    let open_box = app
        .screen()
        .layout("id:dialog-panel")
        .unwrap()
        .expect("dialog-panel laid out while open")
        .bounds;
    let open_cx = open_box.origin.x.0 + open_box.size.width.0 * 0.5;
    assert!(
        (open_cx - 640.0).abs() <= 3.0,
        "Full-window dialog center X should sit at 640px, got {open_cx}"
    );
    log.lock().unwrap().clear();
    app.press("text:Cancel").unwrap();
    app.wait_for_gone("text:Overlay Zero Jump", Duration::from_millis(600))
        .unwrap();
    {
        let batches = log.lock().unwrap();
        assert_exit_survived_before_delete(&batches, "OverlayDialog exit");
    }

    // 2. SpinnerPref (O) As Dialog opens cleanly via single-node base_button press
    app.press("text:As Dialog (O)").unwrap();
    app.wait_for("id:dialog-panel").unwrap();
    app.wait_for("text:Option 1").unwrap();
    app.press("id:dialog-confirm-secondary").unwrap();
    app.wait_for_gone("id:dialog-panel", Duration::from_millis(600))
        .unwrap();

    // 3. In-card nested DropdownMenuSub keeps parent item visible & switches View mode -> Filter cleanly
    app.press("label:NestedMenu").unwrap();
    app.wait_for("text:Top Parent Item").unwrap();
    app.press("text:View mode").unwrap();
    app.wait_for("text:Group by date").unwrap();
    assert!(
        app.shows("Top Parent Item"),
        "Parent menu item must stay visible (dimmed) when nested submenu expands"
    );
    assert!(
        app.shows("Filter"),
        "Sibling DropdownMenuSub trigger must remain visible & clickable"
    );
    app.press("text:Filter").unwrap();
    app.wait_for("text:Camera album").unwrap();
    let cam_box = app.screen().layout("text:Camera album").unwrap().unwrap();
    assert!(
        !cam_box.hidden && cam_box.bounds.size.width.0 > 10.0 && cam_box.bounds.size.height.0 > 8.0,
        "Switching View mode -> Filter must render non-empty child rows (no blank box): {:?}",
        cam_box
    );
    app.press("text:Camera album").unwrap();
    app.wait_for("text:ht=t1 fm=camera").unwrap();

    // 4. Contour TabRow on Home is click-only (horizontal drag does NOT scrub)
    let t1 = app
        .screen()
        .layout("text:ClickTab1")
        .unwrap()
        .unwrap()
        .bounds;
    let t2 = app
        .screen()
        .layout("text:ClickTab2")
        .unwrap()
        .unwrap()
        .bounds;
    let dx = (t2.origin.x.0 + t2.size.width.0 * 0.5) - (t1.origin.x.0 + t1.size.width.0 * 0.5);
    app.drag(
        "text:ClickTab1",
        point(px(dx), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    assert!(
        app.shows("ht=t1 fm=camera"),
        "Contour TabRow must NOT drag-scrub (only GlassSegmented supports drag-scrub)"
    );
    app.press("text:ClickTab2").unwrap();
    app.wait_for("text:ht=t2 fm=camera").unwrap();

    // 5. AOSP & Expansion NavTransitionStyles run smooth exit animations before unmount
    log.lock().unwrap().clear();
    app.press("text:Push AOSP").unwrap();
    app.wait_for("text:Pop Phase9").unwrap();
    log.lock().unwrap().clear();
    app.press("text:Pop Phase9").unwrap();
    app.wait_for_gone("text:Pop Phase9", Duration::from_millis(800))
        .unwrap();
    assert_exit_survived_before_delete(&log.lock().unwrap(), "NavStack AOSP Pop");

    log.lock().unwrap().clear();
    app.press("text:Push Expansion").unwrap();
    app.wait_for("text:Pop Phase9").unwrap();
    log.lock().unwrap().clear();
    app.press("text:Pop Phase9").unwrap();
    app.wait_for_gone("text:Pop Phase9", Duration::from_millis(800))
        .unwrap();
    assert_exit_survived_before_delete(&log.lock().unwrap(), "NavStack Expansion Pop");
}

// ── 7. Animation Migration Protocol: 7-Lifecycle-State Verification Suite ──────
//
// Verifies all 7 mandatory lifecycle states (`Initial State`, `Enter`, `Exit`,
// `Reverse`, `Rapid Toggle`, `Interrupted Animation`, `Component Unmount`) for:
// - Unified `GlassTransformPopup` (`Transform` mode + `ArcDropdown` mode + real `Filter::Blur`)
// - Unified single-container `GlassNavigationRail` morph (zero morph blur, live `overlay_start`)
// - Closed-form `SpringChannel` & `TimingChannel` velocity-preserving physics.

#[test]
fn protocol_spring_and_timing_channel_physics_preserve_velocity_and_settle() {
    // 1. Underdamped spring overshoots slightly and settles cleanly
    let mut s = SpringChannel::settled(0.0).with_threshold(0.001);
    s.set_target(1.0, SpringSpec::folme(0.80, 0.35));
    let mut peak = 0.0_f32;
    for _ in 0..120 {
        if !s.step(1.0 / 60.0) {
            break;
        }
        peak = peak.max(s.value);
    }
    assert!(
        peak > 1.0,
        "d=0.80 spring should exhibit slight overshoot, got peak={peak}"
    );
    assert!(!s.active && (s.value - 1.0).abs() < 1e-4 && s.velocity == 0.0);

    // 2. Mid-flight reversal preserves instantaneous velocity (zero discontinuity)
    let mut rev = SpringChannel::settled(0.0);
    rev.set_target(1.0, SpringSpec::compose(0.95, 322.27));
    for _ in 0..5 {
        rev.step(1.0 / 60.0);
    }
    let val_before = rev.value;
    let vel_before = rev.velocity;
    assert!(val_before > 0.05 && val_before < 0.95 && vel_before > 0.5);
    rev.set_target(0.0, SpringSpec::compose(0.95, 815.67));
    assert_eq!(rev.value, val_before, "retarget must never jump position");
    assert_eq!(
        rev.velocity, vel_before,
        "retarget must preserve instantaneous velocity"
    );
    for _ in 0..180 {
        if !rev.step(1.0 / 60.0) {
            break;
        }
    }
    assert!(!rev.active && rev.value.abs() < 1e-4);

    // 3. Overdamped and critically damped springs settle monotonically
    for spec in [
        SpringSpec::compose(1.0, 438.65),
        SpringSpec::compose(1.35, 300.0),
    ] {
        let mut ch = SpringChannel::settled(0.0);
        ch.set_target(1.0, spec);
        let mut prev = 0.0_f32;
        for _ in 0..240 {
            if !ch.step(1.0 / 60.0) {
                break;
            }
            assert!(
                ch.value >= prev - 1e-4,
                "non-underdamped spring moved backwards"
            );
            prev = ch.value;
        }
        assert!(!ch.active && (ch.value - 1.0).abs() < 1e-4);
    }

    // 4. TimingChannel honors delay + linear/bezier curves
    let mut t = TimingChannel::settled(0.0);
    t.start(1.0, 80.0, 50.0, Easing::Linear);
    assert!(t.step(0.030)); // 30ms < 50ms delay
    assert_eq!(
        t.value, 0.0,
        "TimingChannel must stay at `from` during delay window"
    );
    assert!(t.step(0.060)); // 90ms -> 40ms/80ms = 0.5
    assert!(
        (t.value - 0.5).abs() < 0.02,
        "expected ~0.5 at 90ms, got {}",
        t.value
    );
    assert!(!t.step(0.050)); // 140ms >= 130ms -> done
    assert_eq!(t.value, 1.0);
}

#[component]
fn ProtocolLifecycleHarness() -> impl IntoElement {
    let mounted_host = signal(true);
    let rail_expanded = signal(true);
    let active_tab = signal(SharedString::from("home"));
    let menu_open = signal(false);
    let dd_val = signal(Some(SharedString::from("opt1")));
    let sp_val = signal(SharedString::from("eco"));
    let menu_pick = signal(SharedString::from("none"));

    let primary_items = vec![
        GlassNavItem {
            id: "home".into(),
            label: "Home".into(),
            icon: Some(IconName::HomeScreen),
            badge_text: None,
            badge_dot: false,
        },
        GlassNavItem {
            id: "icon".into(),
            label: "Icon".into(),
            icon: Some(IconName::Photos),
            badge_text: Some("8".into()),
            badge_dot: false,
        },
        GlassNavItem {
            id: "color".into(),
            label: "Color".into(),
            icon: Some(IconName::DecorationMaintenance),
            badge_text: None,
            badge_dot: false,
        },
        GlassNavItem {
            id: "textstyle".into(),
            label: "TextStyle".into(),
            icon: Some(IconName::Book),
            badge_text: None,
            badge_dot: true,
        },
        GlassNavItem {
            id: "settings".into(),
            label: "Settings".into(),
            icon: Some(IconName::AppSettings),
            badge_text: None,
            badge_dot: false,
        },
    ];
    let secondary_items = vec![
        GlassNavItem {
            id: "preferences".into(),
            label: "Preferences".into(),
            icon: Some(IconName::Custom),
            badge_text: None,
            badge_dot: false,
        },
        GlassNavItem {
            id: "glass".into(),
            label: "Glass".into(),
            icon: Some(IconName::Wallpaper),
            badge_text: None,
            badge_dot: false,
        },
    ];

    let dd_items = vec![
        SelectItem::new("opt1", "Option Alpha"),
        SelectItem::new("opt2", "Option Beta"),
        SelectItem::new("opt3", "Option Gamma"),
    ];
    let sp_items = vec![
        SpinnerItem {
            value: "eco".into(),
            title: "Eco".into(),
            summary: Some("Quiet power".into()),
            icon: None,
            color: Some("#36d167".into()),
            disabled: false,
        },
        SpinnerItem {
            value: "turbo".into(),
            title: "Turbo".into(),
            summary: Some("Peak speed".into()),
            icon: None,
            color: Some("#ff5722".into()),
            disabled: false,
        },
    ];

    view()
        .w_full()
        .h_full()
        .flex_col()
        .child(
            view()
                .flex_row()
                .gap(px(8.0))
                .p(px(6.0))
                .child(
                    button()
                        .on_press(move || mounted_host.set(false))
                        .child("Unmount Host"),
                )
                .child(
                    button()
                        .on_press(move || rail_expanded.update(|v| *v = !*v))
                        .child("Flip Rail"),
                )
                .child(
                    button()
                        .on_press(move || active_tab.set("color".into()))
                        .child("Pick Color Tab"),
                )
                .child(
                    button()
                        .on_press(move || menu_open.update(|v| *v = !*v))
                        .child("Flip Menu"),
                )
                .child(text(move || {
                    format!(
                        "tab={} exp={} pick={} dd={} sp={}",
                        active_tab.get(),
                        rail_expanded.get(),
                        menu_pick.get(),
                        dd_val.get().unwrap_or_default(),
                        sp_val.get(),
                    )
                })),
        )
        .child(when(
            move || mounted_host.get(),
            move || {
                scaffold()
                    .floating_navigation_rail(true)
                    .show_navigation_rail(false)
                    .show_top_capsule(false)
                    .show_bottom_bar(false)
                    .glass_rail(
                        glass_navigation_rail()
                            .expanded(move || rail_expanded.get())
                            .visible(true)
                            .active(move || active_tab.get())
                            .items(primary_items.clone())
                            .secondary_items(secondary_items.clone())
                            .on_select(move |id: &SharedString| active_tab.set(id.clone()))
                            .on_expanded_change(move |exp: &bool| rail_expanded.set(*exp)),
                    )
                    .child(
                        view()
                            .w_full()
                            .h_full()
                            .pl(px(280.0))
                            .pt(px(64.0))
                            .pr(px(24.0))
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                view().w_full().flex_row().justify_end().child(
                                    dropdown_menu()
                                        .open(move || Some(menu_open.get()))
                                        .align(Align::End)
                                        .on_open_change(move |ev: &nsh_miuix::DropdownMenuEvent| {
                                            let nsh_miuix::DropdownMenuEvent::OpenChange(o, _) = ev;
                                            menu_open.set(*o);
                                        })
                                        .trigger(
                                            icon_button()
                                                .icon(Some(IconName::More))
                                                .accessibility_label(Some("ProtoMenu".into())),
                                        )
                                        .child(
                                            dropdown_menu_item()
                                                .on_select(move || menu_pick.set("first".into()))
                                                .child("First Action"),
                                        )
                                        .child(
                                            dropdown_menu_item()
                                                .close_on_select(false)
                                                .on_select(move || mounted_host.set(false))
                                                .child("Unmount Mid-Flight"),
                                        )
                                        .child(
                                            dropdown_menu_sub()
                                                .trigger(
                                                    dropdown_menu_sub_trigger()
                                                        .child("Sub Options"),
                                                )
                                                .child(
                                                    dropdown_menu_item()
                                                        .on_select(move || {
                                                            menu_pick.set("nested".into())
                                                        })
                                                        .child("Nested Item"),
                                                ),
                                        ),
                                ),
                            )
                            .child(
                                dropdown_preference()
                                    .title("Proto Dropdown")
                                    .items(dd_items.clone())
                                    .value(move || SelectValue::Controlled(dd_val.get()))
                                    .on_change(move |v: &Option<SharedString>| {
                                        dd_val.set(v.clone())
                                    }),
                            )
                            .child(
                                spinner_preference()
                                    .title("Proto Spinner")
                                    .items(sp_items.clone())
                                    .value(move || Some(sp_val.get()))
                                    .on_change(move |v: &SharedString| sp_val.set(v.clone())),
                            ),
                    )
            },
        ))
}

#[test]
fn protocol_seven_lifecycle_states_for_glass_popup_and_unified_rail_morph() {
    let (mut app, log) = start_with_observer::<ProtocolLifecycleHarness>(1280.0, 800.0);

    // ── STATE 1: Initial State ────────────────────────────────────────────────
    assert!(
        !app.shows("First Action"),
        "Popup must NOT be mounted initially"
    );
    let rail_init = app
        .screen()
        .layout("id:glass-navigation-rail")
        .unwrap()
        .expect("GlassNavigationRail mounted initially")
        .bounds;
    assert!(
        (rail_init.origin.x.0 - 12.0).abs() < 2.0
            && (rail_init.size.width.0 - 250.0).abs() < 2.0
            && rail_init.size.height.0 > 700.0,
        "Initial expanded GlassNavigationRail geometry mismatch: {:?}",
        rail_init
    );

    // ── STATE 2: Enter (Unified Rail Collapse — ZERO fake blur, real single-container morph) ─
    log.lock().unwrap().clear();
    app.press("label:Toggle Sidebar").unwrap();
    // Wait for collapse settle (Headless auto-steps finite `next_frame()` loop under Clock::manual!)
    app.wait_for("label:Show Sidebar").unwrap();
    {
        let batches = log.lock().unwrap();
        let has_element_blur_during_rail = batches.iter().any(|b| {
            b.item_debugs
                .iter()
                .any(|d| d.contains("Filter::Blur(") || d.contains("blur_veil"))
        });
        assert!(
            !has_element_blur_during_rail,
            "GlassNavigationRail morph MUST NOT emit invented content blur (`GlassNavigationRail.kt` has zero morph blur)"
        );
    }
    let rail_collapsed = app
        .screen()
        .layout("id:glass-navigation-rail")
        .unwrap()
        .expect("Same persistent GlassNavigationRail node stays mounted when collapsed")
        .bounds;
    assert!(
        rail_collapsed.size.height.0 <= 48.0
            && rail_collapsed.size.width.0 > 280.0
            && rail_collapsed.origin.x.0 > 200.0,
        "Collapsed GlassNavigationRail must morph into centered 44px top capsule: {:?}",
        rail_collapsed
    );

    // ── STATE 3: Exit / Expand back to left floating sidebar ──────────────────
    app.press("label:Show Sidebar").unwrap();
    app.wait_for("label:Toggle Sidebar").unwrap();
    let rail_restored = app
        .screen()
        .layout("id:glass-navigation-rail")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        (rail_restored.origin.x.0 - 12.0).abs() < 2.0 && rail_restored.size.height.0 > 700.0,
        "Restored GlassNavigationRail geometry mismatch: {:?}",
        rail_restored
    );

    // ── STATE 2 & 3: GlassTransformPopup (`Transform` mode: Enter real element blur -> settled 0 -> Exit) ─
    log.lock().unwrap().clear();
    app.press("label:ProtoMenu").unwrap();
    app.wait_for("text:First Action").unwrap();
    {
        let batches = log.lock().unwrap();
        let saw_real_blur = batches
            .iter()
            .any(|b| b.item_debugs.iter().any(|d| d.contains("Blur(")));
        assert!(
            saw_real_blur,
            "GlassTransformPopup Transform enter must emit real element-own Filter::Blur on content"
        );
    }
    // ── STATE 6: Interrupted Submenu + Escape + Reopen ────────────────────────
    app.press("text:Sub Options").unwrap();
    app.wait_for("text:Nested Item").unwrap();
    app.press_key("Escape").unwrap(); // Close while submenu is open
    app.wait_for_gone("text:First Action", Duration::from_millis(800))
        .unwrap();
    app.press("text:Flip Menu").unwrap(); // Reopen cleanly -> submenu reset
    app.wait_for("text:First Action").unwrap();
    app.press("text:Sub Options").unwrap();
    app.wait_for("text:Nested Item").unwrap();
    app.press("text:Nested Item").unwrap();
    app.wait_for("text:/pick=nested/").unwrap();
    app.wait_for_gone("text:First Action", Duration::from_millis(800))
        .unwrap();

    // ── STATE 2 & 3: GlassTransformPopup (`ArcDropdown` mode: real anchor blur + exit-only blur) ─
    log.lock().unwrap().clear();
    app.press("text:Proto Dropdown").unwrap();
    app.wait_for("text:Option Beta").unwrap();
    app.press("text:Option Beta").unwrap();
    app.wait_for("text:/dd=opt2/").unwrap();
    app.wait_for_gone("id:glass-popup-panel", Duration::from_millis(800))
        .unwrap();
    {
        let batches = log.lock().unwrap();
        let saw_real_blur = batches
            .iter()
            .any(|b| b.item_debugs.iter().any(|d| d.contains("Blur(")));
        assert!(
            saw_real_blur,
            "DropdownPreference ArcDropdown must emit real element-own Filter::Blur on anchor & exit"
        );
    }

    // SpinnerPreference Popup mode shares identical ArcDropdown primitive
    app.press("text:Proto Spinner").unwrap();
    app.wait_for("text:Peak speed").unwrap();
    app.press("text:Turbo").unwrap();
    app.wait_for("text:/sp=turbo/").unwrap();
    app.wait_for_gone("text:Peak speed", Duration::from_millis(800))
        .unwrap();

    // ── STATE 4 & 5: Reverse & Rapid Toggle (6x rail flips + 5x menu flips) ───
    for _ in 0..6 {
        app.press("text:Flip Rail").unwrap();
    }
    app.wait_for("text:/exp=true/").unwrap();
    let after_rapid_rail = app
        .screen()
        .layout("id:glass-navigation-rail")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        (after_rapid_rail.origin.x.0 - 12.0).abs() < 2.0 && after_rapid_rail.size.height.0 > 700.0,
        "Rail bounds must settle cleanly after 6x rapid toggle: {:?}",
        after_rapid_rail
    );

    // Interrupt collapse with tab selection
    app.press("text:Flip Rail").unwrap();
    app.press("text:Pick Color Tab").unwrap();
    app.wait_for("text:/tab=color exp=false/").unwrap();
    let ind_box = app
        .screen()
        .layout("id:glass-rail-indicator")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        ind_box.size.width.0 > 30.0 && ind_box.size.height.0 > 30.0,
        "Persistent active indicator pill must remain valid after interrupted morph+tab switch: {:?}",
        ind_box
    );

    for _ in 0..2 {
        app.press("text:Flip Menu").unwrap();
        app.press_key("Escape").unwrap();
    }
    app.wait_for_gone("text:First Action", Duration::from_millis(800))
        .unwrap();

    // ── STATE 7: Component Unmount mid-flight (zero panic, zero leaked next_frame loops) ─
    app.press("text:Flip Rail").unwrap();
    app.press("text:Flip Menu").unwrap();
    app.press("text:Unmount Mid-Flight").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(
        !app.shows("First Action")
            && app
                .screen()
                .layout("id:glass-navigation-rail")
                .unwrap()
                .is_none(),
        "Unmounted host must cleanly dispose active GlassNavigationRail and GlassTransformPopup without panic or leak"
    );
}

// ── 9. Phase 10 Mandatory 9-Item Rework Regression Suite ──

#[component]
fn Phase10ReworkHarness() -> impl IntoElement {
    let rail_expanded = signal(true);
    let active_tab = signal(SharedString::from("home"));
    let subpage_open = signal(false);
    let clicks = signal(0_u32);
    let menu_a_open = signal(false);
    let menu_b_open = signal(false);
    let dd_w_val = signal(Some(SharedString::from("1")));
    let sheet_open = signal(false);
    let dlg_open = signal(false);
    let toasts = signal(Vec::<ToastItem>::new());

    let primary_items = vec![
        GlassNavItem {
            id: "home".into(),
            label: "Home".into(),
            icon: Some(IconName::HomeScreen),
            badge_text: None,
            badge_dot: false,
        },
        GlassNavItem {
            id: "icon".into(),
            label: "Icon".into(),
            icon: Some(IconName::Photos),
            badge_text: None,
            badge_dot: false,
        },
        GlassNavItem {
            id: "settings".into(),
            label: "Settings".into(),
            icon: Some(IconName::AppSettings),
            badge_text: None,
            badge_dot: false,
        },
    ];

    let long_items = vec![
        SelectItem::new("1", "Option 1"),
        SelectItem::new(
            "12",
            "Long Long Long Long Long Long Long Long Long Long Option 12",
        ),
    ];

    let base_deck = tab_deck()
        .active(move || active_tab.get())
        .snap(move || rail_expanded.get())
        .child(
            tab_pane().value("home").child(
                scroll_sync().child(
                    scroll_area().child(
                        view()
                            .w_full()
                            .p(px(16.0))
                            .pt(px(64.0))
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                button()
                                    .on_press(move || clicks.update(|c| *c += 1))
                                    .child(text(move || format!("HomeClicks:{}", clicks.get()))),
                            )
                            .child(
                                button()
                                    .on_press(move || subpage_open.set(true))
                                    .child("Open PullToRefresh"),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .gap(px(8.0))
                                    .child(
                                        dropdown_menu()
                                            .open(move || Some(menu_a_open.get()))
                                            .anchor_icon(Some(IconName::Tune))
                                            .on_open_change(
                                                move |ev: &nsh_miuix::DropdownMenuEvent| {
                                                    let nsh_miuix::DropdownMenuEvent::OpenChange(
                                                        o,
                                                        _,
                                                    ) = ev;
                                                    menu_a_open.set(*o);
                                                },
                                            )
                                            .trigger(
                                                button()
                                                    .accessibility_label(Some("MenuA".into()))
                                                    .child("MenuA"),
                                            )
                                            .child(dropdown_menu_item().child("AlphaOption"))
                                            .child(
                                                dropdown_menu_item()
                                                    .close_on_select(false)
                                                    .on_select(move || menu_b_open.set(true))
                                                    .child("TriggerMutexB"),
                                            ),
                                    )
                                    .child(
                                        dropdown_menu()
                                            .open(move || Some(menu_b_open.get()))
                                            .anchor_icon(Some(IconName::More))
                                            .on_open_change(
                                                move |ev: &nsh_miuix::DropdownMenuEvent| {
                                                    let nsh_miuix::DropdownMenuEvent::OpenChange(
                                                        o,
                                                        _,
                                                    ) = ev;
                                                    menu_b_open.set(*o);
                                                },
                                            )
                                            .trigger(
                                                button()
                                                    .accessibility_label(Some("MenuB".into()))
                                                    .child("MenuB"),
                                            )
                                            .child(dropdown_menu_item().child("BetaOption")),
                                    )
                                    .child(
                                        button()
                                            .on_press(move || menu_b_open.set(true))
                                            .child("ForceOpenB"),
                                    ),
                            )
                            .child(
                                dropdown_preference()
                                    .title("DropdownPref (W)")
                                    .window_mode(true)
                                    .items(long_items.clone())
                                    .value(move || SelectValue::Controlled(dd_w_val.get()))
                                    .on_change(move |v: &Option<SharedString>| {
                                        dd_w_val.set(v.clone())
                                    }),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .gap(px(8.0))
                                    .child(
                                        button()
                                            .on_press(move || {
                                                toasts.set(
                                                    (1..=10)
                                                        .map(|i| ToastItem {
                                                            id: format!("t-{i}").into(),
                                                            message: format!("QueueItem-{i}")
                                                                .into(),
                                                            variant: SnackbarVariant::Default,
                                                            action_label: None,
                                                            dismissible: false,
                                                        })
                                                        .collect(),
                                                );
                                            })
                                            .child("Push10Toasts"),
                                    )
                                    .child(
                                        button()
                                            .on_press(move || dlg_open.set(true))
                                            .child("OpenFullDialog"),
                                    )
                                    .child(
                                        button()
                                            .on_press(move || sheet_open.set(true))
                                            .child("OpenFullSheet"),
                                    ),
                            )
                            .child(
                                dialog()
                                    .open(move || dlg_open.get())
                                    .center_in_content(true)
                                    .title(Some("FullWinDlg".into()))
                                    .confirm_text(Some("OK".into()))
                                    .on_confirm(move || dlg_open.set(false))
                                    .on_open_change(move |o: &bool| dlg_open.set(*o)),
                            )
                            .child(
                                bottom_sheet()
                                    .open(move || sheet_open.get())
                                    .center_in_content(true)
                                    .title(Some("FullWinSheet".into()))
                                    .on_open_change(move |ev: &nsh_miuix::BottomSheetEvent| {
                                        if let nsh_miuix::BottomSheetEvent::OpenChange(o, _) = ev {
                                            sheet_open.set(*o);
                                        }
                                    })
                                    .child(
                                        view()
                                            .w_full()
                                            .flex_col()
                                            .gap(px(12.0))
                                            .child(
                                                switch_preference()
                                                    .title("Allow Dismiss")
                                                    .checked(true),
                                            )
                                            .child(
                                                switch_preference()
                                                    .title("Enable NestedScroll")
                                                    .checked(true),
                                            )
                                            .child(text_field().label(Some("SheetField".into())))
                                            .child(
                                                switch_preference()
                                                    .title("SwitchPref")
                                                    .checked(false),
                                            ),
                                    ),
                            ),
                    ),
                ),
            ),
        )
        .child(tab_pane().value("icon").child(text("IconTabBody")))
        .child(tab_pane().value("settings").child(text("SettingsTabBody")));

    scaffold()
        .floating_navigation_rail(true)
        .show_navigation_rail(false)
        .show_top_capsule(false)
        .show_bottom_bar(false)
        .glass_rail(
            glass_navigation_rail()
                .expanded(move || rail_expanded.get())
                .visible(true)
                .active(move || active_tab.get())
                .items(primary_items)
                .on_select(move |id: &SharedString| active_tab.set(id.clone()))
                .on_expanded_change(move |exp: &bool| rail_expanded.set(*exp)),
        )
        .snackbar(toaster().items(move || toasts.get()))
        .child(
            nav_stack()
                .open(move || subpage_open.get())
                .base(base_deck)
                .child(
                    view().w_full().h_full().flex_col().child(
                        top_app_bar()
                            .title("PullToRefresh")
                            .large(false)
                            .navigation(
                                icon_button()
                                    .icon(Some(IconName::Back))
                                    .accessibility_label(Some("SubBack".into()))
                                    .on_press(move || subpage_open.set(false)),
                            ),
                    ),
                ),
        )
}

#[test]
fn phase10_nine_item_regression_suite() {
    let (mut app, _log) = start_with_observer::<Phase10ReworkHarness>(1280.0, 800.0);

    // 1. P0 Top-Capsule freeze regression:
    //    Collapse sidebar -> switch tabs (`Icon` -> `Home`) in Top Capsule mode (`snap = false`)
    //    -> click inside Home MUST work -> expand back to sidebar -> click inside Home MUST work!
    app.press("label:Toggle Sidebar").unwrap();
    app.wait_for("label:Show Sidebar").unwrap();
    app.press("id:glass-navigation-rail >> label:Icon").unwrap();
    app.wait_for("text:IconTabBody").unwrap();
    app.press("id:glass-navigation-rail >> label:Home").unwrap();
    app.wait_for("text:HomeClicks:0").unwrap();
    app.press("text:HomeClicks:0").unwrap();
    app.wait_for("text:HomeClicks:1").unwrap();
    app.press("label:Show Sidebar").unwrap();
    app.wait_for("label:Toggle Sidebar").unwrap();
    app.press("text:HomeClicks:1").unwrap();
    app.wait_for("text:HomeClicks:2").unwrap();

    // 2. Subpage `<  Title` linked shift when collapsing Sidebar -> Top Capsule
    app.press("text:Open PullToRefresh").unwrap();
    app.wait_for("id:top-app-bar-title").unwrap();
    let title_expanded = app
        .screen()
        .layout("id:top-app-bar-title")
        .unwrap()
        .unwrap()
        .bounds;
    app.press("label:Toggle Sidebar").unwrap();
    app.wait_for("label:Show Sidebar").unwrap();
    let title_collapsed = app
        .screen()
        .layout("id:top-app-bar-title")
        .unwrap()
        .unwrap()
        .bounds;
    let back_box = app
        .screen()
        .layout("label:SubBack")
        .unwrap()
        .unwrap()
        .bounds;
    let capsule_box = app
        .screen()
        .layout("id:glass-navigation-rail")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        title_collapsed.origin.x.0 < title_expanded.origin.x.0 - 40.0,
        "Subpage title must glide left when Top Capsule opens: expanded={:?} collapsed={:?}",
        title_expanded,
        title_collapsed
    );
    assert!(
        title_collapsed.origin.x.0 >= back_box.origin.x.0 + back_box.size.width.0 - 2.0
            && title_collapsed.origin.x.0 + title_collapsed.size.width.0
                <= capsule_box.origin.x.0 + 4.0,
        "Subpage title must sit right of `<` ({:?}) and clear centered capsule ({:?}): {:?}",
        back_box,
        capsule_box,
        title_collapsed
    );
    app.press("label:Show Sidebar").unwrap();
    app.wait_for("label:Toggle Sidebar").unwrap();
    app.press("label:SubBack").unwrap();
    app.wait_for_gone("label:SubBack", Duration::from_millis(800))
        .unwrap();

    // 3. Popup outside-click dismiss + global single-active mutex + DropdownPref (W) auto-grow width
    app.press("label:MenuA").unwrap();
    app.wait_for("text:AlphaOption").unwrap();
    app.press("id:glass-popup-backdrop").unwrap();
    app.wait_for_gone("text:AlphaOption", Duration::from_millis(800))
        .unwrap();

    // Mutex: open MenuA, then trigger MenuB while MenuA is open -> MenuA must auto-close cleanly!
    app.press("label:MenuA").unwrap();
    app.wait_for("text:AlphaOption").unwrap();
    app.press("text:TriggerMutexB").unwrap();
    app.wait_for("text:BetaOption").unwrap();
    app.wait_for_gone("text:AlphaOption", Duration::from_millis(800))
        .unwrap();
    app.press("id:glass-popup-backdrop").unwrap();
    app.wait_for_gone("text:BetaOption", Duration::from_millis(800))
        .unwrap();

    // DropdownPref (W) single-line auto-grow width > 280px
    app.press("text:DropdownPref (W)").unwrap();
    app.wait_for("text:/Option 12/").unwrap();
    let dd_w_panel = app
        .screen()
        .layout("id:glass-popup-panel")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        dd_w_panel.size.width.0 > 280.0,
        "DropdownPref (W) must auto-grow wider than 280px for single-line long option, got {:?}",
        dd_w_panel
    );
    app.press("id:glass-popup-backdrop").unwrap();
    app.wait_for_gone("id:glass-popup-panel", Duration::from_millis(800))
        .unwrap();

    // 4. Full-window Dialog & non-collapsed BottomSheet centering (run before 10-toast stack covers page)
    app.press("text:OpenFullDialog").unwrap();
    app.wait_for("text:FullWinDlg").unwrap();
    let d_bg = app
        .screen()
        .layout("id:dialog-backdrop")
        .unwrap()
        .unwrap()
        .bounds;
    let d_card = app
        .screen()
        .layout("id:dialog-panel")
        .unwrap()
        .unwrap()
        .bounds;
    assert!((d_bg.size.width.0 - 1280.0).abs() <= 2.0);
    assert!(((d_card.origin.x.0 + d_card.size.width.0 * 0.5) - 640.0).abs() <= 3.0);
    app.press("text:OK").unwrap();
    app.wait_for_gone("text:FullWinDlg", Duration::from_millis(800))
        .unwrap();

    app.press("text:OpenFullSheet").unwrap();
    app.wait_for("text:FullWinSheet").unwrap();
    app.wait_for("text:Allow Dismiss").unwrap();
    app.wait_for("text:Enable NestedScroll").unwrap();
    app.wait_for("text:SwitchPref").unwrap();
    let s_bg = app
        .screen()
        .layout("id:bottom-sheet-backdrop")
        .unwrap()
        .unwrap()
        .bounds;
    let s_panel = app
        .screen()
        .layout("id:bottom-sheet-panel")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        (s_bg.size.width.0 - 1280.0).abs() <= 2.0,
        "BottomSheet backdrop must span full 1280px window, got {:?}",
        s_bg
    );
    assert!(
        ((s_panel.origin.x.0 + s_panel.size.width.0 * 0.5) - 640.0).abs() <= 3.0,
        "BottomSheet panel must center in full window (640), got {:?}",
        s_panel
    );
    assert!(
        s_panel.size.height.0 > 220.0,
        "BottomSheet body must NOT collapse to a thin strip (> 220px), got {:?}",
        s_panel
    );
    app.press_key("Escape").unwrap();
    app.wait_for_gone("text:FullWinSheet", Duration::from_millis(800))
        .unwrap();

    // 5. Unlimited Snackbar queue: 10 simultaneous toasts mounted with zero truncation
    app.press("text:Push10Toasts").unwrap();
    for i in 1..=10 {
        app.wait_for(&format!("text:QueueItem-{i}")).unwrap();
    }
}

// ── 8. Final 7-Item Polish Regression Suite ──────────────────────────────────

#[component]
fn Polish7Harness() -> impl IntoElement {
    let tab = signal(SharedString::from("home"));
    let nav_tab = signal(SharedString::from("blur"));
    let vol = signal(50.0_f64);
    let vol_presses = signal(0_u32);
    let toasts = signal(vec![
        ToastItem {
            id: SharedString::from("t1"),
            message: SharedString::from("Older Toast"),
            variant: SnackbarVariant::Default,
            action_label: None,
            dismissible: true,
        },
        ToastItem {
            id: SharedString::from("t2"),
            message: SharedString::from("Newest Toast"),
            variant: SnackbarVariant::Default,
            action_label: None,
            dismissible: true,
        },
    ]);

    let rail_items = vec![
        GlassNavItem {
            id: SharedString::from("home"),
            label: SharedString::from("Home"),
            icon: Some(IconName::HomeScreen),
            badge_text: None,
            badge_dot: false,
        },
        GlassNavItem {
            id: SharedString::from("icon"),
            label: SharedString::from("Icon"),
            icon: Some(IconName::Photos),
            badge_text: None,
            badge_dot: false,
        },
        GlassNavItem {
            id: SharedString::from("settings"),
            label: SharedString::from("Settings"),
            icon: Some(IconName::AppSettings),
            badge_text: None,
            badge_dot: false,
        },
    ];

    view()
        .relative()
        .w_full()
        .h_full()
        .flex_col()
        .child(
            view()
                .pt(px(64.0))
                .px(px(16.0))
                .flex_1()
                .flex_col()
                .gap(px(12.0))
                .child(
                    view()
                        .flex_row()
                        .gap(px(8.0))
                        .child(
                            button()
                                .on_press(move || nav_tab.set("icon".into()))
                                .child(text("SwitchToIcon")),
                        )
                        .child(
                            button()
                                .on_press(move || {
                                    toasts.update(|list| {
                                        list.retain(|t| t.id.as_str() != "t1");
                                    });
                                })
                                .child(text("DismissOlder")),
                        ),
                )
                .child(
                    view().w_full().h(px(120.0)).child(
                        tab_deck()
                            .active(move || nav_tab.get())
                            .snap(true)
                            .child(
                                tab_pane().value("blur").child(
                                    bg_effect_surface()
                                        .dynamic(true)
                                        .child(text("AuroraActive")),
                                ),
                            )
                            .child(tab_pane().value("icon").child(text("IconActive"))),
                    ),
                )
                .child(
                    arrow_preference()
                        .test_id("vol-row")
                        .title("Volume")
                        .end_text(move || {
                            Some(SharedString::from(format!("{}%", vol.get() as i32)))
                        })
                        .bottom(
                            slider()
                                .test_id("vol-slider")
                                .value(move || Some(vol.get()))
                                .min(0.0)
                                .max(100.0)
                                .on_change(move |v: &f64| vol.set(*v)),
                        )
                        .on_press(move || vol_presses.set(vol_presses.get_untracked() + 1)),
                )
                .child(text(move || format!("VolPresses:{}", vol_presses.get()))),
        )
        .child(
            navigation_bar()
                .floating(true)
                .glass(true)
                .child(
                    navigation_bar_item()
                        .label("Home")
                        .icon(Some(IconName::HomeScreen))
                        .selected(move || tab.get() == "home")
                        .on_press(move || tab.set("home".into())),
                )
                .child(
                    navigation_bar_item()
                        .label("Icon")
                        .icon(Some(IconName::Photos))
                        .selected(move || tab.get() == "icon")
                        .on_press(move || tab.set("icon".into())),
                )
                .child(
                    navigation_bar_item()
                        .label("Settings")
                        .icon(Some(IconName::AppSettings))
                        .selected(move || tab.get() == "settings")
                        .on_press(move || tab.set("settings".into())),
                ),
        )
        .child(
            glass_navigation_rail()
                .expanded(false)
                .visible(true)
                .active(move || tab.get())
                .items(rail_items)
                .on_select(move |id: &SharedString| tab.set(id.clone())),
        )
        .child(toaster().items(move || toasts.get()))
}

#[test]
fn polish7_concentric_capsules_bg_sleep_volume_and_snackbar_exit() {
    let (mut app, _log) = start_exclusive_with_observer::<Polish7Harness>(1000.0, 800.0);

    app.wait_for("id:glass-nav-bar-capsule").unwrap();
    app.wait_for("id:glass-nav-bar-indicator").unwrap();
    app.wait_for("id:glass-navigation-rail").unwrap();
    app.wait_for("id:glass-rail-indicator").unwrap();
    app.wait_for("id:glass-rail-toggle").unwrap();

    // 1. GlassNavigationBar concentric 4-side insets at FIRST item ("Home")
    let bar_cap = app
        .screen()
        .layout("id:glass-nav-bar-capsule")
        .unwrap()
        .unwrap()
        .bounds;
    let bar_ind_first = app
        .screen()
        .layout("id:glass-nav-bar-indicator")
        .unwrap()
        .unwrap()
        .bounds;
    let bar_top = bar_ind_first.origin.y.0 - bar_cap.origin.y.0;
    let bar_bot = (bar_cap.origin.y.0 + bar_cap.size.height.0)
        - (bar_ind_first.origin.y.0 + bar_ind_first.size.height.0);
    let bar_left = bar_ind_first.origin.x.0 - bar_cap.origin.x.0;
    assert!(
        (bar_top - bar_bot).abs() <= 1.0 && (bar_top - bar_left).abs() <= 1.0,
        "GlassNavigationBar first-item insets must be concentric (<=1px): top={bar_top:.2} bot={bar_bot:.2} left={bar_left:.2}"
    );

    // Collapsed GlassNavigationRail concentric insets at FIRST item ("Home")
    let rail_cap = app
        .screen()
        .layout("id:glass-navigation-rail")
        .unwrap()
        .unwrap()
        .bounds;
    let rail_toggle = app
        .screen()
        .layout("id:glass-rail-toggle")
        .unwrap()
        .unwrap()
        .bounds;
    let rail_ind_first = app
        .screen()
        .layout("id:glass-rail-indicator")
        .unwrap()
        .unwrap()
        .bounds;
    let rail_top = rail_ind_first.origin.y.0 - rail_cap.origin.y.0;
    let rail_bot = (rail_cap.origin.y.0 + rail_cap.size.height.0)
        - (rail_ind_first.origin.y.0 + rail_ind_first.size.height.0);
    let toggle_left = rail_toggle.origin.x.0 - rail_cap.origin.x.0;
    let first_gap = rail_ind_first.origin.x.0 - (rail_toggle.origin.x.0 + rail_toggle.size.width.0);
    assert!(
        (rail_top - rail_bot).abs() <= 1.0
            && (toggle_left - 6.0).abs() <= 1.0
            && (rail_toggle.size.width.0 - 44.0).abs() <= 1.0
            && (rail_toggle.size.height.0 - 44.0).abs() <= 1.0
            && first_gap.abs() <= 1.0,
        "Collapsed GlassNavigationRail must match GlassNavigationRail.kt:1287-1292 (44x44 toggle at x=6, first item at x=50): top={rail_top:.2} bot={rail_bot:.2} toggle_left={toggle_left:.2} toggle_size={:?} gap={first_gap:.2}",
        rail_toggle.size
    );

    // Switch to LAST item ("Settings") via uncovered top capsule (shared `tab` signal) and verify right inset on BOTH bars
    app.press("id:glass-navigation-rail >> label:Settings")
        .unwrap();
    app.run_for(Duration::from_millis(720)).unwrap();
    let bar_ind_last = app
        .screen()
        .layout("id:glass-nav-bar-indicator")
        .unwrap()
        .unwrap()
        .bounds;
    let bar_right = (bar_cap.origin.x.0 + bar_cap.size.width.0)
        - (bar_ind_last.origin.x.0 + bar_ind_last.size.width.0);
    assert!(
        (bar_top - bar_right).abs() <= 1.0,
        "GlassNavigationBar last-item right inset must match top ({bar_top:.2}): right={bar_right:.2}"
    );

    let rail_ind_last = app
        .screen()
        .layout("id:glass-rail-indicator")
        .unwrap()
        .unwrap()
        .bounds;
    let rail_right = (rail_cap.origin.x.0 + rail_cap.size.width.0)
        - (rail_ind_last.origin.x.0 + rail_ind_last.size.width.0);
    assert!(
        (rail_top - rail_right).abs() <= 1.0,
        "Collapsed GlassNavigationRail last-item right inset must match top ({rail_top:.2}): right={rail_right:.2}"
    );

    // 2. BgEffectSurface auto-suspends its FrameDriver immediately when switching to inactive tab
    let frames_before = bg_effect_frame_count();
    app.run_for(Duration::from_millis(180)).unwrap();
    let frames_active = bg_effect_frame_count();
    assert!(
        frames_active > frames_before,
        "BgEffectSurface must tick while active: before={frames_before} active={frames_active}"
    );
    app.press("text:SwitchToIcon").unwrap();
    app.wait_for("text:IconActive").unwrap();
    app.run_for(Duration::from_millis(48)).unwrap();
    let frames_after_switch = bg_effect_frame_count();
    app.run_for(Duration::from_millis(420)).unwrap();
    let frames_later = bg_effect_frame_count();
    assert_eq!(
        frames_later, frames_after_switch,
        "BgEffectSurface must stop ticking when its tab becomes inactive (was {frames_after_switch}, grew to {frames_later})"
    );

    // 3. Volume composite row outer Bounds encloses inner Slider Bounds cleanly
    let vol_row = app.screen().layout("id:vol-row").unwrap().unwrap().bounds;
    let vol_slider = app
        .screen()
        .layout("id:vol-slider")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        vol_slider.origin.x.0 >= vol_row.origin.x.0 - 0.5
            && vol_slider.origin.y.0 >= vol_row.origin.y.0 - 0.5
            && vol_slider.origin.x.0 + vol_slider.size.width.0
                <= vol_row.origin.x.0 + vol_row.size.width.0 + 0.5
            && vol_slider.origin.y.0 + vol_slider.size.height.0
                <= vol_row.origin.y.0 + vol_row.size.height.0 + 0.5,
        "Volume composite row {:?} must completely enclose inner Slider {:?}",
        vol_row,
        vol_slider
    );

    // Clicking title header fires row Press cleanly
    app.press("text:Volume").unwrap();
    app.wait_for("text:VolPresses:1").unwrap();

    // 4. Snackbar simultaneous height-collapse exit: dismissing Older Toast removes it cleanly with zero stall
    app.wait_for("text:Older Toast").unwrap();
    app.wait_for("text:Newest Toast").unwrap();
    let newest_y_before = app
        .screen()
        .layout("text:Newest Toast")
        .unwrap()
        .unwrap()
        .bounds
        .origin
        .y
        .0;
    app.press("text:DismissOlder").unwrap();
    app.run_for(Duration::from_millis(80)).unwrap();
    // Still animating (not 0ms hard-cut), then settles cleanly gone
    app.wait_for_gone("text:Older Toast", Duration::from_millis(900))
        .unwrap();
    let newest_y_after = app
        .screen()
        .layout("text:Newest Toast")
        .unwrap()
        .unwrap()
        .bounds
        .origin
        .y
        .0;
    assert!(
        (newest_y_after - newest_y_before).abs() <= 4.0,
        "Bottom-anchored Newest Toast must stay anchored cleanly as Older Toast collapses above: before={newest_y_before} after={newest_y_after}"
    );
}

// ── 10. Comprehensive 11-Workstream Headless Regression Suite ──
// Covers: Monet crash immunity + HCT recoloring, Hover audit, First-frame Progress/Slider
// geometry, OS4 GlassDropdownPopup flight & alignment, Scrollbar inset + ScrollEndHaptic,
// TabDeck Pager User Scroll + Default/Cross-Axis arbitration, 3-state Badge + FloatingToolbar
// + Glass FAB, NavStack Swipe Back + Block Input During Transition, and Global Scale spring.

#[component]
fn MonetProbeContent() -> impl IntoElement {
    let t = theme();
    text(move || {
        let p = t.color(nsh_miuix::theme::semantic::PRIMARY);
        format!("monet-primary={}", p.light.to_hex())
    })
}

#[component]
fn MonetAndFirstFrameHarness() -> impl IntoElement {
    let key_idx = signal(0_i32);
    let style_idx = signal(0_i32);
    let key_items = vec![
        SelectItem::new("0", "Default"),
        SelectItem::new("1", "Blue"),
        SelectItem::new("2", "Green"),
        SelectItem::new("3", "Purple"),
        SelectItem::new("4", "Yellow"),
        SelectItem::new("5", "Orange"),
        SelectItem::new("6", "Pink"),
        SelectItem::new("7", "Teal"),
    ];
    let style_items = vec![
        SelectItem::new("0", "TonalSpot"),
        SelectItem::new("2", "Vibrant"),
        SelectItem::new("9", "Cmf"),
    ];

    theme_scope()
        .monet_enabled(true)
        .monet_key_color(move || key_idx.get())
        .monet_palette_style(move || style_idx.get())
        .surface(true)
        .child(
            view()
                .w_full()
                .h_full()
                .p(px(24.0))
                .flex_col()
                .gap(px(16.0))
                .child(monet_probe_content())
                .child(
                    view().w(px(300.0)).child(
                        progress_indicator()
                            .variant(ProgressVariant::Linear)
                            .value(30.0_f32),
                    ),
                )
                .child(
                    view().w(px(300.0)).child(
                        slider()
                            .value(Some(70.0_f64))
                            .min(0.0)
                            .max(100.0)
                            .accessibility_label(Some("FirstFrameSlider".into())),
                    ),
                )
                .child(
                    dropdown_preference()
                        .title("Key Color")
                        .items(key_items)
                        .value(move || Some(SharedString::from(key_idx.get().to_string())))
                        .on_change(move |v: &Option<SharedString>| {
                            if let Some(s) = v
                                && let Ok(n) = s.as_str().parse::<i32>()
                            {
                                key_idx.set(n);
                            }
                        }),
                )
                .child(
                    dropdown_preference()
                        .title("Palette Style")
                        .items(style_items)
                        .value(move || Some(SharedString::from(style_idx.get().to_string())))
                        .on_change(move |v: &Option<SharedString>| {
                            if let Some(s) = v
                                && let Ok(n) = s.as_str().parse::<i32>()
                            {
                                style_idx.set(n);
                            }
                        }),
                )
                .child(
                    morph_trigger()
                        .test_id("hover-icon-cell")
                        .corner_radius(12.0)
                        .child(view().w(px(48.0)).h(px(48.0)).child(text("IconCell"))),
                ),
        )
}

#[test]
fn monet_crash_immunity_first_frame_geometry_and_glass_dropdown_flight() {
    let (mut app, log) = start_with_observer::<MonetAndFirstFrameHarness>(960.0, 720.0);

    // 1. First-frame ProgressIndicator(30%) & Slider(70%): ZERO clock ticks, ZERO clicks!
    //    Linear ProgressIndicator uses fixed `w_full()` + GPU `translateX` (`-(W - H) * (1 - 0.30)`)
    //    so progress updates trigger ZERO Taffy layout reflows while keeping exact capsule geometry.
    let p_track = app
        .screen()
        .layout("id:progress-linear-track")
        .unwrap()
        .unwrap()
        .bounds;
    let p_fill = app
        .screen()
        .layout("id:progress-linear-fill")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        (p_fill.origin.x.0 - p_track.origin.x.0).abs() <= 1.0
            && (p_fill.size.width.0 - p_track.size.width.0).abs() <= 1.0,
        "Progress fill must use fixed full-track width (zero Taffy reflow): fill={:?} track={:?}",
        p_fill,
        p_track
    );
    let expected_tx = -((p_track.size.width.0 - p_track.size.height.0).max(0.0)) * (1.0 - 0.30);
    let saw_expected_tx = log.lock().unwrap().iter().any(|b| {
        b.raw_ops.iter().any(|op| {
            matches!(
                op,
                AnimationOp::Set { value, .. } if (*value - expected_tx).abs() <= 2.0
            )
        })
    });
    assert!(
        saw_expected_tx,
        "Progress(30%) first-frame GPU translateX must snap to {expected_tx:.2}"
    );
    let lin_a11y = app
        .screen()
        .accessibility(Some("id:progress-linear-track"))
        .unwrap()
        .expect("progress-linear-track a11y");
    assert_eq!(lin_a11y.value.as_deref(), Some("30%"));

    let s_track = app
        .screen()
        .layout("id:slider-track")
        .unwrap()
        .unwrap()
        .bounds;
    let s_fill = app
        .screen()
        .layout("id:slider-active-fill")
        .unwrap()
        .unwrap()
        .bounds;
    let s_thumb = app
        .screen()
        .layout("id:slider-thumb")
        .unwrap()
        .unwrap()
        .bounds;
    let sr = s_track.size.height.0 * 0.5;
    let expected_sw = 2.0 * sr + 0.70 * (s_track.size.width.0 - 2.0 * sr);
    let expected_cx = s_track.origin.x.0 + sr + 0.70 * (s_track.size.width.0 - 2.0 * sr);
    let actual_cx = s_thumb.origin.x.0 + s_thumb.size.width.0 * 0.5;
    assert!(
        (s_fill.origin.x.0 - s_track.origin.x.0).abs() <= 1.0
            && (s_fill.size.width.0 - expected_sw).abs() <= 2.5
            && (actual_cx - expected_cx).abs() <= 2.5,
        "Slider(70%) frame-0 geometry mismatch: track={:?} fill={:?} thumb={:?} expected_sw={expected_sw:.2} expected_cx={expected_cx:.2}",
        s_track,
        s_fill,
        s_thumb
    );

    // 2. Monet dropdown switching never crashes and updates resolved PRIMARY color dynamically
    let initial_primary = app
        .screen()
        .texts()
        .into_iter()
        .find(|s| s.starts_with("monet-primary="))
        .unwrap()
        .to_owned();
    app.press("text:Key Color").unwrap();
    app.run_for(Duration::from_millis(80)).unwrap();
    // Unclipped flying trigger text exists mid-flight and popup panel is visible
    assert!(
        app.screen()
            .layout("id:glass-popup-panel")
            .unwrap()
            .is_some(),
        "GlassDropdownPopup panel must open on Key Color press"
    );
    app.wait_for("text:Green").unwrap();
    let panel = app
        .screen()
        .layout("id:glass-popup-panel")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        panel.origin.y.0 >= 11.0 && panel.origin.y.0 + panel.size.height.0 <= 709.0,
        "GlassDropdownPopup must stay clamped inside viewport safe margin: {:?}",
        panel
    );
    app.press("id:glass-popup-panel >> text:Green").unwrap();
    app.wait_for_gone("id:glass-popup-panel", Duration::from_millis(900))
        .unwrap();
    let green_primary = app
        .screen()
        .texts()
        .into_iter()
        .find(|s| s.starts_with("monet-primary="))
        .unwrap()
        .to_owned();
    assert_ne!(
        initial_primary, green_primary,
        "Monet Key Color switch Default -> Green must update PRIMARY color"
    );

    // Switch Palette Style -> Cmf without any 0xFFFFFFFF / disposed-handle crash
    app.press("text:Palette Style").unwrap();
    app.wait_for("text:Cmf").unwrap();
    app.press("id:glass-popup-panel >> text:Cmf").unwrap();
    app.wait_for_gone("id:glass-popup-panel", Duration::from_millis(900))
        .unwrap();

    // 3. Hover indication node exists inside MorphTrigger (IconPage cell)
    assert!(
        app.screen()
            .layout("id:hover-icon-cell >> id:miuix-indication-hover")
            .unwrap()
            .is_some(),
        "MorphTrigger icon cell must mount miuix-indication-hover overlay"
    );
}

#[component]
fn ScrollHapticAndPagerHarness() -> impl IntoElement {
    let haptic_on = signal(true);
    let user_scroll = signal(true);
    let mode = signal(PagerGestureMode::CrossAxis);
    let active_tab = signal(SharedString::from("p0"));
    let slider_val = signal(20.0_f64);

    view()
        .w_full()
        .h_full()
        .flex_col()
        .child(
            view()
                .flex_row()
                .gap(px(8.0))
                .p(px(8.0))
                .child(text(move || {
                    format!(
                        "tab={} sl={:.0}",
                        active_tab.get(),
                        slider_val.get().round()
                    )
                }))
                .child(
                    button()
                        .on_press(move || haptic_on.update(|v| *v = !*v))
                        .child(text("ToggleHaptic")),
                )
                .child(
                    button()
                        .on_press(move || user_scroll.update(|v| *v = !*v))
                        .child(text("ToggleUserScroll")),
                )
                .child(
                    button()
                        .on_press(move || {
                            mode.set(match mode.get_untracked() {
                                PagerGestureMode::Default => PagerGestureMode::CrossAxis,
                                PagerGestureMode::CrossAxis => PagerGestureMode::Default,
                            });
                        })
                        .child(text("ToggleMode")),
                ),
        )
        .child(
            tab_deck()
                .active(move || active_tab.get())
                .user_scroll(move || user_scroll.get())
                .gesture_mode(move || mode.get())
                .on_change(move |v: &SharedString| active_tab.set(v.clone()))
                .child(
                    tab_pane().value("p0").child(
                        scroll_area()
                            .test_id("haptic-scroll")
                            .top_inset(48.0)
                            .bottom_inset(64.0)
                            .scroll_end_haptic(move || Some(haptic_on.get()))
                            .child(
                                view()
                                    .w_full()
                                    .p(px(20.0))
                                    .flex_col()
                                    .gap(px(16.0))
                                    .child(
                                        slider()
                                            .value(move || Some(slider_val.get()))
                                            .min(0.0)
                                            .max(100.0)
                                            .accessibility_label(Some("PagerInnerSlider".into()))
                                            .on_change(move |v: &f64| slider_val.set(*v)),
                                    )
                                    .child(
                                        view()
                                            .test_id("pager-drag-zone")
                                            .w_full()
                                            .h(px(1200.0))
                                            .child(text("Pane Zero Content")),
                                    ),
                            ),
                    ),
                )
                .child(
                    tab_pane().value("p1").child(
                        view()
                            .test_id("pager-p1-zone")
                            .w_full()
                            .h_full()
                            .p(px(24.0))
                            .child(text("Pane One Content")),
                    ),
                )
                .child(
                    tab_pane()
                        .value("p2")
                        .child(view().w_full().h_full().child(text("Pane Two Content"))),
                ),
        )
}

#[test]
fn scrollbar_insets_scroll_end_haptic_and_pager_user_scroll_arbitration() {
    let (mut app, _log) =
        start_exclusive_with_observer::<ScrollHapticAndPagerHarness>(800.0, 600.0);
    reset_scroll_end_haptic_count();

    // 1. Scrollbar track honors top_inset(48) and bottom_inset(64)
    let sa_box = app
        .screen()
        .layout("id:haptic-scroll")
        .unwrap()
        .unwrap()
        .bounds;
    let vbar = app
        .screen()
        .layout("id:scroll-area-vbar")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        vbar.origin.y.0 >= sa_box.origin.y.0 + 47.0
            && (vbar.origin.y.0 + vbar.size.height.0)
                <= (sa_box.origin.y.0 + sa_box.size.height.0 - 63.0),
        "Scrollbar track must clear top_inset(48) and bottom_inset(64): vbar={:?} scroll={:?}",
        vbar,
        sa_box
    );

    // 2. ScrollEndHaptic fires once on bottom arrival, debounces repeat, re-arms on return to top, silent when OFF
    app.scroll("id:haptic-scroll", px(1600.0)).unwrap();
    let after_bottom = scroll_end_haptic_count();
    assert_eq!(
        after_bottom, 1,
        "Reaching bottom must fire 1 boundary haptic"
    );
    let _ = app.scroll("id:haptic-scroll", px(400.0));
    assert_eq!(
        scroll_end_haptic_count(),
        1,
        "Repeating scroll while already at bottom must not spam haptics"
    );
    app.scroll("id:haptic-scroll", px(-2000.0)).unwrap();
    assert_eq!(
        scroll_end_haptic_count(),
        2,
        "Returning to top after leaving bottom must fire 1 top boundary haptic"
    );
    // Turn haptic OFF -> scrolling to bottom fires 0 additional haptics
    app.press("text:ToggleHaptic").unwrap();
    app.scroll("id:haptic-scroll", px(1600.0)).unwrap();
    assert_eq!(
        scroll_end_haptic_count(),
        2,
        "Disabled ScrollEndHaptic must emit zero haptics"
    );
    app.scroll("id:haptic-scroll", px(-1600.0)).unwrap();

    // 3. Inner Slider drag does NOT hijack TabDeck page swipe
    app.drag(
        "label:PagerInnerSlider",
        point(px(180.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    assert!(
        app.screen().texts().iter().any(|s| s.contains("tab=p0")),
        "Dragging inner Slider must NOT trigger TabDeck swipe; texts={:?}",
        app.screen().texts()
    );
    assert!(
        !app.screen().texts().iter().any(|s| s.ends_with("sl=20")),
        "Dragging inner Slider must still update Slider value"
    );

    // 4. Cross-Axis mode allows horizontal TabDeck swipe immediately even right after vertical scroll
    app.scroll("id:haptic-scroll", px(120.0)).unwrap();
    app.drag(
        "id:pager-drag-zone",
        point(px(-460.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:Pane One Content").unwrap();
    assert!(app.screen().texts().iter().any(|s| s.contains("tab=p1")));

    // 5. Disabling user_scroll blocks horizontal swipe
    app.press("text:ToggleUserScroll").unwrap();
    app.drag(
        "id:pager-p1-zone",
        point(px(-460.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    assert!(
        app.screen().texts().iter().any(|s| s.contains("tab=p1")),
        "TabDeck with user_scroll=false must not switch pages on drag"
    );
}

#[component]
fn BadgeToolbarFabHarness() -> impl IntoElement {
    let expanded = signal(true);
    let show_bar = signal(false);
    let toolbar_pos = signal(FloatingToolbarPosition::TopStart);

    scaffold()
        .show_navigation_rail(false)
        .floating_navigation_rail(true)
        .show_bottom_bar(move || show_bar.get())
        .floating_bottom_bar(true)
        .fab_position(FabPosition::Center)
        .glass_rail(
            glass_navigation_rail()
                .expanded(move || expanded.get())
                .visible(move || !show_bar.get())
                .active("home")
                .items(vec![
                    GlassNavItem {
                        id: "home".into(),
                        label: "Home".into(),
                        icon: Some(IconName::HomeScreen),
                        badge_text: None,
                        badge_dot: false,
                    },
                    GlassNavItem {
                        id: "icon".into(),
                        label: "Icon".into(),
                        icon: Some(IconName::Photos),
                        badge_text: Some("8".into()),
                        badge_dot: false,
                    },
                    GlassNavItem {
                        id: "textstyle".into(),
                        label: "TextStyle".into(),
                        icon: Some(IconName::Book),
                        badge_text: None,
                        badge_dot: true,
                    },
                ])
                .show_badges(true),
        )
        .bottom_bar(
            navigation_bar()
                .floating(true)
                .glass(true)
                .child(
                    navigation_bar_item()
                        .label("Home")
                        .icon(Some(IconName::HomeScreen))
                        .selected(true),
                )
                .child(
                    navigation_bar_item()
                        .label("Icon")
                        .icon(Some(IconName::Photos))
                        .badge(
                            badge()
                                .variant(BadgeVariant::Destructive)
                                .text(Some("8".into())),
                        ),
                ),
        )
        .floating_toolbar(
            floating_toolbar()
                .visible(true)
                .position(move || toolbar_pos.get())
                .orientation(FloatingToolbarOrientation::Horizontal)
                .glass(true)
                .child(icon_button().icon(IconName::Edit)),
        )
        .floating_action_button(
            floating_action_button()
                .icon(Some(IconName::Link))
                .glass(true)
                .accessibility_label(Some("GlassFAB".into())),
        )
        .child(
            scroll_sync().child(
                view()
                    .w_full()
                    .h_full()
                    .flex_col()
                    .child(top_app_bar().title("SafeTop").large(false))
                    .child(
                        view()
                            .pt(px(120.0))
                            .pl(px(300.0))
                            .pr(px(20.0))
                            .flex_row()
                            .gap(px(12.0))
                            .child(
                                button()
                                    .on_press(move || expanded.update(|v| *v = !*v))
                                    .child(text("CollapseRail")),
                            )
                            .child(
                                button()
                                    .on_press(move || show_bar.update(|v| *v = !*v))
                                    .child(text("SwitchMobile")),
                            ),
                    ),
            ),
        )
}

#[test]
fn three_state_badge_floating_toolbar_safe_area_and_glass_fab() {
    let (mut app, _log) = start_with_observer::<BadgeToolbarFabHarness>(1280.0, 800.0);

    // 1. Expanded left sidebar: badge overlays leading 28px icon top-right (`x - rail.x < 64`)
    let rail_exp = app
        .screen()
        .layout("id:glass-navigation-rail")
        .unwrap()
        .unwrap()
        .bounds;
    let badge_exp = app
        .screen()
        .layout("id:glass-rail-badge-icon")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        badge_exp.origin.x.0 - rail_exp.origin.x.0 < 64.0,
        "Expanded rail badge must overlay leading icon top-right, not row far-right: badge={:?} rail={:?}",
        badge_exp,
        rail_exp
    );

    // 2. FloatingToolbar(TopStart) sits BELOW TopAppBar (52px) & RIGHT of expanded sidebar
    let tb = app
        .screen()
        .layout("id:floating-toolbar")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        tb.origin.x.0 >= rail_exp.origin.x.0 + rail_exp.size.width.0 - 1.0 && tb.origin.y.0 >= 52.0,
        "FloatingToolbar(TopStart) must clear sidebar & TopAppBar: tb={:?} rail={:?}",
        tb,
        rail_exp
    );

    // 3. Glass FAB(Center) is 56x56 and horizontally centered inside right content pane
    let pane = app
        .screen()
        .layout("id:scaffold-main-content")
        .unwrap()
        .unwrap()
        .bounds;
    let fab = app
        .screen()
        .layout("id:floating-action-button")
        .unwrap()
        .unwrap()
        .bounds;
    let pane_cx = pane.origin.x.0 + pane.size.width.0 * 0.5;
    let fab_cx = fab.origin.x.0 + fab.size.width.0 * 0.5;
    assert!(
        (fab.size.width.0 - 56.0).abs() <= 1.5
            && (fab.size.height.0 - 56.0).abs() <= 1.5
            && (fab_cx - pane_cx).abs() <= 4.0,
        "Glass FAB(Center) must be 56x56 centered in right pane: fab={:?} pane={:?}",
        fab,
        pane
    );

    // 4. Collapsed top capsule: badge moves inline right of text & vertically centered in 44px capsule
    app.press("text:CollapseRail").unwrap();
    app.run_for(Duration::from_millis(650)).unwrap();
    let rail_col = app
        .screen()
        .layout("id:glass-navigation-rail")
        .unwrap()
        .unwrap()
        .bounds;
    let badge_col = app
        .screen()
        .layout("id:glass-rail-badge-icon")
        .unwrap()
        .unwrap()
        .bounds;
    let col_cy = rail_col.origin.y.0 + rail_col.size.height.0 * 0.5;
    let badge_cy = badge_col.origin.y.0 + badge_col.size.height.0 * 0.5;
    assert!(
        badge_col.origin.x.0 > rail_col.origin.x.0 + 75.0 && (badge_cy - col_cy).abs() <= 4.0,
        "Collapsed top capsule badge must sit inline vertically centered right of label: badge={:?} cap={:?}",
        badge_col,
        rail_col
    );

    // 5. Bottom floating bar: badge overlays icon top-right cleanly
    app.press("text:SwitchMobile").unwrap();
    app.run_for(Duration::from_millis(450)).unwrap();
    assert!(
        app.screen()
            .layout("id:nav-bar-item-badge")
            .unwrap()
            .is_some(),
        "Bottom NavigationBarItem must mount nav-bar-item-badge"
    );
}

#[component]
fn SwipeBackAndBlockInputHarness() -> impl IntoElement {
    let open = signal(true);
    let swipe_enabled = signal(true);
    let block_input = signal(true);
    let base_clicks = signal(0_u32);
    let sub_clicks = signal(0_u32);
    let inner_slider = signal(30.0_f64);

    nav_stack()
        .open(move || open.get())
        .enable_swipe_back(move || swipe_enabled.get())
        .block_input_during_transition(move || block_input.get())
        .on_swipe_back(move || open.set(false))
        .base(
            view()
                .w_full()
                .h_full()
                .p(px(24.0))
                .flex_col()
                .gap(px(12.0))
                .child(text(move || {
                    format!(
                        "base={} sub={} sl={:.0}",
                        base_clicks.get(),
                        sub_clicks.get(),
                        inner_slider.get().round()
                    )
                }))
                .child(
                    button()
                        .on_press(move || base_clicks.update(|n| *n += 1))
                        .child(text("BaseBtn")),
                )
                .child(
                    button()
                        .on_press(move || open.set(true))
                        .child(text("PushAgain")),
                ),
        )
        .child(
            view()
                .test_id("swipe-subpage-body")
                .w_full()
                .h_full()
                .p(px(24.0))
                .flex_col()
                .gap(px(16.0))
                .child(text(move || {
                    format!(
                        "sub-open sub={} sl={:.0}",
                        sub_clicks.get(),
                        inner_slider.get().round()
                    )
                }))
                .child(
                    slider()
                        .value(move || Some(inner_slider.get()))
                        .min(0.0)
                        .max(100.0)
                        .accessibility_label(Some("SwipeInnerSlider".into()))
                        .on_change(move |v: &f64| inner_slider.set(*v)),
                )
                .child(
                    button()
                        .on_press(move || sub_clicks.update(|n| *n += 1))
                        .child(text("SubAction")),
                )
                .child(
                    button()
                        .on_press(move || swipe_enabled.set(false))
                        .child(text("DisableSwipe")),
                )
                .child(
                    button()
                        .on_press(move || open.set(false))
                        .child(text("PopNow")),
                ),
        )
}

#[test]
fn nav_stack_swipe_back_arbitration_and_block_input_during_transition() {
    let (mut app, log) = start_with_observer::<SwipeBackAndBlockInputHarness>(960.0, 720.0);

    // 1. Dragging inner Slider horizontally NEVER pops or moves NavStack
    app.drag(
        "label:SwipeInnerSlider",
        point(px(220.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    assert!(
        app.screen()
            .layout("id:subpage-container")
            .unwrap()
            .is_some()
            && !app.shows("sl=30"),
        "Inner Slider drag must update slider without popping NavStack"
    );

    // 2. Partial Left->Right drag (< 35%) held briefly before lifting rebounds cleanly without popping
    app.drag_and_hold(
        "id:swipe-subpage-body",
        point(px(140.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    app.run_for(Duration::from_millis(120)).unwrap();
    app.drop_held().unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(
        app.screen()
            .layout("id:subpage-container")
            .unwrap()
            .is_some(),
        "Partial swipe (< 35%) must rebound and keep subpage mounted"
    );

    // 3. Full Left->Right drag (> 35%) commits SwipeBack and pops subpage cleanly
    app.drag(
        "id:swipe-subpage-body",
        point(px(520.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    app.wait_for_gone("id:subpage-container", Duration::from_millis(1200))
        .unwrap();

    // 4. Re-push with Block Input During Transition: nav-stack-input-shield mounts on Push start
    //    and stays mounted until after the transition settles (deleted in a strictly later batch).
    log.lock().unwrap().clear();
    app.press("text:PushAgain").unwrap();
    {
        let batches = log.lock().unwrap();
        let shield_created = batches.iter().position(|b| {
            b.item_debugs
                .iter()
                .any(|d| d.contains("nav-stack-input-shield"))
        });
        let shield_deleted = batches
            .iter()
            .enumerate()
            .skip(shield_created.unwrap_or(0) + 1)
            .find(|(_, b)| b.deletes > 0)
            .map(|(i, _)| i);
        assert!(
            shield_created.is_some() && shield_deleted.is_some(),
            "Push with block_input_during_transition must mount nav-stack-input-shield and unmount it only after settle: created={shield_created:?} deleted={shield_deleted:?}"
        );
    }
    assert!(
        app.screen()
            .layout("id:nav-stack-input-shield")
            .unwrap()
            .is_none(),
        "Input shield must be unmounted once Push transition settles"
    );
    app.press("text:SubAction").unwrap();
    assert!(
        app.screen().texts().iter().any(|s| s.contains("sub=1")),
        "SubAction must become clickable once transition settles; texts={:?}",
        app.screen().texts()
    );

    // 5. Disable Swipe Back -> full Left->Right drag does NOT pop
    app.press("text:DisableSwipe").unwrap();
    app.drag(
        "id:swipe-subpage-body",
        point(px(520.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    app.run_for(Duration::from_millis(200)).unwrap();
    assert!(
        app.screen()
            .layout("id:subpage-container")
            .unwrap()
            .is_some(),
        "With enable_swipe_back=false, full swipe must not pop subpage"
    );

    // Pop with Block Input During Transition mounts nav-stack-input-shield during exit, then unmounts cleanly
    log.lock().unwrap().clear();
    app.press("text:PopNow").unwrap();
    app.wait_for_gone("id:subpage-container", Duration::from_millis(1200))
        .unwrap();
    {
        let batches = log.lock().unwrap();
        let shield_created = batches.iter().position(|b| {
            b.item_debugs
                .iter()
                .any(|d| d.contains("nav-stack-input-shield"))
        });
        let shield_deleted = batches
            .iter()
            .enumerate()
            .skip(shield_created.unwrap_or(0) + 1)
            .find(|(_, b)| b.deletes > 0)
            .map(|(i, _)| i);
        assert!(
            shield_created.is_some() && shield_deleted.is_some(),
            "Pop with block_input_during_transition must mount nav-stack-input-shield during exit: created={shield_created:?} deleted={shield_deleted:?}"
        );
    }
    app.press("text:BaseBtn").unwrap();
    assert!(
        app.screen()
            .texts()
            .iter()
            .any(|s| s.contains("base=1 sub=1")),
        "BaseBtn must be interactive after Pop settles; texts={:?}",
        app.screen().texts()
    );
}

#[component]
fn GlobalScaleDeferredHarness() -> impl IntoElement {
    let draft = signal(100.0_f64);
    let committed = signal(100.0_f64);

    theme_scope()
        .global_scale(move || (committed.get() as f32) / 100.0)
        .surface(true)
        .child(
            view()
                .w_full()
                .h_full()
                .p(px(24.0))
                .flex_col()
                .gap(px(16.0))
                .child(text(move || {
                    format!(
                        "draft={:.0}% committed={:.0}%",
                        draft.get().round(),
                        committed.get().round()
                    )
                }))
                .child(
                    view().w(px(300.0)).child(
                        slider()
                            .value(move || Some(draft.get()))
                            .min(80.0)
                            .max(110.0)
                            .step(1.0)
                            .accessibility_label(Some("GlobalScaleSlider".into()))
                            .on_change(move |v: &f64| draft.set(v.round()))
                            .on_change_end(move |v: &f64| {
                                let next = v.round().clamp(80.0, 110.0);
                                draft.set(next);
                                committed.set(next);
                            }),
                    ),
                )
                .child(
                    button()
                        .test_id("scaled-probe-btn")
                        .child(text("Scaled Probe")),
                ),
        )
}

#[test]
fn global_scale_defers_commit_until_release_then_springs_smoothly() {
    let (mut app, _log) = start_with_observer::<GlobalScaleDeferredHarness>(800.0, 600.0);

    let h_before = app
        .screen()
        .layout("id:scaled-probe-btn")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .height
        .0;

    // Drag left WITHOUT releasing: draft % updates immediately, committed scale & button height stay 100%
    app.drag_and_hold(
        "label:GlobalScaleSlider",
        point(px(-140.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    let texts_mid = app.screen().texts();
    assert!(
        texts_mid
            .iter()
            .any(|s| s.contains("committed=100%") && !s.contains("draft=100%")),
        "Dragging Global Scale without release must update ONLY draft % (not committed scale): {texts_mid:?}"
    );
    let h_while_dragging = app
        .screen()
        .layout("id:scaled-probe-btn")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .height
        .0;
    assert!(
        (h_while_dragging - h_before).abs() <= 0.5,
        "External UI bounds must remain 100% stable while dragging before release: before={h_before} during={h_while_dragging}"
    );

    // Release -> commits new scale & springs smoothly through intermediate frame to settled ~80%
    app.drop_held().unwrap();
    app.run_for(Duration::from_millis(80)).unwrap();
    let h_mid = app
        .screen()
        .layout("id:scaled-probe-btn")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .height
        .0;
    app.run_for(Duration::from_millis(620)).unwrap();
    let h_final = app
        .screen()
        .layout("id:scaled-probe-btn")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .height
        .0;
    assert!(
        h_mid < h_before - 0.5 && h_final < h_before - 4.0,
        "After release, Global Scale must spring-animate button height smoothly down: before={h_before:.2} mid={h_mid:.2} final={h_final:.2}"
    );
}

// ============================================================================
// Final 6-Item Polish Regression Suite:
// 1. Toaster burst GPU springs + single LayoutTransition + zero-hole dismiss
// 2. DropdownMenuSub expanded rounded-capsule hover indicators
// 3. Monet nav bar/indicator tinting, PRIMARY selected color & soft HCT surfaces
// 4. Collapsed GlassNavigationRail single-driver monotonic liquid pill flight
// 5. Global Scale ScaleGate freezing covered NavStack::base during spring flight
// ============================================================================

#[component]
fn FinalPolishToasterHarness() -> impl IntoElement {
    let items = signal(Vec::<ToastItem>::new());
    let next_id = stored(1_u32);

    let push_toast = move || {
        let id = next_id.get();
        next_id.replace(id + 1);
        items.update(|list| {
            list.push(ToastItem {
                id: SharedString::from(format!("t{id}")),
                message: SharedString::from(format!("Burst Toast #{id}")),
                action_label: None,
                variant: SnackbarVariant::Default,
                dismissible: true,
            });
        });
    };

    view()
        .w_full()
        .h_full()
        .relative()
        .child(
            view()
                .p(px(16.0))
                .flex_row()
                .gap(px(8.0))
                .child(
                    button()
                        .accessibility_label(Some("PushBurst6".into()))
                        .on_press(move || {
                            push_toast();
                            for step in 1..6_u64 {
                                set_timeout(Duration::from_millis(step * 20), move || {
                                    push_toast();
                                });
                            }
                        })
                        .child(text("Push6")),
                )
                .child(
                    button()
                        .accessibility_label(Some("DismissMiddle".into()))
                        .on_press(move || {
                            items.update(|list| list.retain(|it| it.id.as_str() != "t3"));
                        })
                        .child(text("DismissMid")),
                )
                .child(
                    button()
                        .accessibility_label(Some("DismissNewest".into()))
                        .on_press(move || {
                            items.update(|list| {
                                list.pop();
                            });
                        })
                        .child(text("DismissLast")),
                ),
        )
        .child(
            toaster()
                .items(move || items.get())
                .on_dismiss(move |id: &SharedString| {
                    let target = id.clone();
                    items.update(|list| list.retain(|it| it.id != target));
                }),
        )
}

#[test]
fn final_polish_toaster_burst_gpu_springs_and_zero_hole_exit() {
    let (mut app, log) = start_with_observer::<FinalPolishToasterHarness>(900.0, 700.0);

    // Rapidly burst 6 overlapping toasts 20ms apart (all animating concurrently).
    log.lock().unwrap().clear();
    app.press("label:PushBurst6").unwrap();
    app.run_for(Duration::from_millis(60)).unwrap();
    assert!(
        app.screen()
            .texts()
            .iter()
            .any(|s| s.contains("Burst Toast #4")),
        "At t=60ms into burst, overlapping toasts must be mounted live"
    );
    app.run_for(Duration::from_millis(60)).unwrap();
    assert!(
        app.screen()
            .texts()
            .iter()
            .any(|s| s.contains("Burst Toast #6")),
        "At t=120ms, all 6 burst toasts must be mounted live"
    );
    app.run_for(Duration::from_millis(520)).unwrap();

    let (spring_to_one, layout_count) = {
        let batches = log.lock().unwrap();
        let springs = batches
            .iter()
            .flat_map(|b| b.springs.iter())
            .filter(|(_, to)| (*to - 1.0).abs() < 0.05)
            .count();
        let layouts: usize = batches.iter().map(|b| b.layout_anims).sum();
        (springs, layouts)
    };
    assert!(
        spring_to_one >= 12,
        "Each of 6 burst toasts must run GPU slide + fade springs (got {spring_to_one} to-1.0 springs)"
    );
    assert!(
        layout_count >= 5,
        "Toaster stack_ref must trigger native LayoutTransition::spring on stack insert (got {layout_count})"
    );

    // Dismiss interior toast (#3): verify exit spring starts strictly before Delete + LayoutTransition fires.
    log.lock().unwrap().clear();
    app.press("label:DismissMiddle").unwrap();
    {
        let batches = log.lock().unwrap();
        assert_exit_survived_before_delete(&batches, "Toaster interior dismiss (#3)");
        let exit_layouts: usize = batches.iter().map(|b| b.layout_anims).sum();
        assert!(
            exit_layouts >= 1,
            "Interior dismiss must trigger stack_ref.animate_layout (got {exit_layouts})"
        );
    }

    // Dismiss bottom newest toast (#6): verify exit spring starts strictly before Delete + LayoutTransition fires.
    log.lock().unwrap().clear();
    app.press("label:DismissNewest").unwrap();
    {
        let batches = log.lock().unwrap();
        assert_exit_survived_before_delete(&batches, "Toaster newest dismiss (#6)");
        let exit_layouts: usize = batches.iter().map(|b| b.layout_anims).sum();
        assert!(
            exit_layouts >= 1,
            "Newest dismiss must trigger stack_ref.animate_layout (got {exit_layouts})"
        );
    }

    // Remaining 4 toasts (#1, #2, #4, #5) tightly stacked with zero empty hole.
    let final_texts = app.screen().texts();
    assert!(
        !final_texts.iter().any(|s| s.contains("Burst Toast #3"))
            && !final_texts.iter().any(|s| s.contains("Burst Toast #6")),
        "Dismissed toasts must unmount after exit animation completes: {final_texts:?}"
    );
    let ys: Vec<f32> = [
        "text:Burst Toast #1",
        "text:Burst Toast #2",
        "text:Burst Toast #4",
        "text:Burst Toast #5",
    ]
    .iter()
    .map(|sel| {
        app.screen()
            .layout(sel)
            .unwrap()
            .expect("remaining toast bounds")
            .bounds
            .origin
            .y
            .0
    })
    .collect();
    for pair in ys.windows(2) {
        let gap = pair[1] - pair[0];
        assert!(
            gap > 20.0 && gap < 96.0,
            "Remaining toasts must pack tightly with zero empty hole after dismiss: ys={ys:?}, gap={gap:.2}"
        );
    }
}

#[test]
fn final_polish_dropdown_menu_sub_rounded_capsule_hover() {
    let (mut app, log) = start_with_observer::<Phase8RegressionHarness>(1000.0, 760.0);

    app.press("label:CascadeTrigger").unwrap();
    app.run_for(Duration::from_millis(260)).unwrap();

    // Expand `View mode` submenu inline body.
    log.lock().unwrap().clear();
    app.press("id:dropdown-menu-sub-trigger").unwrap();
    app.run_for(Duration::from_millis(420)).unwrap();

    let sub_body = app
        .screen()
        .layout("id:dropdown-menu-sub-body")
        .unwrap()
        .expect("expanded dropdown-menu-sub-body must mount");
    assert!(
        sub_body.bounds.size.height.0 > 70.0 && sub_body.bounds.size.width.0 > 120.0,
        "Expanded sub-body must have non-zero geometry: {:?}",
        sub_body.bounds
    );
    let expanded_h = sub_body.bounds.size.height.0;

    // Flush 100% full-width hover style (matching DropdownPreference): zero inset capsule clips or white sub-cards.
    assert_eq!(
        app.screen().count("id:miuix-popup-capsule-clip").unwrap(),
        0,
        "DropdownMenu items must use flush full-width hover without 7px inset capsule clips"
    );
    assert_eq!(
        app.screen().count("id:dropdown-menu-sub-card").unwrap(),
        0,
        "DropdownMenuSub must not render legacy white inset sub-card"
    );
    let hover_count = app.screen().count("id:miuix-indication-hover").unwrap();
    assert!(
        hover_count >= 4,
        "Expected flush full-width hover overlays on menu rows (found {hover_count})"
    );
    // Verify expanded child item (`Group by date`) sits inside sub-body with valid layout.
    let sub_item_box = app
        .screen()
        .layout("text:Group by date")
        .unwrap()
        .expect("Group by date child item inside sub-body");
    assert!(
        sub_item_box.bounds.origin.y.0 >= sub_body.bounds.origin.y.0 - 1.0
            && sub_item_box.bounds.origin.y.0 + sub_item_box.bounds.size.height.0
                <= sub_body.bounds.origin.y.0 + sub_body.bounds.size.height.0 + 1.0,
        "Expanded child item must render inside sub-body: body={:?}, item={:?}",
        sub_body.bounds,
        sub_item_box.bounds
    );

    // Collapse `View mode` submenu: observe immediate height contraction + element blur during collapse.
    let sub_body_id = app.screen().id("id:dropdown-menu-sub-body").unwrap();
    let collapse_heights: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));
    let saw_collapse_blur = Arc::new(Mutex::new(false));
    let ch_cb = Arc::clone(&collapse_heights);
    let cb_cb = Arc::clone(&saw_collapse_blur);
    app.observe(move |_step, batch| {
        for item in &batch.items {
            if let MountItem::Frame { id, frame } = item
                && *id == sub_body_id
            {
                ch_cb.lock().unwrap().push(frame.size.height.0);
            }
            let dbg = format!("{item:?}");
            if dbg.contains("Blur(") {
                *cb_cb.lock().unwrap() = true;
            }
        }
    });

    app.press("id:dropdown-menu-sub-trigger").unwrap();
    app.run_for(Duration::from_millis(360)).unwrap();

    let hs = collapse_heights.lock().unwrap().clone();
    let mid_heights: Vec<f32> = hs
        .iter()
        .copied()
        .filter(|&h| h > 8.0 && h < expanded_h - 8.0)
        .collect();
    assert!(
        mid_heights.len() >= 2,
        "DropdownMenuSub collapse must contract smoothly from t=0ms with >=2 intermediate heights (expanded={expanded_h:.1}): {hs:?}"
    );
    assert!(
        *saw_collapse_blur.lock().unwrap(),
        "DropdownMenuSub collapse must apply element Gaussian blur during contraction"
    );
    assert!(
        !app.screen().shows("text:Group by date"),
        "Collapsed submenu items must hide after spring contraction completes"
    );
}

#[component]
fn MonetNavProbe() -> impl IntoElement {
    let t = theme();
    text(move || {
        let nav_bg = t.color(nsh_miuix::theme::semantic::GLASS_NAV_BAR_BACKGROUND);
        let nav_ind = t.color(nsh_miuix::theme::semantic::GLASS_NAV_INDICATOR_BACKGROUND);
        let sc = t.color(nsh_miuix::theme::semantic::SURFACE_CONTAINER);
        let primary = t.color(nsh_miuix::theme::semantic::PRIMARY);
        let on_surface = t.color(nsh_miuix::theme::semantic::ON_SURFACE);
        let selected_fg = if t.is_monet() { primary } else { on_surface };
        format!(
            "monet={} navbg={} navind={} sc_s={:.3} sel_is_primary={}",
            t.is_monet(),
            nav_bg.light.to_hex(),
            nav_ind.light.to_hex(),
            sc.light.s,
            selected_fg == primary
        )
    })
}

#[component]
fn FinalPolishMonetNavHarness() -> impl IntoElement {
    let monet = signal(false);
    let key = signal(0_i32);
    let active = signal(SharedString::from("home"));
    let items = vec![
        GlassNavItem {
            id: "home".into(),
            label: "Home".into(),
            icon: Some(IconName::HomeScreen),
            badge_text: None,
            badge_dot: false,
        },
        GlassNavItem {
            id: "settings".into(),
            label: "Settings".into(),
            icon: Some(IconName::AppSettings),
            badge_text: None,
            badge_dot: false,
        },
    ];

    theme_scope()
        .monet_enabled(move || monet.get())
        .monet_key_color(move || key.get())
        .monet_palette_style(0)
        .surface(true)
        .child(
            view()
                .w_full()
                .h_full()
                .relative()
                .child(
                    view()
                        .p(px(16.0))
                        .flex_col()
                        .gap(px(8.0))
                        .child(monet_nav_probe())
                        .child(
                            button()
                                .accessibility_label(Some("EnableDefaultMonet".into()))
                                .on_press(move || {
                                    monet.set(true);
                                    key.set(0);
                                })
                                .child(text("DefaultMonet")),
                        )
                        .child(
                            button()
                                .accessibility_label(Some("SwitchBlueMonet".into()))
                                .on_press(move || {
                                    monet.set(true);
                                    key.set(1);
                                })
                                .child(text("BlueMonet")),
                        )
                        .child(
                            button()
                                .accessibility_label(Some("SwitchOrangeMonet".into()))
                                .on_press(move || {
                                    monet.set(true);
                                    key.set(5);
                                })
                                .child(text("OrangeMonet")),
                        ),
                )
                .child(
                    glass_navigation_rail()
                        .expanded(true)
                        .visible(true)
                        .active(move || active.get())
                        .items(items)
                        .on_select(move |id: &SharedString| active.set(id.clone())),
                )
                .child(
                    navigation_bar()
                        .floating(true)
                        .glass(true)
                        .child(
                            navigation_bar_item()
                                .label("Home")
                                .icon(Some(IconName::HomeScreen))
                                .selected(move || active.get() == "home")
                                .on_press(move || active.set("home".into())),
                        )
                        .child(
                            navigation_bar_item()
                                .label("Settings")
                                .icon(Some(IconName::AppSettings))
                                .selected(move || active.get() == "settings")
                                .on_press(move || active.set("settings".into())),
                        ),
                ),
        )
}

#[test]
fn final_polish_monet_nav_tint_primary_selected_and_soft_hct() {
    let (mut app, _log) = start_with_observer::<FinalPolishMonetNavHarness>(1100.0, 720.0);

    let probe = |app: &mut Headless| -> String {
        app.screen()
            .texts()
            .into_iter()
            .find(|s| s.starts_with("monet="))
            .expect("MonetNavProbe text")
            .to_string()
    };

    let off = probe(&mut app);
    assert!(
        off.contains("monet=false") && off.contains("sel_is_primary=false"),
        "With Monet off, nav selected color must stay non-primary: {off}"
    );

    // Enable Monet Default (0x6750A4, TonalSpot): soft surface-container (s <= 0.22), PRIMARY active tint.
    app.press("label:EnableDefaultMonet").unwrap();
    let def_str = probe(&mut app);
    assert!(
        def_str.contains("monet=true") && def_str.contains("sel_is_primary=true"),
        "With Monet enabled, nav selected color must switch to PRIMARY: {def_str}"
    );
    let def_s: f32 = def_str
        .split("sc_s=")
        .nth(1)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(
        def_s <= 0.22,
        "Default TonalSpot Light surface-container must be soft (s <= 0.22): {def_str}"
    );

    // Switch Blue (0x3482FF) vs Orange (0xFF5722): nav glass background & indicator must track key color!
    app.press("label:SwitchBlueMonet").unwrap();
    let blue_str = probe(&mut app);
    let blue_s: f32 = blue_str
        .split("sc_s=")
        .nth(1)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(
        blue_s <= 0.22,
        "Blue TonalSpot Light surface-container must stay soft (s <= 0.22): {blue_str}"
    );

    app.press("label:SwitchOrangeMonet").unwrap();
    let orange_str = probe(&mut app);
    assert_ne!(
        blue_str, orange_str,
        "Monet glass-nav-bar-background & glass-nav-indicator-background must shift between Blue and Orange:\nblue={blue_str}\norange={orange_str}"
    );
}

#[component]
fn CollapsedRailTrajectoryHarness() -> impl IntoElement {
    let active = signal(SharedString::from("home"));
    let items = vec![
        GlassNavItem {
            id: "home".into(),
            label: "Home".into(),
            icon: Some(IconName::HomeScreen),
            badge_text: None,
            badge_dot: false,
        },
        GlassNavItem {
            id: "icon".into(),
            label: "Icon".into(),
            icon: Some(IconName::Photos),
            badge_text: None,
            badge_dot: false,
        },
        GlassNavItem {
            id: "color".into(),
            label: "Color".into(),
            icon: Some(IconName::DecorationMaintenance),
            badge_text: None,
            badge_dot: false,
        },
        GlassNavItem {
            id: "textstyle".into(),
            label: "TextStyle".into(),
            icon: Some(IconName::Book),
            badge_text: None,
            badge_dot: false,
        },
        GlassNavItem {
            id: "settings".into(),
            label: "Settings".into(),
            icon: Some(IconName::AppSettings),
            badge_text: None,
            badge_dot: false,
        },
    ];

    view().w_full().h_full().relative().child(
        glass_navigation_rail()
            .expanded(false)
            .visible(true)
            .active(move || active.get())
            .items(items)
            .on_select(move |id: &SharedString| active.set(id.clone())),
    )
}

#[test]
fn final_polish_collapsed_rail_single_driver_smooth_liquid_trajectory() {
    let (mut app, _log) = start_with_observer::<CollapsedRailTrajectoryHarness>(1280.0, 800.0);

    let ind_id = app.screen().id("id:glass-rail-indicator").unwrap();
    let panel_x0 = app
        .screen()
        .layout("id:glass-navigation-rail")
        .unwrap()
        .expect("glass-navigation-rail")
        .bounds
        .origin
        .x
        .0;
    let init_b = app
        .screen()
        .layout("id:glass-rail-indicator")
        .unwrap()
        .expect("glass-rail-indicator")
        .bounds;
    // Convert initial bounds to parent-local coordinates to match `MountItem::Frame`.
    let (l0, r0, w0) = (
        init_b.origin.x.0 - panel_x0,
        (init_b.origin.x.0 - panel_x0) + init_b.size.width.0,
        init_b.size.width.0,
    );
    assert!(
        w0 > 30.0,
        "Initial collapsed capsule indicator must have width: w0={w0}"
    );

    // Record every 16.6ms GPU AnimationOp::Set trajectory of the 3-piece pill AND verify
    // zero mid-flight MountItem::Frame layout mutations on `glass-rail-indicator`.
    let frames: Arc<Mutex<Vec<(f32, f32, f32)>>> = Arc::new(Mutex::new(Vec::new()));
    let layout_frames: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));
    let frames_cb = Arc::clone(&frames);
    let layout_frames_cb = Arc::clone(&layout_frames);
    app.observe(move |_step, batch| {
        let mut sets: Vec<f32> = Vec::new();
        for item in &batch.items {
            match item {
                MountItem::Frame { id, .. } if *id == ind_id => {
                    *layout_frames_cb.lock().unwrap() += 1;
                }
                MountItem::Animation(AnimationOp::Set { value, .. }) => {
                    sets.push(*value);
                }
                _ => {}
            }
        }
        // `publish_frame` sets 5 GPU channels per frame: [cap_left_tx, cap_right_tx, mid_tx, mid_sx, scale].
        if sets.len() >= 5 {
            let l = sets[0];
            let r = sets[1] + 19.0; // cap_r = 38 / 2
            frames_cb.lock().unwrap().push((l, r, (r - l).max(0.0)));
        }
    });

    app.press("label:Settings").unwrap();

    let samples = frames.lock().unwrap().clone();
    let relayout_count = *layout_frames.lock().unwrap();
    assert!(
        relayout_count <= 2,
        "Collapsed pill flight must use GPU transforms with zero mid-flight Taffy relayouts (got {relayout_count} layout frames)"
    );
    assert!(
        samples.len() >= 10,
        "Single GlassDragPill driver must emit >=10 smooth 60fps GPU trajectory frames (got {})",
        samples.len()
    );
    // Approximate t = 40ms (frame ~2), t = 100ms (frame ~6), t = 180ms (frame ~10), and final settle.
    let (l40, r40, _) = samples[2.min(samples.len() - 1)];
    let (l100, r100, _) = samples[6.min(samples.len() - 1)];
    let (l180, r180, _) = samples[10.min(samples.len() - 1)];
    let (lf, rf, wf) = *samples.last().unwrap();
    let max_w = samples.iter().map(|s| s.2).fold(0.0_f32, f32::max);

    assert!(
        r40 > r0 + 5.0 && r100 > r40 + 5.0,
        "Leading right edge must advance smoothly without snapping back: r0={r0:.1} r40={r40:.1} r100={r100:.1} r180={r180:.1} rf={rf:.1}"
    );
    assert!(
        l100 > l40 + 2.0 && l180 > l100 + 2.0,
        "Trailing left edge must progress monotonically across 40/100/180ms: l0={l0:.1} l40={l40:.1} l100={l100:.1} l180={l180:.1} lf={lf:.1}"
    );
    assert!(
        max_w > w0.max(wf) + 8.0,
        "Dual-edge asymmetric lead/trail springs must visibly stretch pill mid-flight: w0={w0:.1} max_w={max_w:.1} wf={wf:.1}"
    );
    assert!(
        lf > l0 + 150.0,
        "Indicator must settle on Settings far-right slot: l0={l0:.1} lf={lf:.1}"
    );
}

#[derive(Clone, Copy)]
struct ScaleGateProbeCtx {
    base_ticks: Signal<u32>,
    timeline: Stored<Vec<(f32, u32)>>,
}

#[component]
fn BaseScaleProbe() -> impl IntoElement {
    let t = theme();
    let probe = use_context::<ScaleGateProbeCtx>();
    let first = stored(true);
    let last_px = signal(t.length(nsh_miuix::theme::semantic::CONTROL_HEIGHT_MD).0);
    effect(move || {
        let h = t.length(nsh_miuix::theme::semantic::CONTROL_HEIGHT_MD).0;
        untracked(|| {
            if first.replace(false) {
                last_px.set(h);
                return;
            }
            last_px.set(h);
            if let Some(p) = probe {
                p.base_ticks.update(|c| *c += 1);
            }
        });
    });
    text(move || format!("base-h={:.2}", last_px.get()))
}

#[component]
fn DetailScaleProbe() -> impl IntoElement {
    let t = theme();
    let probe = use_context::<ScaleGateProbeCtx>();
    let first = stored(true);
    let summary = signal(SharedString::from("timeline="));
    effect(move || {
        let h = t.length(nsh_miuix::theme::semantic::CONTROL_HEIGHT_MD).0;
        untracked(|| {
            if first.replace(false) {
                return;
            }
            if let Some(p) = probe {
                let bt = p.base_ticks.get_untracked();
                p.timeline.with(|list| {
                    list.push((h, bt));
                    let encoded = list
                        .iter()
                        .map(|(px_h, ticks)| format!("{px_h:.2}:{ticks}"))
                        .collect::<Vec<_>>()
                        .join(",");
                    summary.set(SharedString::from(format!("timeline={encoded}")));
                });
            }
        });
    });
    text(move || summary.get())
}

#[component]
fn ScaleGateNavStackHarness() -> impl IntoElement {
    let target_scale = signal(1.0_f32);
    let base_ticks = signal(0_u32);
    let timeline = stored(Vec::<(f32, u32)>::new());
    let open = signal(true);
    provide_context(ScaleGateProbeCtx {
        base_ticks,
        timeline,
    });

    theme_scope()
        .global_scale(move || target_scale.get())
        .surface(true)
        .child(
            nav_stack()
                .open(move || open.get())
                .base(
                    tab_deck()
                        .active("home")
                        .child(
                            tab_pane()
                                .value("home")
                                .child(view().p(px(16.0)).child(base_scale_probe())),
                        )
                        .child(
                            tab_pane()
                                .value("settings")
                                .child(view().p(px(16.0)).child(text("Hidden Tab"))),
                        ),
                )
                .child(
                    view()
                        .w_full()
                        .h_full()
                        .p(px(24.0))
                        .flex_col()
                        .gap(px(12.0))
                        .child(text(move || format!("base-ticks={}", base_ticks.get())))
                        .child(detail_scale_probe())
                        .child(
                            button()
                                .accessibility_label(Some("CommitScale85".into()))
                                .on_press(move || target_scale.set(0.85))
                                .child(text("Set 85%")),
                        )
                        .child(
                            button()
                                .test_id("detail-scale-probe")
                                .child(text("Detail Probe")),
                        ),
                ),
        )
}

#[test]
fn final_polish_global_scale_freezes_covered_base_and_hidden_tab_panes() {
    let (mut app, _log) = start_with_observer::<ScaleGateNavStackHarness>(900.0, 640.0);
    app.run_for(Duration::from_millis(120)).unwrap();

    let base_ticks = |app: &mut Headless| -> u32 {
        app.screen()
            .texts()
            .into_iter()
            .find_map(|s| s.strip_prefix("base-ticks=").and_then(|n| n.parse().ok()))
            .expect("base-ticks text")
    };
    let ticks0 = base_ticks(&mut app);

    // Commit Global Scale 100% -> 85% and record every frame's (detail_h, base_ticks_at_that_frame).
    app.press("label:CommitScale85").unwrap();

    let timeline_str = app
        .screen()
        .texts()
        .into_iter()
        .find(|s| s.starts_with("timeline="))
        .expect("timeline text")
        .to_string();
    let entries: Vec<(f32, u32)> = timeline_str
        .strip_prefix("timeline=")
        .unwrap()
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|pair| {
            let mut it = pair.split(':');
            let h: f32 = it.next().unwrap().parse().unwrap();
            let bt: u32 = it.next().unwrap().parse().unwrap();
            (h, bt)
        })
        .collect();

    assert!(
        entries.len() >= 5,
        "Visible detail page must animate Global Scale across >=5 smooth spring frames: {entries:?}"
    );
    // Intermediate frames (before settle at ~35.7px) must see ZERO updates on covered NavStack::base!
    let mid_frames: Vec<(f32, u32)> = entries
        .iter()
        .copied()
        .filter(|&(h, _)| h > 36.2 && h < 41.8)
        .collect();
    assert!(
        mid_frames.len() >= 3,
        "Expected >=3 intermediate heights strictly between 41.8 and 36.2: {entries:?}"
    );
    for &(h, bt) in &mid_frames {
        assert_eq!(
            bt, ticks0,
            "Covered NavStack::base must stay 100% frozen (ticks={ticks0}) during intermediate frame h={h:.2}, got {bt}: {entries:?}"
        );
    }

    // Upon settle, covered NavStack::base syncs ONCE to the final 85% scale.
    let ticks_final = base_ticks(&mut app);
    assert_eq!(
        ticks_final,
        ticks0 + 1,
        "Covered NavStack::base must sync exactly ONCE upon Global Scale settle (before={ticks0}, after={ticks_final})"
    );
}

#[component]
fn RapidDropdownHarness() -> impl IntoElement {
    let selected = signal(SharedString::from("opt1"));
    let items = vec![
        SelectItem::new("opt1", "Option One"),
        SelectItem::new("opt2", "Option Two"),
        SelectItem::new("opt3", "Option Three"),
        SelectItem::new("opt4", "Option Four"),
    ];

    theme_scope().surface(true).child(
        view().w_full().h_full().p(px(24.0)).child(
            card().child(
                dropdown_preference()
                    .title("RapidPref")
                    .items(items)
                    .value(move || Some(selected.get()))
                    .on_change(move |v: &Option<SharedString>| {
                        if let Some(val) = v {
                            selected.set(val.clone());
                        }
                    }),
            ),
        ),
    )
}

#[test]
fn v090_dropdown_rapid_toggle_zero_leak_work_counts() {
    let (mut app, _log) = start_with_observer::<RapidDropdownHarness>(900.0, 640.0);

    // Measure baseline natural panel size on a clean first open.
    app.press("text:RapidPref").unwrap();
    app.run_for(Duration::from_millis(450)).unwrap();
    let baseline = app
        .screen()
        .layout("id:glass-popup-panel")
        .unwrap()
        .expect("baseline glass-popup-panel")
        .bounds
        .size;
    assert!(
        baseline.width.0 > 120.0 && baseline.height.0 > 150.0,
        "Expected full natural popup dimensions, got {baseline:?}"
    );
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();

    // Hammer open -> mid-flight close 6 times consecutively.
    for _ in 0..6 {
        app.press("text:RapidPref").unwrap();
        app.run_for(Duration::from_millis(32)).unwrap();
        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(32)).unwrap();
    }

    // Reopen cleanly and verify cached natural size was NEVER corrupted by mid-flight closing frames.
    app.press("text:RapidPref").unwrap();
    app.run_for(Duration::from_millis(480)).unwrap();
    let reopened = app
        .screen()
        .layout("id:glass-popup-panel")
        .unwrap()
        .expect("reopened glass-popup-panel")
        .bounds
        .size;
    assert!(
        (reopened.width.0 - baseline.width.0).abs() <= 4.0
            && (reopened.height.0 - baseline.height.0).abs() <= 4.0,
        "Popup size corrupted after 6 rapid toggles: baseline={baseline:?}, reopened={reopened:?}"
    );

    // Select an option (triggers zero-rebuild row Memo update + smooth close) and settle.
    app.press("text:Option Three").unwrap();
    app.run_for(Duration::from_millis(520)).unwrap();
    assert!(
        !app.screen().shows("id:glass-popup-panel"),
        "Popup must close cleanly after selection"
    );

    // `Headless::work_counts()` zero-leak proof: no background FrameDriver commits or layouts
    // fire during 240ms of idle time after settling.
    let wc0 = app.work_counts().unwrap();
    app.run_for(Duration::from_millis(240)).unwrap();
    let wc1 = app.work_counts().unwrap();
    assert_eq!(
        (wc1.commits, wc1.layouts),
        (wc0.commits, wc0.layouts),
        "Leaked post-settle frame loop detected after rapid dropdown toggle: before={wc0:?}, after={wc1:?}"
    );
}

#[component]
fn TabDeckCaptureSwipeHarness() -> impl IntoElement {
    let active = signal(SharedString::from("home"));
    let user_scroll = signal(true);
    let gesture_mode = signal(PagerGestureMode::CrossAxis);
    let card_presses = signal(0_u32);
    let slider_val = signal(25.0_f64);

    theme_scope().surface(true).child(
        view()
            .w_full()
            .h_full()
            .flex_col()
            .child(
                view()
                    .flex_row()
                    .gap(px(8.0))
                    .p(px(8.0))
                    .child(text(move || {
                        format!(
                            "tab={} clicks={} sl={:.0}",
                            active.get(),
                            card_presses.get(),
                            slider_val.get()
                        )
                    }))
                    .child(
                        button()
                            .on_press(move || user_scroll.set(!user_scroll.get_untracked()))
                            .child(text("FlipUserScroll")),
                    )
                    .child(
                        button()
                            .on_press(move || {
                                let next =
                                    if gesture_mode.get_untracked() == PagerGestureMode::Default {
                                        PagerGestureMode::CrossAxis
                                    } else {
                                        PagerGestureMode::Default
                                    };
                                gesture_mode.set(next);
                            })
                            .child(text("FlipGestureMode")),
                    ),
            )
            .child(
                tab_deck()
                    .active(move || active.get())
                    .user_scroll(move || user_scroll.get())
                    .gesture_mode(move || gesture_mode.get())
                    .on_change(move |v: &SharedString| active.set(v.clone()))
                    .child(
                        tab_pane().value("home").child(
                            scroll_area().test_id("v090-swipe-scroll").child(
                                view()
                                    .w_full()
                                    .p(px(16.0))
                                    .flex_col()
                                    .gap(px(16.0))
                                    .child(
                                        card().child(
                                            basic_component()
                                                .test_id("v090-card-row")
                                                .title("Interactive Card Row")
                                                .summary("Drag horizontally across this button")
                                                .on_press(move || {
                                                    card_presses
                                                        .set(card_presses.get_untracked() + 1);
                                                }),
                                        ),
                                    )
                                    .child(
                                        slider()
                                            .accessibility_label(Some("V090InnerSlider".into()))
                                            .min(0.0)
                                            .max(100.0)
                                            .value(move || Some(slider_val.get()))
                                            .on_change(move |v: &f64| slider_val.set(*v)),
                                    )
                                    .child(view().w_full().h(px(1200.0))),
                            ),
                        ),
                    )
                    .child(
                        tab_pane().value("second").child(
                            view()
                                .test_id("v090-second-pane")
                                .w_full()
                                .h_full()
                                .p(px(24.0))
                                .child(text("Second Tab Ready")),
                        ),
                    ),
            ),
    )
}

#[test]
fn v090_tab_deck_capture_swipe_over_cards_and_gesture_modes() {
    let (mut app, _log) = start_with_observer::<TabDeckCaptureSwipeHarness>(800.0, 600.0);

    // 1. Horizontal drag starting directly on an interactive `BasicComponent` button inside a `Card`
    //    must be captured by `TabDeck` and switch to the neighboring tab without firing a card click!
    app.drag(
        "id:v090-card-row",
        point(px(-440.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:Second Tab Ready").unwrap();
    assert!(
        app.screen()
            .texts()
            .iter()
            .any(|s| s.contains("tab=second clicks=0")),
        "Capture swipe over BasicComponent must switch tab without triggering click; texts={:?}",
        app.screen().texts()
    );

    // 2. Drag back to `home`, then verify dragging the inner `Slider` yields via `HorizontalControlLock`.
    app.drag(
        "id:v090-second-pane",
        point(px(440.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    app.wait_for("id:v090-card-row").unwrap();
    app.drag(
        "label:V090InnerSlider",
        point(px(180.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    assert!(
        app.screen().texts().iter().any(|s| s.contains("tab=home")),
        "Inner Slider drag must lock out TabDeck capture swipe; texts={:?}",
        app.screen().texts()
    );
    assert!(
        !app.screen().texts().iter().any(|s| s.contains("sl=25")),
        "Inner Slider value must still update on drag; texts={:?}",
        app.screen().texts()
    );

    // 3. `Default` gesture mode yields right after vertical scroll, while `CrossAxis` allows immediate swipe.
    app.press("text:FlipGestureMode").unwrap(); // -> Default
    app.scroll("id:v090-swipe-scroll", px(120.0)).unwrap();
    app.drag(
        "id:v090-card-row",
        point(px(-440.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    assert!(
        app.screen().texts().iter().any(|s| s.contains("tab=home")),
        "Default gesture mode must yield right after vertical scroll; texts={:?}",
        app.screen().texts()
    );

    app.press("text:FlipGestureMode").unwrap(); // -> CrossAxis
    app.scroll("id:v090-swipe-scroll", px(-60.0)).unwrap();
    app.drag(
        "id:v090-card-row",
        point(px(-440.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:Second Tab Ready").unwrap();

    // 4. `user_scroll=false` locks out horizontal drag completely.
    app.press("text:FlipUserScroll").unwrap();
    app.drag(
        "id:v090-second-pane",
        point(px(440.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    assert!(
        app.screen()
            .texts()
            .iter()
            .any(|s| s.contains("tab=second")),
        "TabDeck with user_scroll=false must block horizontal drag; texts={:?}",
        app.screen().texts()
    );
}

#[component]
fn ExpandedRailAndStreamingHarness() -> impl IntoElement {
    let active = signal(SharedString::from("home"));
    let progress_val = signal(0.0_f32);
    let star_clicks = signal(0_u32);
    let dd_val = signal(SharedString::from("i1"));
    let inner_open = signal(false);

    let items = vec![
        GlassNavItem {
            id: "home".into(),
            label: "Home".into(),
            icon: Some(IconName::HomeScreen),
            badge_text: None,
            badge_dot: false,
        },
        GlassNavItem {
            id: "icon".into(),
            label: "Icon".into(),
            icon: Some(IconName::Photos),
            badge_text: None,
            badge_dot: false,
        },
        GlassNavItem {
            id: "color".into(),
            label: "Color".into(),
            icon: Some(IconName::Custom),
            badge_text: None,
            badge_dot: false,
        },
        GlassNavItem {
            id: "textstyle".into(),
            label: "TextStyle".into(),
            icon: Some(IconName::Book),
            badge_text: None,
            badge_dot: false,
        },
        GlassNavItem {
            id: "settings".into(),
            label: "Settings".into(),
            icon: Some(IconName::AppSettings),
            badge_text: None,
            badge_dot: false,
        },
    ];
    let secondary = vec![GlassNavItem {
        id: "preferences".into(),
        label: "Preferences".into(),
        icon: Some(IconName::Custom),
        badge_text: None,
        badge_dot: false,
    }];
    let long_dd: Vec<SelectItem> = (1..=12)
        .map(|i| SelectItem::new(format!("i{i}"), format!("Scrollable Option {i}")))
        .collect();

    theme_scope().surface(true).child(
        view()
            .w_full()
            .h_full()
            .relative()
            .child(
                view()
                    .pl(px(280.0))
                    .pr(px(24.0))
                    .pt(px(24.0))
                    .w_full()
                    .h_full()
                    .flex_col()
                    .gap(px(12.0))
                    .child(text(move || {
                        format!(
                            "star-clicks={} prog={:.0}",
                            star_clicks.get(),
                            progress_val.get()
                        )
                    }))
                    .child(
                        view()
                            .flex_row()
                            .gap(px(8.0))
                            .child(
                                button()
                                    .on_press(move || {
                                        let next = progress_val.get_untracked() + 4.0;
                                        progress_val.set(if next > 100.0 { 0.0 } else { next });
                                    })
                                    .child(text("StepProgress")),
                            )
                            .child(
                                button()
                                    .on_press(move || progress_val.set(0.0))
                                    .child(text("WrapZero")),
                            )
                            .child(
                                button()
                                    .on_press(move || inner_open.set(!inner_open.get_untracked()))
                                    .child(text("ToggleInnerNav")),
                            ),
                    )
                    .child(progress_indicator().value(move || progress_val.get()))
                    .child(
                        progress_indicator()
                            .variant(ProgressVariant::Circular)
                            .value(move || progress_val.get()),
                    )
                    .child(
                        card()
                            .test_id("v090-star-card")
                            .shape(CardShape::Star)
                            .press_feedback(CardPressFeedback::Sink)
                            .show_indication(true)
                            .w(px(104.0))
                            .h(px(104.0))
                            .on_press(move || star_clicks.set(star_clicks.get_untracked() + 1))
                            .child(text("Title")),
                    )
                    .child(
                        card().child(
                            dropdown_preference()
                                .title("LongScrollDropdown")
                                .items(long_dd)
                                .value(move || Some(dd_val.get()))
                                .on_change(move |v: &Option<SharedString>| {
                                    if let Some(s) = v {
                                        dd_val.set(s.clone());
                                    }
                                }),
                        ),
                    )
                    .child(
                        view().w_full().h(px(220.0)).overflow_hidden().child(
                            nav_stack()
                                .open(move || inner_open.get())
                                .transition_style(NavTransitionStyle::Expansion)
                                .base(view().w_full().h_full().child(text("Inner Base")))
                                .child(view().w_full().h_full().child(text("Inner Pushed"))),
                        ),
                    ),
            )
            .child(
                glass_navigation_rail()
                    .expanded(true)
                    .visible(true)
                    .active(move || active.get())
                    .items(items)
                    .secondary_items(secondary)
                    .on_select(move |id: &SharedString| active.set(id.clone())),
            ),
    )
}

#[test]
fn v090_expanded_rail_snap_progress_streaming_star_card_and_popup_scrollbar() {
    let (mut app, _log) = start_with_observer::<ExpandedRailAndStreamingHarness>(1280.0, 800.0);

    // 1. Expanded GlassNavigationRail: switching Home -> Settings & Settings -> Preferences
    //    must snap Y directly to the new row with ZERO intermediate elevator slide frames!
    let ind_id = app.screen().id("id:glass-rail-indicator").unwrap();
    let y_home = app
        .screen()
        .layout("id:glass-rail-indicator")
        .unwrap()
        .unwrap()
        .bounds
        .origin
        .y
        .0;
    let rail_y0 = app
        .screen()
        .layout("id:glass-navigation-rail")
        .unwrap()
        .unwrap()
        .bounds
        .origin
        .y
        .0;
    let start_local_y = y_home - rail_y0;

    let ind_ys: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));
    let ind_ys_cb = Arc::clone(&ind_ys);
    app.observe(move |_step, batch| {
        for item in &batch.items {
            if let MountItem::Frame { id, frame } = item
                && *id == ind_id
            {
                ind_ys_cb.lock().unwrap().push(frame.origin.y.0);
            }
        }
    });

    app.press("id:glass-navigation-rail >> label:Settings")
        .unwrap();
    app.run_for(Duration::from_millis(240)).unwrap();

    let end_local_y = app
        .screen()
        .layout("id:glass-rail-indicator")
        .unwrap()
        .unwrap()
        .bounds
        .origin
        .y
        .0
        - rail_y0;
    assert!(
        (end_local_y - start_local_y).abs() > 120.0,
        "Settings indicator must move to row 4: start={start_local_y:.1}, end={end_local_y:.1}"
    );
    let recorded_ys = ind_ys.lock().unwrap().clone();
    let mid_elevator_ys: Vec<f32> = recorded_ys
        .iter()
        .copied()
        .filter(|&y| (y - start_local_y).abs() > 2.0 && (y - end_local_y).abs() > 2.0)
        .collect();
    assert!(
        mid_elevator_ys.is_empty(),
        "Expanded rail indicator must snap Y directly without elevator slide across rows: start={start_local_y:.1} end={end_local_y:.1} mid={mid_elevator_ys:?}"
    );

    // Also jump across the divider to secondary item `Preferences` with zero intermediate Y frames.
    ind_ys.lock().unwrap().clear();
    app.press("id:glass-navigation-rail >> label:Preferences")
        .unwrap();
    app.run_for(Duration::from_millis(240)).unwrap();
    let pref_local_y = app
        .screen()
        .layout("id:glass-rail-indicator")
        .unwrap()
        .unwrap()
        .bounds
        .origin
        .y
        .0
        - rail_y0;
    assert!(pref_local_y > end_local_y + 40.0);
    let sec_mid: Vec<f32> = ind_ys
        .lock()
        .unwrap()
        .iter()
        .copied()
        .filter(|&y| (y - end_local_y).abs() > 2.0 && (y - pref_local_y).abs() > 2.0)
        .collect();
    assert!(
        sec_mid.is_empty(),
        "Expanded rail jump across divider must not elevator-slide: {sec_mid:?}"
    );

    // 2. High-frequency streaming ProgressIndicator (0 -> 52 -> 100 -> 0):
    //    Linear fill stays fixed-width (zero Taffy reflows!) driven via GPU `translateX` while
    //    both Linear and Circular reported progress advance live without stalling!
    let linear_now = |app: &mut Headless| -> f32 {
        app.screen()
            .accessibility(Some("id:progress-linear-track"))
            .unwrap()
            .expect("progress-linear-track a11y")
            .value
            .as_deref()
            .and_then(|s| s.trim_end_matches('%').parse::<f32>().ok())
            .unwrap_or(-1.0)
    };
    let circ_now = |app: &mut Headless| -> f32 {
        app.screen()
            .accessibility(Some("id:progress-circular"))
            .unwrap()
            .expect("progress-circular a11y")
            .value
            .as_deref()
            .and_then(|s| s.trim_end_matches('%').parse::<f32>().ok())
            .unwrap_or(-1.0)
    };

    let track_w = app
        .screen()
        .layout("id:progress-linear-track")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .width
        .0;
    let w_zero = app
        .screen()
        .layout("id:progress-linear-fill")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .width
        .0;
    assert!(
        (w_zero - track_w).abs() <= 1.0,
        "Linear progress fill must keep fixed full-track width: w_zero={w_zero:.1}, track={track_w:.1}"
    );
    // Pump 13 rapid steps (0 -> 52%) at 33ms spacing
    for _ in 0..13 {
        app.press("text:StepProgress").unwrap();
        app.run_for(Duration::from_millis(33)).unwrap();
    }
    let w_mid = app
        .screen()
        .layout("id:progress-linear-fill")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .width
        .0;
    let l_mid = linear_now(&mut app);
    let c_mid = circ_now(&mut app);
    assert!(
        (w_mid - track_w).abs() <= 1.0 && (48.0..=56.0).contains(&l_mid),
        "Streaming Linear progress must advance live to ~52% with 0 layout width change (track={track_w:.1}, w_mid={w_mid:.1}, l_mid={l_mid:.1})"
    );
    assert!(
        (48.0..=56.0).contains(&c_mid),
        "Streaming Circular progress must advance live to ~52% without coroutine freeze: c_mid={c_mid:.1}"
    );
    // Pump remaining 12 steps (52 -> 100%)
    for _ in 0..12 {
        app.press("text:StepProgress").unwrap();
        app.run_for(Duration::from_millis(33)).unwrap();
    }
    let w_full = app
        .screen()
        .layout("id:progress-linear-fill")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .width
        .0;
    let l_full = linear_now(&mut app);
    let c_full = circ_now(&mut app);
    assert!(
        (w_full - track_w).abs() <= 1.0 && l_full >= 98.0 && c_full >= 98.0,
        "Streaming Linear & Circular progress must reach 100% with 0 layout width change (w_full={w_full:.1}/{track_w:.1}, l_full={l_full:.1}, c_full={c_full:.1})"
    );
    // Wrap 100 -> 0 immediately without lag
    app.press("text:WrapZero").unwrap();
    let w_wrap = app
        .screen()
        .layout("id:progress-linear-fill")
        .unwrap()
        .unwrap()
        .bounds
        .size
        .width
        .0;
    let l_wrap = linear_now(&mut app);
    let c_wrap = circ_now(&mut app);
    assert!(
        (w_wrap - track_w).abs() <= 1.0 && l_wrap <= 1.0 && c_wrap <= 1.0,
        "100 -> 0 wrap must snap cleanly to 0% on both Linear & Circular: w_wrap={w_wrap:.1}, l_wrap={l_wrap:.1}, c_wrap={c_wrap:.1}"
    );

    // 3. 5-Pointed Rounded Star Card renders SVG silhouette and handles interactive press
    let star_svg = app
        .screen()
        .layout("id:card-star-svg")
        .unwrap()
        .expect("Star Card must render card-star-svg")
        .bounds;
    assert!(
        star_svg.size.width.0 >= 100.0 && star_svg.size.height.0 >= 100.0,
        "Star Card SVG must fill 104x104 bounds: {star_svg:?}"
    );
    app.press("id:v090-star-card").unwrap();
    assert!(
        app.screen()
            .texts()
            .iter()
            .any(|s| s.contains("star-clicks=1")),
        "Star Card must fire on_press cleanly"
    );

    // 4. Long DropdownPreference mounts dynamic Miuix popup scrollbar (no legacy indicator)
    app.press("text:LongScrollDropdown").unwrap();
    app.run_for(Duration::from_millis(420)).unwrap();
    let popup_sb = app
        .screen()
        .layout("id:miuix-popup-scrollbar")
        .unwrap()
        .expect("Scrollable DropdownPreference must mount dynamic miuix-popup-scrollbar")
        .bounds;
    assert!(
        popup_sb.size.height.0 > 200.0 && popup_sb.size.width.0 >= 12.0,
        "Popup scrollbar strip must have full scrollable track dimensions: {popup_sb:?}"
    );
    assert!(
        app.screen()
            .layout("id:popup-scroll-indicator")
            .unwrap()
            .is_none(),
        "Legacy static popup-scroll-indicator must be removed"
    );
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(380)).unwrap();

    // 5. Embedded NavStack Expansion push & pop emit real spring/timing animation ops
    let nav_ops: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));
    let nav_ops_cb = Arc::clone(&nav_ops);
    app.observe(move |_step, batch| {
        for item in &batch.items {
            if let MountItem::Animation(AnimationOp::Start { .. }) = item {
                *nav_ops_cb.lock().unwrap() += 1;
            }
        }
    });
    app.press("text:ToggleInnerNav").unwrap();
    app.wait_for("text:Inner Pushed").unwrap();
    assert!(
        *nav_ops.lock().unwrap() >= 2,
        "Inner NavStack Push must drive native spring/timing transitions (got {})",
        *nav_ops.lock().unwrap()
    );
    *nav_ops.lock().unwrap() = 0;
    app.press("text:ToggleInnerNav").unwrap();
    app.run_for(Duration::from_millis(450)).unwrap();
    assert!(
        *nav_ops.lock().unwrap() >= 2 && !app.screen().shows("text:Inner Pushed"),
        "Inner NavStack Pop must animate and unmount pushed layer after transition (ops={})",
        *nav_ops.lock().unwrap()
    );
}

#[component]
fn LoopingProgressHarness() -> impl IntoElement {
    let covered = signal(false);

    theme_scope().surface(true).child(
        view().w_full().h_full().flex_col().child(
            nav_stack()
                .open(move || covered.get())
                .base(
                    view()
                        .w_full()
                        .h_full()
                        .p(px(16.0))
                        .flex_col()
                        .gap(px(12.0))
                        .child(
                            view()
                                .w(px(320.0))
                                .child(progress_indicator().looping(true)),
                        )
                        .child(
                            progress_indicator()
                                .variant(ProgressVariant::Circular)
                                .looping(true),
                        )
                        .child(
                            button()
                                .on_press(move || covered.set(true))
                                .child(text("CoverPage")),
                        ),
                )
                .child(
                    view()
                        .w_full()
                        .h_full()
                        .p(px(16.0))
                        .child(text("Covering Subpage")),
                ),
        ),
    )
}

#[test]
fn progress_looping_reverse_waveform_canvas_and_inactive_zero_work() {
    let (mut app, log) = start_with_observer::<LoopingProgressHarness>(640.0, 480.0);
    let track_w = app
        .screen()
        .layout("id:progress-linear-track")
        .unwrap()
        .expect("linear track")
        .bounds
        .size
        .width
        .0;
    let fill_w = app
        .screen()
        .layout("id:progress-linear-fill")
        .unwrap()
        .expect("linear fill")
        .bounds
        .size
        .width
        .0;
    assert!(
        (fill_w - track_w).abs() <= 1.0,
        "Looping Linear fill must keep fixed full-track width (zero Taffy reflow): fill={fill_w:.1}, track={track_w:.1}"
    );
    let has_gpu_loop = log.lock().unwrap().iter().any(|b| b.infinite_loops > 0);
    assert!(
        has_gpu_loop,
        "Looping Linear ProgressIndicator must run native GPU infinite keyframe loop on translateX"
    );

    let circ_pct = |app: &mut Headless| -> f32 {
        app.screen()
            .accessibility(Some("id:progress-circular"))
            .unwrap()
            .expect("circular progress")
            .value
            .as_deref()
            .and_then(|s| s.trim_end_matches('%').parse::<f32>().ok())
            .unwrap_or(-1.0)
    };

    // t = 0ms: starts near 0%
    let c0 = circ_pct(&mut app);
    assert!(
        c0 <= 8.0,
        "Looping circular progress must start near 0%: circular={c0:.1}%"
    );

    // t = 500ms: rising mid-phase on FastOutSlowIn (`0 -> 1`) with 0 Taffy layouts triggered by Linear
    let layouts_before = app.work_counts().unwrap().layouts;
    app.run_for(Duration::from_millis(500)).unwrap();
    let layouts_after = app.work_counts().unwrap().layouts;
    assert_eq!(
        layouts_after, layouts_before,
        "Looping Linear & Circular progress must trigger 0 Taffy layout reflows during animation"
    );
    let c500 = circ_pct(&mut app);
    assert!(
        (30.0..=92.0).contains(&c500),
        "t=500ms must be smoothly rising mid-leg: circular={c500:.1}%"
    );

    // t = 1000ms: reaches 100% peak before reversing
    app.run_for(Duration::from_millis(500)).unwrap();
    let c1000 = circ_pct(&mut app);
    assert!(
        c1000 >= 90.0,
        "t=1000ms must peak near 100%: circular={c1000:.1}%"
    );

    // t = 1500ms: symmetric reverse descent (`1 -> 0`) matching t=500ms
    app.run_for(Duration::from_millis(500)).unwrap();
    let c1500 = circ_pct(&mut app);
    assert!(
        (30.0..=92.0).contains(&c1500) && (c1500 - c500).abs() <= 14.0,
        "t=1500ms must descend symmetrically (t500={c500:.1}, t1500={c1500:.1})"
    );

    // t = 2000ms: completes full reverse return back near 0%
    app.run_for(Duration::from_millis(500)).unwrap();
    let c2000 = circ_pct(&mut app);
    assert!(
        c2000 <= 12.0,
        "t=2000ms must return near 0%: circular={c2000:.1}%"
    );

    // Covering the page suspends `PageActiveContext` -> 0 background commits/layouts/ops
    app.press("text:CoverPage").unwrap();
    app.run_for(Duration::from_millis(550)).unwrap();
    let wc0 = app.work_counts().unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    let wc1 = app.work_counts().unwrap();
    assert_eq!(
        (wc1.ops, wc1.commits, wc1.layouts),
        (wc0.ops, wc0.commits, wc0.layouts),
        "Covered looping ProgressIndicator must produce 0 background work: before={wc0:?}, after={wc1:?}"
    );
}

#[component]
fn GestureScrollHarness() -> impl IntoElement {
    let enabled = signal(false);
    let scroll_y = signal(0.0_f32);
    let btn_clicks = signal(0_u32);
    let slider_val = signal(30.0_f64);

    theme_scope()
        .enable_gesture_scroll(move || enabled.get())
        .surface(true)
        .child(
            view()
                .w_full()
                .h_full()
                .flex_col()
                .child(
                    view()
                        .w_full()
                        .h(px(44.0))
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .px(px(12.0))
                        .child(
                            button()
                                .on_press(move || enabled.set(!enabled.get_untracked()))
                                .child(text("ToggleGS")),
                        )
                        .child(text(move || {
                            format!(
                                "gs={} oy={} clicks={} sl={}",
                                enabled.get(),
                                scroll_y.get().round() as i32,
                                btn_clicks.get(),
                                slider_val.get().round() as i32,
                            )
                        })),
                )
                .child(
                    view().flex_1().min_h(px(0.0)).w_full().flex_col().child(
                        scroll_area()
                            .on_scroll(move |ev: &nsh_miuix::ScrollAreaEvent| {
                                if let nsh_miuix::ScrollAreaEvent::Scroll(_x, y) = *ev {
                                    scroll_y.set(y);
                                }
                            })
                            .child(
                                view()
                                    .w_full()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .p(px(12.0))
                                    .child(
                                        button()
                                            .on_press(move || {
                                                btn_clicks.set(btn_clicks.get_untracked() + 1)
                                            })
                                            .child(text("InnerBtn")),
                                    )
                                    .child(
                                        slider()
                                            .value(move || slider_val.get())
                                            .min(0.0)
                                            .max(100.0)
                                            .accessibility_label(Some(SharedString::from(
                                                "GSInnerSlider",
                                            )))
                                            .on_change(move |v: &f64| slider_val.set(*v))
                                            .on_change_end(move |v: &f64| slider_val.set(*v)),
                                    )
                                    .children((0..24).map(|i| {
                                        let id: SharedString = format!("gs-row-{i}").into();
                                        view()
                                            .test_id(id.as_str())
                                            .w_full()
                                            .h(px(64.0))
                                            .items_center()
                                            .justify_center()
                                            .child(text(format!("Gesture Row {i}")))
                                    })),
                            ),
                    ),
                ),
        )
}

#[test]
fn scroll_area_gesture_scroll_opt_in_drag_inertia_and_arbitration() {
    let (mut app, _log) = start_with_observer::<GestureScrollHarness>(480.0, 360.0);
    app.run_for(Duration::from_millis(80)).unwrap();

    let parse_oy = |app: &mut Headless| -> i32 {
        app.screen()
            .texts()
            .into_iter()
            .find_map(|s| {
                s.split_whitespace()
                    .find_map(|tok| tok.strip_prefix("oy=").and_then(|v| v.parse().ok()))
            })
            .unwrap_or(-1)
    };

    // 1. Default OFF: vertical mouse drag must NOT scroll the container
    app.drag(
        "id:gs-row-1",
        point(px(0.0), px(-180.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    app.run_for(Duration::from_millis(120)).unwrap();
    assert_eq!(
        parse_oy(&mut app),
        0,
        "With enable_gesture_scroll=false (default), mouse drag must not scroll"
    );

    // 2. Enable Gesture Scroll: normal clicks & horizontal Slider drags stay 100% intact
    app.press("text:ToggleGS").unwrap();
    app.press("text:InnerBtn").unwrap();
    assert!(
        app.screen().texts().iter().any(|s| s.contains("clicks=1")),
        "Normal tap (<=8px) inside gesture-scroll ScrollArea must still trigger inner Button"
    );
    app.drag(
        "label:GSInnerSlider",
        point(px(160.0), px(0.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    assert!(
        !app.screen().texts().iter().any(|s| s.contains("sl=30")),
        "Horizontal drag on inner Slider must update Slider without gesture-scroll interception"
    );
    assert!(
        parse_oy(&mut app) <= 4,
        "Horizontal Slider drag must not vertically scroll ScrollArea (oy={})",
        parse_oy(&mut app)
    );

    // 3. Vertical upward `drag_and_hold` (-180px) tracks 1:1 without over-jumping,
    //    then a quick `drag` (-180px) releases with velocity and glides strictly past
    //    the 180px drag distance via exponential momentum inertia (`FrameDriver`).
    app.drag_and_hold(
        "id:gs-row-1",
        point(px(0.0), px(-180.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    let oy_held = parse_oy(&mut app);
    assert!(
        (140..=190).contains(&oy_held),
        "Gesture scroll drag_and_hold (-180px) must track 1:1 (oy_held={oy_held})"
    );
    app.run_for(Duration::from_millis(120)).unwrap();
    app.drop_held().unwrap();
    app.run_for(Duration::from_millis(120)).unwrap();
    let oy_after_rest_drop = parse_oy(&mut app);
    assert!(
        (oy_after_rest_drop - oy_held).abs() <= 5,
        "Dropping after >80ms pause must not fling (held={oy_held}, after={oy_after_rest_drop})"
    );

    // Quick fling drag (-180px) carries momentum strictly further than the 180px drag delta
    app.drag(
        "id:gs-row-4",
        point(px(0.0), px(-180.0)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    app.run_for(Duration::from_millis(240)).unwrap();
    let oy_after_fling = parse_oy(&mut app);
    let fling_delta = oy_after_fling - oy_after_rest_drop;
    assert!(
        fling_delta > 210,
        "Fast gesture drag (-180px) must coast past drag distance via inertia (start={oy_after_rest_drop}, end={oy_after_fling}, delta={fling_delta})"
    );
}
