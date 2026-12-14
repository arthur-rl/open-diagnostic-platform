use gpui_kit::{
    App, ClickEvent, ElementId, FontWeight, SharedString, Window, div, prelude::*, px,
};

use super::ClickHandler;
use crate::ui::theme::Theme;

/// Compact sidebar navigation entry with an optional two-letter badge.
#[derive(IntoElement)]
pub struct NavItem {
    id: ElementId,
    label: SharedString,
    badge: Option<SharedString>,
    selected: bool,
    on_click: Option<ClickHandler>,
}

impl NavItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            badge: None,
            selected: false,
            on_click: None,
        }
    }

    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for NavItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let selected = self.selected;

        div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .gap_3()
            .h(px(36.))
            .px_3()
            .rounded_md()
            .cursor_pointer()
            .text_sm()
            .text_color(if selected { t.text } else { t.muted })
            .when(selected, |d| d.bg(t.raised).font_weight(FontWeight::MEDIUM))
            .when(!selected, |d| {
                d.hover(|s| s.bg(t.surface).text_color(t.text))
            })
            // Accent bar on the left edge marks the selected row.
            .when(selected, |d| {
                d.child(
                    div()
                        .absolute()
                        .left_0()
                        .top_2()
                        .bottom_2()
                        .w(px(3.))
                        .rounded_full()
                        .bg(t.accent),
                )
            })
            .when_some(self.badge, |d, text| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(24.))
                        .rounded(px(6.))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .bg(if selected { t.accent } else { t.raised })
                        .text_color(if selected { t.on_accent } else { t.muted })
                        .child(text),
                )
            })
            .child(self.label)
            .when_some(self.on_click, |d, handler| d.on_click(handler))
    }
}

