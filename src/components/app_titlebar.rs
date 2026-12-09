use gpui_kit::{
    assets::IconName,
    component::{TitleBar, badge::Badge, button::Button},
    *,
};

pub struct AppTitlebar {}

impl AppTitlebar {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {}
    }
}

impl Render for AppTitlebar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        TitleBar::new()
            .child(div().flex().items_center().gap_3().child("purrplay"))
            .child(div().flex().items_center().gap_2().child("not recording!"))
    }
}
