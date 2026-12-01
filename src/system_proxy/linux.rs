use std::path::PathBuf;
use std::process::Command;

use anyhow::{bail, Context};
use serde::{Deserialize, Serialize};

use crate::settings::config_dir;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Backup {
    mode: String,
    http_host: String,
    http_port: String,
    https_host: String,
    https_port: String,
    ignore_hosts: String,
}

pub struct SystemProxy {
    backup: Backup,
}

impl SystemProxy {
    pub fn apply(port: u16) -> anyhow::Result<Self> {
        if !supported() {
            bail!("System proxy is only supported on GNOME/Linux");
        }

        restore_stale().context("restoring previous system proxy")?;

        let backup = Backup {
            mode: get("mode")?,
            http_host: get("http.host")?,
            http_port: get("http.port")?,
            https_host: get("https.host")?,
            https_port: get("https.port")?,
            ignore_hosts: get("ignore-hosts")?,
        };
        write_backup(&backup)?;

        let result = (|| -> anyhow::Result<()> {
            set("mode", "manual")?;
            set("http.host", "'127.0.0.1'")?;
            set("http.port", &port.to_string())?;
            set("https.host", "'127.0.0.1'")?;
            set("https.port", &port.to_string())?;
            set("ignore-hosts", "['localhost', '127.0.0.1', '::1']")?;
            Ok(())
        })();

        if let Err(error) = result {
            restore_backup(&backup);
            remove_backup();
            return Err(error);
        }

        Ok(Self { backup })
    }

    pub fn restore(&mut self) {
        restore_backup(&self.backup);
        remove_backup();
    }
}

impl Drop for SystemProxy {
    fn drop(&mut self) {
        self.restore();
    }
}

pub fn supported() -> bool {
    get("mode").is_ok()
}

pub fn restore_stale() -> anyhow::Result<()> {
    let path = backup_path()?;
    if !path.exists() {
        return Ok(());
    }
    let raw = std::fs::read_to_string(&path)?;
    if let Ok(backup) = serde_json::from_str::<Backup>(&raw) {
        restore_backup(&backup);
    }
    let _ = std::fs::remove_file(path);
    Ok(())
}

fn schema() -> &'static str {
    "org.gnome.system.proxy"
}

fn get(key: &str) -> anyhow::Result<String> {
    let schema = if key == "mode" || key == "ignore-hosts" {
        schema()
    } else {
        "org.gnome.system.proxy.http"
    };
    let schema = if key.starts_with("https.") {
        "org.gnome.system.proxy.https"
    } else {
        schema
    };
    let key = key.rsplit_once('.').map(|(_, key)| key).unwrap_or(key);
    let output = Command::new("gsettings")
        .args(["get", schema, key])
        .output()
        .context("gsettings is not available")?;
    if !output.status.success() {
        bail!("gsettings failed to read {schema} {key}");
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn set(key: &str, value: &str) -> anyhow::Result<()> {
    let schema = if key == "mode" || key == "ignore-hosts" {
        schema()
    } else if key.starts_with("https.") {
        "org.gnome.system.proxy.https"
    } else {
        "org.gnome.system.proxy.http"
    };
    let key = key.rsplit_once('.').map(|(_, key)| key).unwrap_or(key);
    let status = Command::new("gsettings")
        .args(["set", schema, key, value])
        .status()
        .context("gsettings is not available")?;
    if !status.success() {
        bail!("gsettings failed to write {schema} {key}");
    }
    Ok(())
}

fn restore_backup(backup: &Backup) {
    let _ = set("mode", &backup.mode);
    let _ = set("http.host", &backup.http_host);
    let _ = set("http.port", &backup.http_port);
    let _ = set("https.host", &backup.https_host);
    let _ = set("https.port", &backup.https_port);
    let _ = set("ignore-hosts", &backup.ignore_hosts);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn values() -> Vec<String> {
        [
            "mode",
            "http.host",
            "http.port",
            "https.host",
            "https.port",
            "ignore-hosts",
        ]
        .into_iter()
        .map(|key| get(key).unwrap())
        .collect()
    }

    #[test]
    #[ignore = "changes the real GNOME system proxy"]
    fn apply_and_restore_gnome_proxy() {
        if !supported() {
            return;
        }

        let before = values();
        let mut guard = SystemProxy::apply(10808).unwrap();

        assert_eq!(get("mode").unwrap(), "'manual'");
        assert_eq!(get("http.host").unwrap(), "'127.0.0.1'");
        assert_eq!(get("http.port").unwrap(), "10808");
        assert_eq!(get("https.port").unwrap(), "10808");

        guard.restore();
        assert_eq!(values(), before);
        assert!(!backup_path().unwrap().exists());
    }
}
