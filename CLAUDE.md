# Menew for Linux: Project Rules for Agents

Native Linux productivity utility built in Rust (GTK4 + Libadwaita). Separate repository from the macOS version (`../menew`). Licensed under **GPL-3.0-only**, the same as the Mac app. The name "Menew", the icon and the website are not covered by the license: see `TRADEMARK.md`.

**Parity with the Mac app is the goal.** Before planning or reviewing any feature, check `../menew` itself (README, `LICENSE`, `TRADEMARK.md`, `Sources/`), not only this repo, and keep `docs/parity.md` up to date.

## Core Principles (Strict - Never Violate)

1. **No Telemetry or Analytics, Ever**: No tracking, no phone-home, no silent network requests.
2. **Minimal Network Activity**: No network calls except ones the user explicitly initiates (e.g. currency conversion) and the update check, which is the one allowed exception, like the Mac's Sparkle: on by default, with a toggle (`auto_update_check` in `config.json` and the tray), every 24 hours, never in `--snapshot` or under `MENEW_TEST=1` without `MENEW_UPDATE_FEED`. It only reads the GitHub release listing and `update.json` and sends nothing but `User-Agent: Menew/<version>`. Updates are installed only after the size, SHA-256 and Ed25519 signature check out (`docs/updates-spec.md`).
3. **Minimal Dependencies**: Prefer standard system libraries, official GTK/Libadwaita bindings, and direct D-Bus protocols.
4. **Localization (i18n)**: Every single UI string must be translatable across 5 languages: English (`en`), Portuguese (`pt`), German (`de`), Spanish (`es`), and Chinese (`zh`).
5. **English Commits**: Conventional Commits in English (e.g., `feat(palette): ...`, `fix(clipboard): ...`).
6. **No Em-Dash**: Never use the em-dash character in documentation or code comments. Always use the regular hyphen (`-`).
7. **Isolation from Mac repo**: Do not touch `../menew`. The Linux version has its own lifecycle.

## Technical Architecture & Decisions

- **UI Stack**: Rust + GTK4 + Libadwaita (`gtk4`, `libadwaita`). No Tauri, no Electron.
- **Window Management**: Use standard GTK4 / Libadwaita floating windows. Do not depend on `gtk4-layer-shell`, which does not work on GNOME Mutter.
- **Target Desktops**: GNOME and KDE Plasma on Wayland. X11 is best effort only.
- **Global Shortcuts**: Handled via `org.freedesktop.portal.GlobalShortcuts` (`ashpd`). Default shortcut is `Ctrl+Alt+Space` (to avoid conflicting with GNOME's `Super+Space`). If the portal is unavailable (such as on GNOME 45-47), display clear user guidance to configure a custom system shortcut calling `menew toggle`.
- **System Tray**: StatusNotifierItem via `ksni`. Works out of the box on KDE; requires AppIndicator extension on GNOME (`gnome-shell-extension-appindicator`).
- **Clipboard Architecture**:
  - On KDE Plasma: a `wl-paste --watch` subprocess (`crates/menew-clipboard/src/lib.rs`). A native Wayland data-control listener (`ext-data-control` / `wlr-data-control`) is the goal, not done yet; "Ignore apps" does not work on KDE until then.
  - On GNOME Wayland: Mutter blocks background clipboard reads. Clipboard history requires the Menew GNOME Shell Extension, which communicates with the daemon over D-Bus (`org.menew.ClipboardService`).
- **Virtual Paste Simulation**:
  - `uinput` (`/dev/uinput`) only, opt-in, needs the `input` group (`data/60-menew-uinput.rules`). The `org.freedesktop.portal.RemoteDesktop` (`libei`) path is planned, not implemented.
- **Updates**: `crates/menew-core/src/updates.rs` (feed, semver, verification, install) and `crates/menew/src/updater.rs` (schedule, tray dot, window, restart). Signed with a Linux-only Ed25519 key: public key in `UPDATE_PUBLIC_KEY`, private key in the `MENEW_UPDATE_SIGNING_KEY` secret, used by `scripts/make-update-json.sh` in the `Release` workflow (which refuses to publish without it).
- **Storage**: Local SQLite database via `rusqlite` with the `bundled` feature flag.
- **Packaging (Planned)**: AppImage, `.deb`, and AUR first. Flatpak sandboxing is fundamentally incompatible with global background clipboard capture and window activation without extensive overrides.
- **Local AI (Planned)**: Connect via HTTP REST API to an already installed local Ollama instance. Do not bundle heavy C++ runtimes like llama.cpp.

## Workspace Structure

- `crates/menew-core`: Pure Rust core logic, desktop entry scanner, inline math evaluator, SQLite storage, i18n dictionary. **Shared with Menew for Windows** ([Quost/menew-windows](https://github.com/Quost/menew-windows)), see below.
- `crates/menew-ui`: Command palette window and widgets using GTK4 and Libadwaita.
- `crates/menew-tray`: System tray implementation with `ksni`.
- `crates/menew-shortcuts`: Global shortcut listener with `ashpd`.
- `crates/menew-clipboard`: Clipboard service: `wl-paste --watch` on KDE, D-Bus listener for the GNOME extension.
- `crates/menew`: Main coordinator daemon and entry point.
- `gnome-extension`: GNOME Shell extension for clipboard bridging on GNOME Wayland.
- `docs/`: Technical findings and architecture specifications.
- `site/content.json`: the texts of the website page https://menew.pururucos.com.br/linux in 5 languages (`en`, `pt`, `de`, `es`, `zh`, same keys in each); its screenshots are `docs/assets/**`. The site itself is built from [Quost/menew-site](https://github.com/Quost/menew-site), which polls this repo; see `site/README.md`. When a change is visible to users, update the page texts in all 5 languages in the same pull request.

## menew-core is shared with Windows

Menew for Windows (Rust core + WinUI 3 interface) uses `menew-core` from this repository, so the crate must keep building and passing its tests on Windows:

- Anything that only exists on Linux (`/proc`, `/sys`, `/usr/share/zoneinfo`, Unix permissions, `date`, `pkexec`, uinput, D-Bus...) goes behind `#[cfg(target_os = "linux")]` or `#[cfg(unix)]`, with the Windows side next to it (as in `time_zones.rs`, `private_fs.rs`, `script_commands.rs`) or left out of Windows when the module is Linux-only. Tests that need Linux get the same `cfg`.
- No new dependency in `menew-core` that does not build on Windows. Linux-only crates go under `[target.'cfg(target_os = "linux")'.dependencies]`.
- Before a pull request that touches the core: `scripts/check-core-windows.sh` (type-check and clippy for Windows from Linux). Menew for Windows builds the core on a real Windows machine in its CI and runs its own tests through it.

## Code Quality Commands

```bash
cargo check
cargo test
cargo clippy
scripts/check-core-windows.sh   # menew-core for Windows (needs: rustup target add x86_64-pc-windows-gnu)
```

When parity changes, run `python3 scripts/parity-check.py`; published parity IDs never change.
