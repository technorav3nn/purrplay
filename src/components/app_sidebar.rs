use crate::{components::app_titlebar::AppTitlebar, gpui::*, views::HomeView, views::Route};
use gpui_kit::{
    base::{h_flex, v_flex},
    component::{IconName, sidebar::*},
};

pub struct AppSidebar {
    titlebar: Entity<AppTitlebar>,
    active_route: Route,
    home_view: Entity<HomeView>,
}

impl AppSidebar {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            titlebar: cx.new(AppTitlebar::new),
            active_route: Route::Home,
            home_view: cx.new(HomeView::new),
        }
    }

    fn set_route(&mut self, route: Route, cx: &mut Context<Self>) {
        if self.active_route != route {
            self.active_route = route;
            cx.notify();
        }
    }

    fn render_main_content(&self, _cx: &mut Context<Self>) -> impl IntoElement {
        match self.active_route {
            Route::Home => div().child(self.home_view.clone()),
            Route::Settings => div().child("settings"),
        }
    }
}

impl Render for AppSidebar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex().size_full().child(self.titlebar.clone()).child(
            h_flex()
                .flex_1()
                .w_full()
                .items_start()
                .child(
                    Sidebar::new("app-sidebar").collapsed(true).child(
                        SidebarMenu::new()
                            .mt(px(-10.0))
                            .child(
                                SidebarMenuItem::new("Dashboard")
                                    .icon(IconName::LayoutDashboard)
                                    .active(self.active_route == Route::Home)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.set_route(Route::Home, cx)
                                    })),
                            )
                            .child(
                                SidebarMenuItem::new("Settings")
                                    .icon(IconName::Settings)
                                    .active(self.active_route == Route::Settings)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.set_route(Route::Settings, cx)
                                    })),
                            ),
                    ),
                )
                .child(
                    div()
                        .flex_1()
                        .h_full()
                        .p_6()
                        .child(self.render_main_content(cx)),
                ),
        )
    }
}
