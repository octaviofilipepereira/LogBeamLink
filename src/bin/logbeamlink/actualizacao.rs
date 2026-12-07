// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! The version check (asked by the author, 07/12/2026): when the program opens, it reads the version.json of the
//! LogBeamLink page (the same file the download buttons use) and, if there is a newer version, says so and how to
//! update in the way this copy was installed: LogBeamOS, .deb, RPM, AUR, Windows, or built from the code. It can be
//! turned off in Settings → System. Only the program's name and version are sent (in the User-Agent).

use anyhow::{Context, Result, ensure};
use std::time::Duration;

pub const URL: &str = "https://logbeam.org/logbeamlink/version.json";
pub const PAGINA: &str = "https://logbeam.org/logbeamlink/";

/// How this copy was installed. Each package says so when it builds (LOGBEAMLINK_FORMATO=deb, rpm or aur);
/// LogBeamOS is seen when the program runs (/etc/logbeamos-release), and Windows by the build itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Formato {
    LogBeamOS,
    Deb,
    Rpm,
    Aur,
    Windows,
    Codigo,
}

pub fn formato() -> Formato {
    if cfg!(windows) {
        return Formato::Windows;
    }
    if std::path::Path::new("/etc/logbeamos-release").exists() {
        return Formato::LogBeamOS;
    }
    do_pacote(option_env!("LOGBEAMLINK_FORMATO"))
}

fn do_pacote(valor: Option<&str>) -> Formato {
    match valor {
        Some("deb") => Formato::Deb,
        Some("rpm") => Formato::Rpm,
        Some("aur") => Formato::Aur,
        _ => Formato::Codigo,
    }
}

/// A way of installing by its short name (the demonstration, for the pictures of each message).
pub fn de_nome(nome: &str) -> Option<Formato> {
    match nome {
        "os" => Some(Formato::LogBeamOS),
        "deb" => Some(Formato::Deb),
        "rpm" => Some(Formato::Rpm),
        "aur" => Some(Formato::Aur),
        "windows" => Some(Formato::Windows),
        "codigo" => Some(Formato::Codigo),
        _ => None,
    }
}

/// The next minor version (the demonstration's "new version": 1.2.0 → 1.3.0).
pub fn seguinte(v: &str) -> String {
    let (n, _, _, _) = chave(v);
    format!("{}.{}.0", n[0], n[1] + 1)
}

/// The key of the text that says how to update.
pub fn como(f: Formato) -> &'static str {
    match f {
        Formato::LogBeamOS => "up_how_os",
        Formato::Deb => "up_how_deb",
        Formato::Rpm => "up_how_rpm",
        Formato::Aur => "up_how_aur",
        Formato::Windows => "up_how_win",
        Formato::Codigo => "up_how_src",
    }
}

/// Whether the window offers to open the download page (not in LogBeamOS, which updates by itself).
pub fn com_pagina(f: Formato) -> bool {
    f != Formato::LogBeamOS
}

/// Sort key of a version as the packages write it: 1.2.0 < 1.2.0-1 < 1.3.0~rc1 < 1.3.0 (a "v" in front, and
/// "-rc" as Cargo writes it, also count).
fn chave(v: &str) -> (Vec<u32>, u32, u8, u32) {
    let v = v.trim().trim_start_matches('v').replace("-rc", "~rc");
    let (base, rc) = match v.split_once("~rc") {
        Some((b, n)) => (b.to_string(), Some(n.parse().unwrap_or(0))),
        None => (v.clone(), None),
    };
    let (numeros, revisao) = match base.split_once('-') {
        Some((n, r)) => (n.to_string(), r.parse().unwrap_or(0)),
        None => (base, 0),
    };
    let mut n: Vec<u32> = numeros.split('.').map(|x| x.parse().unwrap_or(0)).collect();
    n.resize(n.len().max(3), 0);
    (n, revisao, if rc.is_some() { 0 } else { 1 }, rc.unwrap_or(0))
}

/// Whether `publicada` is newer than `esta`.
pub fn mais_nova(publicada: &str, esta: &str) -> bool {
    chave(publicada) > chave(esta)
}

/// The version on the page. Runs in its own thread (up to 15 s without an answer).
pub fn publicada() -> Result<String> {
    let (estado, corpo) = echolink::http::get(URL, Duration::from_secs(15))?;
    ensure!(estado == 200, "HTTP {estado}");
    le_versao(&corpo)
}

fn le_versao(json: &str) -> Result<String> {
    let j: serde_json::Value = serde_json::from_str(json).context("version.json")?;
    let v = j["version"].as_str().context("version.json without \"version\"")?;
    ensure!(!v.is_empty() && v.len() < 40 && v.chars().all(|c| c.is_ascii_alphanumeric() || ".-~".contains(c)), "odd version {v:?}");
    Ok(v.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_versions_in_the_packages_order() {
        assert!(mais_nova("1.3.0", "1.2.0"));
        assert!(mais_nova("1.2.0-1", "1.2.0"));
        assert!(mais_nova("1.2.1", "1.2.0-3"));
        assert!(mais_nova("1.3.0", "1.3.0~rc2"));
        assert!(mais_nova("1.3.0~rc2", "1.3.0~rc1"));
        assert!(mais_nova("1.3.0~rc1", "1.2.0"));
        assert!(mais_nova("1.10.0", "1.9.0"));
        assert!(mais_nova("v1.3.0", "1.3.0-rc1"));
        assert!(!mais_nova("1.2.0", "1.2.0"));
        assert!(!mais_nova("1.2", "1.2.0"));
        assert!(!mais_nova("1.2.0", "1.2.0-1"));
        assert!(!mais_nova("1.3.0~rc1", "1.3.0"));
        assert_eq!(seguinte("1.2.0"), "1.3.0");
        assert_eq!(seguinte("1.3.0~rc1"), "1.4.0");
        assert!(mais_nova(&seguinte(&echolink::versao()), &echolink::versao()));
    }

    #[test]
    fn reads_the_version_of_the_page() {
        let pagina = r#"{"version": "1.2.0", "released": "2026-12-06", "linux": {"amd64": {"download": "x"}}}"#;
        assert_eq!(le_versao(pagina).unwrap(), "1.2.0");
        assert!(le_versao("{}").is_err());
        assert!(le_versao("<html>").is_err());
        assert!(le_versao(r#"{"version": "1.2.0; rm -rf"}"#).is_err());
    }

    #[test]
    fn each_package_its_way_to_update() {
        assert_eq!(do_pacote(Some("deb")), Formato::Deb);
        assert_eq!(do_pacote(Some("rpm")), Formato::Rpm);
        assert_eq!(do_pacote(Some("aur")), Formato::Aur);
        assert_eq!(do_pacote(None), Formato::Codigo);
        assert_eq!(do_pacote(Some("outro")), Formato::Codigo);
        for (nome, f) in [("os", Formato::LogBeamOS), ("deb", Formato::Deb), ("rpm", Formato::Rpm), ("aur", Formato::Aur), ("windows", Formato::Windows), ("codigo", Formato::Codigo)] {
            assert_eq!(de_nome(nome), Some(f));
            // t() gives the key itself back when there is no text for it
            assert_ne!(crate::textos::t(como(f)), como(f), "{f:?}");
        }
        assert!(!com_pagina(Formato::LogBeamOS) && com_pagina(Formato::Rpm));
    }
}
