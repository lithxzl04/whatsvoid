<p align="center">
  <img src="docs/assets/images/logo.svg" alt="WhatsVoid logo" width="88" height="88">
</p>

<h1 align="center">WhatsVoid</h1>

<p align="center"><strong>WhatsApp, native and fast.</strong><br>A lightweight WhatsApp app for Linux.</p>

<p align="center">
  <a href="#install"><strong>Install</strong></a> ·
  <a href="docs/guide/getting-started.md">Getting started</a> ·
  <a href="docs/README.md">Documentation</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

<p align="center">
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Built_with-Rust-00a884" alt="Built with Rust"></a>
  <a href="#install"><img src="https://img.shields.io/badge/Linux-24292f" alt="Linux"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-00a884" alt="MIT license"></a>
  <a href="https://github.com/crmne/zapfast"><img src="https://img.shields.io/badge/fork_of-ZapFast-00a884" alt="Fork of ZapFast"></a>
</p>

> **This is a fork.** WhatsVoid is a Linux-only fork of
> [ZapFast](https://github.com/crmne/zapfast) by Carmine Paolino, MIT licensed.
> It started from ZapFast 0.21.3, carries fixes from upstream, and adds
> features of its own, such as WhatsApp Status. It keeps its own folders and
> keyring entry, so the two apps install side by side.

WhatsVoid is a WhatsApp client written in Rust with
[egui](https://www.egui.rs) and [fastframe](https://fastframe.dev), the
framework behind a family of native desktop apps. It links to your phone as a
companion device through
[whatsapp-rust](https://github.com/oxidezap/whatsapp-rust) and has no browser
engine. In upstream ZapFast's Linux test, it opened in under a second and used
about 200 MB of idle RAM, against 1.13 GB for WhatsApp Web.
[See the measurements](docs/reference/benchmarks.md).

The interface is available in English, Chinese (Simplified and Traditional),
Dutch, French, German, Indonesian, Italian, Portuguese (Brazil), Russian,
Spanish, and Turkish.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/screenshot-light.png">
  <img src="docs/screenshot.png" alt="WhatsVoid showing a conversation with an attachment, voice messages, reactions, a quoted reply, and a link preview">
</picture>

<details>
<summary><strong>Watch ZapFast's launch film</strong> (the app before the fork)</summary>

https://github.com/user-attachments/assets/2bf86b54-45fc-4add-8de7-c426c3cdad9b

</details>

[Features](#your-chats-on-your-desktop) · [Install](#install) · [Link your phone](#link-your-phone) · [Help](#guides-and-help)

## Your chats, on your desktop

| Feature | What you can do |
|---|---|
| **Messages** | Send formatted text, replies, edits, reactions, forwards, pictures, files, stickers, GIFs, polls, and voice messages. |
| **Calls** | Place and answer voice and video calls, and see every call on the Calls page. Group calls work as an experiment. |
| **Status, communities and channels** | View, post and reply to status updates, browse your communities and join their groups, and read the channels you follow. |
| **Pictures** | Crop a picture, draw on it, or add text before you send it, or take a new photo with your camera. |
| **Media in the chat** | Play voice messages, videos, round video messages, GIFs, and animated stickers in place. |
| **Your history** | Keep your chats in an encrypted archive on this computer, fetch older messages from your phone as you scroll, and export locally saved chat history as text or a ZIP with downloaded attachments. |
| **Several numbers** | Link more than one WhatsApp number and switch between them in one window. |
| **Desktop controls** | Use keyboard shortcuts, select and copy text across messages, and stay linked in the tray with notifications. |
| **Themes** | Choose light, dark, system appearance, or custom colours. On Omarchy, follow your desktop theme. |
| **Privacy** | Hide locked chats behind a code, or the whole window behind an app lock. Nothing goes to a server of ours. |

## Install

| Platform | Installation |
|---|---|
| **Flatpak (x86_64)** | Download the `.flatpak` file from the [latest release](https://github.com/lithxzl04/whatsvoid/releases/latest), then run `flatpak install --user` with its name. It fetches the Freedesktop runtime from Flathub if you don't have it yet. |
| **Nix / NixOS** | `nix run github:lithxzl04/whatsvoid` to try it, or `nix profile add github:lithxzl04/whatsvoid` to install it with its desktop entry and icon. There is a [Home Manager module](docs/guide/install.md#nix-and-nixos) too. |
| **Other Linux** | Build from source. In a clone, run `cargo build --release --locked`, then `packaging/install-user.sh` to add it to your launcher. [Install](docs/guide/install.md#from-source-with-cargo) lists the libraries it needs. |
| **macOS / Windows** | Not supported. [ZapFast's releases](https://github.com/crmne/zapfast/releases) have builds of the original app. |

WhatsVoid does not check for updates by default. Watch this repository's
releases to hear about new versions.

## Link your phone

1. Open WhatsVoid. It shows a QR code.
2. On your phone, open WhatsApp, then **Settings**, **Linked devices**,
   **Link a device**, and scan the code. Or click **Link with phone number**
   and enter the eight-character code on your phone.
3. Your recent chats arrive from the phone. Older messages follow as you
   scroll up.

The link survives restarts, and your phone does not need to stay online to
read what WhatsVoid has already stored. See
[Getting started](docs/guide/getting-started.md) for the full walkthrough and
[How it links](docs/reference/how-it-links.md) for the details.

## Guides and help

The manual is in this repository: start at the
**[documentation home](docs/README.md)**, which lists every page.

| You want to… | Read |
|---|---|
| Know what WhatsVoid does and does not do yet | [What is WhatsVoid?](docs/guide/what-is-whatsvoid.md) |
| Install with Flatpak, Nix, or Cargo | [Install](docs/guide/install.md) |
| Link your phone and load your history | [Getting started](docs/guide/getting-started.md) |
| Learn messages, stickers, polls, calls, and shortcuts | [Using WhatsVoid](docs/README.md#using-whatsvoid) |
| Find settings, stored files, encryption, the app lock, and updates | [Settings and files](docs/reference/settings-and-files.md) |
| Make your own theme | [Making a theme](docs/reference/themes.md) |
| Understand what stays on this computer | [How it links](docs/reference/how-it-links.md) |
| Understand account risk | [Account safety](docs/guide/what-is-whatsvoid.md#account-safety) |
| Report a bug or propose a feature | Read [Contributing](CONTRIBUTING.md), then use the [issue forms](https://github.com/lithxzl04/whatsvoid/issues/new/choose). |

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening an issue or pull
request. To look at the interface without a WhatsApp account, run:

```sh
cargo run --features demo -- --demo
```

[AGENTS.md](AGENTS.md) describes the architecture, [DEMO.md](DEMO.md) the
demo pages, screenshots, and recorded tours, and
[PACKAGING.md](PACKAGING.md) releases and packages.

Native notifications use Fastframe on Linux. WhatsVoid keeps
its account/chat routing, privacy settings, notification limits and sound
previews. Clicks open the announced message; reading a chat withdraws its
tracked notifications. OS permissions and notification presentation still apply.


## Acknowledgements

WhatsVoid uses [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust),
[egui](https://www.egui.rs), [fastframe](https://fastframe.dev), the
[Inter](https://rsms.me/inter/) typeface and Noto Color Emoji (OFL), and
[Lucide](https://lucide.dev) icons (ISC), also used for the chat wallpaper
doodles. The notification sounds are [Pidgin](https://pidgin.im)'s, under the
GPL-2.0 (see `assets/sounds/`).

WhatsVoid is an unofficial client and is not affiliated with WhatsApp or Meta.
Using an unofficial client may be against WhatsApp's terms of service and
could get an account suspended. Use it at your own risk. WhatsApp is a
trademark of WhatsApp LLC.

Licensed under the [MIT License](LICENSE).
