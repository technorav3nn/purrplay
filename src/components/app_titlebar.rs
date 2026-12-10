use gpui_kit::{component::TitleBar, *};

pub struct AppTitlebar {}

impl AppTitlebar {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {}
    }
}

impl Render for AppTitlebar {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        TitleBar::new()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child("pawse - ez replay buffers!"),
            )
            .child(div().flex().items_center().gap_2().child("not recording!"))
    }
}
