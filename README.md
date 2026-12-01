# Joukaa

Joukaa is a small local proxy for Linux and Windows. It helps browsers reach
sites on networks that filter DNS or inspect TLS, without routing traffic
through a central server.

It is not a VPN. It does not hide your IP address, and it does not replace
end-to-end TLS.

| Light | Dark |
| --- | --- |
| ![Joukaa light UI](docs/screenshot-light.png) | ![Joukaa dark UI](docs/screenshot-dark.png) |

## Features

- **DNS-over-HTTPS.** Resolves names through Cloudflare, Google, Quad9, and
  AdGuard with pinned endpoints and a short cache.
- **TLS ClientHello splitting.** Splits the opening TLS record, including the
  SNI, across several writes so simple DPI cannot read the hostname in one
  packet.
- **Local HTTP proxy.** Listens only on `127.0.0.1` (default port `10808`) and
  forwards both CONNECT tunnels and plain HTTP requests.
- **Automatic system proxy.** GNOME through `gsettings`; Windows through the
  per-user Internet Settings and a WinINet refresh.
- **Safe restore.** Previous proxy settings are backed up and restored when the
  connection stops, when the app quits, or on the next launch after a crash.
- **Tray on Linux.** StatusNotifierItem support with show/quit actions.
- **Monochrome interface.** Light and dark themes built from off-black and
  off-white tones, with no pure `#000000` or `#ffffff` surfaces.
- **No accounts, no telemetry, no ads.** No traffic history is stored.

## Download

- **Windows:** `Joukaa.exe`
- **Linux:** `Joukaa-x86_64.AppImage`

The current builds are available from the Synckaa App site:

```text
https://app.synckaa.my.id/joukaa
```

The Windows executable is unsigned. SmartScreen may show a warning; choose
**More info → Run anyway** if you trust the source.

## Install and run

### Linux

```sh
chmod +x Joukaa-x86_64.AppImage
./Joukaa-x86_64.AppImage
```

If FUSE is unavailable:

```sh
./Joukaa-x86_64.AppImage --appimage-extract-and-run
```

### Windows

Run `Joukaa.exe`. No installer is required. The proxy starts on
`127.0.0.1:10808`.

## Use

1. Start Joukaa. The connection card should show **ACTIVE**.
2. Press **Enable automatically** to point the system proxy at Joukaa.
   - GNOME: writes the desktop proxy with `gsettings`.
   - Windows: writes the per-user Internet Settings and refreshes WinINet.
3. If a browser still ignores the system proxy, configure it manually:
   - **Chrome, Edge, Brave:** follow the Windows proxy or start the browser with
     `--proxy-server=http://127.0.0.1:10808`.
   - **Firefox:** Settings → Network Settings → manual HTTP/HTTPS proxy at
     `127.0.0.1:10808`. Disable `network.http.http3.enable` in `about:config` if
     it bypasses the proxy.
4. Keep Joukaa running while browsing.

### Stop and restore

- **Stop** stops the local proxy and restores the previous system proxy.
- **Quit** stops the proxy, restores settings, saves preferences, and exits.
- On Linux with a tray host, closing the window hides Joukaa and keeps the proxy
  running. Without a tray host, closing the window quits.
- The Windows build does not have a tray yet; closing the window quits and
  restores the system proxy.
- If the process is killed, the saved backup is restored on the next launch.

## How it works

For an HTTPS request, the browser sends `CONNECT host:443` to Joukaa. Joukaa
resolves the host over DoH, opens a TCP connection, and returns
`200 Connection Established`. It then reads the first TLS record, parses the
ClientHello, and splits the SNI across several writes. The rest of the
connection is relayed as opaque bytes with 64 KB buffers. TLS is never
terminated or decrypted.

For plain HTTP, Joukaa reads the request, rebuilds the absolute URL, removes
proxy-only headers, and forwards it to the destination.

When DoH fails on every endpoint, Joukaa falls back to the system resolver.

## Configuration

| Platform | Settings | System proxy backup |
| --- | --- | --- |
| Linux | `~/.config/joukaa/settings.json` | `~/.config/joukaa/system_proxy.json` |
| Windows | `%APPDATA%\Joukaa\config\settings.json` | `%APPDATA%\Joukaa\config\system_proxy.json` |

Settings currently contain the port and the theme. The default port is `10808`.
The port can only be changed while the connection is stopped.

## Build

Requires Rust 1.90 or newer and a Vulkan or OpenGL driver.

### Linux

```sh
cargo build --release
cargo test
./packaging/build-appimage.sh
```

The AppImage script downloads `appimagetool` on first use and writes
`dist/Joukaa-x86_64.AppImage`.

### Windows cross-build

On Linux, install the MSVC target, `cargo-xwin`, and LLVM tools:

```sh
rustup target add x86_64-pc-windows-msvc
cargo install cargo-xwin
RUSTFLAGS="-C target-feature=+crt-static" \
  cargo xwin build --release --target x86_64-pc-windows-msvc
```

The result is a PE GUI executable with a static CRT:

```text
target/x86_64-pc-windows-msvc/release/joukaa.exe
```

### Checks

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

One test is marked `ignored` because it changes the real GNOME proxy. Run it
manually when needed:

```sh
cargo test system_proxy -- --ignored --nocapture
```

## Project layout

```text
src/
  app.rs             application state and startup
  update.rs          message handling
  settings.rs        JSON settings
  system_proxy/      GNOME and Windows system proxy integration
  tray.rs            Linux StatusNotifierItem tray
  proxy/
    mod.rs           listener lifecycle
    relay.rs         HTTP proxy and CONNECT relay
    doh.rs           DNS-over-HTTPS resolver
    tls.rs           ClientHello and SNI splitter
  ui/                iced interface
  theme.rs           monochrome palette and widget styles
assets/              application icons and logo
packaging/           AppImage build files
docs/                README screenshots
```

## Limitations

- Not a VPN. IP addresses are visible to destinations, and IP-based blocks are
  not handled.
- ClientHello splitting is best effort. A DPI that reassembles the full TCP
  stream can still read the SNI.
- DoH may be blocked; the fallback is the system resolver.
- Automatic system proxy setup is available on GNOME and Windows. Other desktops
  need manual browser configuration.
- The Windows build has no tray yet.
- Builds are unsigned.
- Linux only for tray integration at the moment.

## Privacy and security

- The proxy listens only on IPv4 loopback, `127.0.0.1`.
- There is no authentication; any local process can use the proxy. This is a
  local tool, not a public proxy.
- HTTPS content is not decrypted or modified.
- DNS queries go to the configured DoH providers. Those providers still see the
  names requested.
- Settings and the proxy backup are stored locally. No usage data is sent
  anywhere.

## License

MIT. See [LICENSE](LICENSE).
