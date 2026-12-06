#!/usr/bin/env python3
# Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
# © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
# Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
"""The flags font of LogBeamLink for Windows: packaging/windows/LogBeamLinkFlags.ttf.

Windows has no flag emoji, and Pango draws every emoji run with Segoe UI Emoji, which shows the two letters of the
country. This takes "Twemoji Country Flags" (country-flag-emoji-polyfill 0.1.10 by TalkJS, MIT; the flags of
Twemoji, CC-BY 4.0) and gives each flag a character of the Supplementary Private Use Area-A as well, which Pango
does not treat as emoji, so the font is found through the family list of the window:
    U+F0000 + 26 x (first letter) + (second letter)    the two-letter ISO codes (A = 0)
    U+F02A4, U+F02A5, U+F02A6                         England, Scotland and Wales
The drawings of the flags are not changed. Each colour glyph gets an outline made of its own layers (a composite
glyph): in the original the base glyphs are empty, and Windows (DirectWrite, through cairo) takes the size of a colour
glyph from its outline, so the flags came out blank (06/12/2026). The family is renamed "LogBeamLink Flags" and the
licence goes into the name table. paises.rs (bandeira_propria) makes the same characters.

Usage (fontTools and brotli): bandeiras.py TwemojiCountryFlags.woff2 LogBeamLinkFlags.ttf
The WOFF2 file is package/dist/TwemojiCountryFlags.woff2 of
https://registry.npmjs.org/country-flag-emoji-polyfill/-/country-flag-emoji-polyfill-0.1.10.tgz
"""

import hashlib
import sys

from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont

# package/dist/TwemojiCountryFlags.woff2 of country-flag-emoji-polyfill 0.1.10 (npm shasum ecf854d6…)
WOFF2_SHA256 = "9f04f14429bb6a9f415c7a4dd902a918d7e81a4f7526c415496fdb063954e3b8"
FAMILIA = "LogBeamLink Flags"
PUA = 0xF0000
SUBDIVISOES = {"gbeng": 676, "gbsct": 677, "gbwls": 678}
RI = 0x1F1E6


def ligaduras(fonte):
    """(codepoints of the sequence, flag glyph) of every ligature of GSUB."""
    cmap = {nome: c for c, nome in fonte.getBestCmap().items()}
    for lookup in fonte["GSUB"].table.LookupList.Lookup:
        for sub in lookup.SubTable:
            tipo = lookup.LookupType
            if tipo == 7:
                tipo, sub = sub.ExtensionLookupType, sub.ExtSubTable
            if tipo != 4:
                continue
            for primeiro, ligs in sub.ligatures.items():
                for lig in ligs:
                    yield [cmap[g] for g in [primeiro] + list(lig.Component)], lig.LigGlyph


def caracter(seq):
    """The private character of a flag sequence, or None."""
    if len(seq) == 2 and all(RI <= c < RI + 26 for c in seq):
        return PUA + 26 * (seq[0] - RI) + (seq[1] - RI)
    if len(seq) > 2 and seq[0] == 0x1F3F4 and seq[-1] == 0xE007F:
        etiqueta = "".join(chr(c - 0xE0000) for c in seq[1:-1])
        if etiqueta in SUBDIVISOES:
            return PUA + SUBDIVISOES[etiqueta]
    return None


def preenche_bases(fonte):
    """Gives each empty base glyph of COLR its own layers as outline (components at the same place). Returns how many."""
    glyf, hmtx = fonte["glyf"], fonte["hmtx"]
    desenhos = fonte.getGlyphSet()
    feitos = 0
    for base, camadas in fonte["COLR"].ColorLayers.items():
        if glyf[base].numberOfContours != 0:
            continue
        nomes = [c.name for c in camadas if glyf[c.name].numberOfContours != 0]
        assert nomes, f"{base}: no layer with an outline"
        caneta = TTGlyphPen(desenhos)
        for nome in nomes:
            caneta.addComponent(nome, (1, 0, 0, 1, 0, 0))
        novo = caneta.glyph()
        novo.recalcBounds(glyf)
        glyf[base] = novo
        hmtx[base] = (hmtx[base][0], novo.xMin)
        feitos += 1
    return feitos


def main():
    origem, destino = sys.argv[1], sys.argv[2]
    with open(origem, "rb") as f:
        dados = f.read()
    soma = hashlib.sha256(dados).hexdigest()
    assert soma == WOFF2_SHA256, f"{origem}: sha256 {soma}, not the one of 0.1.10"
    fonte = TTFont(origem, recalcTimestamp=False)
    fonte.flavor = None
    cores = fonte["COLR"].ColorLayers
    novos = {}
    for seq, glifo in ligaduras(fonte):
        c = caracter(seq)
        if c is None:
            print("  sem caracter:", [hex(x) for x in seq])
            continue
        assert glifo in cores, f"{glifo} has no colours"
        assert c not in novos, hex(c)
        novos[c] = glifo
    assert all(PUA + n in novos for n in SUBDIVISOES.values()), "England, Scotland or Wales missing"
    for t in fonte["cmap"].tables:
        assert t.format == 12, t.format
        t.cmap.update(novos)
    preenchidos = preenche_bases(fonte)
    nomes = fonte["name"]
    for i in (0, 1, 2, 3, 4, 6, 13, 14, 16, 17):
        nomes.removeNames(nameID=i)
    versao = str(nomes.getName(5, 3, 1, 0x409) or "Version 0.6.0")
    for i, texto in {
        0: "Flags: Twemoji, Copyright 2020 Twitter, Inc and other contributors (CC-BY 4.0). "
        "Font: country-flag-emoji-polyfill, Copyright (c) 2022 TalkJS (MIT).",
        1: FAMILIA,
        2: "Regular",
        3: f"{FAMILIA} {versao} (Twemoji Country Flags)",
        4: FAMILIA,
        6: "LogBeamLinkFlags-Regular",
        13: "The flags are Twemoji, CC-BY 4.0. Changed for LogBeamLink: each flag also on a character of the "
        "Supplementary Private Use Area-A (U+F0000 to U+F02A6), each colour glyph given an outline made of its own "
        "layers, and the family renamed. The drawings are not changed.",
        14: "https://creativecommons.org/licenses/by/4.0/",
    }.items():
        nomes.setName(texto, i, 3, 1, 0x409)
    fonte.save(destino)
    print(f"{destino}: {len(novos)} flags on private characters ({len(novos) - len(SUBDIVISOES)} countries), "
          f"{preenchidos} colour glyphs given an outline")


if __name__ == "__main__":
    main()
