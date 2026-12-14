use gpui_kit::{
    App, ClickEvent, ElementId, FontWeight, SharedString, Window, div, prelude::*, px,
};

use super::ClickHandler;
use crate::ui::theme::Theme;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    /// Main call to action (accent fill).
    Primary,
    /// Neutral / secondary action.
    Secondary,
    /// Destructive action (red fill).
    Danger,
}

/// A 32px-tall text button.
///
/// ```ignore
/// ActionButton::new("connect", "Connect interface")
///     .style(ButtonStyle::Primary)
///     .full_width()
///     .on_click(cx.listener(|this, _, _, cx| { ... }))
/// ```
#[derive(IntoElement)]
pub struct ActionButton {
    id: ElementId,
    label: SharedString,
    style: ButtonStyle,
    disabled: bool,
    full_width: bool,
    on_click: Option<ClickHandler>,
}

impl ActionButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            style: ButtonStyle::Secondary,
            disabled: false,
            full_width: false,
            on_click: None,
        }
    }

    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = style;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn full_width(mut self) -> Self {
        self.full_width = true;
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

impl RenderOnce for ActionButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let (bg, fg) = match self.style {
            ButtonStyle::Primary => (t.accent, t.on_accent),
            ButtonStyle::Secondary => (t.raised, t.text),
            ButtonStyle::Danger => (t.danger, t.on_accent),
        };

        div()
            .id(self.id)
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .h(px(32.))
            .px_3()
            .rounded_md()
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .when(self.full_width, |d| d.w_full())
            .when(self.disabled, |d| {
                d.bg(t.raised).text_color(t.muted).cursor_not_allowed()
            })
            .when(!self.disabled, |d| {
                d.bg(bg)
                    .text_color(fg)
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.85))
            })
            .when_some(
                self.on_click.filter(|_| !self.disabled),
                |d, handler| d.on_click(handler),
            )
            .child(self.label)
    }
}
