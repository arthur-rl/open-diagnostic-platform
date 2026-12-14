//! Main window: sidebar | function panel | results panel.

use gpui_kit::{Context, Entity, Window, div, prelude::*};

use crate::app::OpenDiagnosticPlatform;
use crate::ui::components::sidebar::Sidebar;
use crate::ui::navigation::Navigation;
use crate::ui::theme::Theme;
use crate::ui::views::function_panel::FunctionPanel;
use crate::ui::views::results_panel::ResultsPanel;

pub struct Dashboard {
    sidebar: Entity<Sidebar>,
    function_panel: Entity<FunctionPanel>,
    results_panel: Entity<ResultsPanel>,
}

impl Dashboard {
    pub fn new(app_state: Entity<OpenDiagnosticPlatform>, cx: &mut Context<Self>) -> Self {
        let navigation = cx.new(|_| Navigation::new());
        let sidebar = cx.new(|cx| Sidebar::new(app_state.clone(), navigation.clone(), cx));
        let function_panel =
            cx.new(|cx| FunctionPanel::new(app_state.clone(), navigation.clone(), cx));
        let results_panel = cx.new(|cx| ResultsPanel::new(app_state, navigation, cx));

        Self {
            sidebar,
            function_panel,
            results_panel,
        }
    }
}

impl Render for Dashboard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_window_title("Open Diagnostic Platform v0.0.1");
        let t = cx.global::<Theme>().clone();

        div()
            .flex()
            .flex_row()
            .size_full()
            .bg(t.bg)
            .font_family("Inter")
            .child(self.sidebar.clone())
            .child(self.function_panel.clone())
            .child(self.results_panel.clone())
    }
}
