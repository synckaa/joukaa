use std::net::{SocketAddr, TcpListener};
use std::time::Duration;

use anyhow::{anyhow, bail, Context};
use tokio::io::{copy_bidirectional_with_sizes, AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use tokio::time::Instant;

use super::doh::Doh;
use super::tls;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const HEADER_LIMIT: usize = 32 * 1024;
const FIRST_BYTES_TIMEOUT: Duration = Duration::from_millis(1500);
const SPLIT_DELAY: Duration = Duration::from_millis(2);
const RELAY_BUFFER: usize = 64 * 1024;

pub async fn serve(
    listener: TcpListener,
    doh: Doh,
    mut stop: oneshot::Receiver<()>,
) -> anyhow::Result<()> {
    let listener = tokio::net::TcpListener::from_std(listener).context("proxy listener")?;

    let mut accept_errors = 0;
    loop {
        tokio::select! {
            _ = &mut stop => break,
            accepted = listener.accept() => {
                let (client, _) = match accepted {
                    Ok(accepted) => {
                        accept_errors = 0;
                        accepted
                    }
                    Err(error) if accept_errors < 100 => {
                        // Transient errors like EMFILE must not kill the listener.
                        accept_errors += 1;
                        tracing::warn!("proxy accept failed: {error}");
                        tokio::time::sleep(Duration::from_millis(100)).await;
                        continue;
                    }
                    Err(error) => return Err(error.into()),
                };
                let doh = doh.clone();
                tokio::spawn(async move {
                    if let Err(error) = handle(client, doh).await {
                        tracing::debug!("proxy connection closed: {error:#}");
                    }
                });
            }
        }
    }

    Ok(())
}

struct Request {
    method: String,
    target: String,
    version: String,
    headers: Vec<(String, String)>,
}

async fn handle(mut client: TcpStream, doh: Doh) -> anyhow::Result<()> {
    let _ = client.set_nodelay(true);
    let request = match read_request(&mut client).await {
        Ok(request) => request,
        Err(error) => {
            let _ = respond(&mut client, "400 Bad Request").await;
            return Err(error);
        }
    };

    if request.method.eq_ignore_ascii_case("CONNECT") {
        tunnel(client, request, doh).await
    } else {
        forward(client, request, doh).await
    }
}

async fn tunnel(mut client: TcpStream, request: Request, doh: Doh) -> anyhow::Result<()> {
    let (host, port) = split_host_port(&request.target, 443)?;
    let mut server = connect_target(&host, port, &doh).await?;

    client
        .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
        .await?;
    client.flush().await?;

    // Encrypted transport to 443 is the case that matters for DPI.
    if port == 443 {
        let first = read_first_bytes(&mut client).await?;
        if !first.is_empty() {
            send_fragmented(&mut server, &first).await?;
        }
    }

    let _ =
        copy_bidirectional_with_sizes(&mut client, &mut server, RELAY_BUFFER, RELAY_BUFFER).await;
    Ok(())
}

async fn forward(mut client: TcpStream, request: Request, doh: Doh) -> anyhow::Result<()> {
    let absolute = if request.target.starts_with("http://") {
        request.target.clone()
    } else {
        let host = request
            .headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("host"))
            .map(|(_, value)| value.clone())
            .ok_or_else(|| anyhow!("missing Host header"))?;
        format!("http://{host}{}", request.target)
    };

    let url = url::Url::parse(&absolute).context("invalid proxy URL")?;
    if url.scheme() != "http" {
        let _ = respond(&mut client, "400 Bad Request").await;
        bail!("only plain HTTP is supported without CONNECT");
    }

    let host = url.host_str().ok_or_else(|| anyhow!("empty host"))?;
    let port = url.port_or_known_default().unwrap_or(80);
    let mut server = connect_target(host, port, &doh).await?;

    let mut path = url.path().to_string();
    if let Some(query) = url.query() {
        path.push('?');
        path.push_str(query);
    }
    if path.is_empty() {
        path.push('/');
    }

    let mut head = format!("{} {path} {}\r\n", request.method, request.version);
    for (name, value) in &request.headers {
        if name.eq_ignore_ascii_case("proxy-connection")
            || name.eq_ignore_ascii_case("proxy-authorization")
        {
            continue;
        }
        head.push_str(name);
        head.push_str(": ");
        head.push_str(value);
        head.push_str("\r\n");
    }
    head.push_str("\r\n");

    server.write_all(head.as_bytes()).await?;
    server.flush().await?;

    let _ =
        copy_bidirectional_with_sizes(&mut client, &mut server, RELAY_BUFFER, RELAY_BUFFER).await;
    Ok(())
}

async fn connect_target(host: &str, port: u16, doh: &Doh) -> anyhow::Result<TcpStream> {
    let addresses = doh.resolve(host).await?;

    let mut last_error = None;
    for address in addresses {
        match tokio::time::timeout(
            CONNECT_TIMEOUT,
            TcpStream::connect(SocketAddr::new(address, port)),
        )
        .await
        {
            Ok(Ok(stream)) => {
                let _ = stream.set_nodelay(true);
                return Ok(stream);
            }
            Ok(Err(error)) => last_error = Some(error.into()),
            Err(error) => last_error = Some(error.into()),
        }
    }

    Err(last_error.unwrap_or_else(|| anyhow!("could not connect to {host}:{port}")))
}

async fn read_request(stream: &mut TcpStream) -> anyhow::Result<Request> {
    let mut head = Vec::with_capacity(1024);
    let mut byte = [0u8; 1];

    loop {
        if tokio::time::timeout(Duration::from_secs(10), stream.read(&mut byte))
            .await
            .map_err(|_| anyhow!("proxy header timeout"))??
            == 0
        {
            bail!("connection closed before header");
        }
        head.push(byte[0]);
        if head.ends_with(b"\r\n\r\n") {
            break;
        }
        if head.len() > HEADER_LIMIT {
            bail!("proxy header too large");
        }
    }

    let text = String::from_utf8_lossy(&head);
    let mut lines = text.split("\r\n");
    let first = lines.next().ok_or_else(|| anyhow!("empty header"))?;
    let mut parts = first.split_whitespace();
    let method = parts.next().ok_or_else(|| anyhow!("empty method"))?;
    let target = parts.next().ok_or_else(|| anyhow!("empty target"))?;
    let version = parts.next().unwrap_or("HTTP/1.1");

    let mut headers = Vec::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            headers.push((name.trim().to_string(), value.trim().to_string()));
        }
    }

    Ok(Request {
        method: method.to_string(),
        target: target.to_string(),
        version: version.to_string(),
        headers,
    })
}

async fn read_first_bytes(stream: &mut TcpStream) -> anyhow::Result<Vec<u8>> {
    let deadline = Instant::now() + FIRST_BYTES_TIMEOUT;
    let mut buffer = Vec::new();
    let mut chunk = [0u8; 4096];

    loop {
        let read = tokio::time::timeout_at(deadline, stream.read(&mut chunk)).await;
        let read = match read {
            Ok(Ok(0)) => break,
            Ok(Ok(count)) => count,
            Ok(Err(error)) => return Err(error.into()),
            Err(_) => break,
        };
        buffer.extend_from_slice(&chunk[..read]);

        if buffer.len() >= 5 {
            if buffer[0] != 0x16 || buffer[1] != 0x03 {
                break;
            }
            let length = usize::from(u16::from_be_bytes([buffer[3], buffer[4]])) + 5;
            if length > 65_536 {
                break;
            }
            if buffer.len() >= length {
                break;
            }
        }

        if buffer.len() > 65_536 {
            break;
        }
    }

    Ok(buffer)
}

async fn send_fragmented(stream: &mut TcpStream, data: &[u8]) -> anyhow::Result<()> {
    let points = tls::split_points(data);
    let mut start = 0;

    for point in points {
        stream.write_all(&data[start..point]).await?;
        stream.flush().await?;
        tokio::time::sleep(SPLIT_DELAY).await;
        start = point;
    }

    stream.write_all(&data[start..]).await?;
    stream.flush().await?;
    Ok(())
}

async fn respond(stream: &mut TcpStream, status: &str) -> anyhow::Result<()> {
    let response = format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    stream.write_all(response.as_bytes()).await?;
    stream.flush().await?;
    Ok(())
}

fn split_host_port(target: &str, default_port: u16) -> anyhow::Result<(String, u16)> {
    if let Some(rest) = target.strip_prefix('[') {
        let (host, tail) = rest
            .split_once(']')
            .ok_or_else(|| anyhow!("invalid IPv6 address"))?;
        let port = tail
            .strip_prefix(':')
            .map(|port| port.parse::<u16>())
            .transpose()?
            .unwrap_or(default_port);
        return Ok((host.to_string(), port));
    }

    if let Some((host, port)) = target.rsplit_once(':') {
        if !host.contains(':') && !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) {
            return Ok((host.to_string(), port.parse()?));
        }
    }

    Ok((target.to_string(), default_port))
}

#[cfg(test)]
mod tests;
