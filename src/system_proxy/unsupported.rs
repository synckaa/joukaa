use anyhow::bail;

pub struct SystemProxy;

impl SystemProxy {
    pub fn apply(_port: u16) -> anyhow::Result<Self> {
        bail!("automatic setup is not available on this platform")
    }
}

pub fn supported() -> bool {
    false
}

pub fn restore_stale() -> anyhow::Result<()> {
    Ok(())
}
