#!/bin/bash
# Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
# © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
# Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
# LogBeamLink: builds the .deb (amd64, on the system it runs on: the Ubuntu 24.04 base of LogBeamOS). The library
# dependencies come from dpkg-shlibdeps; the colour emoji font (flags) and notify-send are recommended.
# Usage (from the repository): packaging/construir-deb.sh VERSION OUT_DIR    (e.g. 1.0.0~rc12 /srv/build/saida)
set -e
VER=${1:?versão em falta}
SAI=${2:?pasta de saída em falta}
R=$(cd "$(dirname "$0")/.." && pwd)
cd "$R"
export PATH=/usr/lib/rust-1.97/bin:$PATH
# LogBeamLink rc9: the program shows its version, taken from Cargo.toml ("0.1.0-rc9" there is "0.1.0~rc9" here)
# 1.0.0~rc12: numbered as LogBeamOS (1.0.0, then 1.0.0-1, 1.0.0-2…; tests 1.0.0~rcN, 1.0.0-1~rcN), so only "-rc"
# becomes "~rc": "1.0.0-rc12" is 1.0.0~rc12, "1.0.0-1" stays 1.0.0-1, "1.0.0-1-rc1" is 1.0.0-1~rc1
CV=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1 | sed 's/-rc/~rc/')
[ "$CV" = "$VER" ] || { echo "ERRO: o Cargo.toml diz $CV e o pacote seria $VER"; exit 1; }
# the program says how to update in the way it was installed (in LogBeamOS it sees the system by itself)
export LOGBEAMLINK_FORMATO=deb
cargo build --release --locked
ARQ=$(dpkg --print-architecture)
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
P=$T/pacote
install -D -m 755 target/release/logbeamlink "$P/usr/bin/logbeamlink"
install -D -m 644 packaging/org.logbeam.LogBeamLink.desktop "$P/usr/share/applications/org.logbeam.LogBeamLink.desktop"
for i in packaging/icons/hicolor/*/apps/logbeamlink.png; do install -D -m 644 "$i" "$P/usr/share/${i#packaging/}"; done
install -D -m 644 packaging/copyright "$P/usr/share/doc/logbeamlink/copyright"
install -D -m 644 data/cty.dat.LICENSE "$P/usr/share/doc/logbeamlink/cty.dat.LICENSE"

# Library dependencies of the program, as dpkg-shlibdeps finds them
mkdir -p "$T/debian"
printf 'Source: logbeamlink\n\nPackage: logbeamlink\nArchitecture: any\n' > "$T/debian/control"
DEP=$(cd "$T" && dpkg-shlibdeps -O "$P/usr/bin/logbeamlink" 2>/dev/null | sed -n 's/^shlibs:Depends=//p')
[ -n "$DEP" ] || { echo "ERRO: dpkg-shlibdeps não deu dependências"; exit 1; }

mkdir -p "$P/DEBIAN"
cat > "$P/DEBIAN/control" <<EOF
Package: logbeamlink
Version: $VER
Architecture: $ARQ
Maintainer: Octávio Filipe Pereira Gonçalves CT7BFV <ct7bfv@gmail.com>
Installed-Size: $(du -sk "$P/usr" | cut -f1)
Depends: $DEP
Recommends: fonts-noto-color-emoji, libnotify-bin
Section: hamradio
Priority: optional
Homepage: https://logbeam.org/
Description: Client for the EchoLink® network
 LogBeamLink connects to the EchoLink® network from the computer's microphone and
 speaker: the station list with flags, favorites, alarms, new stations and
 history, the countries by continent and on a map, a dark display with the RX/TX
 levels, the receive quality and the QSO time, push-to-talk (hold, toggle or
 VOX), noise reduction and levelling of what is received, recording to WAV, an
 agenda of nets, a refusal list, chat, and an automatic proxy (the
 fastest) for Starlink, mobile internet or when the UDP ports can't be opened.
 The history can be saved as ADIF for any logging program.
 In Portuguese, English, Spanish and French.
 .
 The engine comes from echolink-tui by KI6UIT. EchoLink® is a registered
 trademark of Synergenix Interactive, LLC; this project isn't affiliated with or
 endorsed by it.
EOF
# The network test when installing (UDP 5198 and 5199 from the EchoLink server), kept for the whole computer in
# /var/lib/logbeamlink: once per computer (an update doesn't repeat it), never in a chroot (where the LogBeamOS image
# is built; there the program does the test when it first opens), and it never makes the installation fail. The
# purge takes the result away.
cat > "$P/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = configure ]; then
    if command -v ischroot >/dev/null 2>&1 && ischroot; then
        echo "LogBeamLink network test: skipped in a chroot (the program does it when it first opens)"
    else
        timeout 60 /usr/bin/logbeamlink --teste-rede=instalacao || true
    fi
fi
exit 0
EOF
cat > "$P/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = purge ]; then
    rm -rf /var/lib/logbeamlink
fi
exit 0
EOF
chmod 755 "$P/DEBIAN/postinst" "$P/DEBIAN/postrm"
mkdir -p "$SAI"
D="$SAI/logbeamlink_${VER}_${ARQ}.deb"
dpkg-deb --root-owner-group -Zxz --build "$P" "$D" >/dev/null
echo "pacote: $D"
dpkg-deb -f "$D" Package Version Architecture Depends Recommends Installed-Size
dpkg-deb -c "$D" | awk '{print $1, $3, $6}'
md5sum "$D"
