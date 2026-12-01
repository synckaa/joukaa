use std::path::PathBuf;

use anyhow::{bail, Context};
use serde::{Deserialize, Serialize};
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
use winreg::RegKey;

use crate::settings::config_dir;

const SETTINGS_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";
const ENABLE: &str = "ProxyEnable";
const SERVER: &str = "ProxyServer";
const OVERRIDE: &str = "ProxyOverride";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Backup {
    enable: Option<u32>,
    server: Option<String>,
    override_hosts: Option<String>,
}

pub struct SystemProxy {
    backup: Backup,
}

impl SystemProxy {
    pub fn apply(port: u16) -> anyhow::Result<Self> {
        if !supported() {
            bail!("Windows proxy settings are not available");
        }

        restore_stale().context("restoring previous Windows proxy")?;

        let key = open(KEY_READ | KEY_WRITE).context("opening Windows proxy settings")?;
        let backup = Backup {
            enable: key.get_value::<u32, _>(ENABLE).ok(),
            server: key.get_value::<String, _>(SERVER).ok(),
            override_hosts: key.get_value::<String, _>(OVERRIDE).ok(),
        };
        write_backup(&backup)?;

        let result = (|| -> anyhow::Result<()> {
            key.set_value(ENABLE, &1u32)?;
            key.set_value(
                SERVER,
                &format!("http=127.0.0.1:{port};https=127.0.0.1:{port}"),
            )?;
            key.set_value(OVERRIDE, &"<local>;localhost;127.0.0.1;::1")?;
            notify();
            Ok(())
        })();

        if let Err(error) = result {
            restore_values(&key, &backup);
            remove_backup();
            return Err(error.into());
        }

        Ok(Self { backup })
    }

    pub fn restore(&mut self) {
        if let Ok(key) = open(KEY_READ | KEY_WRITE) {
            restore_values(&key, &self.backup);
        }
        remove_backup();
    }
}

impl Drop for SystemProxy {
    fn drop(&mut self) {
        self.restore();
    }
}

pub fn supported() -> bool {
    open(KEY_READ).is_ok()
}

pub fn restore_stale() -> anyhow::Result<()> {
    let path = backup_path()?;
    if !path.exists() {
        return Ok(());
    }

    let raw = std::fs::read_to_string(&path)?;
    if let Ok(backup) = serde_json::from_str::<Backup>(&raw) {
        if let Ok(key) = open(KEY_READ | KEY_WRITE) {
            restore_values(&key, &backup);
        }
    }
    let _ = std::fs::remove_file(path);
    Ok(())
}

fn open(access: u32) -> anyhow::Result<RegKey> {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(SETTINGS_KEY, access)
        .context("opening Internet Settings")
}

fn restore_values(key: &RegKey, backup: &Backup) {
    match &backup.enable {
        Some(value) => {
            let _ = key.set_value(ENABLE, value);
        }
        None => {
            let _ = key.delete_value(ENABLE);
        }
    }

    match &backup.server {
        Some(value) => {
            let _ = key.set_value(SERVER, value);
        }
        None => {
            let _ = key.delete_value(SERVER);
        }
    }

    match &backup.override_hosts {
        Some(value) => {
            let _ = key.set_value(OVERRIDE, value);
        }
        None => {
            let _ = key.delete_value(OVERRIDE);
        }
    }

    notify();
}

fn notify() {
    use windows_sys::Win32::Networking::WinInet::{
        InternetSetOptionW, INTERNET_OPTION_REFRESH, INTERNET_OPTION_SETTINGS_CHANGED,
    };

    unsafe {
        InternetSetOptionW(
            std::ptr::null_mut(),
            INTERNET_OPTION_SETTINGS_CHANGED,
            std::ptr::null_mut(),
            0,
        );
        InternetSetOptionW(
            std::ptr::null_mut(),
            INTERNET_OPTION_REFRESH,
            std::ptr::null_mut(),
            0,
        );
    }
}

fn backup_path() -> anyhow::Result<PathBuf> {
    Ok(config_dir()
        .ok_or_else(|| anyhow::anyhow!("config directory is not available"))?
        .join("system_proxy.json"))
}

fn write_backup(backup: &Backup) -> anyhow::Result<()> {
    let path = backup_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, serde_json::to_string(backup)?)?;
    Ok(())
}

fn remove_backup() {
    if let Ok(path) = backup_path() {
        let _ = std::fs::remove_file(path);
    }
}
