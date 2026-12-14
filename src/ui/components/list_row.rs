use gpui_kit::{
    App, ClickEvent, ElementId, FontWeight, SharedString, Window, div, prelude::*, px,
};

use super::ClickHandler;
use crate::ui::theme::Theme;

/// A selectable row used for drill-down lists (makes, models, engines,
/// ECUs, functions).
///
/// ```ignore
/// ListRow::new(("model", ix), "Golf Mk7")
///     .subtitle("2013–2020")
///     .chevron()
///     .on_click(cx.listener(move |this, _, _, cx| { ... }))
/// ```
#[derive(IntoElement)]
pub struct ListRow {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    badge: Option<SharedString>,
    trailing: Option<SharedString>,
    chevron: bool,
    selected: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl ListRow {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            badge: None,
            trailing: None,
            chevron: false,
            selected: false,
            disabled: false,
            on_click: None,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Short text in a rounded square on the left.
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Muted, fixed-width text on the right (e.g. a CAN address).
    pub fn trailing(mut self, trailing: impl Into<SharedString>) -> Self {
        self.trailing = Some(trailing.into());
        self
    }

    /// Shows a `›` to signal the row opens another level.
    pub fn chevron(mut self) -> Self {
        self.chevron = true;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

impl RenderOnce for ListRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.global::<Theme>().clone();
        let selected = self.selected;
        let disabled = self.disabled;

        div()
            .id(self.id)
            .flex()
            .items_center()
            .gap_3()
            .px_3()
            .py_2()
            .min_h(px(48.))
            .rounded_lg()
            .border_1()
            .border_color(if selected { t.accent } else { t.border })
            .bg(if selected { t.raised } else { t.surface })
            .when(disabled, |d| d.opacity(0.5).cursor_not_allowed())
            .when(!disabled && !selected, |d| {
                d.cursor_pointer().hover(|s| s.bg(t.raised))
            })
            .when_some(self.badge, |d, badge| {
                d.child(
                    div()
                        .flex()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .size(px(28.))
                        .rounded(px(6.))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .bg(if selected { t.accent } else { t.raised })
                        .text_color(if selected { t.on_accent } else { t.muted })
                        .child(badge),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(t.text)
                            .truncate()
                            .child(self.title),
                    )
                    .when_some(self.subtitle, |d, subtitle| {
                        d.child(
                            div()
                                .text_xs()
                                .text_color(t.muted)
                                .truncate()
                                .child(subtitle),
                        )
                    }),
            )
            .when_some(self.trailing, |d, trailing| {
                d.child(
                    div()
                        .flex_shrink_0()
                        .text_xs()
                        .font_family(crate::ui::theme::MONO_FONT)
                        .text_color(t.muted)
                        .child(trailing),
                )
            })
            .when(self.chevron, |d| {
                d.child(div().flex_shrink_0().text_color(t.muted).child("›"))
            })
            .when_some(self.on_click.filter(|_| !disabled), |d, handler| {
                d.on_click(handler)
            })
    }
}
