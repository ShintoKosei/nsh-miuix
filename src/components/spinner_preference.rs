//! `SpinnerPreference`: Miuix rich option-picker preference row aligned 1:1 with
//! `OverlaySpinnerPreference.kt`, `WindowSpinnerPreference.kt`, `SpinnerSection.kt`,
//! and `Dropdown.kt`:
//! - `Popup` mode: right-anchored OS4 frosted glass popup (zero 4-corner shadow bleed),
//!   `24×24` (`rounded(6px)`) color swatch / icon, multiline-safe text, right-aligned bold
//!   `Ok` checkmark (`SymbolWeights.Max = 700`), and `1.5px` `HorizontalDivider` between
//!   groups with stacked multi-line summary.
//! - `Dialog` mode (`As Dialog`): frosted rounded `Dialog` with full-width edge-to-edge
//!   rows (`tertiaryContainer` pale-blue selected fill), left `24×24` color icon, center
//!   title/summary, RIGHT bold `Ok` blue checkmark, `1.5px` group dividers, and light-gray
//!   secondary `"OK"` bottom button (`ButtonVariant::Default`, dark text).

use nsh_base::{OpenChangeReason, button as base_button};
use nsh_core::prelude::*;

use crate::{
    components::{
        basic_component::{
            PREFERENCE_BACKGROUND, PREFERENCE_GAP, PREFERENCE_PADDING_X, PREFERENCE_PADDING_Y,
            PREFERENCE_SUMMARY, PREFERENCE_TITLE,
        },
        dialog::dialog,
        dropdown_menu::{MENU_ITEM_HOVER, MENU_ITEM_SELECTED, MENU_ITEM_SELECTED_FOREGROUND},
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
        semantic::{
            DISABLED_ON_SURFACE, DIVIDER_LINE, ON_SURFACE_CONTAINER, ON_SURFACE_VARIANT_ACTIONS,
            ON_SURFACE_VARIANT_SUMMARY, ON_TERTIARY_CONTAINER, PRIMARY, TERTIARY_CONTAINER,
            TEXT_BODY1, TEXT_BODY2, TEXT_FOOTNOTE1,
        },
        theme,
    },
};

/// Presentation mode of [`SpinnerPreference`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SpinnerMode {
    /// Right-anchored frosted glass dropdown popup (`default`).
    #[default]
    Popup,
    /// Centered / bottom-attached Miuix frosted dialog (`As Dialog`, `OverlaySpinnerPreference.kt`).
    Dialog,
}

nsh_core::static_reactive!(SpinnerMode: SpinnerMode);

/// Single rich option in a [`SpinnerPreference`].
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct SpinnerItem {
    /// Machine value emitted on selection.
    pub value: SharedString,
    /// Primary option title.
    pub title: SharedString,
    /// Optional secondary summary line shown below `title`.
    pub summary: Option<SharedString>,
    /// Optional built-in icon shown before the title (and in the collapsed trigger row).
    pub icon: Option<IconName>,
    /// Optional color swatch hex (e.g. `"#ff5b29"`) shown as a `24×24` (`r=6`) rounded square.
    pub color: Option<SharedString>,
    /// Disables selecting this item (`SpinnerSection.kt:295`).
    #[prop(default)]
    pub disabled: bool,
}

/// Independent selection group inside a grouped [`SpinnerPreference`].
#[derive(Debug, Clone, PartialEq, Eq, Default, JsObject)]
pub struct SpinnerGroup {
    /// Options belonging to this group.
    pub items: Vec<SpinnerItem>,
    /// Currently selected item `value` within this group.
    pub selected: Option<SharedString>,
}

fn parse_swatch_color(spec: &str) -> Option<Rgba> {
    let hex = spec.trim().strip_prefix('#')?;
    if hex.len() == 6 {
        let rgb = u32::from_str_radix(hex, 16).ok()?;
        Some(rgba((rgb << 8) | 0xFF))
    } else if hex.len() == 8 {
        let val = u32::from_str_radix(hex, 16).ok()?;
        Some(rgba(val))
    } else {
        None
    }
}

/// The props of [`SpinnerPreference`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpinnerPreferenceProps {
    /// Primary setting title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Optional helper summary below `title`.
    pub summary: Prop<Option<SharedString>>,
    /// Presentation mode (`"popup"` default or `"dialog"`).
    #[prop(default)]
    pub mode: Prop<SpinnerMode>,
    /// Bottom secondary button label when `mode = "dialog"` (`"OK"` default).
    #[prop(default = SharedString::from("OK"))]
    pub dialog_button_text: Prop<SharedString>,
    /// Anchors Dialog mode inside the parent `Scaffold` right main content pane (`OverlaySpinnerPreference`).
    #[prop(default)]
    pub center_in_content: Prop<bool>,
    /// Controlled selected item `value` in single-group mode.
    pub value: Prop<Option<SharedString>>,
    /// Initial selected item `value` when uncontrolled in single-group mode.
    pub default_value: Prop<Option<SharedString>>,
    /// Rich selectable items in single-group mode.
    #[prop(default)]
    pub items: Prop<Vec<SpinnerItem>>,
    /// Independent selection groups separated by `1.5px` `HorizontalDivider`.
    #[prop(default)]
    pub groups: Prop<Vec<SpinnerGroup>>,
    /// Closes popup/dialog on item selection (`true` for single-group, `false` for grouped when omitted).
    pub collapse_on_selection: Prop<Option<bool>>,
    /// Disables opening and changing the selection.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Optional leading slot (icon or swatch).
    pub start_action: Prop<Option<Slot>>,
}

/// Events emitted by [`SpinnerPreference`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpinnerPreferenceEvent {
    /// Emitted in single-group mode when the user picks an option.
    #[args(value)]
    Change(SharedString),
    /// Emitted in grouped mode (`groups`) when the user picks an option in `groupIndex`.
    #[args(group_index, value)]
    ChangeGroup(u32, SharedString),
    /// Emitted when the popup or dialog opens or closes.
    #[args(open)]
    OpenChange(bool),
}

/// Miuix rich spinner preference row supporting Popup, Dialog, and Grouped modes.
#[component]
pub fn SpinnerPreference(
    props: SpinnerPreferenceProps,
    cx: Scope<SpinnerPreferenceEvent>,
) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let scope = capture_scope();
    let disabled = props.disabled;
    let mode = props.mode;
    let dialog_btn_text = props.dialog_button_text;
    let center_in_content = props.center_in_content;
    let items = props.items;
    let groups = props.groups;
    let collapse_prop = props.collapse_on_selection;

    let internal = signal(props.default_value.get_untracked());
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

    let selected_value = move || props.value.get().or_else(|| internal.get());
    let selected_item = move || {
        let cur = selected_value();
        let list = items.get();
        cur.as_ref()
            .and_then(|v| list.iter().find(|it| &it.value == v))
            .or_else(|| list.first())
            .cloned()
    };

    let group_selected_for = move |gi: usize| -> Option<SharedString> {
        let g_list = groups.get();
        if let Some(g) = g_list.get(gi)
            && g.selected.is_some()
        {
            return g.selected.clone();
        }
        local_group_sel
            .get()
            .get(gi)
            .cloned()
            .flatten()
            .or_else(|| {
                g_list
                    .get(gi)
                    .and_then(|g| g.items.first().map(|it| it.value.clone()))
            })
    };

    let selected_items_summary = computed(move || {
        if is_grouped.get() {
            let g_list = groups.get();
            let mut out = Vec::with_capacity(g_list.len());
            for (gi, g) in g_list.iter().enumerate() {
                let sv = group_selected_for(gi);
                if let Some(found) = sv
                    .as_ref()
                    .and_then(|v| g.items.iter().find(|it| &it.value == v))
                    .or_else(|| g.items.first())
                {
                    out.push(found.clone());
                }
            }
            out
        } else {
            selected_item().into_iter().collect()
        }
    });

    let title_size = move || t.length(TEXT_BODY1);
    let body2_size = move || t.length(TEXT_BODY2);
    let foot_size = move || t.length(TEXT_FOOTNOTE1);

    let press_ctrl = PressController::indication();
    let dialog_open = signal(false);
    let popup_open = signal(false);
    let pointer_down = signal(false);
    let anchor_ref = element_ref();
    let anchor_blur = AnchorBlurController::new();

    let cfg = GlassPopupConfig {
        mode: PopupMotionMode::ArcDropdown,
        placement: Placement::Bottom,
        align: Align::End,
        offset: 4.0,
        min_width: 216.0,
        max_width: 268.0,
        max_height: 360.0,
        anchor_icon: None,
    };
    let popup = GlassPopupController::new(&cfg);

    let hold_active = computed(move || !disabled.get() && (popup_open.get() || dialog_open.get()));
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
    let popup_open_memo = computed(move || popup_open.get() && !disabled.get());
    let first_popup_open = stored(true);
    effect(move || {
        let is_open = popup_open_memo.get();
        let os4 = t.is_os4();
        if first_popup_open.get() {
            first_popup_open.replace(false);
            if !is_open {
                return;
            }
        }
        untracked(|| {
            if is_open {
                let lbl = selected_items_summary
                    .get_untracked()
                    .first()
                    .map(|e| e.title.clone())
                    .unwrap_or_default();
                popup.set_anchor_label(lbl);
            }
            anchor_blur.set_hidden(is_open);
            popup.sync_open(is_open, anchor_ref, os4);
        });
    });

    let set_popup_open = move |next: bool| {
        if disabled.get_untracked() && next {
            return;
        }
        if popup_open.get_untracked() != next {
            popup_open.set(next);
            cx.emit(SpinnerPreferenceEvent::OpenChange(next));
        }
    };

    let build_trigger_body = move || {
        let end_stack = dynamic(move || {
            let summary_list = selected_items_summary.get();
            let mut col = view().flex_col().items_end().gap(px(4.0));
            for it in summary_list {
                let swatch = it.color.as_deref().and_then(parse_swatch_color);
                let icon_name = it.icon;
                let lbl = it.title.clone();
                col = col.child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(if let Some(c) = swatch {
                            Some(
                                view()
                                    .w(px(18.0))
                                    .h(px(18.0))
                                    .flex_shrink_0()
                                    .rounded(px(5.0))
                                    .bg(c)
                                    .into_element(),
                            )
                        } else {
                            icon_name.map(|name| {
                                view()
                                    .w(px(18.0))
                                    .h(px(18.0))
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .text_color(move || t.color(ON_SURFACE_VARIANT_ACTIONS))
                                    .child(icon_view(t, move || name.clone(), || px(15.0)))
                                    .into_element()
                            })
                        })
                        .child(
                            text(lbl)
                                .text_size(body2_size)
                                .line_height(move || line_height(body2_size()))
                                .text_color(move || {
                                    if disabled.get() {
                                        t.color(DISABLED_ON_SURFACE)
                                    } else {
                                        t.color(ON_SURFACE_VARIANT_ACTIONS)
                                    }
                                }),
                        ),
                );
            }
            col
        });

        view()
            .w_full()
            .min_h(px(56.0))
            .flex_row()
            .items_center()
            .gap(move || t.length(PREFERENCE_GAP))
            .px(move || t.length(PREFERENCE_PADDING_X))
            .py(move || t.length(PREFERENCE_PADDING_Y))
            .child(view().child(props.start_action.place(|s| s)))
            .child(
                view()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        text(move || props.title.get())
                            .text_size(title_size)
                            .line_height(move || line_height(title_size()))
                            .font_weight(FontWeight::NORMAL)
                            .text_color(move || {
                                if disabled.get() {
                                    t.color(DISABLED_ON_SURFACE)
                                } else {
                                    t.color(PREFERENCE_TITLE)
                                }
                            }),
                    )
                    .child(dynamic(move || {
                        props.summary.get().filter(|s| !s.is_empty()).map(|s| {
                            text(s)
                                .text_size(body2_size)
                                .line_height(move || line_height(body2_size()))
                                .text_color(move || {
                                    if disabled.get() {
                                        t.color(DISABLED_ON_SURFACE)
                                    } else {
                                        t.color(PREFERENCE_SUMMARY)
                                    }
                                })
                        })
                    })),
            )
            .child(
                view()
                    .element_ref(&anchor_ref)
                    .relative()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .flex_shrink_0()
                    .opacity(move || {
                        if popup.trigger_hidden.get() {
                            0.0_f32
                        } else {
                            anchor_blur.alpha.get()
                        }
                    })
                    .translate_y(move || px(anchor_blur.shift_y.get()))
                    .style_with(move |s| apply_element_blur(s, anchor_blur.blur_sigma.get()))
                    .child(end_stack)
                    .child(
                        view()
                            .text_color(move || {
                                if disabled.get() {
                                    t.color(DISABLED_ON_SURFACE)
                                } else {
                                    t.color(ON_SURFACE_VARIANT_ACTIONS)
                                }
                            })
                            .child(icon_view(t, || IconName::ChevronsUpDown, || px(15.0))),
                    ),
            )
    };

    if mode.get_untracked() == SpinnerMode::Dialog {
        // Attach ALL hover/press handlers directly onto `base_button()` (NEVER a nested child
        // `view()`) so Windows `pick_press()` routes mouse clicks straight to `on_press`!
        let trigger_btn = base_button()
            .w_full()
            .disabled(disabled)
            .on_layout(move |b: &Bounds<Points>| press_ctrl.record_layout(b))
            .on_mouse_enter(move |_: &MouseEvent| {
                press_ctrl.hover_enter(!disabled.get_untracked());
            })
            .on_mouse_leave(move |_: &MouseEvent| press_ctrl.hover_leave())
            .__listen(
                nsh_core::EventKind::Touch,
                nsh_core::element::Listener::from(move |payload: &nsh_core::EventPayload| {
                    if let nsh_core::EventPayload::Touch(ev) = payload
                        && ev.phase == nsh_core::TouchPhase::Cancel
                    {
                        pointer_down.set(false);
                        if !hold_active.get_untracked() {
                            press_ctrl.cancel();
                        }
                    }
                }),
            )
            .on_press_down(move |_: &_| {
                pointer_down.set(true);
                press_ctrl.down(!disabled.get_untracked());
            })
            .on_press_up(move |_: &_| {
                pointer_down.set(false);
                if !hold_active.get_untracked() {
                    press_ctrl.up();
                }
            })
            .on_press(move |_: &_| {
                if !disabled.get_untracked() {
                    crate::foundation::haptics::haptic_menu_open();
                    dialog_open.set(true);
                    cx.emit(SpinnerPreferenceEvent::OpenChange(true));
                }
            })
            .relative()
            .overflow_hidden()
            .bg(move || t.color(PREFERENCE_BACKGROUND))
            .child(press_ctrl.indication_overlay())
            .child(build_trigger_body());

        let dialog_list = dynamic(move || {
            scope.provide();
            provide_text_color();
            let grouped = is_grouped.get();
            let close_on_pick = collapse_prop.get().unwrap_or(!grouped);

            let build_dialog_row = |item: SpinnerItem,
                                    is_sel: Memo<bool>,
                                    on_pick: std::rc::Rc<dyn Fn()>|
             -> AnyElement {
                let item_disabled = item.disabled;
                let title_str = item.title.clone();
                let summary_str = item.summary.clone();
                let icon_name = item.icon;
                let swatch_color = item.color.as_deref().and_then(parse_swatch_color);

                let fg = move || {
                    if item_disabled {
                        t.color(DISABLED_ON_SURFACE)
                    } else if is_sel.get() {
                        t.color(ON_TERTIARY_CONTAINER)
                    } else {
                        t.color(ON_SURFACE_CONTAINER)
                    }
                };
                let sum_fg = move || {
                    if item_disabled {
                        t.color(DISABLED_ON_SURFACE)
                    } else if is_sel.get() {
                        t.color(ON_TERTIARY_CONTAINER)
                    } else {
                        t.color(ON_SURFACE_VARIANT_SUMMARY)
                    }
                };

                // Exact `SpinnerSection.kt:306-320`: 24×24 rounded-6 color square on the LEFT.
                let leading_visual = if let Some(c) = swatch_color {
                    Some(
                        view()
                            .test_id("spinner-dialog-swatch")
                            .w(px(24.0))
                            .h(px(24.0))
                            .mr(px(12.0))
                            .flex_shrink_0()
                            .rounded(px(6.0))
                            .opacity(if item_disabled { 0.45_f32 } else { 1.0_f32 })
                            .bg(c)
                            .into_element(),
                    )
                } else {
                    icon_name.map(|name| {
                        view()
                            .w(px(24.0))
                            .h(px(24.0))
                            .mr(px(12.0))
                            .flex_shrink_0()
                            .rounded(px(6.0))
                            .opacity(if item_disabled { 0.45_f32 } else { 1.0_f32 })
                            .bg(move || t.color(MENU_ITEM_HOVER))
                            .items_center()
                            .justify_center()
                            .child(icon_view(t, move || name.clone(), || px(16.0)))
                            .into_element()
                    })
                };

                let row_press = PressController::indication();
                row_press
                    .bind(
                        base_button()
                            .w_full()
                            .disabled(item_disabled)
                            .on_mouse_enter(move |_: &MouseEvent| {
                                row_press.hover_enter(!item_disabled);
                            })
                            .on_mouse_leave(move |_: &MouseEvent| row_press.hover_leave())
                            .on_press(move |_: &_| {
                                if item_disabled {
                                    return;
                                }
                                crate::foundation::haptics::haptic_selection();
                                on_pick();
                                if close_on_pick {
                                    dialog_open.set(false);
                                    cx.emit(SpinnerPreferenceEvent::OpenChange(false));
                                }
                            })
                            .relative()
                            .w_full()
                            .min_h(px(56.0))
                            .flex_row()
                            .items_center()
                            .px(px(28.0))
                            .py(px(12.0))
                            // Exact `DropdownDefaults.dialogDropdownColors()`: full-width pale blue highlight.
                            .bg(move || {
                                if is_sel.get() {
                                    t.color(TERTIARY_CONTAINER)
                                } else {
                                    AdaptiveColor::TRANSPARENT
                                }
                            })
                            .text_color(fg)
                            .child(row_press.indication_overlay())
                            .child(leading_visual)
                            .child(
                                view()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(
                                        text(title_str)
                                            .text_size(title_size)
                                            .line_height(move || line_height(title_size()))
                                            .font_weight(FontWeight::NORMAL)
                                            .style_when(
                                                move || is_sel.get(),
                                                move |s| s.font_weight(medium(t)),
                                            )
                                            .text_color(fg),
                                    )
                                    .child(summary_str.filter(|s| !s.is_empty()).map(|s| {
                                        text(s)
                                            .text_size(body2_size)
                                            .line_height(move || line_height(body2_size()))
                                            .text_color(sum_fg)
                                    })),
                            )
                            // RIGHT-aligned shared animated stroke checkmark (`Dropdown.kt:210-218`).
                            .child(
                                view()
                                    .test_id("spinner-dialog-check")
                                    .w(px(20.0))
                                    .h(px(20.0))
                                    .ml(px(12.0))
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

            let mut col = view().w_full().flex_col();
            if grouped {
                let g_list = groups.get();
                for (gi, g) in g_list.into_iter().enumerate() {
                    if gi > 0 {
                        col = col.child(
                            view()
                                .test_id("spinner-group-divider")
                                .w_full()
                                .px(px(20.0))
                                .py(px(4.0))
                                .child(
                                    view().w_full().h(px(1.5)).bg(move || t.color(DIVIDER_LINE)),
                                ),
                        );
                    }
                    for it in g.items {
                        let val = it.value.clone();
                        let val_eq = val.clone();
                        let is_sel =
                            computed(move || group_selected_for(gi).as_ref() == Some(&val_eq));
                        let pick_val = val.clone();
                        col = col.child(build_dialog_row(
                            it,
                            is_sel,
                            std::rc::Rc::new(move || {
                                local_group_sel.update(|vec| {
                                    if vec.len() <= gi {
                                        vec.resize(gi + 1, None);
                                    }
                                    vec[gi] = Some(pick_val.clone());
                                });
                                cx.emit(SpinnerPreferenceEvent::ChangeGroup(
                                    gi as u32,
                                    pick_val.clone(),
                                ));
                            }),
                        ));
                    }
                }
            } else {
                for it in items.get() {
                    let val = it.value.clone();
                    let val_eq = val.clone();
                    let is_sel = computed(move || selected_value().as_ref() == Some(&val_eq));
                    let pick_val = val.clone();
                    col = col.child(build_dialog_row(
                        it,
                        is_sel,
                        std::rc::Rc::new(move || {
                            if props.value.get_untracked().is_none() {
                                internal.set(Some(pick_val.clone()));
                            }
                            cx.emit(SpinnerPreferenceEvent::Change(pick_val.clone()));
                        }),
                    ));
                }
            }
            let dlg_scroll_ref = element_ref();
            view()
                .relative()
                .w_full()
                .child(
                    scroll()
                        .element_ref(&dlg_scroll_ref)
                        .w_full()
                        .max_h(px(340.0))
                        .scrollbar(false)
                        .smooth_wheel(true)
                        .child(col),
                )
                .child(popup_scrollbar(t, dlg_scroll_ref))
        });

        return view()
            .w_full()
            .child(trigger_btn)
            .child(
                dialog()
                    .open(move || dialog_open.get())
                    .center_in_content(center_in_content)
                    .full_bleed_body(true)
                    .secondary_confirm(true)
                    .title(move || Some(props.title.get()))
                    .confirm_text(move || Some(dialog_btn_text.get()))
                    .on_confirm(move || {
                        dialog_open.set(false);
                        cx.emit(SpinnerPreferenceEvent::OpenChange(false));
                    })
                    .on_open_change(move |open: &bool| {
                        dialog_open.set(*open);
                        cx.emit(SpinnerPreferenceEvent::OpenChange(*open));
                    })
                    .child(dialog_list),
            )
            .into_element();
    }

    let trigger_row = view()
        .relative()
        .w_full()
        .overflow_hidden()
        .bg(move || t.color(PREFERENCE_BACKGROUND))
        .accessible(true)
        .role(AccessibilityRole::Button)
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
            set_popup_open(next);
        })
        .child(press_ctrl.indication_overlay())
        .child(build_trigger_body());

    let list_struct_key = computed(move || (is_grouped.get(), items.get(), groups.get()));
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
        move |_| set_popup_open(false),
        move || {
            dynamic(move || {
                scope.provide();
                provide_text_color();
                let popup_ctx = use_context::<GlassPopupContext>();
                // Rebuild list ONLY when items/groups structure changes; per-row `Memo<bool>`
                // updates selection color and checkmark with 0 DOM teardown on click.
                let (grouped, item_list, group_list) = list_struct_key.get();
                let pop_scroll_ref = element_ref();

                // Full-width flush option column so outer glass panel clips first/last item hover concentrically.
                let mut col = view().w_full().flex_col().gap(px(0.0));

                let build_popup_row = |item: SpinnerItem,
                                       is_sel: Memo<bool>,
                                       on_pick: std::rc::Rc<dyn Fn()>|
                 -> AnyElement {
                    let item_disabled = item.disabled;
                    let title_str = item.title.clone();
                    let summary_str = item.summary.clone();
                    let icon_name = item.icon;
                    let swatch_color = item.color.as_deref().and_then(parse_swatch_color);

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
                    let sum_fg = move || {
                        if item_disabled {
                            t.color(DISABLED_ON_SURFACE)
                        } else if is_sel.get() {
                            t.color(PRIMARY)
                        } else {
                            t.color(ON_SURFACE_VARIANT_SUMMARY)
                        }
                    };

                    // Exact `SpinnerSection.kt:306-320`: 24×24 (`r=6`) rounded square swatch.
                    let leading_visual = if let Some(c) = swatch_color {
                        Some(
                            view()
                                .w(px(24.0))
                                .h(px(24.0))
                                .mr(px(12.0))
                                .flex_shrink_0()
                                .rounded(px(6.0))
                                .opacity(if item_disabled { 0.45_f32 } else { 1.0_f32 })
                                .bg(c)
                                .into_element(),
                        )
                    } else {
                        icon_name.map(|name| {
                            view()
                                .w(px(24.0))
                                .h(px(24.0))
                                .mr(px(12.0))
                                .flex_shrink_0()
                                .rounded(px(6.0))
                                .opacity(if item_disabled { 0.45_f32 } else { 1.0_f32 })
                                .bg(move || t.color(MENU_ITEM_HOVER))
                                .items_center()
                                .justify_center()
                                .child(icon_view(t, move || name.clone(), || px(16.0)))
                                .into_element()
                        })
                    };

                    let item_press = PressController::indication();
                    item_press
                        .bind(
                            base_button()
                                .disabled(move || disabled.get() || item_disabled)
                                .role(AccessibilityRole::Menuitem)
                                .on_mouse_enter(move |_: &MouseEvent| {
                                    item_press
                                        .hover_enter(!disabled.get_untracked() && !item_disabled);
                                })
                                .on_mouse_leave(move |_: &MouseEvent| item_press.hover_leave())
                                .on_press_down(move |_: &_| {
                                    item_press.down(!disabled.get_untracked() && !item_disabled);
                                })
                                .on_press_up(move |_: &_| item_press.up())
                                .on_press(move |_: &_| {
                                    if disabled.get_untracked() || item_disabled {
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
                                .flex_row()
                                .items_center()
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
                                .child(leading_visual)
                                .child(
                                    view()
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .flex_col()
                                        .gap(px(2.0))
                                        .child(
                                            text(title_str)
                                                .text_size(px(15.0))
                                                .line_height(px(20.0))
                                                .font_weight(FontWeight::NORMAL)
                                                .style_when(
                                                    move || is_sel.get(),
                                                    move |s| s.font_weight(medium(t)),
                                                )
                                                .text_color(fg),
                                        )
                                        .child(summary_str.filter(|s| !s.is_empty()).map(|s| {
                                            text(s)
                                                .text_size(foot_size)
                                                .line_height(move || line_height(foot_size()))
                                                .text_color(sum_fg)
                                        })),
                                )
                                .child(
                                    view()
                                        .w(px(20.0))
                                        .h(px(20.0))
                                        .ml(px(12.0))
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
                            col = col.child(
                                view()
                                    .test_id("spinner-group-divider")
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
                            col = col.child(build_popup_row(
                                it,
                                is_sel,
                                std::rc::Rc::new(move || {
                                    local_group_sel.update(|vec| {
                                        if vec.len() <= gi {
                                            vec.resize(gi + 1, None);
                                        }
                                        vec[gi] = Some(pick_val.clone());
                                    });
                                    cx.emit(SpinnerPreferenceEvent::ChangeGroup(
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
                        let is_sel = computed(move || selected_value().as_ref() == Some(&val_eq));
                        let pick_val = val.clone();
                        col = col.child(build_popup_row(
                            it,
                            is_sel,
                            std::rc::Rc::new(move || {
                                if props.value.get_untracked().is_none() {
                                    internal.set(Some(pick_val.clone()));
                                }
                                cx.emit(SpinnerPreferenceEvent::Change(pick_val.clone()));
                            }),
                        ));
                    }
                }
                view()
                    .relative()
                    .w_full()
                    .child(
                        scroll()
                            .element_ref(&pop_scroll_ref)
                            .w_full()
                            .max_h(px(340.0))
                            .scrollbar(false)
                            .smooth_wheel(true)
                            .child(col),
                    )
                    .child(popup_scrollbar(t, pop_scroll_ref))
            })
        },
    );

    view()
        .w_full()
        .child(trigger_row)
        .child(overlay_node)
        .into_element()
}
