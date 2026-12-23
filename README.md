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
  <a href="#before-you-start">Before you start</a> ·
  <a href="#build-a-server">Build a server</a> ·
  <a href="docs/usage.md">All options</a> ·
  <a href="https://soulshale.org/downloads#builder">Download</a>
</p>

<p align="center">
  <img src="docs/images/done.png" width="420" alt="Soulshale Builder after a finished build, with Open folder and Start server">
</p>

The app builds the [Soulshale](https://github.com/hthoene/soulshale) server from the version you choose and puts it into
your server folder. It can add the [Open Bukkit Layer](https://github.com/hthoene/open-bukkit-layer) for Java plugins.
You need no command line, and the app gets nearly everything it needs by itself.

**Just want to play?** Take the finished server from [soulshale.org/downloads](https://soulshale.org/downloads). The
Builder is for testing a version that is not released yet.

## Before you start

- **Space:** a build needs about 10 GB on your disk.
- **Back up your world.** The app keeps the last *program* as `soulshale.bak`, but it does not back up your world. A
  development version may change a world so that an older version no longer opens it.
- **Linux** needs a C compiler and `make` (`build-essential` or similar). **macOS** and **Windows** may ask once to
  install the build tools of Apple or Microsoft.

## Build a server

1. Download the zip for your system from
   **[soulshale.org/downloads](https://soulshale.org/downloads#builder)** and unpack it.

   | System | File |
   |---|---|
   | Windows 10/11 | `soulshale-builder-windows-x86_64.zip` |
   | Linux (x86_64) | `soulshale-builder-linux-x86_64.zip` |
   | macOS (Apple silicon) | `soulshale-builder-macos-aarch64.zip` |
   | macOS (Intel) | `soulshale-builder-macos-x86_64.zip` |

2. Start `soulshale-builder`. On macOS, right-click it and choose Open the first time.
3. **Version:** keep `dev` for the newest development version, or choose another branch.
4. **Server folder:** choose the folder. The app makes it if it does not exist.
5. **Bukkit layer:** turn it on if you use Java plugins.
6. Press **Build**. The first build takes a while. Later ones are faster, because only what changed is built again.
7. Press **Start server**.

**It worked when** the window looks like the picture above. If a build fails, your server folder stays as it was, and
**Copy log** copies the details for a [report](https://github.com/hthoene/soulshale-builder/issues).

Commits, tags, build types, forks and what the app installs: [docs/usage.md](docs/usage.md).

## Build the app from source

With [Rust](https://rustup.rs): `cargo build --release`. The app is then `target/release/soulshale-builder`. The checks
are in [`check.yml`](.github/workflows/check.yml). Releases, signing and how to check a download:
[docs/releases.md](docs/releases.md).

## License

Apache License 2.0, see [LICENSE](LICENSE) and [NOTICE](NOTICE). The app's font is Mona Sans (SIL Open
Font License 1.1, [assets/MonaSans-OFL.txt](assets/MonaSans-OFL.txt)). Security problems:
[SECURITY.md](SECURITY.md).
