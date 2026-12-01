# WhatsVoid documentation

WhatsVoid is a native WhatsApp client for Linux, written in Rust. It links to
your phone as a companion device, keeps your chats in an encrypted archive on
this computer, and runs without a browser engine.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot.png">
  <img src="screenshot-light.png" alt="WhatsVoid showing a conversation with an attachment, voice messages, reactions, a quoted reply, and a link preview" width="900">
</picture>

New here? Read the three pages under **Start here** in order.

## Start here

| Page | What it covers |
|---|---|
| [What is WhatsVoid?](guide/what-is-whatsvoid.md) | What it does, what it does not do yet, and the risk to your account |
| [Install](guide/install.md) | Nix and NixOS, Flatpak, or building with Cargo, and the libraries it needs |
| [Getting started](guide/getting-started.md) | Linking your phone, loading message history, and a first message |

## Using WhatsVoid

| Page | What it covers |
|---|---|
| [Messages](guide/messages.md) | Writing and formatting, replies and mentions, selecting, starring, pinning, copying, and links |
| [Stickers, attachments and media](guide/media.md) | Stickers, files and pictures, locations, videos and photos, voice messages |
| [Polls and interactive messages](guide/polls-and-interactive-messages.md) | Polls, and business buttons, lists and carousels |
| [Chats, labels and locked chats](guide/chats.md) | The chat list and its filters, archiving and deleting chats, labels, and locked chats |
| [Calls](guide/calls.md) | Voice and video calls, devices, and group calls |
| [Status](guide/status.md) | Viewing, posting, muting and privacy for status updates |
| [Communities](guide/communities.md) | The Communities tab, announcements, and community groups |
| [Notifications and the tray](guide/notifications.md) | Running in the background, the tray icon, and notifications |
| [Screen readers](guide/accessibility.md) | Using WhatsVoid with a screen reader and the keyboard |

## Reference

| Page | What it covers |
|---|---|
| [Settings and files](reference/settings-and-files.md) | Every setting, where files are stored, archive encryption, the app lock, updates, and logs |
| [Making a theme](reference/themes.md) | Writing your own colour theme |
| [How it links](reference/how-it-links.md) | How WhatsVoid connects to WhatsApp and what stays on this computer |
| [Benchmarks](reference/benchmarks.md) | Upstream ZapFast's memory and startup measurements |
| [Packaging](reference/packaging.md) | How release packages are defined |

## For contributors

- [Contributing](../CONTRIBUTING.md): issues, pull requests, and building for development
- [AGENTS.md](../AGENTS.md): how the code is laid out and the rules it follows
- [DEMO.md](../DEMO.md): running the interface without a WhatsApp account
- [PACKAGING.md](../PACKAGING.md): packaging and the release process
- [Interactive message actions](interactive-message-actions.md): what WhatsVoid sends when you tap a business button or list

## Help and bugs

Found a problem or a page that is wrong? Open an
[issue](https://github.com/lithxzl04/whatsvoid/issues/new/choose).

This manual started as upstream [ZapFast](https://github.com/crmne/zapfast)'s
and has been adapted for WhatsVoid.
