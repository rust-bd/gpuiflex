#![windows_subsystem = "windows"]

use std::sync::Arc;

use gpui::{
    AnyElement, App, Application, Bounds, Context, CursorStyle, Decorations, FontWeight, Image,
    ImageFormat, KeyBinding, MouseButton, ObjectFit, Pixels, ResizeEdge, SharedString, Tiling,
    TitlebarOptions, Window, WindowBounds, WindowControlArea, WindowDecorations, WindowOptions,
    actions, div, img, point, prelude::*, px, rgb, size,
};

actions!(gpuiflex, [Quit]);

const APP_LOGO_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/logo_titlebar.png"));

struct CardSpec {
    label: &'static str,
    color: u32,
}

const CARDS: [CardSpec; 8] = [
    CardSpec {
        label: "1",
        color: 0x7aa2f7,
    },
    CardSpec {
        label: "2",
        color: 0xc09df8,
    },
    CardSpec {
        label: "3",
        color: 0xf2a979,
    },
    CardSpec {
        label: "4",
        color: 0x9ece8a,
    },
    CardSpec {
        label: "5",
        color: 0x87cdc8,
    },
    CardSpec {
        label: "6",
        color: 0xf28ba3,
    },
    CardSpec {
        label: "7",
        color: 0xe7cf96,
    },
    CardSpec {
        label: "8",
        color: 0xa4b3f7,
    },
];

struct FlexboxGallery {
    logo: Arc<Image>,
}

impl FlexboxGallery {
    fn new() -> Self {
        let logo = Arc::new(Image::from_bytes(
            ImageFormat::Png,
            APP_LOGO_BYTES.to_vec(),
        ));
        Self { logo }
    }
    fn render_apple_button(
        id: &'static str,
        area: WindowControlArea,
        fill_color: u32,
        border_color: u32,
        glyph: impl IntoElement,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        div()
            .id(id)
            .w(px(18.0))
            .h(px(22.0))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .when(cfg!(target_os = "windows"), |this| {
                this.window_control_area(area)
            })
            .when(cfg!(not(target_os = "windows")), |this| {
                this.on_click(move |_, window, cx| on_click(window, cx))
            })
            .child(
                div()
                    .id(SharedString::from(format!("{id}-dot")))
                    .size(px(12.5))
                    .rounded_full()
                    .bg(rgb(fill_color))
                    .border_1()
                    .border_color(rgb(border_color))
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(|style| style.opacity(0.9))
                    .active(|style| style.opacity(0.72))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .opacity(0.0)
                            .group_hover("traffic-lights", |style| style.opacity(1.0))
                            .child(glyph),
                    ),
            )
    }

    fn render_titlebar(&self, is_maximized: bool) -> impl IntoElement {
        let min_glyph = div()
            .w(px(6.0))
            .h(px(1.5))
            .rounded_full()
            .bg(rgb(0x995700));

        let max_glyph = if is_maximized {
            div()
                .size(px(5.5))
                .border_1()
                .border_color(rgb(0x006500))
                .rounded(px(1.0))
        } else {
            div()
                .relative()
                .size(px(6.0))
                .flex()
                .items_center()
                .justify_center()
                .child(div().w(px(6.0)).h(px(1.5)).rounded_full().bg(rgb(0x006500)))
                .child(
                    div()
                        .absolute()
                        .w(px(1.5))
                        .h(px(6.0))
                        .rounded_full()
                        .bg(rgb(0x006500)),
                )
        };

        let close_glyph = div()
            .text_size(px(10.0))
            .line_height(px(10.0))
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(0x4d0000))
            .child("×");

        div()
            .id("titlebar")
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .w_full()
            .h(px(34.0))
            .flex_shrink_0()
            .when(cfg!(not(target_os = "windows")), |this| {
                // GPUI only hit-tests WindowControlArea::Drag on Windows; Linux compositors/WMs
                // require explicit start_window_move() on mouse press.
                this.on_mouse_down(MouseButton::Left, |event, window, _| {
                    if event.click_count == 2 {
                        window.zoom_window();
                    } else {
                        window.start_window_move();
                    }
                })
                .on_mouse_down(MouseButton::Right, |event, window, _| {
                    window.show_window_menu(event.position);
                })
            })
            .child(
                div()
                    .id("titlebar-drag-left")
                    .w(px(84.0))
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .child(
                div()
                    .id("titlebar-drag")
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(6.0))
                    .window_control_area(WindowControlArea::Drag)
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(0xd4d7e3))
                    .child(
                        img(self.logo.clone())
                            .size(px(18.0))
                            .object_fit(ObjectFit::Contain),
                    )
                    .child("flexbox"),
            )
            .child(
                div()
                    .id("traffic-lights-slot")
                    .w(px(84.0))
                    .h_full()
                    .pr(px(14.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_end()
                    .child(
                        div()
                            .id("traffic-lights")
                            .group("traffic-lights")
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(3.0))
                            .when(cfg!(not(target_os = "windows")), |this| {
                                this.on_mouse_down(MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation();
                                })
                                .on_mouse_down(MouseButton::Right, |_, _, cx| {
                                    cx.stop_propagation();
                                })
                            })
                            .child(Self::render_apple_button(
                                "window-minimize",
                                WindowControlArea::Min,
                                0xfebc2e,
                                0xd89e24,
                                min_glyph,
                                |window, _| window.minimize_window(),
                            ))
                            .child(Self::render_apple_button(
                                "window-maximize",
                                WindowControlArea::Max,
                                0x28c840,
                                0x1aab29,
                                max_glyph,
                                |window, _| window.zoom_window(),
                            ))
                            .child(Self::render_apple_button(
                                "window-close",
                                WindowControlArea::Close,
                                0xff5f57,
                                0xe0443e,
                                close_glyph,
                                |window, _| window.remove_window(),
                            )),
                    ),
            )
    }

    fn render_resize_handles(tiling: Tiling) -> Vec<AnyElement> {
        const EDGE: Pixels = px(6.0);
        const CORNER: Pixels = px(10.0);

        let handle = |id: &'static str, edge: ResizeEdge, cursor: CursorStyle| {
            div()
                .id(id)
                .absolute()
                .cursor(cursor)
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    window.start_window_resize(edge);
                })
        };

        let mut handles = Vec::new();
        if !tiling.top {
            handles.push(
                handle("resize-top", ResizeEdge::Top, CursorStyle::ResizeUpDown)
                    .top_0()
                    .left(CORNER)
                    .right(CORNER)
                    .h(EDGE)
                    .into_any_element(),
            );
        }
        if !tiling.bottom {
            handles.push(
                handle("resize-bottom", ResizeEdge::Bottom, CursorStyle::ResizeUpDown)
                    .bottom_0()
                    .left(CORNER)
                    .right(CORNER)
                    .h(EDGE)
                    .into_any_element(),
            );
        }
        if !tiling.left {
            handles.push(
                handle("resize-left", ResizeEdge::Left, CursorStyle::ResizeLeftRight)
                    .left_0()
                    .top(CORNER)
                    .bottom(CORNER)
                    .w(EDGE)
                    .into_any_element(),
            );
        }
        if !tiling.right {
            handles.push(
                handle("resize-right", ResizeEdge::Right, CursorStyle::ResizeLeftRight)
                    .right_0()
                    .top(CORNER)
                    .bottom(CORNER)
                    .w(EDGE)
                    .into_any_element(),
            );
        }
        if !(tiling.top || tiling.left) {
            handles.push(
                handle(
                    "resize-top-left",
                    ResizeEdge::TopLeft,
                    CursorStyle::ResizeUpLeftDownRight,
                )
                .top_0()
                .left_0()
                .size(CORNER)
                .into_any_element(),
            );
        }
        if !(tiling.top || tiling.right) {
            handles.push(
                handle(
                    "resize-top-right",
                    ResizeEdge::TopRight,
                    CursorStyle::ResizeUpRightDownLeft,
                )
                .top_0()
                .right_0()
                .size(CORNER)
                .into_any_element(),
            );
        }
        if !(tiling.bottom || tiling.left) {
            handles.push(
                handle(
                    "resize-bottom-left",
                    ResizeEdge::BottomLeft,
                    CursorStyle::ResizeUpRightDownLeft,
                )
                .bottom_0()
                .left_0()
                .size(CORNER)
                .into_any_element(),
            );
        }
        if !(tiling.bottom || tiling.right) {
            handles.push(
                handle(
                    "resize-bottom-right",
                    ResizeEdge::BottomRight,
                    CursorStyle::ResizeUpLeftDownRight,
                )
                .bottom_0()
                .right_0()
                .size(CORNER)
                .into_any_element(),
            );
        }
        handles
    }

    fn render_card(spec: &CardSpec) -> impl IntoElement {
        div()
            .id(SharedString::from(format!("card-{}", spec.label)))
            .flex()
            .items_center()
            .justify_center()
            .flex_grow()
            .flex_shrink()
            .flex_basis(px(220.0))
            .min_w(px(180.0))
            .min_h(px(88.0))
            .rounded(px(12.0))
            .bg(rgb(spec.color))
            .text_color(rgb(0x14161e))
            .text_size(px(36.0))
            .font_weight(FontWeight::BOLD)
            .hover(|style| style.opacity(0.93))
            .child(spec.label)
    }
}

impl Render for FlexboxGallery {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let is_maximized = window.is_maximized();
        let client_tiling = match window.window_decorations() {
            Decorations::Client { tiling } if !is_maximized => Some(tiling),
            _ => None,
        };

        div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x1c1e26))
            .border_1()
            .border_color(rgb(0x323544))
            .overflow_hidden()
            .child(self.render_titlebar(is_maximized))
            .child(
                div()
                    .id("cards-scroll")
                    .flex_1()
                    .w_full()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .w_full()
                            .min_h_full()
                            .px(px(20.0))
                            .pt(px(8.0))
                            .pb(px(20.0))
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .content_stretch()
                            .gap(px(18.0))
                            .children(CARDS.iter().map(Self::render_card)),
                    ),
            )
            .when_some(client_tiling, |this, tiling| {
                this.children(Self::render_resize_handles(tiling))
            })
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.bind_keys([KeyBinding::new("escape", Quit, None)]);

        let bounds = Bounds::centered(None, size(px(620.0), px(560.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(240.0), px(280.0))),
                window_decorations: Some(WindowDecorations::Client),
                titlebar: Some(TitlebarOptions {
                    title: Some("flexbox".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(14.0), px(11.0))),
                }),
                ..Default::default()
            },
            |_, cx| cx.new(|_| FlexboxGallery::new()),
        )
        .expect("failed to open flexbox window");

        cx.activate(true);
    });
}
