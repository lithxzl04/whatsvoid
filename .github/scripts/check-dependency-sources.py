#!/usr/bin/env python3
"""Fails when a dependency comes from a source the maintainer has not approved.

Crates come from crates.io. A git dependency or a [patch] entry may only name
a repository under https://github.com/crmne/ or the explicitly approved upstream
https://github.com/oxidezap/whatsapp-rust. The group-send backport below is the
only temporary exception. Adding or changing a dependency still needs the
maintainer's approval (CONTRIBUTING.md, "Design principles"). This reads every
tracked Cargo.toml, Cargo.lock and .cargo/config.toml.
"""

import os
import subprocess
import sys
import tomllib
from pathlib import Path
from urllib.parse import urlsplit

CRATES_IO = {
    "registry+https://github.com/rust-lang/crates.io-index",
    "sparse+https://index.crates.io/",
}
# Remove with the group-send backport when switching back to upstream.
BACKPORT = "https://github.com/lithxzl04/whatsapp-rust"
BACKPORT_REV = "2a618f86bccbe149549be2bb021214a67cfd0b54"
BACKPORT_LOCK = f"git+{BACKPORT}?rev={BACKPORT_REV}#{BACKPORT_REV}"
MANIFESTS = ("/Cargo.toml", "/Cargo.lock", "/.cargo/config.toml", "/.cargo/config")


def allowed_git_source(url):
    """True for maintainer repositories and the approved WhatsApp upstream."""
    parts = urlsplit(url)
    segments = parts.path.strip("/").removesuffix(".git").split("/")
    return (
        parts.scheme == "https"
        and parts.netloc == "github.com"
        and len(segments) == 2
        and (segments[0] == "crmne" or segments == ["oxidezap", "whatsapp-rust"])
        and segments[1] not in ("", ".", "..")
        and "%" not in parts.path
    )


def git_urls(value, table=()):
    """Yields (table, url, revision) for every git key in a parsed manifest."""
    if isinstance(value, dict):
        for key, item in value.items():
            if key == "git" and isinstance(item, str):
                yield ".".join(table), item, value.get("rev")
            else:
                yield from git_urls(item, (*table, key))
    elif isinstance(value, list):
        for item in value:
            yield from git_urls(item, table)


def replacements(data):
    """Yields (section, crate, spec) for every [patch] and [replace] entry."""
    for entries in data.get("patch", {}).values():
        for crate, spec in entries.items():
            yield "patch", crate, spec
    for crate, spec in data.get("replace", {}).items():
        yield "replace", crate, spec


def problems(files):
    """Returns (path, message) for every disallowed source in {path: TOML text}."""
    found = []
    for path, text in sorted(files.items()):
        data = tomllib.loads(text)
        if path.endswith("Cargo.lock"):
            for package in data.get("package", []):
                source = package.get("source")
                if not source or source in CRATES_IO or source == BACKPORT_LOCK:
                    continue
                if not (source.startswith("git+") and allowed_git_source(source[4:])):
                    found.append((path, f"{package['name']} comes from {source}"))
            continue
        for table, url, rev in git_urls(data):
            if url == BACKPORT and rev == BACKPORT_REV:
                continue
            if not allowed_git_source(url):
                found.append((path, f"{table} points at {url}"))
        for section, crate, spec in replacements(data):
            if not (isinstance(spec, dict) and "git" in spec):
                found.append((path, f"[{section}] {crate} must name an approved git repository; see CONTRIBUTING.md"))
        for section in ("source", "registries"):
            if section in data:
                found.append((path, f"[{section}] adds a crate source besides crates.io"))
    return found


def tracked_manifests(root):
    listing = subprocess.run(["git", "ls-files", "-z"], cwd=root, check=True, capture_output=True, text=True).stdout
    paths = [path for path in listing.split("\0") if f"/{path}".endswith(MANIFESTS)]
    return {path: (root / path).read_text() for path in paths if (root / path).is_file()}


def main():
    found = problems(tracked_manifests(Path(__file__).resolve().parents[2]))
    for path, message in found:
        print(f"::error file={path}::{message}" if os.environ.get("GITHUB_ACTIONS") else f"{path}: {message}")
    if found:
        print(
            "Dependencies come from crates.io, repositories under https://github.com/crmne/, "
            "or the approved upstream https://github.com/oxidezap/whatsapp-rust. "
            f"The temporary backport {BACKPORT} requires rev {BACKPORT_REV}. "
            "Send a dependency fix upstream and ask the maintainer to carry it; see CONTRIBUTING.md, Design principles."
        )
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
