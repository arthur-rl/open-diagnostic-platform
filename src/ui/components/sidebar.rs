use gpui_kit::{
    Bounds, Context, Entity, FontWeight, Hsla, SharedString, Window, WindowBounds, WindowOptions,
    div, prelude::*, px, size,
};

use crate::app::OpenDiagnosticPlatform;
use crate::j2534::connection_status::ConnectionStatus;
use crate::ui::components::button::{ActionButton, ButtonStyle};
use crate::ui::components::nav_item::NavItem;
use crate::ui::navigation::{Navigation, Section};
use crate::ui::theme::{MONO_FONT, Theme};
use crate::ui::views::device_management::DeviceManagement;
use crate::vehicles::MANUFACTURERS;

pub struct Sidebar {
    app_state: Entity<OpenDiagnosticPlatform>,
    navigation: Entity<Navigation>,
}

impl Sidebar {
    pub fn new(
        app_state: Entity<OpenDiagnosticPlatform>,
        navigation: Entity<Navigation>,
        cx: &mut Context<Self>,
    ) -> Self {
        // Re-render whenever connection or navigation state changes.
        cx.observe(&app_state, |_, _, cx| cx.notify()).detach();
        cx.observe(&navigation, |_, _, cx| cx.notify()).detach();
        Self {
            app_state,
            navigation,
        }
    }

    fn select(&mut self, section: Section, cx: &mut Context<Self>) {
        self.navigation.update(cx, |nav, cx| {
            nav.select_section(section);
            cx.notify();
        });
    }

    fn header(&self, t: &Theme) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap_3()
            .h(px(60.))
            .px_4()
            .flex_shrink_0()
            .child(div().size(px(28.)).rounded(px(8.)).bg(t.accent))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Open Diagnostic Platform"),
                    )
                    .child(div().text_xs().text_color(t.muted).child("v0.0.1")),
            )
    }

    fn connection_card(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app_state.read(cx);
        let driver_name = app.selected_driver.as_ref().map(|d| d.name.clone());
        let status = app.connection_status.clone();
        let voltage = app.battery_voltage;
        let vin = app.vin.clone();
        let connected = status.is_connected();
        let can_connect = connected || app.selected_driver.is_some();

        let (dot, title, subtitle): (Hsla, SharedString, SharedString) = match &status {
            ConnectionStatus::Connected { vehicle_detected } => {
                let voltage_text = voltage.map(|v| format!(" · {v:.1} V")).unwrap_or_default();
                let (dot, state) = if *vehicle_detected {
                    (t.ok, "Vehicle connected")
                } else {
                    (t.warn, "No vehicle detected")
                };
                (
                    dot,
                    driver_name.unwrap_or_default().into(),
                    format!("{state}{voltage_text}").into(),
                )
            }
            ConnectionStatus::ConnectionFailed(error) => {
                (t.danger, "Connection failed".into(), error.clone().into())
            }
            _ => (
                t.muted,
                "No interface".into(),
                match driver_name {
                    Some(name) => format!("Selected: {name}").into(),
                    None => "Choose a device in Manage devices".into(),
                },
            ),
        };

        let (button_label, button_style) = match &status {
            ConnectionStatus::Connected { .. } => ("Disconnect", ButtonStyle::Secondary),
            ConnectionStatus::ConnectionFailed(_) => ("Retry", ButtonStyle::Primary),
            _ => ("Connect interface", ButtonStyle::Primary),
        };

        div()
            .flex()
            .flex_col()
            .gap_3()
            .mx_3()
            .mb_3()
            .p_3()
            .rounded_lg()
            .bg(t.surface)
            .border_1()
            .border_color(t.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().size(px(8.)).flex_shrink_0().rounded_full().bg(dot))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .truncate()
                                    .child(title),
                            )
                            .child(div().text_xs().text_color(t.muted).child(subtitle)),
                    ),
            )
            .when_some(vin, |card, vin| {
                let (text, color) = match vin {
                    Ok(vin) => (vin, t.text),
                    Err(_) => ("Unavailable".to_string(), t.muted),
                };
                card.child(
                    div()
                        .flex()
                        .justify_between()
                        .text_xs()
                        .child(div().text_color(t.muted).child("VIN"))
                        .child(div().font_family(MONO_FONT).text_color(color).child(text)),
                )
            })
            .child(
                ActionButton::new("connection-button", button_label)
                    .style(button_style)
                    .disabled(!can_connect)
                    .full_width()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.app_state.update(cx, |app, cx| {
                            if connected {
                                app.disconnect(cx);
                            } else {
                                app.connect(cx);
                            }
                        });
                    })),
            )
            .when(connected, |card| {
                card.child(
                    ActionButton::new("read-vin-button", "Read VIN")
                        .full_width()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app_state.update(cx, |app, cx| app.read_vin(cx));
                        })),
                )
            })
    }

    fn nav(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let section = self.navigation.read(cx).section;

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0() // lets the scroll area shrink instead of pushing the footer off-screen
            .px_2()
            .child(
                NavItem::new("generic-obd", "Generic OBD-II")
                    .badge("OBD")
                    .selected(section == Section::GenericObd)
                    .on_click(cx.listener(|this, _, _, cx| this.select(Section::GenericObd, cx))),
            )
            .child(
                div()
                    .px_3()
                    .pt_4()
                    .pb_1()
                    .text_xs()
                    .text_color(t.muted)
                    .child("Manufacturers"),
            )
            .child(
                div()
                    .id("manufacturer-list")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .gap_1()
                    .overflow_y_scroll()
                    .children(MANUFACTURERS.iter().enumerate().map(|(ix, m)| {
                        NavItem::new(("manufacturer", ix), m.name)
                            .badge(m.badge)
                            .selected(section == Section::Manufacturer(ix))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.select(Section::Manufacturer(ix), cx)
                            }))
                    })),
            )
    }

    fn footer(&self, t: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let section = self.navigation.read(cx).section;

        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap_1()
            .p_2()
            .border_t_1()
            .border_color(t.border)
            .child(
                NavItem::new("devices", "Manage devices").on_click(cx.listener(
                    |this, _event, _window, cx| {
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
                    },
                )),
            )
            .child(
                NavItem::new("settings", "Settings")
                    .selected(section == Section::Settings)
                    .on_click(cx.listener(|this, _, _, cx| this.select(Section::Settings, cx))),
            )
    }
}

impl Render for Sidebar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        div()
            .flex()
            .flex_col()
            .w(px(248.))
            .h_full()
            .flex_shrink_0()
            .bg(t.bg)
            .border_r_1()
            .border_color(t.border)
            .text_color(t.text)
            .child(self.header(&t))
            .child(self.connection_card(&t, cx))
            .child(self.nav(&t, cx))
            .child(self.footer(&t, cx))
    }
}
