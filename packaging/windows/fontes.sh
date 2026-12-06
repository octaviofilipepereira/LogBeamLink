#!/bin/bash
# Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
# © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
# Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
# LogBeamLink for Windows: the source of the third-party packages of the program folder, as MSYS2 published it.
# It fetches every source package that licencas/terceiros.txt lists (juntar.sh writes it) into OUT_DIR and checks
# it; a package that brings no licence file (GStreamer) gets the COPYING of its upstream archive in
# licencas/terceiros/<package>/. In the end every package has its licence, or the script fails.
# Usage (MSYS2 shell, after juntar.sh): packaging/windows/fontes.sh PROGRAM_DIR OUT_DIR
set -euo pipefail
PASTA=${1:?pasta do programa em falta}
SAI=${2:?pasta de saída em falta}
T="$PASTA/licencas/terceiros"
mkdir -p "$SAI"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

# package and source address of each entry of terceiros.txt (the package line comes just before "licence:")
awk '/^    licence: / { n = ultimo } /^    source: / { print n, $2 } { ultimo = $1 }' \
    "$PASTA/licencas/terceiros.txt" > "$TMP/lista"
[ -s "$TMP/lista" ] || { echo "terceiros.txt sem pacotes" >&2; exit 1; }

while read -r n u; do
    f="$SAI/${u##*/}"
    [ -s "$f" ] || curl -fsSL --retry 3 -o "$f" "$u"
    zstd -tq "$f"
    [ -z "$(ls -A "$T/$n")" ] || continue
    # no licence file in the package: those at the top of the upstream archive, inside the source package
    tar --zstd -tf "$f" > "$TMP/conteudo"
    a=$(grep -m1 -E '\.(tar\.(xz|gz|bz2|zst)|tgz)$' "$TMP/conteudo" || true)
    [ -n "$a" ] || { echo "$n: sem arquivo de origem em ${u##*/}" >&2; exit 1; }
    rm -rf "$TMP/x" && mkdir -p "$TMP/x"
    tar --zstd -xf "$f" -C "$TMP/x" "$a"
    tar -tf "$TMP/x/$a" > "$TMP/conteudo"
    l=$(grep -E '^[^/]+/(COPYING|LICEN[CS]E|COPYRIGHT)[^/]*$' "$TMP/conteudo" || true)
    [ -n "$l" ] || { echo "$n: sem licença em $a" >&2; exit 1; }
    tar -xf "$TMP/x/$a" -C "$TMP/x" $l
    for x in $l; do cp "$TMP/x/$x" "$T/$n/"; done
    echo "$n: licença tirada de ${a##*/}: $(for x in $l; do basename "$x"; done | paste -sd ' ')"
done < "$TMP/lista"

falta=$(for d in "$T"/*/; do [ -n "$(ls -A "$d")" ] || basename "$d"; done)
[ -z "$falta" ] || { echo "pacotes sem licença: $falta" >&2; exit 1; }
cp "$PASTA/licencas/terceiros.txt" "$SAI/"
echo "fontes: $(ls "$SAI"/*.src.tar.zst | wc -l) pacotes de origem, $(du -sh "$SAI" | cut -f1)"
echo "licenças: $(ls "$T" | wc -l) pacotes, $(find "$T" -type f | wc -l) ficheiros"
