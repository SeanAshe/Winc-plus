# Releasing winc

Every merge into `main` is a release. It creates the annotated tag `<version>_<fork>`, explicitly
dispatches the Release workflow on that tag, builds the Windows x64 target, and publishes one
GitHub Release. No platform job uploads directly to a Release, and nobody publishes it by hand.

Raise the version on `dev` before opening the pull request into `main`: its "Release version" check
fails while the version is already tagged, and a push to `main` with such a version fails instead
of releasing it again. To retry a failed build, rerun the Release workflow on the existing tag.

## Layout

| Path | Contents |
| --- | --- |
| `.github/workflows/release-tag.yml` | Tags each merge into `main` and starts the Release workflow |
| `.github/workflows/release.yml` | Entry point: prepare, the Windows x64 build, and publication |
| `.github/workflows/release-{prepare,windows}.yml` | Reusable jobs called by `release.yml` |
| `.github/actions/build-setup/` | Shared source check and toolchain setup; pins the release Rust version |
| `release/windows/` | `package.ps1` (NSIS, MSI, portable zip), `sign.ps1`, `verify.ps1`, installer templates |
| `release/common/` | Version, build config, update signing, remote servers, asset staging, and publication |

## Version and source

The release version is the single line of the `VERSION` file at the repository root. To prepare a
version, edit that file, commit it, then merge into `main`. The program reads the same file at
compile time through the `winc-version` crate.

The crates themselves carry no version: Cargo hashes a package's version into its build
artifacts, so a version in `Cargo.toml` would rebuild every crate from scratch on each release and
leave the old artifacts in `target`. `Cargo.lock` therefore does not change with the release
version. The Release workflow rejects a `Cargo.lock` that does not match `Cargo.toml`, a tag that
does not equal `<version>_<fork>` (`release/fork-version` is how many commits this checkout is
ahead of DEEIX-AI/Winc `dev`), a checkout that differs from the workflow's immutable commit, or a
tag that moved after the build began.

The Release workflow can also be dispatched manually. With `release_tag` set, a branch-context request
dispatches a new run on that existing tag. With no tag selected, a branch run builds downloadable
Actions artifacts and does not create a Release. An existing version tag is not recreated;
rerun the Release workflow on that tag to retry a failed build.

## Signing configuration

Apart from the update key, names are identical to DEEIX Chat. Store private values as repository or
organization **Secrets**, not Variables or committed files. Upstream keeps those keys in a `release`
environment that admits only `v*` tags and waits for a maintainer. This fork has no such environment,
and its tags are `<version>_<fork>`, so the Windows job reads the repository secrets directly.

| Secrets | Purpose |
| --- | --- |
| `WINC_UPDATE_PRIVATE_KEY` | Required: contents of a current Sparkle exported key file, base64 encoding a 32-byte Ed25519 seed |
| `WINDOWS_CERTIFICATE`, `WINDOWS_CERTIFICATE_PASSWORD` | Optional Windows Authenticode provider; certificate is a base64-encoded PFX |

Without a Windows certificate, installers are unsigned. Updater signatures remain mandatory.

`WINC_UPDATE_PRIVATE_KEY` is a **Sparkle seed** that signs every update package and appcast. Store
it in this repository's Secrets; it is never shared with other projects. With the pinned Sparkle
tools, generate a dedicated Winc key and export it using
`generate_keys --account com.deeix.winc`, followed by
`generate_keys --account com.deeix.winc -x <private-key-file>`. Use the exported file's contents as
the Secret; do not commit it. Older 96-byte Sparkle exports are rejected.
Keep this key across releases: an installed application trusts the public key embedded in its build.

The build derives `WINC_UPDATE_PUBLIC_KEY` from that seed and `WINC_UPDATE_CHANNELS` from the
version (see below). Neither needs a repository Variable.

## Artifacts and updates

| Platform | Release filenames, prefixed with `Winc-<version>-` |
| --- | --- |
| Windows x86_64 | `windows-x64-setup.exe`, `windows-x64.msi`, `windows-x64-portable.zip` |

Packages include the terminal helper. They do not include the remote servers, the programs Winc
uploads to an SSH host. The Windows remote-servers job builds the Linux and Windows servers (Darwin
needs Apple's SDK, and this fork does not run a macOS job). The build records their sizes and
SHA-256 (`WINC_REMOTE_SERVERS`, from `release/common/servers.mjs`), and they become release assets
`winc-server-<version>-<system>` (`Linux-x86_64`, `Linux-aarch64`, `Windows-x86_64`,
`Windows-aarch64`). When a host lacks the current server, the app looks beside the install (or
`WINC_SERVER_DIR`), then in its cache, and otherwise downloads that one from this repository's
GitHub Releases and checks it against the record. Darwin hosts are not in the manifest.

Each release also has one signed appcast for the in-app updater: `appcast-windows.xml` (x86_64).
It lists the NSIS and MSI installers, each with its EdDSA
signature; the portable zip is a download only. `SHA256SUMS` covers every file.

### Update channel

The in-app updater reads this repository's GitHub Releases. The channel URL built into the app is
`https://github.com/SeanAshe/Winc-plus/releases/latest/download` for both releases and prereleases
(`releases/latest` is the newest non-prerelease).

An x86_64 build reads `<channel URL>/appcast-windows.xml`. The appcast's download URLs are
`<channel URL>/<file name>`. Publishing a GitHub Release that contains the appcast, the packages
it lists, and the `winc-server-<version>-<system>` assets ships the update. The appcast is signed,
so those assets must be uploaded unchanged. The channel URL is defined once, in `channelBase` in
`release/common/config.mjs`. Keep each release's servers: an installed version downloads its own
servers when it meets a host whose server is in the manifest.

The in-app release notes are not part of a channel. The app reads
`https://winc.si/releases/notes/<language>.md` (`en.md`, `zh-cn.md`) when the user opens them;
winc.si generates these files from its changelog. Each release starts with a `## <version> · <date>`
line, which the app uses to pick the releases to show (`crates/winc-app/src/release_notes.rs`).

Windows NSIS installations are per-user; MSI installations are per-machine and use the fixed
UpgradeCode `00FDC6A5-D527-59AE-B4A5-E051B25222F3`. Do not change it between releases. Each installer
writes `winc-installation` beside the executable. The updater selects the matching NSIS/MSI
enclosure, verifies its signature, waits for the app to exit, installs silently, and restarts only
when requested. MSI updates request elevation when required. Portable Windows installations
continue to use manual updates.

## Verification and publication

Before uploading, the Windows job verifies its packages: it checks signatures and exercises
NSIS/MSI installation and the update launcher using paths containing spaces.

The publication job requires the verified Windows x64 target. It refuses missing,
duplicate or unexpected assets, multiple releases for the tag, and replacing an already published
Release. A failed upload stays unpublished and a retry replaces the same expected asset names,
then publishes the release. A finished release is live; rerunning the workflow will not replace it.
