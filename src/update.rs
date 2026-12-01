use iced::window::Mode;
use iced::Task;

use crate::app::App;
use crate::message::Message;
use crate::proxy::ProxyHandle;
use crate::system_proxy::SystemProxy;
use crate::tray::TrayCommand;

impl App {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::WindowFound(id) => {
                self.window = id;
                Task::none()
            }
            Message::Tick => {
                if self.proxy.as_ref().is_some_and(|proxy| !proxy.alive()) {
                    self.stop_proxy();
                    self.status = Some("Connection stopped. Automatic setup was disabled.".into());
                }

                if let Some(receiver) = &self.tray_rx {
                    if let Ok(command) = receiver.try_recv() {
                        match command {
                            TrayCommand::Show => return self.show_window(),
                            TrayCommand::Quit => return self.quit(),
                        }
                    }
                }
                Task::none()
            }
            Message::ToggleProxy => {
                if self.running() {
                    self.stop_proxy();
                    self.status = Some("Connection stopped.".into());
                } else {
                    self.start_proxy();
                }
                Task::none()
            }
            Message::CopyAddress => {
                self.status = Some("Address copied.".into());
                iced::clipboard::write(self.address())
            }
            Message::SetSystemProxy(enabled) => {
                if enabled {
                    if self.system_proxy.is_none() {
                        if !self.running() {
                            self.status = Some("Start the connection first.".into());
                        } else if !self.system_supported {
                            self.status =
                                Some("Automatic setup is not available on this desktop.".into());
                        } else {
                            match SystemProxy::apply(self.port()) {
                                Ok(guard) => {
                                    self.system_proxy = Some(guard);
                                    self.status = Some("Automatic setup enabled.".into());
                                }
                                Err(error) => {
                                    tracing::warn!("failed to enable system proxy: {error:#}");
                                    self.status = Some(
                                        "Automatic setup failed. Configure the browser manually."
                                            .into(),
                                    );
                                }
                            }
                        }
                    }
                } else if self.system_proxy.take().is_some() {
                    self.status = Some("Automatic setup disabled.".into());
                }
                Task::none()
            }
            Message::PortChanged(value) => {
                if self.running() {
                    self.status = Some("Stop the connection before changing the port.".into());
                } else {
                    self.port_input = value;
                    self.port_error = None;
                }
                Task::none()
            }
            Message::ApplyPort => {
                self.apply_port();
                Task::none()
            }
            Message::SetDark(dark) => {
                self.settings.dark = dark;
                self.save_settings();
                Task::none()
            }
            Message::CloseRequested(id) => {
                self.window = Some(id);
                if self.tray_ok {
                    self.hide_window()
                } else {
                    self.quit()
                }
            }
            Message::Quit => self.quit(),
        }
    }

    fn start_proxy(&mut self) {
        match ProxyHandle::start(self.settings.port) {
            Ok(proxy) => {
                self.proxy = Some(proxy);
                self.status = None;
            }
            Err(error) => {
                tracing::warn!("failed to start proxy: {error:#}");
                self.status = Some("Connection failed to start. Try another port.".into());
            }
        }
    }

    fn stop_proxy(&mut self) {
        self.system_proxy = None;
        if let Some(proxy) = self.proxy.take() {
            proxy.stop();
        }
    }

    fn apply_port(&mut self) {
        if self.running() {
            self.status = Some("Stop the connection before changing the port.".into());
            return;
        }
        let port = match self.port_input.trim().parse::<u16>() {
            Ok(port) if port > 0 => port,
            _ => {
                self.port_error = Some("Port must be between 1 and 65535.".into());
                return;
            }
        };
        self.port_error = None;
        self.settings.port = port;
        self.port_input = port.to_string();
        self.save_settings();
        self.status = None;
    }

    fn hide_window(&self) -> Task<Message> {
        match self.window {
            Some(id) => iced::window::set_mode(id, Mode::Hidden),
            None => Task::none(),
        }
    }

    fn show_window(&self) -> Task<Message> {
        match self.window {
            Some(id) => Task::batch([
                iced::window::set_mode(id, Mode::Windowed),
                iced::window::gain_focus(id),
            ]),
            None => Task::none(),
        }
    }

    fn quit(&mut self) -> Task<Message> {
        self.system_proxy = None;
        if let Some(proxy) = self.proxy.take() {
            proxy.stop();
        }
        self.settings.save();
        iced::exit()
    }
}
