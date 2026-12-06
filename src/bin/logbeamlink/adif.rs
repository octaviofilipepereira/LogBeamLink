// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! The history saved to an .adi file, for any logging program. The QSOs are not handed to LogBeam Uplink: an
//! EchoLink QSO goes through the internet, not by radio, and would be counted in the log as a radio one.
//!
//! An EchoLink QSO has no band and no mode; the station may say in the Settings which ones go in the file (some
//! logging programs won't import a QSO without them). PROP_MODE is INTERNET.

use crate::historico::Contacto;
use std::io::Write;
use std::path::Path;

/// One ADIF field ("<CALL:6>CT1ABC "); the length counts characters, as ADIF says.
fn campo(out: &mut String, nome: &str, valor: &str) {
    let valor = valor.trim();
    if !valor.is_empty() {
        out.push_str(&format!("<{nome}:{}>{valor} ", valor.chars().count()));
    }
}

/// Days since 1970-01-01 -> (year, month, day) (H. Hinnant's algorithm).
fn civil(dias: i64) -> (i64, u32, u32) {
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// Seconds since 1970 (UTC) -> ("YYYYMMDD", "HHMMSS"), as ADIF writes them.
pub fn data_hora(segundos: i64) -> (String, String) {
    let (a, m, d) = civil(segundos.div_euclid(86_400));
    let s = segundos.rem_euclid(86_400);
    (format!("{a:04}{m:02}{d:02}"), format!("{:02}{:02}{:02}", s / 3600, s / 60 % 60, s % 60))
}

/// "CT1ABC-R" -> "CT1ABC" (the node suffix is not part of the callsign).
pub fn indicativo(call: &str) -> String {
    let c = call.trim().to_uppercase();
    match c.rsplit_once('-') {
        Some((base, "L" | "R")) => base.to_string(),
        _ => c,
    }
}

/// Whether a QSO with this station goes to the file: never a conference nor the echo test.
pub fn conta(call: &str) -> bool {
    let c = call.trim();
    !c.is_empty() && !c.starts_with('*')
}

/// One QSO as an ADIF record (ending in <EOR>).
pub fn registo(c: &Contacto, meu: &str, banda: &str, modo: &str) -> String {
    let mut r = String::new();
    let (data, hora) = data_hora(c.inicio);
    let (data_fim, hora_fim) = data_hora(c.inicio + c.duracao as i64);
    campo(&mut r, "CALL", &indicativo(&c.indicativo));
    campo(&mut r, "QSO_DATE", &data);
    campo(&mut r, "TIME_ON", &hora);
    if data_fim != data {
        campo(&mut r, "QSO_DATE_OFF", &data_fim);
    }
    campo(&mut r, "TIME_OFF", &hora_fim);
    campo(&mut r, "BAND", &banda.to_lowercase());
    campo(&mut r, "MODE", &modo.to_uppercase());
    campo(&mut r, "PROP_MODE", "INTERNET");
    campo(&mut r, "STATION_CALLSIGN", &meu.to_uppercase());
    let nota = if c.no > 0 { format!("EchoLink {} node {}", c.indicativo.to_uppercase(), c.no) } else { format!("EchoLink {}", c.indicativo.to_uppercase()) };
    campo(&mut r, "COMMENT", &nota);
    r.push_str("<EOR>\n");
    r
}

/// The history in an .adi file (newest first, as in the window), without conferences and the echo test.
/// Returns how many QSOs went into it.
pub fn exporta(caminho: &Path, contactos: &[Contacto], meu: &str, banda: &str, modo: &str) -> std::io::Result<usize> {
    let mut texto = String::from("LogBeamLink ADIF export\n");
    campo(&mut texto, "ADIF_VER", "3.1.4");
    campo(&mut texto, "PROGRAMID", "LogBeamLink");
    campo(&mut texto, "PROGRAMVERSION", &echolink::versao());
    texto.push_str("<EOH>\n");
    let mut n = 0;
    for c in contactos.iter().filter(|c| conta(&c.indicativo)) {
        texto.push_str(&registo(c, meu, banda, modo));
        n += 1;
    }
    let mut f = std::fs::File::create(caminho)?;
    f.write_all(texto.as_bytes())?;
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_times() {
        assert_eq!(data_hora(0), ("19700101".into(), "000000".into()));
        // 30/11/2026 23:12:00 UTC
        assert_eq!(data_hora(1_795_996_800 + 23 * 3600 + 12 * 60), ("20261130".into(), "231200".into()));
        // 29/02/2024 12:00:05 UTC
        assert_eq!(data_hora(1_709_208_005), ("20240229".into(), "120005".into()));
    }

    #[test]
    fn an_adif_record() {
        let c = Contacto { indicativo: "CT1DEMO-R".into(), no: 200006, inicio: 1_795_996_800 + 23 * 3600 + 58 * 60, duracao: 252 };
        let r = registo(&c, "ct7demo", "2M", "fm");
        assert_eq!(
            r,
            "<CALL:7>CT1DEMO <QSO_DATE:8>20261130 <TIME_ON:6>235800 <QSO_DATE_OFF:8>20261201 <TIME_OFF:6>000212 \
             <BAND:2>2m <MODE:2>FM <PROP_MODE:8>INTERNET <STATION_CALLSIGN:7>CT7DEMO \
             <COMMENT:30>EchoLink CT1DEMO-R node 200006 <EOR>\n"
        );
        // without band and mode the fields are left out
        assert!(!registo(&c, "CT7DEMO", "", "").contains("<BAND"));
    }

    /// The file: header, then one record per QSO, without conferences and the echo test.
    #[test]
    fn the_exported_file() {
        let pasta = std::env::temp_dir().join(format!("llink-adif-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let ficheiro = pasta.join("teste.adi");
        let lista = vec![
            Contacto { indicativo: "CT1DEMO".into(), no: 200001, inicio: 1_795_996_800, duracao: 60 },
            Contacto { indicativo: "*ECHOTEST*".into(), no: 9999, inicio: 1_795_996_900, duracao: 30 },
            Contacto { indicativo: "EA1DEMO-R".into(), no: 300002, inicio: 1_795_997_000, duracao: 90 },
        ];
        assert_eq!(exporta(&ficheiro, &lista, "CT7DEMO", "", "").unwrap(), 2);
        let texto = std::fs::read_to_string(&ficheiro).unwrap();
        std::fs::remove_dir_all(&pasta).ok();
        assert!(texto.contains("<EOH>\n<CALL:7>CT1DEMO <QSO_DATE:8>20261130 <TIME_ON:6>000000 "), "{texto}");
        assert_eq!(texto.matches("<EOR>").count(), 2);
        assert!(!texto.contains("ECHOTEST") && !texto.contains("<BAND"));
    }

    #[test]
    fn what_goes_to_the_file() {
        assert!(conta("CT1ABC"));
        assert!(conta("CT1ABC-R"));
        assert!(conta("CT1ABC-L"));
        assert!(!conta("*ECHOTEST*"));
        assert!(!conta("*EUROPA*"));
        assert!(!conta(" "));
        assert_eq!(indicativo("ct1abc-l"), "CT1ABC");
        assert_eq!(indicativo("EA8/CT1ABC"), "EA8/CT1ABC");
    }
}
