mod components;
mod theme;
mod views;

use gpui_kit::*;
use gpui_kit::{
    component::{Theme, ThemeSet},
    private::serde_json,
};
use std::rc::Rc;

use crate::components::app_sidebar::AppSidebar;

struct Root {
    sidebar: Entity<AppSidebar>,
}

fn apply_catppuccin(cx: &mut App) {
    let json = include_str!("../themes/catppuccin.json");
    let theme_set: ThemeSet = serde_json::from_str(json).expect("valid catppuccin.json");

    if let Some(mocha) = theme_set
        .themes
        .iter()
        .find(|t| t.name == "Catppuccin Mocha")
    {
        Theme::update(cx, |current| {
            current.apply_config(&Rc::new(mocha.clone()));
        });
    }
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.sidebar.clone())
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        apply_catppuccin(cx);

        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: None,
                appears_transparent: true,
                traffic_light_position: Some(point(px(9.0), px(9.0))),
            }),
            kind: WindowKind::Normal,
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(500.0), px(400.0)),
                cx,
            ))),
            ..Default::default()
        };
        open_window(options, cx, |_, cx| {
            cx.new(|cx| Root {
                sidebar: cx.new(AppSidebar::new),
            })
        })
        .detach_and_log_err(cx);
    });
}
