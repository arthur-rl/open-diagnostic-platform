use gpui_kit::*;
mod app;
mod j2534;
mod obd;
mod ui;
mod vehicles;

use crate::app::OpenDiagnosticPlatform;
use crate::ui::views::dashboard::Dashboard;

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            gpui_kit::init(cx);
            ui::theme::init(cx);
            let app_state = cx.new(|_| OpenDiagnosticPlatform::new());

            let bounds = Bounds::centered(None, size(px(1280.0), px(900.0)), cx);

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                move |_, cx| cx.new(|cx| Dashboard::new(app_state.clone(), cx)),
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
