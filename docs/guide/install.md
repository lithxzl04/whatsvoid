# Install

WhatsVoid runs on Linux. Each release has a ready-made Flatpak for x86_64;
with Nix or Cargo, or on another architecture, you build it yourself.

| Way | Good for |
|---|---|
| [Nix and NixOS](#nix-and-nixos) | Nix users: one command, and updates come with the flake |
| [Flatpak](#flatpak) | Any distribution: a download for x86_64, or built from your checkout. Sandboxed, with its own data folder |
| [From source with Cargo](#from-source-with-cargo) | Any distribution, with a Rust toolchain and the [system libraries](#system-libraries) |

## Nix and NixOS

With [Nix](https://nixos.org), build and run straight from the flake:

```sh
nix run github:lithxzl04/whatsvoid        # run once
nix profile add github:lithxzl04/whatsvoid # install on your PATH
```

NixOS configurations can add the repository as a flake input and include
`inputs.whatsvoid.packages.${pkgs.system}.default` in
`environment.systemPackages`.

With [Home Manager](https://github.com/nix-community/home-manager), the
flake's module installs WhatsVoid and declares its settings:

```nix
imports = [ inputs.whatsvoid.homeManagerModules.default ];

programs.whatsvoid = {
  enable = true;
  settings = {
    check_for_updates = false;
    message_sound = "none";
  };
};
```

`settings` takes the keys of `settings.json` (see
[Settings & Files](../reference/settings-and-files.md)). They are merged into the file on
every activation, so the window size, recent emoji, and lock verifiers the app
keeps there are left alone. A declared key that is changed in the app is reset
on the next activation. Per-account preferences such as read receipts and
notifications live in each account's own file and cannot be declared here.
Restart WhatsVoid after activating: it reads the file at
start, and its next save writes back the values it already had.

Values in `settings` are copied to the Nix store, which every user on the
computer can read, so keep secrets such as proxy credentials or a GIPHY key
out of it. Either set them in the app and leave them undeclared, or name a
file for each key in `secretFiles`, for example one that sops-nix or agenix
decrypts. The module reads those files when it activates:

```nix
programs.whatsvoid.secretFiles.proxy = config.sops.secrets.whatsvoid-proxy.path;
```

## Flatpak

Download the `.flatpak` file from the
[latest release](https://github.com/lithxzl04/whatsvoid/releases/latest), then
install and run it, with the version you downloaded in place of `X.Y.Z`:

```sh
flatpak install --user whatsvoid-X.Y.Z-x86_64.flatpak
flatpak run io.github.lithxzl04.WhatsVoid
```

It fetches the Freedesktop 26.08 runtime from Flathub if you don't have it yet.
WhatsVoid itself is not on Flathub, so Flatpak does not update it for you: see
[Updates](../reference/settings-and-files.md#updates).

The Flatpak keeps its session, archive and settings under
`~/.var/app/io.github.lithxzl04.WhatsVoid/`, apart from a Nix or Cargo install,
so it links to your phone as a device of its own. It may read only the files you
pick in the file chooser, and it reaches the keyring, notifications, the tray,
sound, the network, and your camera.

### Build the Flatpak yourself

The manifest in `packaging/flatpak/` builds WhatsVoid from your checkout inside
the Freedesktop SDK, so the build needs nothing from your distribution but
Flatpak itself. Install the builder once, from Flathub:

```sh
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak install --user flathub org.flatpak.Builder
```

The build is offline, so first list every crate `Cargo.lock` names. From the
repository root, with Python's `aiohttp` and `tomlkit` installed:

```sh
curl -L -o /tmp/flatpak-cargo-generator.py \
  https://raw.githubusercontent.com/flatpak/flatpak-builder-tools/de2225a6dee4818c1339b3cdbf29f90c471fcb7e/cargo/flatpak-cargo-generator.py
python3 /tmp/flatpak-cargo-generator.py Cargo.lock -o packaging/flatpak/cargo-sources.json
```

Then build, install and run it:

```sh
flatpak run org.flatpak.Builder --user --install --install-deps-from=flathub \
  --force-clean build-dir packaging/flatpak/io.github.lithxzl04.WhatsVoid.yml
flatpak run io.github.lithxzl04.WhatsVoid
```

The first build downloads the SDK and its Rust and LLVM extensions and compiles
everything, which takes a while. Run the generator again whenever `Cargo.lock`
changes.

## From source with Cargo

Clone the repository and install the binary with Cargo:

```sh
git clone https://github.com/lithxzl04/whatsvoid whatsvoid
cd whatsvoid
cargo install --path .
```

On Linux, `cargo install` puts `whatsvoid` on your `PATH` but adds no launcher
entry. For a desktop launcher with the icon, build a release and run the
installer script, which writes the binary, icon, and desktop file under
`~/.local`:

```sh
cargo build --release --locked
packaging/install-user.sh
```

See [Getting started](getting-started.md) for the full walkthrough.

## System libraries

WhatsVoid needs a C/C++ toolchain, CMake, and Perl to build (for the bundled
OpenSSL, libopus, and the H.264 decoder), plus egui's development libraries,
ALSA, and PipeWire with clang. It runs against glibc 2.36 or newer, the
standard egui libraries, ALSA, and libpipewire 0.3.53 or newer: `libglvnd`,
`libxkbcommon`, `wayland`, `libx11`, `alsa-lib`, and `libpipewire` (on Debian
or Ubuntu: `libasound2t64`, `libpipewire-0.3-0t64`, `libgl1`, `libxkbcommon0`,
`libwayland-client0`). Sound goes to PipeWire itself, else to PulseAudio, else
to ALSA. Emoji come from the desktop's colour emoji font when one is installed
(`noto-fonts-emoji`, `fonts-noto-color-emoji` on Debian), else from the copy
WhatsVoid bundles. The file picker uses `xdg-desktop-portal`.

---

← [What is WhatsVoid?](what-is-whatsvoid.md) · [Docs home](../README.md) · [Getting started](getting-started.md) →
