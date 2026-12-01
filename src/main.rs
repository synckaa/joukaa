#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod message;
mod proxy;
mod settings;
mod system_proxy;
mod theme;
mod tray;
mod ui;
mod update;

use app::App;
use iced::window;
use iced::Size;

fn main() -> iced::Result {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("error,joukaa=info")),
        )
        .init();

    let icon =
        iced::window::icon::from_rgba(include_bytes!("../assets/joukaa.rgba").to_vec(), 256, 256)
            .ok();

    iced::application(App::new, App::update, App::view)
        .title("Joukaa")
        .theme(App::theme)
        .subscription(App::subscription)
        .exit_on_close_request(false)
        .window(window::Settings {
            size: Size::new(600.0, 780.0),
            min_size: Some(Size::new(520.0, 620.0)),
            position: window::Position::Centered,
            icon,
            ..window::Settings::default()
        })
        .antialiasing(true)
        .run()
}
