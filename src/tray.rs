#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    Show,
    Quit,
}

pub struct TrayHandle;

#[cfg(target_os = "linux")]
mod platform {
    use std::process::Command;
    use std::sync::mpsc::Sender;

    use anyhow::bail;

    use super::{TrayCommand, TrayHandle};

    pub fn start(tx: Sender<TrayCommand>) -> anyhow::Result<TrayHandle> {
        if !watcher_available() {
            bail!("StatusNotifierWatcher not found");
        }

        let service = ksni::TrayService::new(Tray { tx });
        service.spawn();
        Ok(TrayHandle)
    }

    fn watcher_available() -> bool {
        Command::new("gdbus")
            .args([
                "call",
                "--session",
                "--dest",
                "org.kde.StatusNotifierWatcher",
                "--object-path",
                "/StatusNotifierWatcher",
                "--method",
                "org.freedesktop.DBus.Peer.Ping",
            ])
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    struct Tray {
        tx: Sender<TrayCommand>,
    }

    impl ksni::Tray for Tray {
        fn id(&self) -> String {
            "joukaa".into()
        }

        fn title(&self) -> String {
            "Joukaa".into()
        }

        fn icon_pixmap(&self) -> Vec<ksni::Icon> {
            vec![icon()]
        }

        fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
            use ksni::menu::{MenuItem, StandardItem};

            vec![
                StandardItem {
                    label: "Show Joukaa".into(),
                    activate: Box::new(|tray: &mut Tray| {
                        let _ = tray.tx.send(TrayCommand::Show);
                    }),
                    ..StandardItem::default()
                }
                .into(),
                MenuItem::Separator,
                StandardItem {
                    label: "Quit".into(),
                    activate: Box::new(|tray: &mut Tray| {
                        let _ = tray.tx.send(TrayCommand::Quit);
                    }),
                    ..StandardItem::default()
                }
                .into(),
            ]
        }

        fn activate(&mut self, _x: i32, _y: i32) {
            let _ = self.tx.send(TrayCommand::Show);
        }
    }

    fn icon() -> ksni::Icon {
        let rgba = include_bytes!("../assets/joukaa.rgba");
        let mut data = Vec::with_capacity(rgba.len());
        for [r, g, b, a] in rgba.as_chunks::<4>().0 {
            data.extend_from_slice(&[*a, *r, *g, *b]);
        }
        ksni::Icon {
            width: 256,
            height: 256,
            data,
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod platform {
    use std::sync::mpsc::Sender;

    use anyhow::bail;

    use super::{TrayCommand, TrayHandle};

    pub fn start(_tx: Sender<TrayCommand>) -> anyhow::Result<TrayHandle> {
        bail!("tray is not available on this platform")
    }
}

pub use platform::start;
