use gpui::{
    AnyElement, App, IntoElement, ParentElement, Pixels, RenderOnce, StyleRefinement, Styled,
    Window, px,
};
use gpui_base::DialogTitle as BaseDialogTitle;

use crate::StyledExt as _;

/// The title's line, which a dialog's close button is centred on.
pub(crate) const TITLE_LINE_HEIGHT: Pixels = px(20.);

/// Title element for a dialog header.
#[derive(IntoElement)]
pub struct DialogTitle {
    base: BaseDialogTitle,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl DialogTitle {
    pub fn new() -> Self {
        Self {
            base: BaseDialogTitle::new(),
            style: StyleRefinement::default(),
            children: vec![],
        }
    }
}

impl ParentElement for DialogTitle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for DialogTitle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for DialogTitle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.base
            .text_size(px(16.))
            .font_semibold()
            .line_height(TITLE_LINE_HEIGHT)
            .refine_style(&self.style)
            .children(self.children)
    }
}
