# Install

WhatsVoid runs on Linux. This fork publishes no prebuilt binaries yet, so you
build it from source. A recent stable [Rust](https://rustup.rs) toolchain and
the system libraries listed at the end are all you need.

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

## Arch Linux

Build the latest commit from the
[AUR](https://aur.archlinux.org/packages/whatsvoid-git):

```sh
yay -S whatsvoid-git
```

## Any distribution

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
