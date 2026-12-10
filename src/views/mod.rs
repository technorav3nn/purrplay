mod home;
mod settings;

pub use home::HomeView;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Home,
    Settings,
}
