#!/bin/bash
# Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
# © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
# Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
# LogBeamLink for Windows: the program folder, with GTK from MSYS2 (UCRT64), as the installer puts it on the PC:
#   bin\      logbeamlink.exe and every DLL it needs (as ldd finds them in the MSYS2 prefix)
#   lib\      the image loaders of gdk-pixbuf (PNG, SVG) and their cache
#   share\    the GTK settings schemas, the icons (Adwaita, hicolor and LogBeamLink's), the GTK/GLib texts in
#             Portuguese, Spanish and French (English is built in) and the flags font (fonts\, see letra.rs)
#   licences  GPL v3, the copyright file, the cty.dat licence and the flags font licence (Twemoji, CC-BY 4.0)
# Usage (MSYS2 UCRT64 shell, from the repository, after cargo build --release): packaging/windows/juntar.sh OUT_DIR
set -euo pipefail
SAI=${1:?pasta de saída em falta}
R=$(cd "$(dirname "$0")/../.." && pwd)
P=${MINGW_PREFIX:-/ucrt64}
rm -rf "$SAI"
mkdir -p "$SAI/bin" "$SAI/lib" "$SAI/share/icons" "$SAI/share/glib-2.0/schemas" "$SAI/share/locale"
install -m 755 "$R/target/release/logbeamlink.exe" "$SAI/bin/"

# Image loaders (gdk-pixbuf) and their cache
PB=lib/gdk-pixbuf-2.0/2.10.0
mkdir -p "$SAI/$PB/loaders"
cp "$P/$PB/loaders/"*.dll "$SAI/$PB/loaders/"
cp "$P/$PB/loaders.cache" "$SAI/$PB/loaders.cache"

# DLLs: of the program and of the loaders, those of the MSYS2 prefix (the system's own stay out)
dlls() { ldd "$@" 2>/dev/null | awk '{print $3}' | grep -i "^$P/bin/.*\.dll$" | sort -u; }
for d in $(dlls "$SAI/bin/logbeamlink.exe" "$SAI/$PB/loaders/"*.dll); do cp -n "$d" "$SAI/bin/"; done
# a second pass, in case a DLL brought another one ldd did not show the first time
for d in $(dlls "$SAI/bin/"*.dll); do cp -n "$d" "$SAI/bin/"; done
echo "DLL: $(ls "$SAI/bin/"*.dll | wc -l)"

# GTK settings schemas
cp "$P/share/glib-2.0/schemas/"org.gtk.gtk4.*.xml "$SAI/share/glib-2.0/schemas/"
glib-compile-schemas "$SAI/share/glib-2.0/schemas"

# Icons: Adwaita (the symbolic icons of the buttons), hicolor and LogBeamLink's own
cp -r "$P/share/icons/Adwaita" "$SAI/share/icons/"
cp -r "$P/share/icons/hicolor" "$SAI/share/icons/"
cp -r "$R/packaging/icons/hicolor/." "$SAI/share/icons/hicolor/"
if command -v gtk4-update-icon-cache >/dev/null; then
    gtk4-update-icon-cache -q -f "$SAI/share/icons/hicolor" || true
    gtk4-update-icon-cache -q -f "$SAI/share/icons/Adwaita" || true
fi

# GTK and GLib texts (dialogs, buttons) in pt, es and fr
for l in pt es fr; do
    for mo in gtk40 glib20; do
        [ -f "$P/share/locale/$l/LC_MESSAGES/$mo.mo" ] || continue
        mkdir -p "$SAI/share/locale/$l/LC_MESSAGES"
        cp "$P/share/locale/$l/LC_MESSAGES/$mo.mo" "$SAI/share/locale/$l/LC_MESSAGES/"
    done
done

# The flags font: Windows has no flag emoji (packaging/windows/bandeiras.py made it; letra.rs loads it)
mkdir -p "$SAI/share/fonts"
cp "$R/packaging/windows/LogBeamLinkFlags.ttf" "$SAI/share/fonts/"

# Licences
mkdir -p "$SAI/licencas"
cp "$R/LICENSE" "$SAI/licencas/LICENSE.txt"
cp "$R/packaging/copyright" "$SAI/licencas/copyright.txt"
cp "$R/data/cty.dat.LICENSE" "$SAI/licencas/cty.dat.LICENSE.txt"
cp "$R/packaging/windows/LogBeamLinkFlags.LICENCE.txt" "$SAI/licencas/"

echo "loaders.cache (primeiras entradas):"
grep -m 3 '\.dll' "$SAI/$PB/loaders.cache" || true
du -sh "$SAI"
