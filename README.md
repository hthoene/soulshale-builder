<p align="center">
  <img src="https://raw.githubusercontent.com/hthoene/soulshale/dev/docs/assets/logo.svg" width="96" alt="Soulshale logo">
</p>

<h1 align="center">Soulshale Builder</h1>

<p align="center">
  <b>Any Soulshale version in your server folder, in a few clicks.</b><br>
  A small app for Windows, Linux and macOS for server owners who want to try a new version.
</p>

<p align="center">
  <a href="https://github.com/hthoene/soulshale-builder/actions/workflows/check.yml?query=branch%3Amain"><img src="https://img.shields.io/github/actions/workflow/status/hthoene/soulshale-builder/check.yml?branch=main&label=check&logo=github" alt="Check status on main"></a>
  <a href="https://github.com/hthoene/soulshale-builder/releases/latest"><img src="https://img.shields.io/github/v/release/hthoene/soulshale-builder?sort=semver&label=release" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/hthoene/soulshale-builder?color=blue" alt="License: Apache 2.0"></a>
</p>

<p align="center">
  <a href="https://github.com/hthoene/soulshale"><img src="https://img.shields.io/badge/server-Soulshale-e2ac3f" alt="Soulshale"></a>
  <a href="https://docs.soulshale.org"><img src="https://img.shields.io/badge/docs-docs.soulshale.org-e2ac3f" alt="Documentation"></a>
  <a href="https://discord.soulshale.org"><img src="https://img.shields.io/badge/Discord-join-5865f2?logo=discord&logoColor=white" alt="Discord"></a>
</p>

<p align="center">
  <a href="#features">Features</a> ·
  <a href="#download">Download</a> ·
  <a href="#usage">Usage</a> ·
  <a href="#building-from-source">Building</a> ·
  <a href="#license">License</a> ·
  <a href="https://github.com/hthoene/soulshale-builder/releases/latest">Downloads</a>
</p>

<p align="center">
  <img src="docs/images/start.png" width="210" alt="The start view: version, server folder, Bukkit layer and build type">
  <img src="docs/images/version.png" width="210" alt="Choosing the version: the branches of the repository, with search">
  <img src="docs/images/build.png" width="210" alt="A running build: the steps Source, Setup, Server, Layer and Install">
  <img src="docs/images/done.png" width="210" alt="A finished build with Open folder and Start server">
</p>

It builds the [Soulshale](https://github.com/hthoene/soulshale) server you choose, the newest
development version or any other, straight into your server folder, and adds the
[Open Bukkit Layer](https://github.com/hthoene/open-bukkit-layer) for Paper and Spigot plugins if
you want it. No command line, no setup: the app fetches everything it needs by itself.

## Features

- **Any version** of Soulshale: the newest development version or any branch, commit or tag.
- **Plugins included:** the Open Bukkit Layer that fits the chosen version, with one switch.
- **Nothing to install by hand:** the app sets up the tools for the build on its own.
- **Your server stays safe:** the folder is only changed after everything built, and the previous
  version is kept as a backup.
- **Faster the second time:** a rebuild only compiles what changed.
- **Signed** for Windows, with checksums for every download.

## Download

Download the zip for your system from the
[newest release](https://github.com/hthoene/soulshale-builder/releases/latest) (also on
[soulshale.org/downloads](https://soulshale.org/downloads#builder)):

| System | File |
|---|---|
| Windows 10/11 | `soulshale-builder-windows-x86_64.zip` |
| Linux (x86_64) | `soulshale-builder-linux-x86_64.zip` |
| macOS (Apple silicon) | `soulshale-builder-macos-aarch64.zip` |
| macOS (Intel) | `soulshale-builder-macos-x86_64.zip` |

Unpack it and start `soulshale-builder` (`soulshale-builder.exe` on Windows); there is nothing to
install. On macOS, open it the first time with right-click > Open.

## Usage

1. **Version:** keep `dev` for the newest development version, or pick another branch.
2. **Server folder:** choose where your server goes (it is created if missing).
3. **Bukkit layer:** switch it on if you use Paper or Spigot plugins.
4. Press **Build** and wait; the first build takes a while, later ones are faster.
5. Press **Start server**. That's it.

Every option explained, forks and what the app sets up: [docs/usage.md](docs/usage.md).

## Building from source

With [Rust](https://rustup.rs): `cargo build --release`; the app is then
`target/release/soulshale-builder`. CI checks `cargo fmt --check`,
`cargo clippy --locked --all-targets -- -D warnings` (also with
`--target x86_64-pc-windows-gnu`), `cargo test --locked` and
`cargo deny --locked --all-features check`. Releases, code signing and how to verify a download:
[docs/releases.md](docs/releases.md).

## License

Apache License 2.0, see [LICENSE](LICENSE) and [NOTICE](NOTICE). The app's font is Inter (SIL Open
Font License 1.1, [assets/Inter-LICENSE.txt](assets/Inter-LICENSE.txt)). Security problems:
[SECURITY.md](SECURITY.md).
