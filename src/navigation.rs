use leptos::prelude::*;

use crate::app::Point;

#[derive(Clone, Copy)]
pub(crate) struct NavigationContext {
    pub offset: RwSignal<Point>,
    pub scale: RwSignal<f64>,
    pub panning: RwSignal<bool>,
}

impl NavigationContext {
    pub(crate) fn new() -> Self {
        Self {
            offset: RwSignal::new(Point::default()),
            scale: RwSignal::new(1.0),
            panning: RwSignal::new(false),
        }
    }

    pub(crate) fn pan(&self, delta: Point) {
        self.offset.update(|offset| {
            offset.x += delta.x;
            offset.y += delta.y;
        });
    }

    pub(crate) fn zoom_at(&self, mouse: Point, factor: f64) {
        let old_scale = self.scale.get();
        let new_scale = (old_scale * factor).clamp(0.01, 100.0);

        let old_offset = self.offset.get();

        let world_x = (mouse.x - old_offset.x) / old_scale;
        let world_y = (mouse.y - old_offset.y) / old_scale;

        self.offset.set(Point {
            x: mouse.x - world_x * new_scale,
            y: mouse.y - world_y * new_scale,
        });

        self.scale.set(new_scale);
    }
}

#[component]
pub fn MouseTracker(children: Children) -> impl IntoView {
    #[cfg(feature = "hydrate")]
    {
        use leptos::{
            ev::{PointerEvent, WheelEvent},
            prelude::*,
        };
        use leptos_use::{use_css_var, use_mouse, UseMouseReturn, UseWindowSizeReturn};
        use wasm_bindgen::JsCast;

        let navigation = expect_context::<NavigationContext>();

        let pointer = RwSignal::new(Point::default());
        let pan_origin = RwSignal::new(Point::default());
        let world_origin = RwSignal::new(Point::default());

        let (_, set_css_var_scale) = use_css_var("--scale");

        Effect::new(move |_| {
            set_css_var_scale.set(navigation.scale.get().to_string());
        });

        let UseMouseReturn {
            x: mouse_x,
            y: mouse_y,
            ..
        } = use_mouse();

        let on_wheel = move |ev: WheelEvent| {
            ev.prevent_default();

            let mouse = Point {
                x: mouse_x.get(),
                y: mouse_y.get(),
            };

            let factor = if ev.delta_y() < 0.0 { 1.1 } else { 0.9 };

            navigation.zoom_at(mouse, factor);
        };

        let on_pointer_down = move |ev: PointerEvent| {
            ev.prevent_default();
            // Middle mouse button.
            if ev.button() != 1 {
                return;
            }

            if let Some(target) = ev.current_target() {
                let element: web_sys::Element = target.unchecked_into();

                let _ = element.set_pointer_capture(ev.pointer_id());
            }

            let position = Point {
                x: ev.client_x() as f64,
                y: ev.client_y() as f64,
            };

            pointer.set(position);
            pan_origin.set(position);
            world_origin.set(navigation.offset.get());

            navigation.panning.set(true);
        };

        let on_pointer_move = move |ev: PointerEvent| {
            pointer.set(Point {
                x: ev.client_x() as f64,
                y: ev.client_y() as f64,
            });
        };

        let stop_panning = move || {
            navigation.panning.set(false);
        };

        let on_pointer_up = move |ev: PointerEvent| {
            if ev.button() == 1 {
                stop_panning();
            }
        };

        let on_pointer_cancel = move |_| {
            stop_panning();
        };

        Effect::new(move |_| {
            if !navigation.panning.get() {
                return;
            }

            let origin = world_origin.get();
            let anchor = pan_origin.get();
            let current = pointer.get();

            navigation.offset.set(Point {
                x: origin.x + current.x - anchor.x,
                y: origin.y + current.y - anchor.y,
            });
        });

        let transform = move || {
            let offset = navigation.offset.get();
            let scale = navigation.scale.get();

            format!(
                "translate({:}px, {:}px) scale({:})",
                offset.x, offset.y, scale,
            )
        };

        view! {
            <div
                class="canvas_overlay"
                on:wheel=on_wheel
                on:pointerdown=on_pointer_down
                on:pointermove=on_pointer_move
                on:pointerup=on_pointer_up
                on:pointercancel=on_pointer_cancel
            />

            <div
                on:wheel=on_wheel
                on:pointerdown=on_pointer_down
                on:pointermove=on_pointer_move
                on:pointerup=on_pointer_up
                on:pointercancel=on_pointer_cancel
                style:position="absolute"
                style:transform=transform
                style:transform-origin="0 0"
            >
                {children()}
            </div>
        }
    }

    #[cfg(not(feature = "hydrate"))]
    {
        let navigation = NavigationContext::new();
        provide_context(navigation);

        view! {
            <div class="canvas_overlay" />
            <div style:position="absolute">
                {children()}
            </div>
        }
    }
}
