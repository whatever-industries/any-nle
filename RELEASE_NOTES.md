# Any NLE v0.1.0-alpha.13

## Avid to Premiere

- Keep verified linked originals in place when rewrapping managed media. Rewrap accepts qualified DNxHD files with verified terminal padding.
- The wizard follows the recommended clip layout until you choose a different layout. Review provides recovery steps when bundled media tools fail verification.
- The macOS packager records the final signed media tool hashes. The app can check for a newer published version at launch.

## Download

| Platform |
| --- |
| [**Windows (x64)**](https://github.com/whatever-industries/any-nle/releases/download/v0.1.0-alpha.13/Any.NLE_Windows_x64_v0.1.0-alpha.13.exe) |
| [**Windows (ARM64)**](https://github.com/whatever-industries/any-nle/releases/download/v0.1.0-alpha.13/Any.NLE_Windows_ARM_v0.1.0-alpha.13.exe) |
| [**macOS (Apple Silicon)**](https://github.com/whatever-industries/any-nle/releases/download/v0.1.0-alpha.13/Any.NLE_macOS_ARM_v0.1.0-alpha.13.zip) |
| [**macOS (Intel)**](https://github.com/whatever-industries/any-nle/releases/download/v0.1.0-alpha.13/Any.NLE_macOS_x64_v0.1.0-alpha.13.zip) |
| [**Linux (x64)**](https://github.com/whatever-industries/any-nle/releases/download/v0.1.0-alpha.13/Any.NLE_Linux_x64_v0.1.0-alpha.13.AppImage) |
| [**Linux (ARM64)**](https://github.com/whatever-industries/any-nle/releases/download/v0.1.0-alpha.13/Any.NLE_Linux_ARM_v0.1.0-alpha.13.AppImage) |

Each package includes the `any-nle` CLI, `any-nle-gui`, verified FFmpeg/ffprobe
8.1, dependency notices, an SBOM and corresponding FFmpeg source. macOS
packages also include the reviewed Resolve templates. Separate
provenance archives and [SHA256 checksums](https://github.com/whatever-industries/any-nle/releases/download/v0.1.0-alpha.13/SHA256SUMS) accompany the downloads.

macOS apps are ad hoc signed and verified, without Apple notarization. Windows
installers are unsigned and install for the current user. Linux AppImages require
Ubuntu 22.04 or a compatible glibc 2.35 desktop, installed X11/Wayland and
OpenGL/EGL libraries, desktop portals and compatible graphics drivers. Distro
shared libraries are not bundled; see the included Linux requirements. No file association is
registered for Avid bins.

This is an alpha. Synthetic automated checks establish bounded parser, writer,
backend and packaging behavior. Full local private-corpus acceptance remains a
separate gate. Opening and listening in the editing application is a separate
compatibility check; automated structural tests do not establish application
read-back. Wider codecs, clocks and unqualified routing remain subject to explicit
refusal or reported loss. No automatic updater is included.
