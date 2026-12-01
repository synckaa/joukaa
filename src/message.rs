use iced::window;

#[derive(Debug, Clone)]
pub enum Message {
    WindowFound(Option<window::Id>),
    Tick,
    ToggleProxy,
    CopyAddress,
    SetSystemProxy(bool),
    PortChanged(String),
    ApplyPort,
    SetDark(bool),
    CloseRequested(window::Id),
    Quit,
}
