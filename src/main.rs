mod components;
mod theme;

use gpui_kit::component::ActiveTheme;
use gpui_kit::*;
use gpui_kit::{
    component::{
        Theme, ThemeSet,
        button::{Button, ButtonVariants},
        label::Label,
    },
    private::serde_json,
};
use std::rc::Rc;

use crate::components::app_sidebar::AppSidebar;
use crate::components::app_titlebar::AppTitlebar;

struct Root {
    sidebar: Entity<AppSidebar>,
    titlebar: Entity<AppTitlebar>,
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
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.titlebar.clone())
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
            ..Default::default()
        };
        open_window(options, cx, |_, cx| {
            cx.new(|cx| Root {
                sidebar: cx.new(AppSidebar::new),
                titlebar: cx.new(AppTitlebar::new),
            })
        })
        .detach_and_log_err(cx);
    });
}
