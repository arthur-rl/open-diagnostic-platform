//! Middle column: picks *what* to talk to and *what* to do.
//!
//! - Generic OBD-II: function list for the engine ECU.
//! - Manufacturer: Make → Model → Engine → ECU drill-down, then the same
//!   function list for the chosen ECU.

use gpui_kit::{AnyElement, Context, Entity, Window, div, prelude::*, px};

use crate::app::OpenDiagnosticPlatform;
use crate::ui::components::list_row::ListRow;
use crate::ui::components::panel::{EmptyState, PanelHeader};
use crate::ui::navigation::{Function, Navigation, Section, Target};
use crate::ui::theme::Theme;

pub struct FunctionPanel {
    app_state: Entity<OpenDiagnosticPlatform>,
    navigation: Entity<Navigation>,
}

impl FunctionPanel {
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

    fn update_nav(&self, cx: &mut Context<Self>, f: impl FnOnce(&mut Navigation)) {
        self.navigation.update(cx, |nav, cx| {
            f(nav);
            cx.notify();
        });
    }

    /// Scrollable column of rows below a header.
    fn list(rows: Vec<AnyElement>) -> impl IntoElement {
        div()
            .id("function-panel-list")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap_2()
            .p_4()
            .overflow_y_scroll()
            .children(rows)
    }

    fn back_button(
        &self,
        cx: &mut Context<Self>,
    ) -> impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut gpui_kit::App) + 'static {
        cx.listener(|this, _, _, cx| this.update_nav(cx, Navigation::back))
    }

    fn function_rows(
        &self,
        target: Target,
        selected: Option<Function>,
        connected: bool,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        Function::ALL
            .iter()
            .enumerate()
            .map(|(ix, &function)| {
                ListRow::new(("function", ix), function.label())
                    .subtitle(function.description())
                    .selected(selected == Some(function))
                    .disabled(!connected || !function.is_available())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.update_nav(cx, |nav| nav.function = Some(function));
                        this.app_state.update(cx, |app, cx| match function {
                            Function::ReadFaultCodes => {
                                app.read_fault_codes(target.address, cx)
                            }
                            // Show the confirmation prompt, not a stale result.
                            Function::ClearFaultCodes => app.reset_clear_result(cx),
                            Function::LiveData => {}
                        });
                    }))
                    .into_any_element()
            })
            .collect()
    }

    fn generic_obd(&self, nav: &Navigation, connected: bool, cx: &mut Context<Self>) -> AnyElement {
        let target = nav.target().expect("generic OBD always has a target");
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(
                PanelHeader::new("Generic OBD-II")
                    .subtitle(format!("Emissions diagnostics · {}", target.address)),
            )
            .child(if connected {
                Self::list(self.function_rows(target, nav.function, true, cx)).into_any_element()
            } else {
                EmptyState::new(
                    "Not connected",
                    "Connect an interface to read fault codes and live data.",
                )
                .into_any_element()
            })
            .into_any_element()
    }

    fn manufacturer(&self, nav: &Navigation, connected: bool, cx: &mut Context<Self>) -> AnyElement {
        let manufacturer = nav.manufacturer().expect("manufacturer section");
        let path = nav.vehicle;

        let (header, rows) = if let (Some(engine), Some(target)) = (nav.engine(), nav.target()) {
            // Level 5: functions for the chosen ECU.
            let crumb = format!(
                "{} › {} › {}",
                nav.make().map_or("", |m| m.name),
                nav.model().map_or("", |m| m.name),
                engine.name
            );
            (
                PanelHeader::new(target.name)
                    .breadcrumb(crumb)
                    .subtitle(target.address.to_string())
                    .on_back(self.back_button(cx)),
                self.function_rows(target, nav.function, connected, cx),
            )
        } else if let Some(engine) = nav.engine() {
            // Level 4: ECUs fitted to this engine variant.
            let rows = engine
                .ecus
                .iter()
                .enumerate()
                .map(|(ix, ecu)| {
                    ListRow::new(("ecu", ix), ecu.name)
                        .trailing(format!("{:03X}", ecu.address.request))
                        .chevron()
                        .disabled(!connected)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.update_nav(cx, |nav| nav.select_ecu(ix))
                        }))
                        .into_any_element()
                })
                .collect();
            let subtitle = if connected {
                "Select an ECU"
            } else {
                "Connect an interface to communicate with ECUs"
            };
            (
                PanelHeader::new(format!("{} ({})", engine.name, engine.code))
                    .breadcrumb(format!(
                        "{} › {}",
                        nav.make().map_or("", |m| m.name),
                        nav.model().map_or("", |m| m.name)
                    ))
                    .subtitle(subtitle)
                    .on_back(self.back_button(cx)),
                rows,
            )
        } else if let Some(model) = nav.model() {
            // Level 3: engines.
            let rows = model
                .engines
                .iter()
                .enumerate()
                .map(|(ix, engine)| {
                    ListRow::new(("engine", ix), engine.name)
                        .subtitle(engine.code)
                        .chevron()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.update_nav(cx, |nav| nav.select_engine(ix))
                        }))
                        .into_any_element()
                })
                .collect();
            (
                PanelHeader::new(model.name)
                    .breadcrumb(nav.make().map_or("", |m| m.name))
                    .subtitle("Select an engine")
                    .on_back(self.back_button(cx)),
                rows,
            )
        } else if let Some(make) = nav.make() {
            // Level 2: models.
            let rows = make
                .models
                .iter()
                .enumerate()
                .map(|(ix, model)| {
                    ListRow::new(("model", ix), model.name)
                        .subtitle(model.years)
                        .chevron()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.update_nav(cx, |nav| nav.select_model(ix))
                        }))
                        .into_any_element()
                })
                .collect();
            (
                PanelHeader::new(make.name)
                    .breadcrumb(manufacturer.name)
                    .subtitle("Select a model")
                    .on_back(self.back_button(cx)),
                rows,
            )
        } else {
            // Level 1: makes.
            debug_assert!(path.make.is_none());
            let rows = manufacturer
                .makes
                .iter()
                .enumerate()
                .map(|(ix, make)| {
                    ListRow::new(("make", ix), make.name)
                        .subtitle(match make.models.len() {
                            1 => "1 model".to_string(),
                            n => format!("{n} models"),
                        })
                        .chevron()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.update_nav(cx, |nav| nav.select_make(ix))
                        }))
                        .into_any_element()
                })
                .collect();
            (
                PanelHeader::new(manufacturer.name).subtitle("Select a make"),
                rows,
            )
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .child(header)
            .child(Self::list(rows))
            .into_any_element()
    }
}

impl Render for FunctionPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let nav = self.navigation.read(cx).clone();
        let connected = self.app_state.read(cx).is_connected();

        let content = match nav.section {
            Section::GenericObd => self.generic_obd(&nav, connected, cx),
            Section::Manufacturer(_) => self.manufacturer(&nav, connected, cx),
            Section::Settings => div()
                .flex()
                .flex_col()
                .size_full()
                .child(PanelHeader::new("Settings"))
                .child(EmptyState::new("Nothing here yet", "Settings will live here."))
                .into_any_element(),
        };

        div()
            .flex()
            .flex_col()
            .w(px(360.))
            .h_full()
            .flex_shrink_0()
            .bg(t.panel)
            .border_r_1()
            .border_color(t.border)
            .text_color(t.text)
            .child(content)
    }
}
