use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Redirect, Route, Router, Routes},
    hooks::use_params_map,
    path,
};

use crate::{
    navigation::{MouseTracker, NavigationContext},
    node::{load_canvas, render_node, Canvas, Node, NodeContext, NodeState, StyleAttributes},
};

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    let hover = NodeContext {
        file: RwSignal::new(None),
        position: RwSignal::new(None),
        size: RwSignal::new(None),
        state: RwSignal::new(NodeState::Normal),
    };
    provide_context(hover.clone());
    provide_context(NavigationContext::new());

    view! {
        <Stylesheet id="leptos" href="/pkg/portfolio_website.css" />
        <Title text="Audrick Yeu | Portfolio" />

        <Router>
            <main>
                <SideBar />
                <Routes fallback=|| "Page not found.".into_view()>
                    <Route path=path!("/") view=|| view! { <Redirect path="/canvas/Portfolio" /> }/>
                    <Route path=path!("/canvas/:name") view=ObsidianCanvas/>
                </Routes>
                <FootBar />
            </main>
        </Router>
    }
}

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <link
                    rel="icon"
                    href="/favicon_light.svg"
                    type="image/svg+xml"
                    media="(prefers-color-scheme: light)"
                />
                <link
                    rel="icon"
                    href="/favicon_dark.svg"
                    type="image/svg+xml"
                    media="(prefers-color-scheme: dark)"
                />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Point {
    pub x: f64,
    pub y: f64,
}

#[component]
fn ObsidianCanvas() -> impl IntoView {
    let params = use_params_map();

    let canvas = Resource::new(
        move || params.read().get("name").unwrap_or_default(),
        |name| async move {
            match load_canvas(name).await {
                Ok(canvas) => canvas,
                Err(e) => Canvas {
                    nodes: vec![Node::Text {
                        id: "404".into(),
                        x: 600,
                        y: 600,
                        width: 500,
                        height: 500,
                        text: format!("Error: {:?}", e),
                        style_attributes: Some(StyleAttributes {
                            text_align: Some("center".into()),
                        }),
                    }],
                },
            }
        },
    );

    view! {
        <Suspense fallback=|| view! {
            <div class="loading">"Loading canvas..."</div>
        }>
            {move || {
                canvas.get().map(|canvas_file| {
                    view! {
                        <MouseTracker>
                            <FocusBox />
                            <div class="obsidian_canvas" >
                                {canvas_file.nodes.into_iter().map(render_node).collect_view()}
                            </div>
                        </MouseTracker>
                    }
                })
            }}
        </Suspense>
    }
}

#[server]
pub async fn list_canvases() -> Result<Vec<String>, ServerFnError> {
    Ok(std::fs::read_dir("public/canvas/Canvas")?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("canvas"))
        .filter_map(|p| p.file_stem().and_then(|s| s.to_str()).map(str::to_owned))
        .collect())
}

#[component]
fn FootBar() -> impl IntoView {
    let hover = expect_context::<NodeContext>();
    view! {<footer>{move || {
        hover.file.get()
            .unwrap_or_else(|| "(੭｡╹▿╹｡)੭".into())
    }}</footer>}
}

#[component]
fn FocusBox() -> impl IntoView {
    let node_context = expect_context::<NodeContext>();

    view! {
        <div
            class="focus-box"
            class:expand=move || matches!(node_context.state.get(), NodeState::Fullscreen)
            class:hidden=move || matches!(node_context.state.get(), NodeState::Normal)
            style=move || {
                let position = node_context.position.get().unwrap_or_default();
                let size = node_context.size.get().unwrap_or_default();

                format!(
                    "position:absolute;\
                     left:{}px;\
                     top:{}px;\
                     width:{}px;\
                     height:{}px;",
                    position.0,
                    position.1,
                    size.0,
                    size.1
                )
            }
        ></div>
    }
}

#[component]
fn SideBar() -> impl IntoView {
    use leptos_router::components::A;

    let node_context = expect_context::<NodeContext>();
    let canvases = Resource::new(
        || (),
        |_| async { list_canvases().await.unwrap_or_default() },
    );

    let (collapsed, set_collapsed) = signal(false);

    let toggle_collapse = move |_| {
        set_collapsed.update(|c| *c = !*c);
    };

    #[cfg(feature = "hydrate")]
    {
        use leptos_use::use_css_var;

        let (_, set_template) = use_css_var("--columns-template");

        Effect::new(move |_| {
            set_template.set(if collapsed.get() {
                "0fr 1fr".to_string()
            } else {
                "1fr 6fr".to_string()
            });
        });
    }

    let disabled_focus_box = move |_| node_context.state.set(NodeState::Normal);

    let collapse_button = move || {
        view! {
            <button on:click=toggle_collapse>
                {move || {
                    if collapsed.get() {
                        view! {
                            <svg
                                xmlns="http://www.w3.org/2000/svg"
                                width="24"
                                height="24"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="2"
                                stroke-linecap="round"
                                stroke-linejoin="round"
                            >
                                <rect width="18" height="18" x="3" y="3" rx="2"/>
                                <path d="M9 3v18"/>
                                <path d="m14 9 3 3-3 3"/>
                            </svg>
                        }
                    } else {
                        view! {
                            <svg
                                xmlns="http://www.w3.org/2000/svg"
                                width="24"
                                height="24"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="2"
                                stroke-linecap="round"
                                stroke-linejoin="round"
                            >
                                <rect width="18" height="18" x="3" y="3" rx="2"/>
                                <path d="M9 3v18"/>
                                <path d="m16 15-3-3 3-3"/>
                            </svg>
                        }
                    }
                }}
            </button>
        }
    };

    let canvas_list = move || {
        canvases.get().map(|list| {
            view! {
                <ul>
                    <For
                        each=move || list.clone()
                        key=|name| name.clone()
                        children=move |name| {
                            view! {
                                <li>
                                    <A href=format!("/canvas/{name}")>
                                        {name}
                                    </A>
                                </li>
                            }
                        }
                    />
                </ul>
            }
        })
    };

    view! {
        <nav on:click=disabled_focus_box class:collapsed=move || collapsed.get()>
        {collapse_button}
            <Suspense fallback=|| view! {
                <ul>
                    <li>"Loading…"</li>
                </ul>
            }>
                {canvas_list}
            </Suspense>
        </nav>
    }
}
