# Cross-platform parity plan

The Mac is the specification: every Mac feature belongs in [parity.md](parity.md). Each row has a permanent ID shared with the Windows port; published IDs never change or get reused. Run `python3 scripts/parity-check.py` when the map changes. It checks all Swift targets against the map.

Linux `docs/*-spec.md` files are the cross-platform contract. Windows ports their test vectors to xUnit; Linux stays one phase ahead. Keep `notes.json` (dates in seconds since 2001), `snippets.json`, `.menew` backups and `.menewsecret` files interoperable. Test with files produced by Mac demo mode.

A feature is done when it has code, test vectors, five languages, its parity row, README and CHANGELOG updates, and evidence from a real desktop. Headless tests alone do not establish shortcuts, portals, paste or polkit behavior.

Local AI is proposed: Ollama or LM Studio on 127.0.0.1, off when absent, whisper.cpp for transcription and Bergamot for offline translation. Nothing leaves the machine. The maintainer has not chosen the backend yet.

## Release tiers

- **R1, core:** full palette; clipboard images, OCR, paste queue, smart actions and snippets; protected and password notes; screenshots with editor, OCR and QR; window snapping; quick actions; monitor with top processes; tray popover Now/Actions, Menew window, settings, welcome, languages and updates.
- **R2, everyday parity:** start with AI agents (sessions, plan limits and usage from `~/.claude`, `~/.codex` and other local tool logs), MCP (`menew --mcp` and optional HTTP on 127.0.0.1), and Secret Share (X25519, AES-GCM, PBKDF2 600,000 rounds and Mac-compatible `.menewsecret`). Follow with smart search, typing expansion, screenshot pinning, screen recording, scrolling capture, shelf, image and PDF tools; full monitoring including 24-hour, 7-day and 30-day history, alerts and custom rules, temperatures, battery health and wear, Wi-Fi, internet and speed test, device batteries, startup items, cleanup, uninstaller, screen time, slow-computer diagnosis, runaway apps and system report; presentation and cleaning modes, profiles, automations, next meeting, favorites, `.menew` backup, reminders, MPRIS now playing and world clocks beyond R1.
- **R3, AI and depth:** Memory capture, OCR, questions, graph and automatic sources; recordings and minutes, captions, Ask AI, natural-language commands, rewrite selected text, translation, file organization, screen questions, transcription, note summaries and to-dos, background removal and Live Text.

## Changes of form and no equivalent

| Mac feature | Linux direction | Status |
|---|---|---|
| Notch | Notifications and tray; no notch as such | ❌ |
| Widgets | KDE plasmoid may be evaluated later | ❌ |
| Siri, Shortcuts, Spotlight | D-Bus actions, GNOME Shell search provider, KRunner | 🔁 |
| Focus filters | Desktop Do Not Disturb | 🔁 |
| Menu bar hider | Desktop manages the tray | ❌ |
| Continuity Camera | KDE Connect may be evaluated later | ❌ |
| Liquid Glass | libadwaita styling | 🔁 |
| Typing expansion | Unavailable on Wayland without an input method; evaluate an IBus engine | ❌ on Wayland |
| Scrolling capture | Unavailable on Wayland | ❌ on Wayland |

## Linux phases

| Phase | Scope | Status |
|---|---|---|
| L0 | Parity IDs, missing features, plan and checker | This PR |
| L1 | Close R1: tray Now/Actions, `AdwNavigationSplitView` Menew window, world clocks card and editor, quick links editor, module switches and shortcut selection. Salvage `feat/release-1-parity` tray `shell.rs` and `scripts/desktop-test/r1-checks.sh`. | Planned |
| L2 | Real-desktop campaign on Ubuntu 24.04 GNOME and Fedora KDE Plasma 6, on real machines or VMs pending maintainer choice. Check portal shortcuts, screenshot picker, uinput paste, Paste next while hidden, polkit, editor drag-out, audio devices, brightness, eject and snapping shortcuts; fix failures. | Planned |
| L3 | v1.0.0: .deb and AppImage, no Flatpak because its sandbox breaks most features; screenshots with fake data, /linux site texts and CHANGELOG. | Planned |
| L4 | R2 starting with agents, MCP and Secret Share; full monitor, shelf and tools, screen recording via ScreenCast portal and PipeWire, profiles, automations, next meeting via Evolution Data Server or Akonadi, and backup. | Planned |
| L5 | R3 local AI: Memory using portal, Tesseract and SQLite FTS; recordings using PipeWire, whisper.cpp and Ollama; captions, rewrite and translation. | Planned |

L1 is split into PRs: popover and focus options; Menew window; settings editors and module switches. Each L1 PR ticks its parity rows by ID.

## Workflow and decisions

Use agent-relay: Claude Opus plans and reviews, Codex or Sonnet executes, and the orchestrator reruns every check. Make one PR per phase or coherent block.

Pending maintainer decisions: L2 test desktops (VMs or a spare machine), local AI backend, and the final list of ❌ and 🔁 rows.
