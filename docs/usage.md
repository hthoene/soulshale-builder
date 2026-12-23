# Using Soulshale Builder in detail

The [README](../README.md) has the short version. This page explains every option.

## Options and steps

1. **Version**: the branch, picked from the repository's branches (with search); `dev` is
   preselected. Under *More options* a commit or tag can be entered; empty means the branch's
   newest commit.
2. **Server folder**: where the server goes, typed or picked with *Choose*. It is created if
   missing.
3. **Bukkit layer** (optional): the Open Bukkit Layer goes into `plugins/openbukkit/` of the
   folder. By default (*Matching*) it is the layer that fits the chosen version: for a release
   (a `v…` tag, or the newest commit of `main` or a `release/…` branch) the layer release it
   pins (`crates/soulshale-plugin-bridge/openbukkit.txt`, the release the server's own
   auto-setup would install), downloaded and checked against the pinned SHA-256, or built from
   its tag if the release has no archive for the machine. For any other version (the pin is
   renewed only at a release, so on `dev` the pinned layer is older than the core) it is the
   layer's branch of the same name if it has one, else its `main`, built from source, at its
   newest commit whose plugin ABI the server has: the layer pins `soulshale-abi` by a server
   commit (`openbukkit-jvm/Cargo.toml`), and a server whose history holds that commit offers
   that ABI. If none of the recent layer commits fits, the run stops before building; if GitHub
   cannot be asked, the newest commit is taken and the log says so. Both commits are fixed
   when the run starts, and the result names them ("dev@abc1234 with layer main@def5678").
   *More options* forces *Release x.y.z* (a red line warns when it is older than the server),
   *Latest main* or, if the layer has it, *Branch <name>*, none checked against the server.
   Building from source needs a JDK and bash, which the app sets up. The layer's `config.toml`, its Java runtime,
   downloaded libraries and plugin data stay; its own files are replaced.
4. **Build**: *Release* (as the published builds, slowest to build), *Fast* (the
   `release-fast` profile: nearly as fast, a fraction of the build time) or *Debug*.
5. **Build** starts. The steps are Source, Setup, Server, Layer and Install; *Details* shows
   the log of the tools. The server folder is only touched in the last step, after everything
   built: `soulshale` (`soulshale.exe`) is replaced, the one before is kept as `soulshale.bak`
   (`soulshale.bak.exe`) unless *Keep the previous version* is off. A failed or cancelled run
   leaves the folder as it was.

   The time left comes from earlier builds: the app keeps the last five successful builds per
   build type, clean ones and warm ones (most already compiled) apart, and uses their median.
   Failed and cancelled runs are not counted. Without such a build the window says *First build*
   instead of a time, as the speed of the machine is not known yet.

When it is done, *Open folder* and *Start server* (in a terminal window of its own) are there.
A failure says what went wrong and what to do, and *Copy log* puts the whole log into the
clipboard. *Build again* goes back to the options. The window is dark or light like the system
(on Linux it is dark). The choices are remembered for the next start.

## Other repositories

The gear opens *Settings*, where a fork can take the place of the official repositories: the
Git URL of the server's repository and, separately, of the Open Bukkit Layer's (https, or SSH
such as `git@github.com:owner/name.git`). *Reset to official* goes back; URLs used before are
offered under *Recent*. Before a repository that is not the official one is used the first
time, the app asks once whether its code is trusted. While one is in use, the window says so
above the options.

A fork is fetched with Git (the branch list with `git ls-remote`), so a private one works with
the machine's own Git login (credential manager or SSH key); the app stores no login. Its sources
get a folder of their own, and the build stops with a clear message if the repository is not a
Soulshale workspace (or, for the layer, not the Open Bukkit Layer). With a layer fork, the pinned
layer version is built from its tag in the fork instead of downloaded. Git comes from the system;
on Windows the app sets up a portable Git if there is none.

## What it sets up

On the first build the app sets up what the build needs, without administrator rights where
the platform allows it:

| Tool | Where it comes from |
|---|---|
| Rust | An installed rustup (on the `PATH` or in `~/.cargo/bin`), else rustup installed into the app's folder; then the toolchain `rust-toolchain.toml` pins. |
| C compiler and linker | Linux: `cc` and `make` must be installed (`build-essential` and the like; that needs administrator rights, the app says how). macOS: the Xcode Command Line Tools; the app opens their installer. Windows: the C++ build tools of Visual Studio, installed with one confirmation of the administrator prompt. |
| Java | Only for a layer built from source: `JAVA_HOME` if it is a JDK of the layer's Java release (`java` in its `plugin.toml`) or newer, else Eclipse Temurin from Adoptium (checksum checked) in the app's folder. |
| Git | Only for a repository other than the official ones: the system's; on Windows Git for Windows', else its portable edition (as for bash). |
| bash | Only for a layer built from source: the system's; on Windows Git for Windows' bash, else its portable edition (pinned by version and SHA-256) in the app's folder. |
| Vanilla data | As for every build (see [Development](https://github.com/hthoene/soulshale/blob/dev/docs/development.md#vanilla-data)): made by the first build, cached per machine. |

The app's folder holds the sources (one folder per repository: a rebuild only writes the files
that changed, so cargo only compiles what changed), the build output and the tools it
installed: `~/.local/share/soulshale-builder` on Linux, `~/Library/Application
Support/soulshale-builder` on macOS, `%LOCALAPPDATA%\soulshale-builder` on Windows. Deleting it
removes everything the app installed. A build needs about 10 GB of disk space.

The official sources come as GitHub's source archives and the branch list from GitHub's Git HTTP
interface: for them Git is not needed.

