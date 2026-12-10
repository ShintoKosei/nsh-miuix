//! `Collapsible`: Native height-and-opacity expandable container backed by
//! `Presence`, `ElementRef::animate_layout`, and `AnimatedValue` spring physics
//! (aligned 1:1 with `compose-miuix-ui/miuix` `AnimatedVisibility` `expandVertically` /
//! `shrinkVertically`, `spring(1.0, 400.0)`).

use nsh_core::{element::LayoutTransition, prelude::*};

use crate::foundation::motion::{MotionTokens, Presence};

/// The props of [`Collapsible`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapsibleProps {
    /// Whether the collapsible region is expanded (`false` by default).
    #[prop(default)]
    pub open: Prop<bool>,
    /// Content revealed while expanded or playing the collapse animation.
    pub children: Prop<Children>,
}

/// Native smooth expandable/collapsible container that keeps children mounted
/// via `Presence` until the spring collapse completes.
#[component]
pub fn Collapsible(props: CollapsibleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let open = props.open;
    let spring = MotionTokens::collapsible();
    let presence = Presence::with_springs(move || open.get(), spring, spring);
    let container_ref = element_ref();

    // Schedule scoped layout animation whenever `open` flips so height expands/collapses smoothly.
    let open_memo = computed(move || open.get());
    let first = stored(true);
    effect(move || {
        let _ = open_memo.get();
        if first.get() {
            first.replace(false);
            return;
        }
        if !reduce_motion() {
            container_ref.animate_layout(LayoutTransition::spring(spring));
        }
    });

    let slide_y = presence.progress.interpolate(&[0.0, 1.0], &[-6.0, 0.0]);
    let opacity = presence
        .progress
        .interpolate(&[0.0, 0.25, 1.0], &[0.0, 0.4, 1.0]);

    view()
        .element_ref(&container_ref)
        .w_full()
        .overflow_hidden()
        .style_when(move || !open.get(), |s| s.h(px(0.0)))
        .child(when(
            move || presence.mounted.get(),
            move || {
                view()
                    .w_full()
                    .pointer_events(move || {
                        if presence.closing.get() {
                            PointerEvents::None
                        } else {
                            PointerEvents::Auto
                        }
                    })
                    .bind_opacity(&opacity)
                    .bind_translate_y(&slide_y)
                    .child(props.children)
            },
        ))
}
