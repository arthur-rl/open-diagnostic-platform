//! Right column: output of the selected function (fault codes, clear
//! confirmation, live data).

use gpui_kit::{AnyElement, Context, Entity, FontWeight, Window, div, prelude::*, px};

use crate::app::OpenDiagnosticPlatform;
use crate::obd::dtc::{Dtc, DtcKind};
use crate::ui::components::button::{ActionButton, ButtonStyle};
use crate::ui::components::panel::{Chip, EmptyState, PanelHeader};
use crate::ui::navigation::{Function, Navigation, Target};
use crate::ui::theme::{MONO_FONT, Theme};

pub struct ResultsPanel {
    app_state: Entity<OpenDiagnosticPlatform>,
    navigation: Entity<Navigation>,
}

impl ResultsPanel {
    pub fn new(
        app_state: Entity<OpenDiagnosticPlatform>,
        navigation: Entity<Navigation>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&app_state, |_, _, cx| cx.notify()).detach();
        cx.observe(&navigation, |_, _, cx| cx.notify()).detach();
        Self {
            app_state,
            navigation,
        }
    }

    fn header(title: &str, target: Target) -> PanelHeader {
        PanelHeader::new(title.to_string()).subtitle(format!("{} · {}", target.name, target.address))
    }

    fn dtc_row(dtc: &Dtc, ix: usize, t: &Theme) -> AnyElement {
        let chip_color = match dtc.kind {
            DtcKind::Stored | DtcKind::Permanent => t.danger,
            DtcKind::Pending => t.warn,
        };
        div()
            .id(("dtc", ix))
            .flex()
            .items_center()
            .gap_3()
            .px_3()
            .py_2()
            .rounded_lg()
            .bg(t.surface)
            .border_1()
            .border_color(t.border)
            .child(
                div()
                    .w(px(96.))
                    .flex_shrink_0()
                    .font_family(MONO_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(dtc.to_string()),
            )
            .child(div().flex_1())
            .when_some(dtc.status, |d, status| {
                d.child(
                    div()
                        .text_xs()
                        .font_family(MONO_FONT)
                        .text_color(t.muted)
                        .child(format!("status {status:02X}")),
                )
            })
            .child(Chip::new(dtc.kind.label(), chip_color))
            .into_any_element()
    }

    fn fault_codes(&self, target: Target, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let report = self
            .app_state
            .read(cx)
            .dtc_report
            .clone()
            .filter(|r| r.target == target.address);

        let refresh = ActionButton::new("refresh-dtcs", "Read again").on_click(cx.listener(
            move |this, _, _, cx| {
                this.app_state
                    .update(cx, |app, cx| app.read_fault_codes(target.address, cx));
            },
        ));

        let body = match report {
            None => EmptyState::new("No results yet", "Select Read fault codes to query this ECU.")
                .into_any_element(),
            Some(report) => {
                let summary = format!(
                    "{} · {}",
                    match report.codes.len() {
                        0 => "No fault codes".to_string(),
                        1 => "1 fault code".to_string(),
                        n => format!("{n} fault codes"),
                    },
                    if report.uds_fallback {
                        "read via UDS 19 02"
                    } else {
                        "read via OBD 03 / 07 / 0A"
                    }
                );
                div()
                    .id("dtc-list")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .gap_2()
                    .p_4()
                    .overflow_y_scroll()
                    .child(div().text_xs().text_color(t.muted).child(summary))
                    .children(
                        report
                            .codes
                            .iter()
                            .enumerate()
                            .map(|(ix, dtc)| Self::dtc_row(dtc, ix, t)),
                    )
                    .children(report.errors.iter().map(|(kind, error)| {
                        div()
                            .text_xs()
                            .text_color(t.muted)
                            .child(format!("{}: {error}", kind.label()))
                    }))
                    .into_any_element()
            }
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .child(Self::header("Fault codes", target).action(refresh))
            .child(body)
            .into_any_element()
    }

    fn clear_codes(&self, target: Target, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let result = self
            .app_state
            .read(cx)
            .clear_result
            .clone()
            .filter(|r| r.target == target.address);

        let body = match result {
            Some(result) => {
                let (color, message) = match &result.result {
                    Ok(()) => (t.ok, "Fault codes cleared.".to_string()),
                    Err(e) => (t.danger, format!("Clear failed: {e}")),
                };
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .p_4()
                    .child(div().text_sm().text_color(color).child(message))
                    .child(
                        div().flex().child(
                            ActionButton::new("clear-again", "Done").on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.navigation.update(cx, |nav, cx| {
                                        nav.function = None;
                                        cx.notify();
                                    });
                                },
                            )),
                        ),
                    )
                    .into_any_element()
            }
            None => div()
                .flex()
                .flex_col()
                .gap_3()
                .m_4()
                .p_4()
                .rounded_lg()
                .border_1()
                .border_color(t.warn)
                .bg(t.warn.opacity(0.08))
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("This erases data on the vehicle"),
                )
                .child(div().text_xs().text_color(t.muted).child(
                    "Clearing removes stored and pending fault codes, freeze-frame data and \
                     readiness monitor status. Record the codes first. Codes come back if \
                     the fault is still present.",
                ))
                .child(
                    div().flex().child(
                        ActionButton::new("confirm-clear", format!("Clear codes on {}", target.name))
                            .style(ButtonStyle::Danger)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.app_state
                                    .update(cx, |app, cx| app.clear_fault_codes(target.address, cx));
                            })),
                    ),
                )
                .into_any_element(),
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .child(Self::header("Clear fault codes", target))
            .child(body)
            .into_any_element()
    }
}

impl Render for ResultsPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let nav = self.navigation.read(cx).clone();
        let connected = self.app_state.read(cx).is_connected();

        let content = match (nav.function, nav.target()) {
            _ if !connected => EmptyState::new(
                "Not connected",
                "Connect an interface, then choose a function.",
            )
            .into_any_element(),
            (Some(Function::ReadFaultCodes), Some(target)) => self.fault_codes(target, &t, cx),
            (Some(Function::ClearFaultCodes), Some(target)) => self.clear_codes(target, &t, cx),
            (Some(Function::LiveData), Some(_)) => {
                EmptyState::new("Live data", "Coming soon.").into_any_element()
            }
            _ => EmptyState::new("No function selected", "Choose a function to see results here.")
                .into_any_element(),
        };

        div()
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .min_w_0()
            .bg(t.bg)
            .text_color(t.text)
            .child(content)
    }
}
