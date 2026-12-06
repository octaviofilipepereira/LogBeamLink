// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! The country of a callsign and its flag. The prefixes come from cty.dat (Country Files by Jim Reisert AD1C, MIT
//! licence, data/cty.dat, read into the program): exact callsigns first, then the longest prefix. The entity is
//! turned into an ISO 3166 code by paises_tabela.rs, and the code into a flag emoji (on Windows, into a character
//! of the program's flags font: see letra.rs).

use crate::paises_tabela::ENTIDADES;
use std::collections::HashMap;
use std::sync::OnceLock;

/// cty.dat is Latin-1 text.
const CTY: &[u8] = include_bytes!("../../../data/cty.dat");

/// A DXCC entity of cty.dat: its country, continent and position.
pub struct Entidade {
    /// ISO code ("" = no flag).
    pub codigo: &'static str,
    /// EU, AF, AS, NA, SA, OC (two letters, as in cty.dat).
    pub continente: String,
    pub lat: f32,
    /// East positive (cty.dat has West positive).
    pub lon: f32,
    /// The entity's main prefix ("CT", "CT3", "EA8").
    pub prefixo: String,
}

struct Prefixos {
    /// The entities, in the order of cty.dat.
    entidades: Vec<Entidade>,
    exactos: HashMap<String, usize>,
    prefixos: HashMap<String, usize>,
    maior: usize,
    /// For each country: the entity that stands for it (the shortest main prefix: Spain for ES, not the Canary
    /// Islands), for its continent and its place on the map.
    principal: HashMap<&'static str, usize>,
}

/// A prefix or callsign of cty.dat without its overrides: (CQ zone) [ITU zone] <lat/lon> {continent} ~UTC offset~.
fn limpa(t: &str) -> &str {
    let fim = t.find(['(', '[', '<', '{', '~']).unwrap_or(t.len());
    t[..fim].trim()
}

fn tabela() -> &'static Prefixos {
    static P: OnceLock<Prefixos> = OnceLock::new();
    P.get_or_init(|| {
        let texto: String = CTY.iter().map(|&b| b as char).collect();
        let iso: HashMap<&str, &'static str> = ENTIDADES.iter().copied().collect();
        let mut p = Prefixos {
            entidades: Vec::new(),
            exactos: HashMap::new(),
            prefixos: HashMap::new(),
            maior: 0,
            principal: HashMap::new(),
        };
        let mut actual = 0usize;
        for linha in texto.lines() {
            if linha.trim().is_empty() {
                continue;
            }
            if !linha.starts_with([' ', '\t']) {
                // Entity: name: CQ: ITU: continent: lat: lon: offset: primary prefix:
                let campos: Vec<&str> = linha.split(':').map(str::trim).collect();
                actual = p.entidades.len();
                let numero = |i: usize| campos.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
                let pri = campos.get(7).map(|v| v.trim_start_matches('*')).unwrap_or("");
                let codigo = iso.get(campos[0]).copied().unwrap_or("");
                p.entidades.push(Entidade {
                    codigo,
                    continente: campos.get(3).copied().unwrap_or("").to_string(),
                    lat: numero(4),
                    lon: -numero(5),
                    prefixo: pri.to_string(),
                });
                if !pri.is_empty() {
                    p.maior = p.maior.max(pri.len());
                    p.prefixos.entry(pri.to_string()).or_insert(actual);
                }
                if !codigo.is_empty() {
                    let entidades = &p.entidades;
                    p.principal
                        .entry(codigo)
                        .and_modify(|i| {
                            if pri.len() < entidades[*i].prefixo.len() {
                                *i = actual;
                            }
                        })
                        .or_insert(actual);
                }
                continue;
            }
            for t in linha.split(',') {
                let t = limpa(t.trim().trim_end_matches(';'));
                if let Some(call) = t.strip_prefix('=') {
                    p.exactos.insert(call.to_string(), actual);
                } else if !t.is_empty() {
                    p.maior = p.maior.max(t.len());
                    p.prefixos.insert(t.to_string(), actual);
                }
            }
        }
        p
    })
}

/// The part of an EchoLink callsign that says the country: without "-R"/"-L", and for "EA8/CT1ABC" the prefix
/// before the bar; "CT1ABC/P" keeps the callsign.
fn base(indicativo: &str) -> String {
    let c = indicativo.trim().to_uppercase();
    let c = c.split('-').next().unwrap_or("").to_string();
    match c.split_once('/') {
        Some((a, b)) if a.len() <= 4 && b.len() > a.len() => a.to_string(),
        Some((a, _)) => a.to_string(),
        None => c,
    }
}

/// The ISO code of the callsign's country, or None (conferences, unknown prefixes).
pub fn codigo(indicativo: &str) -> Option<&'static str> {
    if indicativo.trim().starts_with('*') {
        return None;
    }
    let p = tabela();
    let c = base(indicativo);
    let i = p.exactos.get(&c).copied().or_else(|| {
        (1..=c.len().min(p.maior)).rev().find_map(|n| c.get(..n).and_then(|pre| p.prefixos.get(pre)).copied())
    })?;
    Some(p.entidades[i].codigo).filter(|s| !s.is_empty())
}

/// The entity that stands for a country (its continent and its place on the map).
pub fn principal(codigo: &str) -> Option<&'static Entidade> {
    let p = tabela();
    p.principal.get(codigo).map(|&i| &p.entidades[i])
}

/// Every country code that has a flag, with its entity (for the tests).
#[cfg(test)]
pub fn todos() -> Vec<(&'static str, &'static Entidade)> {
    let p = tabela();
    p.principal.iter().map(|(c, &i)| (*c, &p.entidades[i])).collect()
}

/// The continents, in the order they are shown.
pub const CONTINENTES: [&str; 6] = ["EU", "AF", "AS", "NA", "SA", "OC"];

/// On Windows, set by letra.rs once the program's flags font is loaded.
#[cfg(windows)]
pub static BANDEIRAS_PROPRIAS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The flag of an ISO code (two letters, or GB-ENG/GB-SCT/GB-WLS): the emoji, or on Windows, where there are no
/// flag emoji, the character of the program's flags font (when it is loaded and has that flag).
pub fn bandeira(codigo: &str) -> String {
    #[cfg(windows)]
    if BANDEIRAS_PROPRIAS.load(std::sync::atomic::Ordering::Relaxed) {
        if let Some(c) = bandeira_propria(codigo) {
            return c.to_string();
        }
    }
    emoji(codigo)
}

/// The character of a flag in the flags font of Windows (packaging/windows/bandeiras.py makes the same ones):
/// U+F0000 + 26 × first letter + second letter (A = 0), and U+F02A4 to U+F02A6 for England, Scotland and Wales.
/// Private characters: Pango does not take them for emoji, so the font is found through the window's family list.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
pub fn bandeira_propria(codigo: &str) -> Option<char> {
    let n = match codigo {
        "GB-ENG" => 676,
        "GB-SCT" => 677,
        "GB-WLS" => 678,
        _ => {
            let b = codigo.as_bytes();
            if b.len() != 2 || !b.iter().all(u8::is_ascii_uppercase) {
                return None;
            }
            (b[0] - b'A') as u32 * 26 + (b[1] - b'A') as u32
        }
    };
    char::from_u32(0xF0000 + n)
}

/// The flag emoji of an ISO code.
fn emoji(codigo: &str) -> String {
    if let Some(sub) = codigo.strip_prefix("GB-") {
        // black flag + tag letters "gb" + subdivision + cancel tag
        let mut s = String::from('\u{1F3F4}');
        for c in format!("gb{}", sub.to_lowercase()).chars() {
            s.push(char::from_u32(0xE0000 + c as u32).unwrap_or(' '));
        }
        s.push('\u{E007F}');
        return s;
    }
    if codigo.len() != 2 || !codigo.chars().all(|c| c.is_ascii_uppercase()) {
        return String::new();
    }
    codigo.chars().filter_map(|c| char::from_u32(0x1F1E6 + (c as u32 - 'A' as u32))).collect()
}

/// The flag of a callsign: the country's, a globe for conferences, nothing when unknown.
pub fn bandeira_de(indicativo: &str) -> String {
    if indicativo.trim().starts_with('*') {
        return "🌐".into();
    }
    codigo(indicativo).map(bandeira).unwrap_or_default()
}

/// The country's name in the session's language (paises_nomes.rs, from iso-codes).
pub fn nome(codigo: &str) -> Option<&'static str> {
    crate::paises_nomes::NOMES.iter().find(|(c, _)| *c == codigo).map(|(_, n)| n[crate::textos::lingua()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countries_of_callsigns() {
        assert_eq!(codigo("CT1ABC"), Some("PT"));
        assert_eq!(codigo("CT1ABC-R"), Some("PT"));
        assert_eq!(codigo("CU2ABC"), Some("PT"));
        assert_eq!(codigo("CT3ABC"), Some("PT"));
        assert_eq!(codigo("EA4ABC-L"), Some("ES"));
        assert_eq!(codigo("EA8ABC"), Some("ES"));
        assert_eq!(codigo("F4ABC"), Some("FR"));
        assert_eq!(codigo("DL1ABC"), Some("DE"));
        assert_eq!(codigo("G4ABC"), Some("GB-ENG"));
        assert_eq!(codigo("GM4ABC"), Some("GB-SCT"));
        assert_eq!(codigo("K1ABC"), Some("US"));
        assert_eq!(codigo("VE3ABC"), Some("CA"));
        assert_eq!(codigo("JA1ABC"), Some("JP"));
        assert_eq!(codigo("PY2ABC"), Some("BR"));
        assert_eq!(codigo("EA8/CT1ABC"), Some("ES"));
        assert_eq!(codigo("*ECHOTEST*"), None);
    }

    #[test]
    fn continents_and_places() {
        let pt = principal("PT").unwrap();
        assert_eq!((pt.continente.as_str(), pt.prefixo.as_str()), ("EU", "CT"));
        assert!((pt.lat - 39.5).abs() < 0.01 && (pt.lon + 8.0).abs() < 0.01, "Portugal is West: {}", pt.lon);
        assert_eq!(principal("ES").unwrap().prefixo, "EA");
        assert_eq!(principal("US").unwrap().continente, "NA");
        assert_eq!(principal("RU").unwrap().continente, "EU");
        assert!(todos().iter().all(|(_, e)| CONTINENTES.contains(&e.continente.as_str()) || e.continente == "AN"));
        assert!(todos().len() > 150);
    }

    #[test]
    fn flags() {
        assert_eq!(bandeira("PT"), "🇵🇹");
        assert_eq!(bandeira("GB-SCT"), "🏴\u{E0067}\u{E0062}\u{E0073}\u{E0063}\u{E0074}\u{E007F}");
        assert_eq!(bandeira(""), "");
        assert_eq!(bandeira_de("*ECHOTEST*"), "🌐");
        assert_eq!(nome("PT"), Some("Portugal"));
        assert!(nome("GB-SCT").is_some());
    }

    #[test]
    fn private_flag_characters() {
        assert_eq!(bandeira_propria("AA"), Some('\u{F0000}'));
        assert_eq!(bandeira_propria("PT"), Some('\u{F0199}'));
        assert_eq!(bandeira_propria("ZZ"), Some('\u{F02A3}'));
        assert_eq!(bandeira_propria("GB-WLS"), Some('\u{F02A6}'));
        assert_eq!(bandeira_propria(""), None);
        assert_eq!(bandeira_propria("pt"), None);
        assert_eq!(bandeira_propria("GB-NIR"), None);
    }

    const FONTE_BANDEIRAS: &[u8] = include_bytes!("../../../packaging/windows/LogBeamLinkFlags.ttf");

    fn u16_(ttf: &[u8], o: usize) -> usize {
        u16::from_be_bytes([ttf[o], ttf[o + 1]]) as usize
    }

    fn u32_(ttf: &[u8], o: usize) -> u32 {
        u32::from_be_bytes([ttf[o], ttf[o + 1], ttf[o + 2], ttf[o + 3]])
    }

    /// Where a table of a TrueType font starts.
    fn tabela(ttf: &[u8], etiqueta: &[u8; 4]) -> usize {
        let r = (0..u16_(ttf, 4)).map(|i| 12 + 16 * i).find(|&r| &ttf[r..r + 4] == etiqueta);
        u32_(ttf, r.unwrap_or_else(|| panic!("no {}", String::from_utf8_lossy(etiqueta))) + 8) as usize
    }

    /// The size of the outline of a glyph in glyf (0: an empty glyph, which Windows draws blank even with colours).
    fn tamanho_contorno(ttf: &[u8], glifo: u32) -> u32 {
        let (head, loca) = (tabela(ttf, b"head"), tabela(ttf, b"loca"));
        let g = glifo as usize;
        if u16_(ttf, head + 50) == 0 {
            2 * (u16_(ttf, loca + 2 * g + 2) - u16_(ttf, loca + 2 * g)) as u32
        } else {
            u32_(ttf, loca + 4 * g + 4) - u32_(ttf, loca + 4 * g)
        }
    }

    /// The (first, last, glyph) groups of the format 12 cmap subtables of a TrueType font.
    fn grupos_cmap(ttf: &[u8]) -> Vec<(u32, u32, u32)> {
        let u16_ = |o: usize| u16_(ttf, o);
        let u32_ = |o: usize| u32_(ttf, o);
        let cmap = tabela(ttf, b"cmap");
        let mut grupos = Vec::new();
        for i in 0..u16_(cmap + 2) {
            let sub = cmap + u32_(cmap + 4 + 8 * i + 4) as usize;
            if u16_(sub) == 12 {
                for g in 0..u32_(sub + 12) as usize {
                    let o = sub + 16 + 12 * g;
                    grupos.push((u32_(o), u32_(o + 4), u32_(o + 8)));
                }
            }
        }
        grupos
    }

    /// The flags font of Windows has the flag of every country of the table, on the character bandeira_propria
    /// gives, and each flag has an outline (06/12/2026: with the empty outlines of the original font Windows drew
    /// nothing).
    #[test]
    fn windows_flags_font_has_every_country() {
        let grupos = grupos_cmap(FONTE_BANDEIRAS);
        assert!(!grupos.is_empty());
        let glifo = |c: char| {
            let c = c as u32;
            grupos.iter().find(|&&(a, b, _)| (a..=b).contains(&c)).map(|&(a, _, g)| g + (c - a)).filter(|&g| g != 0)
        };
        let tem = |c: char| glifo(c).is_some();
        let mut n = 0;
        for (_, codigo) in crate::paises_tabela::ENTIDADES.iter().filter(|(_, c)| !c.is_empty()) {
            let c = bandeira_propria(codigo).unwrap_or_else(|| panic!("{codigo}"));
            let g = glifo(c).unwrap_or_else(|| panic!("{codigo}: U+{:X} not in the font", c as u32));
            assert!(tamanho_contorno(FONTE_BANDEIRAS, g) > 0, "{codigo}: the flag (glyph {g}) has no outline");
            n += 1;
        }
        assert!(n > 300, "{n}");
        assert!(tem(bandeira_propria("GB-SCT").unwrap()) && tem(bandeira_propria("GB-WLS").unwrap()));
        assert!(!tem('\u{F02A7}'));
    }
}
