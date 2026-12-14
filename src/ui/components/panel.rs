//! Panel chrome: headers, empty states and status chips.

use gpui_kit::{
    AnyElement, App, ClickEvent, FontWeight, Hsla, SharedString, Window, div, prelude::*, px,
};

use super::ClickHandler;
use crate::ui::theme::Theme;

/// Title bar for a content panel, with optional breadcrumb, back button and
/// right-aligned action.
#[derive(IntoElement)]
pub struct PanelHeader {
    title: SharedString,
    subtitle: Option<SharedString>,
    breadcrumb: Option<SharedString>,
    on_back: Option<ClickHandler>,
    action: Option<AnyElement>,
}

impl PanelHeader {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            breadcrumb: None,
            on_back: None,
            action: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Small muted trail above the title, e.g. "BMW › 3 Series".
    pub fn breadcrumb(mut self, breadcrumb: impl Into<SharedString>) -> Self {
        self.breadcrumb = Some(breadcrumb.into());
        self
    }

    pub fn on_back(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_back = Some(Box::new(handler));
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for PanelHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();

        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap_3()
            .min_h(px(64.))
            .px_5()
            .py_3()
            .border_b_1()
            .border_color(t.border)
            .when_some(self.on_back, |d, handler| {
                d.child(
                    div()
                        .id("panel-back")
                        .flex()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .size(px(28.))
                        .rounded_md()
                        .cursor_pointer()
                        .text_color(t.muted)
                        .hover(|s| s.bg(t.raised))
                        .on_click(handler)
                        .child("‹"),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .when_some(self.breadcrumb, |d, crumb| {
                        d.child(div().text_xs().text_color(t.muted).truncate().child(crumb))
                    })
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(self.title),
                    )
                    .when_some(self.subtitle, |d, subtitle| {
                        d.child(div().text_xs().text_color(t.muted).truncate().child(subtitle))
                    }),
            )
            .when_some(self.action, |d, action| d.child(action))
    }
}

/// Centred message for panels with nothing to show yet.
#[derive(IntoElement)]
pub struct EmptyState {
    title: SharedString,
    message: SharedString,
}

impl EmptyState {
    pub fn new(title: impl Into<SharedString>, message: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
        }
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .items_center()
            .justify_center()
            .gap_2()
            .p_6()
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text)
                    .child(self.title),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(t.muted)
                    .text_center()
                    .max_w(px(280.))
                    .child(self.message),
            )
    }
}

/// Small coloured label, e.g. a DTC status.
#[derive(IntoElement)]
pub struct Chip {
    label: SharedString,
    color: Hsla,
}

impl Chip {
    pub fn new(label: impl Into<SharedString>, color: Hsla) -> Self {
        Self {
            label: label.into(),
            color,
        }
    }
}

impl RenderOnce for Chip {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex_shrink_0()
            .px_2()
            .py(px(2.))
            .rounded_md()
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .bg(self.color.opacity(0.15))
            .text_color(self.color)
            .child(self.label)
    }
}
