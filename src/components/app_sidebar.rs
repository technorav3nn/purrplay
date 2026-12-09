use crate::gpui::*;
use gpui_kit::{
    base::h_flex,
    component::{IconName, sidebar::*},
};

pub struct AppSidebar {}

impl AppSidebar {
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Self {}
    }
}

impl Render for AppSidebar {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        h_flex().size_full().child(
            Sidebar::new("app-sidebar").collapsed(true).child(
                SidebarMenu::new()
                    .mt(px(-10.0))
                    .child(
                        SidebarMenuItem::new("Dashboard")
                            .icon(IconName::LayoutDashboard)
                            .on_click(|_, _, _| println!("Dashboard clicked")),
                    )
                    .child(
                        SidebarMenuItem::new("Settings")
                            .icon(IconName::Settings)
                            .on_click(|_, _, _| println!("Settings clicked")),
                    ),
            ),
        )
    }
}
