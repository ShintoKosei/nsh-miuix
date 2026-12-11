//! `DropdownPreference`: Miuix preference row aligned 1:1 with
//! `OverlayDropdownPreference.kt`, `WindowDropdownPreference.kt`, `Dropdown.kt`,
//! and `DropdownEntriesContent.kt`:
//! - Right-anchored OS4 frosted glass popup (`200..240px`, `rounded(24px)` on outer overlay
//!   with zero 4-corner shadow/clip bleed) and `OS3` classic popup.
//! - Automatic multiline option wrapping (no single-line `...` truncation) + right-aligned
//!   official `miuix-icons-symbol` `Ok` checkmark (`SymbolWeights.Max = 700`).
//! - Multi-group (`groups`) support with `1.5px` `HorizontalDivider` between groups (ZERO
//!   invented group title headers), independent per-group selection, and stacked right-aligned
//!   multi-line summary (`Option A-1\nOption B-1\nOption C-1`).

use nsh_base::{OpenChangeReason, SelectItem, SelectValue, button as base_button};
use nsh_core::prelude::*;

use crate::{
    components::{
        basic_component::{
            PREFERENCE_ACTION, PREFERENCE_BACKGROUND, PREFERENCE_GAP, PREFERENCE_PADDING_X,
            PREFERENCE_PADDING_Y, preference_text_column,
        },
        dropdown_menu::{MENU_ITEM_SELECTED, MENU_ITEM_SELECTED_FOREGROUND},
        glass_popup::{GlassPopupConfig, GlassPopupContext, GlassPopupController, PopupMotionMode},
        scroll_area::popup_scrollbar,
    },
    foundation::{
        checkmark::animated_checkmark_view,
        icon::{IconName, icon_view, provide_text_color},
        motion::{AnchorBlurController, apply_element_blur},
        press::PressController,
        typography::{line_height, medium},
    },
    theme::{
        capture_scope,
        semantic::{DISABLED_ON_SURFACE, DIVIDER_LINE, ON_SURFACE_CONTAINER, PRIMARY, TEXT_BODY2},
        theme,
    },
};

/// One independent selection group inside a grouped [`DropdownPreference`]
/// (`DropdownEntry` in `Dropdown.kt:315-327` — intentionally has NO title header).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct DropdownGroup {
    /// Options belonging to this group.
    pub items: Vec<SelectItem>,
    /// Currently selected item `value` within this group.
    pub selected: Option<SharedString>,
}

/// The props of [`DropdownPreference`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownPreferenceProps {
    /// Primary row title.
    pub title: Prop<SharedString>,
    /// Optional summary below the title.
    pub summary: Prop<Option<SharedString>>,
    /// Single-group selectable dropdown items (`{ value, title, disabled? }`).
    #[prop(default)]
    pub items: Prop<Vec<SelectItem>>,
    /// Multi-group independent selection entries separated by `1.5px` `HorizontalDivider`
    /// (`DropdownEntriesContent.kt`, zero invented group header text).
    #[prop(default)]
    pub groups: Prop<Vec<DropdownGroup>>,
    /// Controlled selected item value in single-group mode.
    #[prop(default)]
    pub value: Prop<SelectValue>,
    /// Initial value when uncontrolled in single-group mode.
    pub default_value: Prop<Option<SharedString>>,
    /// Fallback text when nothing is selected.
    pub placeholder: Prop<Option<SharedString>>,
    /// Shows the selected option label(s) before the `ChevronsUpDown` arrow (`true` default).
    #[prop(default = true)]
    pub show_value: Prop<bool>,
    /// Whether selecting an option closes the popup (`true` for single-group, `false` for multi-group when omitted).
    pub collapse_on_selection: Prop<Option<bool>>,
    /// Holds the row in pressed visual state while externally active.
    #[prop(default)]
    pub hold_down: Prop<bool>,
    /// Optional leading icon slot.
    pub start_action: Prop<Option<Slot>>,
    /// Renders single-line auto-growing window dropdown options (`WindowDropdownPreference.kt`)
    /// up to viewport safe margins instead of wrapping at `240px`.
    #[prop(default)]
    pub window_mode: Prop<bool>,
    /// Disables opening the dropdown.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional accessible label override.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`DropdownPreference`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownPreferenceEvent {
    /// Emitted in single-group mode when the user picks an option.
    #[args(value)]
    Change(Option<SharedString>),
    /// Emitted in multi-group mode (`groups`) when the user picks an option inside `groupIndex`.
    #[args(group_index, value)]
    ChangeGroup(u32, SharedString),
    /// Emitted when the dropdown popup opens or closes.
    #[args(open)]
    OpenChange(bool),
}

/// Miuix dropdown selection preference with multiline option wrapping, official bold
/// `Ok` checkmarks, and multi-group `HorizontalDivider` independent selection.
#[component]
pub fn DropdownPreference(
    props: DropdownPreferenceProps,
    cx: Scope<DropdownPreferenceEvent>,
) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let scope = capture_scope();
    let disabled = props.disabled;
    let items = props.items;
    let groups = props.groups;
    let value = props.value;
    let default_value = props.default_value;
    let placeholder = props.placeholder;
    let show_value = props.show_value;
    let collapse_prop = props.collapse_on_selection;
    let hold_down = props.hold_down;
    let window_mode = props.window_mode;

    let local = signal(default_value.get_untracked());
    let local_group_sel = signal(
        groups
            .get_untracked()
            .iter()
            .map(|g| {
                g.selected
                    .clone()
                    .or_else(|| g.items.first().map(|it| it.value.clone()))
            })
            .collect::<Vec<_>>(),
    );

    let is_grouped = computed(move || !groups.get().is_empty());

    let current = computed(move || match value.get() {
        SelectValue::Controlled(v) => v,
        SelectValue::Uncontrolled => local.get(),
    });

    let group_selected_for = move |g_idx: usize| -> Option<SharedString> {
        let g_list = groups.get();
        if let Some(g) = g_list.get(g_idx)
            && g.selected.is_some()
        {
            return g.selected.clone();
        }
        local_group_sel
            .get()
            .get(g_idx)
            .cloned()
            .flatten()
            .or_else(|| {
                g_list
                    .get(g_idx)
                    .and_then(|g| g.items.first().map(|it| it.value.clone()))
            })
    };

    // Single-group: selected title; Multi-group: `\n`-stacked titles (`OverlayDropdownPreference.kt:283-301`).
    let current_label = computed(move || {
        if is_grouped.get() {
            let g_list = groups.get();
            let mut lines = Vec::with_capacity(g_list.len());
            for (gi, g) in g_list.iter().enumerate() {
                let sel_val = group_selected_for(gi);
                if let Some(sv) = sel_val
                    && let Some(found) = g.items.iter().find(|it| it.value == sv)
                    && !found.title.is_empty()
                {
                    lines.push(found.title.to_string());
                }
            }
            if !lines.is_empty() {
                return SharedString::from(lines.join("\n"));
            }
            return placeholder.get().unwrap_or_default();
        }
        if let Some(val) = current.get()
            && let Some(item) = items.get().into_iter().find(|it| it.value == val)
        {
            return item.title;
        }
        placeholder.get().unwrap_or_default()
    });

    let end_color = move || {
        if disabled.get() {
            t.color(DISABLED_ON_SURFACE)
        } else {
            t.color(PREFERENCE_ACTION)
        }
    };

    // Exact `BasicComponent.kt` + `GlassDropdownPreference.kt:115-139`:
    // ZERO row press scale (`PressController::indication()`); steady hold-down highlight
    // while popup is open; right-side value text + `ChevronsUpDown` blur via REAL element-own
    // `Styled::blur` (`AnchorBlurController`, `folmeSpring(0.95, 0.35)`, zero `backdrop_blur` veil).
    let press_ctrl = PressController::indication();
    let popup_open = signal(false);
    let pointer_down = signal(false);
    let anchor_ref = element_ref();
    let anchor_blur = AnchorBlurController::new();

    let compute_window_min_w = move || -> f32 {
        if !window_mode.get() {
            return 200.0;
        }
        let max_chars = if is_grouped.get() {
            groups
                .get()
                .iter()
                .flat_map(|g| g.items.iter())
                .map(|it| it.title.chars().count())
                .max()
                .unwrap_or(0)
        } else {
            items
                .get()
                .iter()
                .map(|it| it.title.chars().count())
                .max()
                .unwrap_or(0)
        };
        let win_max_w = (window().width.0 - 24.0).max(200.0);
        ((max_chars as f32) * 7.8 + 76.0).clamp(200.0, win_max_w)
    };

    let is_window_init = window_mode.get_untracked();
    let cfg = GlassPopupConfig {
        mode: PopupMotionMode::ArcDropdown,
        placement: Placement::Bottom,
        align: Align::End,
        offset: 4.0,
        min_width: untracked(compute_window_min_w),
        max_width: if is_window_init { 1400.0 } else { 240.0 },
        max_height: 360.0,
        anchor_icon: None,
    };
    let popup = GlassPopupController::new(&cfg);

    effect(move || {
        let mw = compute_window_min_w();
        untracked(|| popup.set_min_width(mw));
    });

    // Steady hold-down highlight while popup is open or external `holdDown` is true (zero flicker).
    let hold_active = computed(move || !disabled.get() && (popup_open.get() || hold_down.get()));
    let first_hold = stored(true);
    effect(move || {
        let held = hold_active.get();
        press_ctrl.set_held(held);
        if first_hold.get() {
            first_hold.replace(false);
            if held {
                press_ctrl.down(true);
            }
            return;
        }
        untracked(|| {
            if held {
                press_ctrl.down(true);
            } else if !pointer_down.get_untracked() {
                press_ctrl.up();
            }
        });
    });

    // Anchor value+chevron real element-own blur & `GlassDropdownPopup` arc open/exit sync.
    let open_memo = computed(move || popup_open.get() && !disabled.get());
    let first_open = stored(true);
    effect(move || {
        let is_open = open_memo.get();
        let os4 = t.is_os4();
        if first_open.get() {
            first_open.replace(false);
            if !is_open {
                return;
            }
        }
        untracked(|| {
            if is_open && show_value.get_untracked() {
                popup.set_anchor_label(current_label.get_untracked());
            } else if is_open {
                popup.set_anchor_label(SharedString::from(""));
            }
            anchor_blur.set_hidden(is_open);
            popup.sync_open(is_open, anchor_ref, os4);
        });
    });

    let set_open = move |next: bool| {
        if disabled.get_untracked() && next {
            return;
        }
        if popup_open.get_untracked() != next {
            popup_open.set(next);
            cx.emit(DropdownPreferenceEvent::OpenChange(next));
        }
    };

    let trigger_row = view()
        .relative()
        .w_full()
        .min_h(px(56.0))
        .flex_row()
        .items_center()
        .gap(move || t.length(PREFERENCE_GAP))
        .px(move || t.length(PREFERENCE_PADDING_X))
        .py(move || t.length(PREFERENCE_PADDING_Y))
        .overflow_hidden()
        .bg(move || t.color(PREFERENCE_BACKGROUND))
        .accessible(true)
        .role(AccessibilityRole::Button)
        .optional_label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| Some(props.title.get()))
        })
        .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
        .on_mouse_enter(move |_: &MouseEvent| {
            press_ctrl.hover_enter(!disabled.get_untracked());
        })
        .on_mouse_leave(move |_: &MouseEvent| press_ctrl.hover_leave())
        .on_touch(move |ev: &nsh_core::TouchEvent| {
            if ev.phase == nsh_core::TouchPhase::Cancel {
                pointer_down.set(false);
                if !hold_active.get_untracked() {
                    press_ctrl.cancel();
                }
            }
        })
        .on_press_down(move |_: &PressEvent| {
            pointer_down.set(true);
            press_ctrl.down(!disabled.get_untracked());
        })
        .on_press_up(move |_: &PressEvent| {
            pointer_down.set(false);
            if !hold_active.get_untracked() {
                press_ctrl.up();
            }
        })
        .on_press(move |_: &PressEvent| {
            let next = !popup_open.get_untracked();
            if next && !disabled.get_untracked() {
                crate::foundation::haptics::haptic_menu_open();
            }
            set_open(next);
        })
        .child(press_ctrl.indication_overlay())
        .child(props.start_action.place(|s| s.flex_shrink_0()))
        .child(preference_text_column(props.title, props.summary, disabled))
        .child(
            view()
                .element_ref(&anchor_ref)
                .relative()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .flex_shrink_0()
                .max_w(px(180.0))
                .text_color(end_color)
                .opacity(move || {
                    if popup.trigger_hidden.get() {
                        0.0_f32
                    } else {
                        anchor_blur.alpha.get()
                    }
                })
                .translate_y(move || px(anchor_blur.shift_y.get()))
                .style_with(move |s| apply_element_blur(s, anchor_blur.blur_sigma.get()))
                .child(when(
                    move || show_value.get() && !current_label.get().is_empty(),
                    move || {
                        text(current_label)
                            .text_right()
                            .text_size(move || t.length(TEXT_BODY2))
                            .line_height(move || line_height(t.length(TEXT_BODY2)))
                            .text_color(end_color)
                    },
                ))
                .child(icon_view(t, || IconName::ChevronsUpDown, || px(15.0))),
        );

    // Invalidate cached popup dimensions only when list structure (`items`/`groups`/`window_mode`) changes.
    let list_struct_key = computed(move || {
        (
            is_grouped.get(),
            window_mode.get(),
            items.get(),
            groups.get(),
        )
    });
    let first_struct = stored(true);
    effect(move || {
        let _ = list_struct_key.get();
        if first_struct.replace(false) {
            return;
        }
        popup.invalidate_cached_size();
    });

    let overlay_node = popup.render_overlay(
        scope,
        cfg,
        move |_| set_open(false),
        move || {
            dynamic(move || {
                scope.provide();
                provide_text_color();
                let popup_ctx = use_context::<GlassPopupContext>();
                // Rebuild list ONLY when `items`/`groups`/`window_mode` structure actually changes;
                // selection state updates independently via per-row `Memo<bool>` (0 DOM rebuilds on click!).
                let (grouped, is_window, item_list, group_list) = list_struct_key.get();
                let scroll_ref = element_ref();

                // Full-width flush option column: outer `overflow_hidden()` glass panel
                // clips top/bottom item hover concentrically with zero corner pinching.
                let mut col = view().w_full().flex_col().gap(px(0.0));

                let build_row = |it: SelectItem,
                                 is_sel: Memo<bool>,
                                 on_pick: std::rc::Rc<dyn Fn()>|
                 -> AnyElement {
                    let item_disabled = it.disabled;
                    let item_title = it.title.clone();
                    let fg = move || {
                        if item_disabled {
                            t.color(DISABLED_ON_SURFACE)
                        } else if is_sel.get() {
                            if t.is_os4() {
                                t.color(PRIMARY)
                            } else {
                                t.color(MENU_ITEM_SELECTED_FOREGROUND)
                            }
                        } else {
                            t.color(ON_SURFACE_CONTAINER)
                        }
                    };
                    let item_press = PressController::indication();
                    item_press
                        .bind(
                            base_button()
                                .disabled(item_disabled)
                                .role(AccessibilityRole::Menuitem)
                                .on_mouse_enter(move |_: &MouseEvent| {
                                    item_press.hover_enter(!item_disabled);
                                })
                                .on_mouse_leave(move |_: &MouseEvent| item_press.hover_leave())
                                .on_press_down(move |_: &_| item_press.down(!item_disabled))
                                .on_press_up(move |_: &_| item_press.up())
                                .on_press(move |_: &_| {
                                    if item_disabled {
                                        return;
                                    }
                                    crate::foundation::haptics::haptic_selection();
                                    on_pick();
                                    let close_on_pick =
                                        collapse_prop.get_untracked().unwrap_or(!grouped);
                                    if close_on_pick && let Some(p) = popup_ctx {
                                        p.close(OpenChangeReason::Select);
                                    }
                                })
                                .relative()
                                .w_full()
                                .min_h(px(44.0))
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(12.0))
                                .px(px(18.0))
                                .py(px(12.0))
                                .rounded(px(0.0))
                                .overflow_hidden()
                                .bg(move || {
                                    if is_sel.get() && !t.is_os4() {
                                        t.color(MENU_ITEM_SELECTED)
                                    } else {
                                        AdaptiveColor::TRANSPARENT
                                    }
                                })
                                .text_color(fg)
                                .child(item_press.indication_overlay())
                                // Overlay `(O)`: multiline wrapping (`Dropdown.kt:175`).
                                // Window `(W)`: single-line auto-grow (`WindowDropdownPreference.kt`).
                                .child(
                                    text(item_title)
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .style_when(
                                            move || is_window,
                                            |s| s.whitespace_nowrap().overflow_hidden(),
                                        )
                                        .text_size(move || t.length(TEXT_BODY2))
                                        .line_height(move || line_height(t.length(TEXT_BODY2)))
                                        .font_weight(FontWeight::NORMAL)
                                        .style_when(
                                            move || is_sel.get(),
                                            move |s| s.font_weight(medium(t)),
                                        )
                                        .text_color(fg),
                                )
                                .child(
                                    view()
                                        .w(px(20.0))
                                        .h(px(20.0))
                                        .flex_shrink_0()
                                        .items_center()
                                        .justify_center()
                                        .child(animated_checkmark_view(
                                            move || is_sel.get(),
                                            || false,
                                            20.0,
                                            2.5,
                                        )),
                                ),
                        )
                        .into_element()
                };

                if grouped {
                    for (gi, g) in group_list.into_iter().enumerate() {
                        if gi > 0 {
                            // Exact `DropdownEntriesContent.kt:54`: `1.5dp` divider between groups, ZERO header text.
                            col = col.child(
                                view()
                                    .test_id("dropdown-group-divider")
                                    .w_full()
                                    .px(px(14.0))
                                    .py(px(4.0))
                                    .child(
                                        view()
                                            .w_full()
                                            .h(px(1.5))
                                            .bg(move || t.color(DIVIDER_LINE)),
                                    ),
                            );
                        }
                        for it in g.items {
                            let val = it.value.clone();
                            let val_eq = val.clone();
                            let is_sel =
                                computed(move || group_selected_for(gi).as_ref() == Some(&val_eq));
                            let pick_val = val.clone();
                            col = col.child(build_row(
                                it,
                                is_sel,
                                std::rc::Rc::new(move || {
                                    local_group_sel.update(|vec| {
                                        if vec.len() <= gi {
                                            vec.resize(gi + 1, None);
                                        }
                                        vec[gi] = Some(pick_val.clone());
                                    });
                                    cx.emit(DropdownPreferenceEvent::ChangeGroup(
                                        gi as u32,
                                        pick_val.clone(),
                                    ));
                                }),
                            ));
                        }
                    }
                } else {
                    for it in item_list {
                        let val = it.value.clone();
                        let val_eq = val.clone();
                        let is_sel = computed(move || current.get().as_ref() == Some(&val_eq));
                        let pick_val = val.clone();
                        col = col.child(build_row(
                            it,
                            is_sel,
                            std::rc::Rc::new(move || {
                                local.set(Some(pick_val.clone()));
                                cx.emit(DropdownPreferenceEvent::Change(Some(pick_val.clone())));
                            }),
                        ));
                    }
                }
                view()
                    .relative()
                    .w_full()
                    .child(
                        scroll()
                            .element_ref(&scroll_ref)
                            .w_full()
                            .max_h(px(340.0))
                            .scrollbar(false)
                            .smooth_wheel(true)
                            .child(col),
                    )
                    .child(popup_scrollbar(t, scroll_ref))
            })
        },
    );

    view().w_full().child(trigger_row).child(overlay_node)
}
