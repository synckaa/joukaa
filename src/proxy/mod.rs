use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use anyhow::{anyhow, Context};
use tokio::sync::oneshot;

pub mod doh;
mod relay;
pub mod tls;

use doh::Doh;

pub struct ProxyHandle {
    pub port: u16,
    alive: Arc<AtomicBool>,
    stop: Option<oneshot::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl ProxyHandle {
    pub fn start(port: u16) -> anyhow::Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", port))
            .with_context(|| format!("could not listen on 127.0.0.1:{port}"))?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();

        let doh = Doh::new().context("setting up DoH")?;
        let alive = Arc::new(AtomicBool::new(true));
        let thread_alive = Arc::clone(&alive);
        let (stop, stop_rx) = oneshot::channel();

        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()?;

        let thread = std::thread::Builder::new()
            .name("joukaa-proxy".into())
            .spawn(move || {
                runtime.block_on(async move {
                    if let Err(error) = relay::serve(listener, doh, stop_rx).await {
                        tracing::error!("proxy stopped: {error:#}");
                    }
                });
                thread_alive.store(false, Ordering::Relaxed);
            })
            .map_err(|error| anyhow!("proxy thread failed: {error}"))?;

        Ok(Self {
            port,
            alive,
            stop: Some(stop),
            thread: Some(thread),
        })
    }

    pub fn alive(&self) -> bool {
        self.alive.load(Ordering::Relaxed)
    }

    pub fn stop(mut self) {
        self.shutdown();
    }

    fn shutdown(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for ProxyHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;

    use super::*;

    #[test]
    fn start_and_stop_release_the_port() {
        let proxy = ProxyHandle::start(0).unwrap();
        let port = proxy.port;
        assert_ne!(port, 0);
        assert!(proxy.alive());
        proxy.stop();
        TcpListener::bind(("127.0.0.1", port)).expect("port must be free after stop");
    }
}
