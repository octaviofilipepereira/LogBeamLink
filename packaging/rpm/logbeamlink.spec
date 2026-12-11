# Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
# © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
# Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
# LogBeamLink as an RPM (Fedora, openSUSE), built from the code of the release on GitHub, with the same pieces as
# the .deb: the program, the menu entry, the icons and the licences. The libraries it needs (GTK 4, ALSA) are found
# by rpmbuild from the program itself; the colour emoji font (flags) and notify-send are recommended, as in the .deb.
# Built on the oldest Fedora still supported, so that it installs on the newer ones; rpmbuild strips the program and
# keeps the debugging symbols in a separate -debuginfo package, which is not published.
# The network test when installing (UDP 5198 and 5199 from the EchoLink server), kept for the whole computer in
# /var/lib/logbeamlink, as in the .deb: once per computer (an update doesn't repeat it), never in a chroot (where a
# system is being installed; there the program does the test when it first opens), and it never makes the
# installation fail. Removing the package takes the result away (it is a ghost file of the package).
# Built and checked by .github/workflows/linux.yml (rpmlint with logbeamlink.rpmlintrc).

Name:           logbeamlink
Version:        1.3.1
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
# the result of the network test (written after installing, below)
install -d %{buildroot}%{_sharedstatedir}/logbeamlink
touch %{buildroot}%{_sharedstatedir}/logbeamlink/teste-rede

%check
export CARGO_HOME=%{_builddir}/cargo-home
export LOGBEAMLINK_FORMATO=rpm
desktop-file-validate %{buildroot}%{_datadir}/applications/org.logbeam.LogBeamLink.desktop
cargo test --release --locked

%post
if command -v systemd-detect-virt >/dev/null 2>&1 && systemd-detect-virt -q --chroot; then
  echo "LogBeamLink network test: skipped in a chroot (the program does it when it first opens)"
else
  timeout 60 %{_bindir}/logbeamlink --teste-rede=instalacao || :
fi

%files
%license LICENSE data/cty.dat.LICENSE
%doc README.md
%{_bindir}/logbeamlink
%{_datadir}/applications/org.logbeam.LogBeamLink.desktop
%{_datadir}/icons/hicolor/*/apps/logbeamlink.png
%dir %{_sharedstatedir}/logbeamlink
%ghost %{_sharedstatedir}/logbeamlink/teste-rede

%changelog
* Fri Dec 11 2026 Octávio Filipe Pereira Gonçalves CT7BFV <ct7bfv@gmail.com> - 1.3.1-1
- LogBeamLink 1.3.1: the country chosen stays on the rows of the directory until it is taken away.

* Mon Dec 07 2026 Octávio Filipe Pereira Gonçalves CT7BFV <ct7bfv@gmail.com> - 1.3.0-1
- LogBeamLink 1.3.0: Call CQ, the network test and the System tab in the settings.
- The network test also runs when installing; its result is kept in /var/lib/logbeamlink.

* Mon Dec 07 2026 Octávio Filipe Pereira Gonçalves CT7BFV <ct7bfv@gmail.com> - 1.2.0-1
- First RPM of LogBeamLink 1.2.0, with the same pieces as the .deb.
