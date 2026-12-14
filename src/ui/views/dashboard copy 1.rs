use crate::{app, ui::views::device_management::DeviceManagement};
use gpui::{
    App, AppContext, Bounds, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    QuitMode, Render, StatefulInteractiveElement, Styled, TaskExt, Window, WindowBounds,
    WindowOptions, div, px, rgb, size,
};
use gpui_platform::application;

use crate::app::OpenDiagnosticPlatform;
pub struct Dashboard {
    app_state: Entity<OpenDiagnosticPlatform>,
}

impl Dashboard {
    pub fn new(app_state: Entity<OpenDiagnosticPlatform>) -> Self {
        Self { app_state }
    }
}

impl Render for Dashboard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let connection_status = self
            .app_state
            .read(cx)
            .connection_status
            .display_text()
            .to_string();
        div()
            .flex()
            .flex_col()
            .gap_4()
            .bg(rgb(0x1e1e2e))
            .size_full()
            .justify_center()
            .items_center()
            .child(
                div()
                    .text_3xl()
                    .text_color(rgb(0xcdd6f4))
                    .child("Open Diagnostic Platform"),
            )
            .child(connection_status)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .flex_col()
                    .child(
                        div()
                            .id("open_device_manager")
                            .px_4()
                            .py_2()
                            .bg(rgb(0x313244))
                            .hover(|style| style.bg(rgb(0x45475a)))
                            .rounded_md()
                            .cursor_pointer()
                            .text_color(rgb(0xcdd6f4))
                            .on_click(cx.listener(|this, _event, _window, cx| {
                                let app_state = this.app_state.clone();

                                let bounds = Bounds::centered(None, size(px(900.0), px(600.0)), cx);

                                cx.open_window(
                                    WindowOptions {
                                        window_bounds: Some(WindowBounds::Windowed(bounds)),
                                        ..Default::default()
                                    },
                                    move |_, cx| cx.new(|_| DeviceManagement::new(app_state)),
                                )
                                .detach_and_log_err(cx);
                            }))
                            .child("Open Device Manager"),
                    )
                    .child(
                        div()
                            .flex()
                            .justify_center()
                            .id("increment")
                            .px_4()
                            .py_2()
                            .bg(rgb(0x313244))
                            .hover(|style| style.bg(rgb(0x45475a)))
                            .rounded_md()
                            .cursor_pointer()
                            .text_color(rgb(0xcdd6f4))
                            .child("Settings"),
                    ),
            )
    }
}
