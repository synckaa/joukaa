use std::sync::mpsc;
use std::time::Duration;

use iced::{Element, Subscription, Task, Theme};

use crate::message::Message;
use crate::proxy::ProxyHandle;
use crate::settings::Settings;
use crate::system_proxy::{self, SystemProxy};
use crate::theme::{self, Palette};
use crate::tray::{self, TrayCommand, TrayHandle};
use crate::ui;

pub struct App {
    pub window: Option<iced::window::Id>,
    pub settings: Settings,
    pub proxy: Option<ProxyHandle>,
    pub system_proxy: Option<SystemProxy>,
    pub system_supported: bool,
    pub tray_ok: bool,
    pub tray_rx: Option<mpsc::Receiver<TrayCommand>>,
    pub status: Option<String>,
    pub port_input: String,
    pub port_error: Option<String>,
    _tray: Option<TrayHandle>,
}

impl App {
    pub fn new() -> (Self, Task<Message>) {
        let mut settings = Settings::load();
        if settings.port == 0 {
            settings.port = 10808;
        }

        let mut status = None;
        if let Err(error) = system_proxy::restore_stale() {
            tracing::warn!("failed to restore previous system proxy: {error:#}");
            status = Some("Previous settings could not be restored.".into());
        }

        let proxy = match ProxyHandle::start(settings.port) {
            Ok(proxy) => Some(proxy),
            Err(error) => {
                tracing::warn!("failed to start proxy: {error:#}");
                status = Some("Connection failed to start. Try another port.".into());
                None
            }
        };

        let (tray_tx, tray_rx) = mpsc::channel();
        let (tray, tray_ok) = match tray::start(tray_tx) {
            Ok(handle) => (Some(handle), true),
            Err(_) => (None, false),
        };

        let port_input = settings.port.to_string();

        let app = Self {
            window: None,
            settings,
            proxy,
            system_proxy: None,
            system_supported: system_proxy::supported(),
            tray_ok,
            tray_rx: Some(tray_rx),
            status,
            port_input,
            port_error: None,
            _tray: tray,
        };

        (app, iced::window::oldest().map(Message::WindowFound))
    }

    pub fn view(&self) -> Element<'_, Message> {
        ui::view(self)
    }

    pub fn theme(&self) -> Theme {
        theme::iced_theme(self.settings.dark)
    }

    pub fn palette(&self) -> Palette {
        theme::palette(self.settings.dark)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            iced::time::every(Duration::from_millis(250)).map(|_| Message::Tick),
            iced::window::close_requests().map(Message::CloseRequested),
        ])
    }

    pub fn running(&self) -> bool {
        self.proxy.is_some()
    }

    pub fn system_active(&self) -> bool {
        self.system_proxy.is_some()
    }

    pub fn port(&self) -> u16 {
        self.proxy
            .as_ref()
            .map(|proxy| proxy.port)
            .unwrap_or(self.settings.port)
    }

    pub fn address(&self) -> String {
        format!("127.0.0.1:{}", self.port())
    }

    pub fn save_settings(&self) {
        self.settings.save();
    }
}
