# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

(Tauri desktop app: the UI is HTML/CSS/JS rendered in the system webview on Windows and macOS. Native window chrome and a system tray icon come from Tauri.)

## Stack

Rust engine (`systemshare` crate) + Tauri 2 shell in `app/`, UI in plain static HTML/CSS/JS (no frontend build step).

## Users

The general public: anyone who wants one folder kept identical across two computers, typically a Windows PC and a Mac, without a cloud account. Many are not technical, so terms like IP address, port and pairing password must be explained in plain language at the point of use.

## Product Purpose

System Share keeps a folder identical on two computers, directly over the network. Success means the user sets it up once and then forgets it: files edited on one machine appear on the other within seconds, nothing is lost, and conflicts are kept as visible copies instead of being silently overwritten.

## Positioning

Direct device-to-device sync with no cloud and no account: the files never pass through a third-party server. Encrypted end to end (Noise protocol, key derived from a shared password). Only the changed pieces of a file travel, so editing or renaming large files is cheap.

## Operating Context

- One machine is the "server" (waits for connections); the other is the "client" (connects to the server's address). Both use the same pairing password.
- Daily use is tray-first: configured once, then runs hidden near the clock. The window opens only to check status or change settings.
- Typical setup moment: the user has both computers in front of them and copies the address shown on one into the other.

## Capabilities and Constraints

- Two-way sync, deletions propagate, conflicts become `name (conflito <id> <date>).ext` copies, overwritten/deleted files go to `.systemshare/lixeira/`.
- Instant sync via filesystem watcher plus server change notifications; periodic safety check.
- Currently LAN/direct address only (no relay, no automatic discovery), exactly two computers, no compression.
- Pairing password strength is the security boundary; minimum 8 characters.
- Interface languages: Portuguese (Brazil) and English, selectable.

## Evidence on Hand

None yet: no users, testimonials, benchmarks or logos. Do not invent any.

## Product Principles

1. Set up once, then invisible: the tray icon is the main surface, the window is for checking and fixing.
2. Never lose a file: every destructive action is recoverable and conflicts are shown, not resolved silently.
3. Plain language over jargon: explain network terms where the user meets them.
4. Honest status: always show whether the folder is actually in sync, waiting, or failing, and why.

## Accessibility & Inclusion

Bilingual (pt-BR/en). Status must not rely on color alone (text label always present). Keyboard-operable forms.
