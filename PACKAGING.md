# Packaging

WhatsVoid is built from source in three ways: the Nix flake, the Flatpak
manifest, and Cargo. Each release carries one download, an x86_64 Flatpak;
there are no DEB, RPM, AppImage or AUR packages. People installing it should
read [Install](docs/guide/install.md); this page is for maintaining the
packaging.

## What is in `packaging/`

| Path | What it is |
|---|---|
| `applications/whatsvoid.desktop`, `icons/` | The desktop entry and icons, installed by the flake, the Flatpak and `install-user.sh` |
| `install-user.sh`, `test-install-user.sh` | Installs a Cargo release build under `~/.local` with its desktop entry and icon, and the test for it |
| `flatpak/` | The Flatpak manifests and metainfo, `flathub.sh`, and `test-packaging.py` |
| `release-notes/` | One file per release. Those up to 0.21.3 are upstream ZapFast's, kept for their history |
| `UPDATE_SIGNING.md` | How the in-app updater verifies releases, for when this fork signs its own |

## Nix

`flake.nix` builds the `whatsvoid` package for Linux and provides a development
shell and a Home Manager module (`nix/home-manager.nix`):

```sh
nix build        # result/bin/whatsvoid
nix develop      # the toolchain and libraries for cargo
```

The package wraps the binary with the Wayland, X11 and GL libraries it loads at
run time and installs the desktop entry, the icon and the Omarchy theme hook.
Its test suite is skipped (`doCheck = false`); run the checks in `nix develop`
instead.

## Flatpak

`packaging/flatpak/io.github.lithxzl04.WhatsVoid.yml` builds from source, with
offline Cargo sources generated from the lockfile into `cargo-sources.json`
beside it; [Install](docs/guide/install.md#build-the-flatpak-yourself) has the
commands. The bundle manifest beside it packages an already-built binary that a
release job unpacks into `packaging/flatpak/built/`; this fork has no such job
yet. Both grant Wayland/X11, GPU, audio, network, keyring and tray
access; attachments chosen by the user use portals. No home-directory
permission is granted. `--persist=.local/state` keeps the archive and session
on Flatpak versions without `XDG_STATE_HOME`.

`test-packaging.py` checks that the two manifests grant the same sandbox and
that the metainfo matches the app ID (Python needs `PyYAML`):

```sh
python3 packaging/flatpak/test-packaging.py
```

The keyring entry that holds each archive's key stays under the app's first
ID, `rocks.whatsvoid.WhatsVoid`, so renaming the Flatpak did not cost anyone
their archive. Do not change it in `src/archive/encryption.rs`.

To prepare a pinned Flathub checkout for a tag (Python needs `aiohttp`,
`tomlkit` and `PyYAML`):

```sh
packaging/flatpak/flathub.sh vX.Y.Z /path/to/flathub-checkout
flatpak run org.flatpak.Builder --user --install --install-deps-from=flathub \
  --force-clean build-dir /path/to/flathub-checkout/io.github.lithxzl04.WhatsVoid.yml
```

Flathub needs a public repository, and submission is a separate step the
manifest does not take. A maintainer must submit it by hand:
[Flathub's requirements](https://docs.flathub.org/docs/for-app-authors/requirements#generative-ai-policy)
prohibit AI agents from submitting or writing submission interactions and
require disclosure of generated material. The manifests use the Freedesktop
26.08 runtime.

## Cargo

`cargo install --path .` installs the binary alone. For a launcher entry,
build a release and run the installer script, which writes the binary, icon
and desktop file under `~/.local` (or `$PREFIX`):

```sh
cargo build --release --locked
packaging/install-user.sh
```
