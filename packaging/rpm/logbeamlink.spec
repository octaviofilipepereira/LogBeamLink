# Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
# © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
# Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
# LogBeamLink as an RPM (Fedora, openSUSE), built from the code of the release on GitHub, with the same pieces as
# the .deb: the program, the menu entry, the icons and the licences. The libraries it needs (GTK 4, ALSA) are found
# by rpmbuild from the program itself; the colour emoji font (flags) and notify-send are recommended, as in the .deb.
# Built on the oldest Fedora still supported, so that it installs on the newer ones; rpmbuild strips the program and
# keeps the debugging symbols in a separate -debuginfo package, which is not published.
# Built and checked by .github/workflows/linux.yml (rpmlint with logbeamlink.rpmlintrc).

Name:           logbeamlink
Version:        1.2.0
Release:        1%{?dist}
Summary:        Client for the EchoLink® network
License:        GPL-3.0-or-later
URL:            https://logbeam.org/logbeamlink/
Source0:        https://github.com/octaviofilipepereira/LogBeamLink/archive/refs/tags/v%{version}.tar.gz#/LogBeamLink-%{version}.tar.gz
ExclusiveArch:  x86_64

BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  gcc
BuildRequires:  pkgconfig(gtk4) >= 4.12
BuildRequires:  pkgconfig(alsa)
BuildRequires:  gsm-devel
BuildRequires:  desktop-file-utils

Recommends:     (google-noto-color-emoji-fonts or google-noto-coloremoji-fonts)
Recommends:     (/usr/bin/notify-send or libnotify-tools)

%description
LogBeamLink connects to the EchoLink® network from the computer's
microphone and speaker: the station list with flags, favorites, alarms,
new stations and history, the countries by continent and on a map, a
dark display with the RX/TX levels, the receive quality and the QSO
time, push-to-talk (hold, toggle or VOX), noise reduction and the same
volume for strong and weak stations, recording to WAV, an agenda of
nets, a refusal list, chat, and an automatic proxy (the fastest) for
Starlink, mobile internet or when the UDP ports can't be opened. The
history can be saved as ADIF for any logging program. In Portuguese,
English, Spanish and French.

The engine comes from echolink-tui by KI6UIT. EchoLink® is a registered
trademark of Synergenix Interactive, LLC; this project isn't affiliated
with or endorsed by it.

%prep
%autosetup -n LogBeamLink-%{version}

%build
export CARGO_HOME=%{_builddir}/cargo-home
# the program says how to update in the way it was installed
export LOGBEAMLINK_FORMATO=rpm
cargo build --release --locked

%install
install -D -m 755 target/release/logbeamlink %{buildroot}%{_bindir}/logbeamlink
install -D -m 644 packaging/org.logbeam.LogBeamLink.desktop %{buildroot}%{_datadir}/applications/org.logbeam.LogBeamLink.desktop
for i in packaging/icons/hicolor/*/apps/logbeamlink.png; do
  install -D -m 644 "$i" "%{buildroot}%{_datadir}/${i#packaging/}"
done

%check
export CARGO_HOME=%{_builddir}/cargo-home
export LOGBEAMLINK_FORMATO=rpm
desktop-file-validate %{buildroot}%{_datadir}/applications/org.logbeam.LogBeamLink.desktop
cargo test --release --locked

%files
%license LICENSE data/cty.dat.LICENSE
%doc README.md
%{_bindir}/logbeamlink
%{_datadir}/applications/org.logbeam.LogBeamLink.desktop
%{_datadir}/icons/hicolor/*/apps/logbeamlink.png

%changelog
* Mon Dec 07 2026 Octávio Filipe Pereira Gonçalves CT7BFV <ct7bfv@gmail.com> - 1.2.0-1
- First RPM of LogBeamLink 1.2.0, with the same pieces as the .deb.
