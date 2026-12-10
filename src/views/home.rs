use gpui_kit::Render;
use gpui_kit::prelude::*;
use gpui_kit::*;

pub struct HomeView {}

impl HomeView {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {}
    }
}

impl Render for HomeView {
    fn render(
        &mut self,
        window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::prelude::Context<Self>,
    ) -> impl IntoElement {
        div().child("hi")
    }
}
