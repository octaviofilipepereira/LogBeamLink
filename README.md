<p align="center"><img src="docs/images/logo.png" width="96" alt="LogBeamLink"></p>

<h1 align="center">LogBeamLink</h1>

<p align="center"><b>Client for the EchoLink® network, for LogBeamOS and other systems, Linux and Windows.</b></p>

<p align="center">
  <a href="https://github.com/octaviofilipepereira/LogBeamLink/releases"><img alt="Download" src="https://img.shields.io/badge/download-releases-2f81f7"></a>
  <img alt="Linux (.deb)" src="https://img.shields.io/badge/Linux-.deb-e95420">
  <img alt="Linux (.rpm)" src="https://img.shields.io/badge/Linux-.rpm-51a2da">
  <img alt="Arch Linux (PKGBUILD)" src="https://img.shields.io/badge/Arch_Linux-PKGBUILD-1793d1">
  <img alt="Windows (.exe)" src="https://img.shields.io/badge/Windows-.exe-0078d4">
  <a href="https://www.gnu.org/licenses/gpl-3.0.html"><img alt="Licence GPL v3" src="https://img.shields.io/badge/licence-GPL%20v3-blue"></a>
</p>

<p align="center"><a href="README.pt.md">Português</a> · <b>English</b> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a></p>

---

LogBeamLink connects the computer to the EchoLink® network with the microphone and the speaker: repeaters, links, conferences and other stations around the world, from the directory list. It has favorites, alarms, the countries by continent and on a map, a schedule of nets and the history of contacts, which can be exported to ADIF for any logging program. It is part of [LogBeamOS](https://logbeam.org) and runs on other Linux systems (`.deb` and `.rpm` packages, and Arch Linux) and on Windows 10 and 11.

> ✅ **LogBeamOS is not required.** LogBeamLink installs on any 64-bit Linux system based on Ubuntu 24.04 or Debian 13, or later, on Fedora 44 and 45, on openSUSE Tumbleweed, on Arch Linux and on 64-bit Windows 10 and 11: just download the `.deb`, the `.rpm` or the Windows installer from the [releases page](https://github.com/octaviofilipepereira/LogBeamLink/releases); on Arch Linux, it is built with the `PKGBUILD`. See [Install](#install).

> 🛠️ **In preparation:** the arm64 version (Raspberry Pi) and the package in the AUR.

**Contents:** [Features](#features) · [Screenshots](#screenshots) · [Install](#install) · [Getting started](#getting-started) · [Privacy](#privacy) · [Building](#building) · [Credits](#credits) · [Contributing](#contributing-and-security) · [Licence](#licence)

## Features

### Directory

| Feature | Description |
|---|---|
| Station list | All, repeaters, links, conferences and users, with the country flag. Search by callsign, place or node number. Click a column title to sort the list; click again for the reverse order |
| New | The stations that joined the directory in the last half hour |
| Favorites and alarms | The star marks a favorite. The bell turns on an alarm, which tells you when the station comes in, leaves, becomes free or busy |
| Countries and map | The countries by continent, with the stations of each, and the world map |
| Worked | The countries already worked, taken from the history, with the number of connections |

### During a QSO

| Feature | Description |
|---|---|
| Display | Receive and transmit levels, receive loss and jitter, QSO duration and transmit time |
| To transmit | Hold the PTT button or the Space bar; press once to start and again to stop; or VOX. Each transmission is limited to 3 minutes |
| At the station | Who is connected to the station or conference; a click finds the callsign in the list |
| Chat | Text messages with the connected station |
| Sound | Noise reduction (RNNoise) on receive, without cutting the voice of noisy stations, and on the microphone, the same volume for strong and weak stations, and microphone bass and treble from −12 to +12 dB |
| Recording | The QSO recorded to a WAV file, in the Music/LogBeamLink folder |
| Audio test | Connects to *ECHOTEST* (node 9999), which plays back what you said |

### Connection and logging

| Feature | Description |
|---|---|
| Direct or proxy connection | Direct, with UDP ports 5198 and 5199 open on the router, or through a proxy: the fastest from the public list, chosen automatically, or one of your choice. A proxy is for Starlink, mobile internet or when the ports can't be opened |
| Port warning | Without a proxy, it warns when the router changes the ports, which stops some stations from answering |
| Incoming calls | The “Accept calls when idle” option decides whether LogBeamLink answers callers. Those on the refusal list (callsigns or country codes such as PT, ES, FR) get the busy answer |
| Call CQ | The EchoLink server pairs two stations that are calling CQ and accept each other (languages, station types and countries); LogBeamLink connects to the station that answers. The stations of the last contacts and those on the refusal list are left out |
| History | Who, when (UTC) and for how long; double-click to connect again. Exports to ADIF for any logging program |
| Schedule | Nets at fixed times (UTC), with a notice before and when they start |
| Four languages | Portuguese, English, Spanish and French, following the system language; in any other language, English |

## Screenshots

<table>
  <tr>
    <td align="center"><a href="docs/images/en-lista.png"><img src="docs/images/en-lista.png" width="380" alt="Station list"></a><br><sub>Station list</sub></td>
    <td align="center"><a href="docs/images/en-ligado.png"><img src="docs/images/en-ligado.png" width="380" alt="Connected to a repeater"></a><br><sub>Connected to a repeater</sub></td>
  </tr>
  <tr>
    <td align="center"><a href="docs/images/en-paises.png"><img src="docs/images/en-paises.png" width="380" alt="Countries by continent"></a><br><sub>Countries by continent</sub></td>
    <td align="center"><a href="docs/images/en-mapa.png"><img src="docs/images/en-mapa.png" width="380" alt="Map"></a><br><sub>Map</sub></td>
  </tr>
  <tr>
    <td align="center"><a href="docs/images/en-agenda.png"><img src="docs/images/en-agenda.png" width="380" alt="Schedule of nets"></a><br><sub>Schedule of nets</sub></td>
    <td align="center"><a href="docs/images/en-definicoes-1.png"><img src="docs/images/en-definicoes-1.png" width="380" alt="Settings, Internet connection"></a><br><sub>Settings → Internet connection</sub></td>
  </tr>
</table>

## Install

| System | Status |
|---|---|
| LogBeamOS (comes with the system, from LogBeamOS Update 1.0.0-6) | ✅ Available |
| Ubuntu 24.04 or later, Debian 13 or later and other distributions with the same base, on amd64 (`.deb`) | ✅ Available |
| 64-bit Windows 10 and 11 (`.exe` installer) | ✅ Available |
| Fedora 44 and 45, openSUSE Tumbleweed, on x86_64 (`.rpm`) | ✅ Available |
| Arch Linux, on x86_64 (`PKGBUILD`) | ✅ Available |
| Arch Linux in the AUR | 🛠️ In preparation |
| Raspberry Pi and other arm64 systems | 🛠️ In preparation |

### Ubuntu, Debian and other Linux systems

- **Requirements:** a 64-bit system (`amd64`) with `.deb` packages, based on Ubuntu 24.04 or Debian 13, or later. Tested on LogBeamOS, on a clean Ubuntu 24.04 and on a clean Debian 13.
- **Installation:** download the `.deb` from the [releases page](https://github.com/octaviofilipepereira/LogBeamLink/releases) and install it with `sudo apt install ./logbeamlink_X.Y.Z_amd64.deb`.
- **Check the package:** `sha256sum logbeamlink_X.Y.Z_amd64.deb`. The result must match the SHA-256 published on the release page.
- **Remove:** `sudo apt remove logbeamlink`. The settings stay in `~/.config/logbeamlink`, the history in `~/.local/share/logbeamlink` and the activity log in `~/.local/state/logbeamlink`.

> ⚠️ The LogBeamOS apt repository is for LogBeamOS only: it carries packages of the system itself, which must not go onto other distributions. On other systems, install the `.deb` from the releases page.

### Fedora and openSUSE

- **Requirements:** 64-bit Fedora 44 or 45 or openSUSE Tumbleweed (`x86_64`). Tested on a clean Fedora 44, on a clean Fedora 45 and on a clean openSUSE Tumbleweed.
- **Installation:** download the `.rpm` from the [releases page](https://github.com/octaviofilipepereira/LogBeamLink/releases) and install it with `sudo dnf install ./logbeamlink-X.Y.Z-1.fc44.x86_64.rpm` on Fedora, or with `sudo zypper install --allow-unsigned-rpm ./logbeamlink-X.Y.Z-1.fc44.x86_64.rpm` on openSUSE (the package has no digital signature).
- **Check the package:** `sha256sum logbeamlink-X.Y.Z-1.fc44.x86_64.rpm`. The result must match the SHA-256 published on the release page.
- **Remove:** `sudo dnf remove logbeamlink` or `sudo zypper remove logbeamlink`. The settings, the history and the activity log stay in the same folders as on Ubuntu.

### Arch Linux

- **Requirements:** Arch Linux (`x86_64`) with `base-devel` and `git`. Tested on a clean Arch Linux.
- **Installation:** LogBeamLink is built on the computer from the release code, with the PKGBUILD of the [logbeamlink-arch](https://github.com/octaviofilipepereira/logbeamlink-arch) repository, the same way an AUR helper does it; `makepkg` checks the SHA-256 of the code before building it:
  ```
  git clone https://github.com/octaviofilipepereira/logbeamlink-arch.git
  cd logbeamlink-arch && makepkg -si
  ```
- **Update:** in the same folder, `git pull && makepkg -si`.
- **Remove:** `sudo pacman -R logbeamlink`. The settings, the history and the activity log stay in the same folders as on Ubuntu.

The package in the AUR comes later; logbeamlink-arch holds the same files it will have.

### On LogBeamOS

LogBeamLink comes with LogBeamOS, from LogBeamOS Update 1.0.0-6: it arrives and is updated through **Update LogBeamOS**, like the other radio programs. It is part of the system: there is no need to install it, and it should not be removed.

### Windows

- **Requirements:** 64-bit Windows 10 or 11. No administrator rights needed. Tested on Windows 11 and on Windows Server 2022.
- **Installation:** download `LogBeamLink-Setup-X.Y.Z.exe` from the [releases page](https://github.com/octaviofilipepereira/LogBeamLink/releases) and open it. The program goes to `%LOCALAPPDATA%\Programs\LogBeamLink`, with a shortcut in the Start menu.
- **Check the installer:** in PowerShell, `Get-FileHash LogBeamLink-Setup-X.Y.Z.exe`. The result must match the SHA-256 published on the release page (PowerShell shows it in capitals).
- **Update:** install the new version over the old one. The settings and the history are kept.
- **Remove:** in Windows Settings, Apps → Installed apps → LogBeamLink → Uninstall. The settings and the history stay in `%APPDATA%\logbeamlink` and the activity log in `%LOCALAPPDATA%\logbeamlink`.

> ⚠️ The program is free and open source, and is distributed **without a digital signature**:
> - **SmartScreen:** Windows may show "Windows protected your PC". To continue: "More info" → "Run anyway".
> - **Smart App Control (Windows 11):** may block the installer with no option to continue. In that case it has to be turned off in Windows Security → App & browser control → Smart App Control.

## Getting started

1. You need a callsign validated on the EchoLink® network, at [echolink.org](https://www.echolink.org).
2. On first start, **Settings** opens. On the **Station** tab, enter your personal callsign (no -L or -R), your EchoLink password, your name and your location.
3. On the **Internet connection** tab, choose **Direct** if UDP ports 5198 and 5199 are open on the router; otherwise, or with Starlink or mobile internet, choose **Automatic proxy**.
4. Double-click a station in the list, or enter a node number and press **Connect**. To talk, use the **PTT** button or the Space bar.

> 💡 The **Audio test** connects to *ECHOTEST*, which plays back what you said: use it to set the microphone before your first QSO.

## Privacy

- LogBeamLink connects only to the EchoLink® servers (directory, public proxy list and, for the network test and Call CQ, www.echolink.org), to the chosen proxy and to the stations. When it opens, it also reads the version file on logbeam.org: it sends only the program's name and version, and this can be turned off in Settings → System. It sends no other data to LogBeam or to third parties.
- The network test (when installing, at the first opening and in Settings → System) asks www.echolink.org to send one packet to UDP ports 5198 and 5199. Its result stays on the computer: `/var/lib/logbeamlink/teste-rede` or `~/.local/state/logbeamlink/teste-rede` (on Windows, `%LOCALAPPDATA%\logbeamlink\teste-rede`).
- Call CQ, only when asked for, sends to www.echolink.org, over HTTPS, the callsign and the password (in Base64, as the official program does), the station type, the country and the window's choices: the languages, station types and countries accepted, and the callsigns refused (the last contacts and those on the refusal list).
- The EchoLink password is kept in `~/.config/logbeamlink/config.toml` (on Windows, in `%APPDATA%\logbeamlink\config.toml`), readable only by the user. It goes to the directory encrypted (RSA, as in the official program), never in clear.
- The activity log (`~/.local/state/logbeamlink/activity.log`; on Windows, `%LOCALAPPDATA%\logbeamlink\activity.log`) stays on the computer. If you attach it to a bug report, remove anything you don't want to make public.

## Building

<details>
<summary>How to build LogBeamLink and its package</summary>

<br>

Requirements: a recent [Rust](https://rustup.rs) (tested with 1.97) and, on Ubuntu or a distribution with the same base:

```
sudo apt install build-essential pkg-config libgtk-4-dev libasound2-dev libgsm1-dev
```

Build and test:

```
cargo build --release
cargo test --release
```

The end-to-end test connects the engine to a simulated station (`tests/peer.py`, in Python 3) on a private network, without administrator rights and without touching the computer's network:

```
sh tests/run-peer-test.sh
```

`.deb` package, with the version from `Cargo.toml` (`1.0.0-rc1` in `Cargo.toml` gives `1.0.0~rc1` in the package):

```
packaging/construir-deb.sh 1.3.1 dist
```

`.rpm` package (Fedora, openSUSE) and Arch Linux package, from the release code: [packaging/rpm/logbeamlink.spec](packaging/rpm/logbeamlink.spec) (`rpmbuild -ba`) and [packaging/aur/PKGBUILD](packaging/aur/PKGBUILD) (`makepkg -si`). [.github/workflows/linux.yml](.github/workflows/linux.yml) builds both, checks them (`rpmlint`, `namcap`) and tries them on clean systems.

Windows version: it builds in [MSYS2](https://www.msys2.org) (UCRT64). The steps, from the program to the installer, are in [.github/workflows/windows.yml](.github/workflows/windows.yml) and in [packaging/windows](packaging/windows).

</details>

## Credits

- The network engine started from [echolink-tui](https://github.com/KI6UIT/echolink-tui), by Jeremy (KI6UIT), which follows the protocol as [SvxLink's echolib](https://github.com/sm0svx/svxlink/tree/master/src/echolib) implements it.
- Country prefixes: [cty.dat](https://www.country-files.com), by Jim Reisert AD1C.
- Map: [Natural Earth](https://www.naturalearthdata.com).
- Noise reduction: [nnnoiseless](https://github.com/jneem/nnnoiseless), the Rust version of RNNoise.
- Flags in the Windows version: [Twemoji](https://github.com/twitter/twemoji) (CC-BY 4.0), in the font of [country-flag-emoji-polyfill](https://github.com/talkjs/country-flag-emoji-polyfill), by TalkJS (MIT).
- Windows version: GTK and the other libraries of [MSYS2](https://www.msys2.org).

## Contributing and security

- Contributions: see [CONTRIBUTING.md](CONTRIBUTING.md).
- Security issues: report them privately, as described in [SECURITY.md](SECURITY.md).

## Licence

LogBeamLink is free software, released under the [GNU General Public License v3.0](https://www.gnu.org/licenses/gpl-3.0.html) or later. The full text is in the [LICENSE](LICENSE) file. The files that come from echolink-tui keep their original licence, GPL v2 or later, which allows the whole to be distributed under GPL v3. The details for each file are in [packaging/copyright](packaging/copyright). In the Windows version, the MSYS2 libraries and the flags font keep their own licences: the list and the texts are in the program's `licencas` folder, and the source of those libraries is on the page of each release.

## Disclaimer

- EchoLink® is a registered trademark of Synergenix Interactive, LLC. This project isn't affiliated with or endorsed by it.
- LogBeamLink is provided without any warranty, under the terms of GPL v3 (sections 15 and 16). The author is not liable for any damage or loss arising from its use, whether of the official version or of a modified one.
- Whoever modifies and distributes a version is solely responsible for it.
- The only official versions are those published on this repository's [releases page](https://github.com/octaviofilipepereira/LogBeamLink/releases) and in the LogBeamOS apt repository (https://logbeam.org/apt).
- The LogBeamLink name and icon identify the official version; modified versions must use a different name (GPL v3, section 7(e)).

---

<p align="center">© 2026 Octávio Filipe Pereira Gonçalves (CT7BFV) · <a href="https://logbeam.org">logbeam.org</a></p>
