use gpui::InteractiveElement;
use gpui::ParentElement;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::div;
use gpui::px;

use crate::ui::BUTTON_PADDING_X;
use crate::ui::BUTTON_PADDING_Y;
use crate::ui::Theme;

#[derive(Default)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum ButtonVariant {
    #[default]
    Plain,
    Primary,
    Secondary,
    Danger,
}

#[derive(gpui::IntoElement)]
pub struct Button {
    inner: gpui::Stateful<gpui::Div>,
    variant: ButtonVariant,
}

impl Button {
    pub fn new<I>(id: I) -> Self
    where
        I: Into<gpui::ElementId>,
    {
        Self {
            inner: div()
                .id(id)
                .flex()
                .items_center()
                .justify_center()
                .px(BUTTON_PADDING_X)
                .py(BUTTON_PADDING_Y)
                .rounded_md(),
            variant: ButtonVariant::default(),
        }
    }

    pub fn into_inner(self) -> gpui::Stateful<gpui::Div> {
        self.inner
    }

    pub fn child<E>(mut self, el: E) -> Self
    where
        E: gpui::IntoElement,
    {
        self.inner = self.inner.child(el);
        self
    }

    pub fn label<S>(self, label: S) -> Self
    where
        S: Into<gpui::SharedString>,
    {
        self.child(label.into())
    }

    pub fn variant(mut self, v: ButtonVariant) -> Self {
        self.variant = v;
        self
    }

    pub fn plain(self) -> Self {
        self.variant(ButtonVariant::Plain)
    }

    pub fn primary(self) -> Self {
        self.variant(ButtonVariant::Primary)
    }

    pub fn secondary(self) -> Self {
        self.variant(ButtonVariant::Secondary)
    }

    pub fn danger(self) -> Self {
        self.variant(ButtonVariant::Danger)
    }

    pub fn on_click<F>(mut self, f: F) -> Self
    where
        F: Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
    {
        self.inner = self.inner.on_click(f);
        self
    }
}

impl gpui::RenderOnce for Button {
    fn render(self, _win: &mut gpui::Window, cx: &mut gpui::App) -> impl gpui::IntoElement {
        let t = cx.global::<Theme>();

        #[rustfmt::skip]
        let (bg, text, hover, pressed) = match self.variant {
            ButtonVariant::Plain => return self.inner,
            ButtonVariant::Primary => (t.primary, t.on_primary, t.primary_hover, t.primary_pressed),
            ButtonVariant::Secondary => (t.secondary, t.on_secondary, t.secondary_hover, t.secondary_pressed),
            ButtonVariant::Danger => (t.danger, t.on_danger, t.danger_hover, t.danger_pressed),
        };

        self.inner
            .bg(bg)
            .text_color(text)
            .hover(move |s| s.bg(hover))
            .active(move |s| s.bg(pressed))
    }
}
