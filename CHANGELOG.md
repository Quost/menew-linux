# Changelog

## Unreleased

- Pasting a very long or deeply nested text into the palette (thousands of parentheses, for example) no longer crashes Menew: the calculator ignores texts over 512 characters or nested more than 200 levels.
- For developers: `menew-core` now builds and runs its tests on Windows too, so Menew for Windows can share it. The Unix file permissions, the `date`/zoneinfo time zones, the script launcher and the AppImage/`.deb` install steps sit behind `cfg`; on Windows the zone rules come from chrono-tz (checked against the system tz database by a Linux test) and scripts run through PowerShell, `cmd` or the interpreter of their extension. Nothing changes on Linux. `scripts/check-core-windows.sh` type-checks the core for Windows from Linux.

## 0.1.0-alpha.4

- Restore focus before pasting queued items and give icon-only buttons accessible names.

- Settings now includes editors for world clocks and quick links, module switches, and shortcut selection. World clock, quick link, module and shortcut changes apply after restarting Menew.

- **Screenshots work on GNOME again.** GNOME 45 to 47 refuse a silent capture from a background app (they want to ask for the "screenshot" permission in a dialog only the app in front can show), so Menew answered "the portal refused" and saved nothing. On GNOME every capture now goes through the system picker, which needs no permission; on KDE the silent capture is still tried first and the picker is the fallback. This fixes the screenshot, "copy text from the screen" and the QR scan there.
- **Settings window** (`menew settings`, the palette and the tray): interface language (system or one of the five), start at login, welcome and update check, the clipboard options (paste mode, entries kept, auto delete, OCR, ignored apps) and the tray metrics, instead of editing `config.json` by hand. The language, the clipboard options and the tray metrics are read at startup, so they apply the next time Menew starts.
- **The clipboard history database has a schema version** (`PRAGMA user_version`). Each update of the schema runs in one transaction, so a failed one leaves the database as it was, and the database is first copied to `clipboard.db.v<old version>.bak` (private, like the original). The first migration replaces the index on the whole copied text (up to 20 MB a row) by an index on a hash of it, so the database is smaller while finding a repeated copy still uses an index.
- **If the clipboard history can't be opened**, Menew says so in a notification instead of silently keeping the history in memory until it quits, and it doesn't clean up anything at startup.
- **Apps open the way the desktop opens them**: through their `.desktop` file with GIO, so `Terminal=true` apps open in a terminal, D-Bus activated apps start through D-Bus and the app gets the focus on Wayland (activation token). Apps started by Menew no longer stay behind as zombie processes.
- **GNOME:** if the Menew extension is installed but off (the rename to `menew-bridge@pururucos.com.br` only carried over an extension that was on), Menew tells you once how to turn it on.
- The language now follows `LANGUAGE` and `LC_MESSAGES` too (in gettext's order: `LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, `LANG`).
- Cleaning up the history (the limit of entries and days, images whose file is gone) runs in one transaction, and texts sent by older GNOME extensions are saved off the D-Bus thread.
- For developers: the crates declare `rust-version = "1.92"` (GTK 0.11 and its bindings need it), the tray and palette strings of `i18n.rs` moved into the one table of `strings.rs`, whose test now also checks the `t("...")` keys, and `Cargo.lock` is complete again (it was missing `url` and the packages it needs, so the `--locked` release build would have failed).

## 0.1.0-alpha.3

**Early preview for testers.** Menew now sets itself up: install the .deb, open Menew from the app grid and a welcome window shows what it did. Quick actions and window snapping join the palette. If you have 0.1.0-alpha.1 or alpha.2, Menew offers this update by itself.

### What is new

- **It sets itself up on the first start**, like the Mac app: start at login is on, the GNOME extension is turned on (log out and back in once so GNOME loads it), and on GNOME 45 to 47, which have no global shortcuts portal, the shortcuts are created in Settings › Keyboard › Custom Shortcuts. The AppImage writes its GNOME extension to your home folder first.
- **Welcome window** with what Menew is, what it set up on your desktop (with a button where something is still missing, like the tray on GNOME without the AppIndicator extension) and the shortcuts to remember. Open it again with "Welcome and setup" in the palette or `menew welcome`.
- **Opening Menew from the app grid shows the palette** (it used to start hidden in the tray, so it looked like nothing happened). Right-click the icon for the clipboard history, a screenshot, a new note or the welcome window.
- **Window snapping** with the Mac's 17 positions, from the palette (`window left`, `corner`, `third`, `center`...) and the shortcuts `Ctrl+Alt+Shift+Arrows` and `Ctrl+Alt+Enter`. On KDE Plasma it works out of the box; on GNOME it needs the Menew extension version 2 (log out and in after updating).
- **The GNOME extension is now `menew-bridge@pururucos.com.br`** (it was `menew-bridge@menew.web.app`), and the links point at the new website, https://menew.pururucos.com.br. If you had turned on the old extension, Menew switches to the new name by itself; log out and back in once.
- **Quick actions** in the palette: mute the microphone (`Ctrl+Alt+M`) or the sound, switch the sound output and input, dark mode, keep awake (also `awake 2h`), lock screen, empty trash, color picker, plain text clipboard, eject disks, brightness (also external displays with `ddcutil`), quit or force quit apps (`quit firefox`, `kill firefox`, "Quit all apps" with a never-quit list) and stop a server on a port (`port 3000`).
- **New note** with `Ctrl+Alt+J`.
- `menew run <id>` runs any of these from a terminal or a custom shortcut (`menew run qa.mic`, `menew run win.left`, `menew run note.new`), for GNOME 45 to 47, which have no GlobalShortcuts portal.

### Fixed

- **Security:** the `.deb` update is now downloaded into a new private temporary folder (mode 0700, checked to belong to you) instead of a predictable one that another user of the computer could have prepared, since that file is then installed as root.
- The data folder `~/.local/share/menew` (clipboard history, images, notes, snippets) is now private to you: folders 0700 and files 0600. Existing folders and `clipboard.db` files are fixed at startup.
- `config.json` is written atomically, so a crash never leaves it half written.
- The default log now keeps warnings and errors of every part of Menew, and notifications are logged by id only, never with the copied text they show.
- GNOME extension: its pending timers are removed when it is disabled, and each copy is logged only at debug level. `install.sh` works from any folder.
- The Portuguese description of the app has its accents back, and the metainfo lists 0.1.0-alpha.2 and says which network requests Menew makes (the optional update check and the currency rate).

### Known limitations

- Double-clicking the .deb needs a recent App Center (Ubuntu 24.04 shipped one that only spins); update it with `sudo snap refresh snap-store` or install with `sudo apt install ./menew_0.1.0-alpha.3_amd64.deb`.
- GNOME on Wayland loads a new extension only at login: the clipboard history on GNOME starts after you log out and back in once.
- Quitting apps sends a signal: Wayland can't ask an app to close its windows.
- Snapping needs KWin or the GNOME extension; X11 sessions without either can't snap.
- Audio devices, brightness, eject, the new shortcuts and the first-run setup were tested only on headless GNOME Shell 46 and KWin 5.27.

### Install

- **Ubuntu 24.04+ / Debian 13 (.deb)**: double-click `menew_0.1.0-alpha.3_amd64.deb`, or `sudo apt install ./menew_0.1.0-alpha.3_amd64.deb`. Then open Menew from the app grid.
- **Any distro (AppImage)**: `chmod +x Menew-0.1.0-alpha.3-x86_64.AppImage && ./Menew-0.1.0-alpha.3-x86_64.AppImage`.
- Check downloads against `SHA256SUMS`.

## 0.1.0-alpha.2

**Early preview for testers.** Screenshots with annotations, text from the screen, QR codes and the system monitor join the command palette, the clipboard history and notes. If you installed 0.1.0-alpha.1, Menew offers this update by itself.

### What is new

- **Screenshots** (`Ctrl+Alt+Shift+S`, `menew capture`, the palette or the tray): capture an area, a window or the whole screen (the system takes the picture through the screenshot portal and shows its own picker), then annotate it with a pen, arrows, rectangles and text, **blur** sensitive data (the pixels are really pixelated), undo, copy, save to your Desktop as `Screenshot <date>.png`, or drag it into another app. The file the portal writes is deleted right after it is read.
- **Copy text from the screen** (`Ctrl+Alt+Shift+T`, `menew capture-text`): needs `tesseract`.
- **QR codes**: read one from the screen (the content is copied, a link is never opened), and show the QR code of the copied text, a link or your Wi-Fi.
- **System monitor** (`menew monitor`, the palette or the tray): CPU with a graph and each core, GPU (AMD), memory with swap and pressure, disk, network speed, battery with time left, and the top processes by CPU and by memory with one-click quit (SIGTERM, then an explicit Force Quit; system and other users' processes are never offered). It samples only while its window is open. Metrics can also go in the tray (`monitor_tray_items` in `config.json`; text in the panel on KDE only, tooltip on GNOME).

### Not there yet

- Pinning a screenshot on the screen, screen recording, scrolling capture and asking about the screen.
- System monitor history, temperatures and fans, battery health and alerts.
- Window management, quick actions, Memory and on-device AI.

### Known limitations

- The screenshot portal and its picker were not tested on a real desktop yet, and neither was dragging a capture out of the editor into another app. Everything was tested only on headless GNOME Shell 46 and KWin 5.27 sessions (Ubuntu 24.04).
- Global shortcuts need the GlobalShortcuts portal (KDE Plasma, GNOME 48+). On GNOME 45 to 47, create custom shortcuts that run `menew toggle`, `menew clipboard`, `menew paste-next`, `menew capture` and `menew capture-text`.
- On GNOME, the clipboard history needs the bundled GNOME Shell extension, and the tray icon needs the AppIndicator extension.
- Pasting into the app you came from needs write access to `/dev/uinput` (optional, see the README); without it Menew copies and tells you to press Ctrl+V.
- Wayland first; X11 is best effort.

### Install

- **Debian / Ubuntu 24.04+ (.deb)**: `sudo apt install ./menew_<version>_amd64.deb`. The GNOME extension is installed but not enabled: run `gnome-extensions enable menew-bridge@menew.web.app` and log in again.
- **Any distro (AppImage)**: `chmod +x Menew-<version>-x86_64.AppImage && ./Menew-<version>-x86_64.AppImage`.
- Check downloads against `SHA256SUMS`.

## 0.1.0-alpha.1

**Early preview for testers.** This is the first build of Menew for Linux, the port of [Menew for Mac](https://github.com/Quost/menew). It has the command palette, the clipboard history and notes; the rest of the core of the Mac app (screenshots, window management, quick actions, system monitor and the Menew window) is still being ported, see [docs/parity.md](https://github.com/Quost/menew-linux/blob/main/docs/parity.md). Please try it on your GNOME or KDE desktop and [report what breaks](https://github.com/Quost/menew-linux/issues/new/choose).

### What works

- **Command palette** (`Ctrl+Alt+Space` or `menew toggle`): apps and Menew actions with your recent picks first, math and unit conversions, currencies (the rate is fetched only when you press Enter), time zones, transforms of the copied text with a live preview, JWT, UUID and Unix timestamps, quick links and web search, emoji and symbols, timers, alarms and a focus timer with the countdown in the tray, and script commands (Raycast headers work).
- **Clipboard history** (`Ctrl+Alt+V` or `menew clipboard`): text, links, images and files with search, filters and a preview; pins; pause for 15 minutes or an hour; smart actions for phones, addresses, e-mails, tracking codes, colors and meeting links; the text inside copied images is found by search (with `tesseract`); snippets with variables; a paste queue with "Paste next" (`Ctrl+Alt+N`). Copies flagged by password managers are never saved.
- **Notes** (`menew notes`): many notes with `#tags`, search and Markdown with checklists. Protected and password notes keep their content in your keyring (GNOME Keyring or KWallet), never in plain files; a copied password stays out of the history and is cleared after 30 seconds.
- **Automatic updates**, like the Mac app: Menew checks once a day (you can switch it off in the tray), shows a dot on the tray icon when a new version is out, and installs it after you confirm. The AppImage replaces itself; the .deb installs through your password prompt. Every update is checked against an Ed25519 signature before anything is installed. Testers on an alpha get the next alphas.
- **Tray icon**, opt-in start at login, and the interface in English, Portuguese, German, Spanish and Chinese.
- No telemetry and no account. The only network requests are the update check (once a day, can be switched off) and the currency rate, when you press Enter on a conversion.

### Known limitations

- Tested so far only on headless GNOME Shell 46 and KWin 5.27 sessions (Ubuntu 24.04). This is the first time it meets real desktops.
- Global shortcuts need the GlobalShortcuts portal (KDE Plasma, GNOME 48+). On GNOME 45 to 47, create custom shortcuts that run `menew toggle`, `menew clipboard` and `menew paste-next`.
- On GNOME, the clipboard history needs the bundled GNOME Shell extension, and the tray icon needs the AppIndicator extension.
- Pasting into the app you came from needs write access to `/dev/uinput` (optional, see the README); without it Menew copies and tells you to press Ctrl+V.
- Opening a protected note asks for your password through polkit only with the .deb (which installs the policy); with the AppImage the keyring unlocked at login is the protection, and the notes window says so.
- Wayland first; X11 is best effort.

### Install

- **Debian 13 / Ubuntu 24.04+ (.deb)**: `sudo apt install ./menew_0.1.0-alpha.1_amd64.deb`. To use the clipboard on GNOME, enable the extension with `gnome-extensions enable menew-bridge@menew.web.app` and log in again.
- **Any x86_64 distribution (AppImage)**: `chmod +x Menew-0.1.0-alpha.1-x86_64.AppImage && ./Menew-0.1.0-alpha.1-x86_64.AppImage`.
- Check the files against `SHA256SUMS`.

