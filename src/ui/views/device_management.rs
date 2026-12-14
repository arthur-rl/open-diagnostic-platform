use crate::{
    app::OpenDiagnosticPlatform, ui::theme::Theme,
};
use gpui_kit::prelude::FluentBuilder;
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
        let t = cx.global::<Theme>().clone();

        // Read everything we need from app state in one go.
        let (drivers, selected_path) = {
            let app = self.app_state.read(cx);
            (
                app.j2534_manager.get_drivers(),
                app.selected_driver.as_ref().map(|d| d.dll_path.clone()),
            )
        };
        let drivers_count = drivers.len();

        let driver_elements = drivers
            .iter()
            .enumerate()
            .map(|(ix, driver)| {
                let driver = driver.clone();
                let is_selected = selected_path.as_ref() == Some(&driver.dll_path);

                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .p_4()
                    .rounded_lg()
                    .bg(t.surface)
                    .border_1()
                    .border_color(if is_selected { t.accent } else { t.border })
                    .child(
                        // min_w_0 lets the long DLL path truncate instead of
                        // stretching the card.
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .gap_1()
                            .child(
                                div()
                                    .flex()
                                    .items_baseline()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(driver.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(t.muted)
                                            .child(driver.vendor.clone()),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(t.muted)
                                    .truncate()
                                    .child(driver.dll_path.clone()),
                            ),
                    )
                    .child(
                        div()
                            .id(("select-device", ix))
                            .flex()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .h(px(32.))
                            .px_3()
                            .rounded_md()
                            .cursor_pointer()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .when(!is_selected, |d| {
                                d.bg(t.accent)
                                    .text_color(t.on_accent)
                                    .hover(|s| s.opacity(0.9))
                            })
                            .when(is_selected, |d| {
                                d.bg(t.raised)
                                    .text_color(t.text)
                                    .child(div().size(px(8.)).rounded_full().bg(t.ok))
                            })
                            .on_click(cx.listener(move |this, _event, _window, cx| {
                                this.app_state.update(cx, |app, cx| {
                                    app.selected_driver = Some(driver.clone());
                                    cx.notify();
                                });
                            }))
                            .child(if is_selected {
                                "In use"
                            } else {
                                "Use this device"
                            }),
                    )
            })
            .collect::<Vec<_>>();

        let body = if drivers_count == 0 {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .items_center()
                .justify_center()
                .gap_2()
                .child(
                    div()
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("No interfaces found"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(t.muted)
                        .child("Install your adapter's J2534 driver, then select Refresh."),
                )
                .into_any_element()
        } else {
            div()
                .id("device-list")
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .gap_3()
                .p_6()
                .overflow_y_scroll()
                .children(driver_elements)
                .into_any_element()
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(t.bg)
            .text_color(t.text)
            // Header: title on the left, refresh on the right.
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .flex_shrink_0()
                    .px_6()
                    .py_4()
                    .border_b_1()
                    .border_color(t.border)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Manage devices"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(t.muted)
                                    .child("J2534 interfaces installed on this computer"),
                            ),
                    )
                    .child(
                        div()
                            .id("refresh_devices")
                            .flex()
                            .items_center()
                            .h(px(32.))
                            .px_3()
                            .rounded_md()
                            .cursor_pointer()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .bg(t.raised)
                            .hover(|s| s.bg(t.border))
                            .on_click(cx.listener(|this, _event, _window, cx| {
                                this.app_state.update(cx, |app, cx| {
                                    if let Err(e) = app.j2534_manager.discover_drivers() {
                                        eprintln!("driver discovery failed: {e}");
                                    }
                                    cx.notify();
                                });
                                cx.notify();
                            }))
                            .child("Refresh"),
                    ),
            )
            .child(body)
            // Footer: quiet count.
            .child(
                div()
                    .flex_shrink_0()
                    .px_6()
                    .py_3()
                    .border_t_1()
                    .border_color(t.border)
                    .text_xs()
                    .text_color(t.muted)
                    .child(match drivers_count {
                        1 => "1 interface found".to_string(),
                        n => format!("{n} interfaces found"),
                    }),
            )
    }
}
