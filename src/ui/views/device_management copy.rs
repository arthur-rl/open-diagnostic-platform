use crate::{
    app::OpenDiagnosticPlatform, j2534::manager::J2534Manager, ui::components::button::odp_button,
};
use gpui_kit::*;

pub struct DeviceManagement {
    app_state: Entity<OpenDiagnosticPlatform>,
}

impl DeviceManagement {
    pub fn new(app_state: Entity<OpenDiagnosticPlatform>) -> Self {
        Self { app_state }
    }
}

impl Render for DeviceManagement {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_window_title("Manage Devices");
        let drivers = self.app_state.read(cx).j2534_manager.get_drivers();

        let drivers_count = drivers.len();

        let driver_elements = drivers
            .iter()
            .map(|driver| {
                let driver = driver.clone();
                div()
                    .p_3()
                    .border_1()
                    .rounded_md()
                    .bg(rgb(0x313244))
                    .child(driver.name.clone())
                    .child(driver.vendor.clone())
                    .child(driver.dll_path.clone())
                    .child(
                        odp_button("select-device", "Select device").on_click(cx.listener(
                            move |this, _event, _window, cx| {
                                this.app_state.update(cx, |app, cx| {
                                    app.selected_driver = Some(driver.clone());
                                    cx.notify();
                                });
                            },
                        )),
                    )
            })
            .collect::<Vec<_>>();

        div()
            .size_full()
            .bg(rgb(0x1e1e2e))
            .flex()
            .flex_col()
            .text_color(rgb(0xcdd6f4))
            .child(
                div()
                    .text_center()
                    .text_3xl()
                    .child("ODP Device Discovery")
                    .child(format!(
                        "Available diagnostic interfaces will appear here. ({} available)",
                        drivers_count
                    )),
            )
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .text_color(white())
                    .px_4()
                    .py_4()
                    .children(driver_elements),
            )
            .child(
                div()
                    .id("refresh_devices")
                    .px_4()
                    .py_2()
                    .bg(rgb(0x313244))
                    .hover(|style| style.bg(rgb(0x45475a)))
                    .rounded_md()
                    .cursor_pointer()
                    .text_color(rgb(0xcdd6f4))
                    .on_click(cx.listener(|this, _event, _window, cx| {
                        this.app_state.update(cx, |app, cx| {
                            app.j2534_manager
                                .discover_drivers()
                                .map_err(|e| e.to_string());
                            cx.notify();
                        });

                        cx.notify();
                    }))
                    .child("Refresh devices"),
            )
    }
}
