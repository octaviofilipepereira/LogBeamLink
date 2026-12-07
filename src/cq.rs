// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! Call CQ (1.3.0): the station asks the EchoLink server for a QSO with someone it does not know yet, the way the
//! official program does it (Station → Call CQ). Three POSTs to www.echolink.org, each with the callsign in the
//! address and the password (Base64) in the X-EchoLink-Auth header:
//!
//! - `register`: who we are (callsign, node type, country) and whom we accept (languages, node types, countries;
//!   no country = any) and refuse (callsigns). The official program does not read the answer: only a request that
//!   fails is told.
//! - `find`, every 15 seconds: `{"error":"No match"}` = nobody yet, go on; "Callsign not registered (for CQ)" =
//!   the call has ended on the server; `{"result":"Match","matchedCallsign":…,"matchedInternetAddress":…}` = the
//!   station to connect to.
//! - `cancel`: the call ends.
//!
//! The body of `find` and `cancel` holds only the callsign.

use crate::http;
use base64ct::{Base64, Encoding};
use serde::Serialize;
use serde_json::{Value, json};
use std::net::Ipv4Addr;
use std::time::Duration;

const SERVIDOR: &str = "https://www.echolink.org/cqqserver/cqq/";
/// How often the server is asked for a match (the official program's 15 seconds).
pub const INTERVALO: Duration = Duration::from_secs(15);
const ESPERA_HTTP: Duration = Duration::from_secs(15);

/// The node types, as the server names them: users, links, repeaters.
pub const TIPOS: [&str; 3] = ["U", "L", "R"];

/// What is sent when the call starts.
#[derive(Clone, Debug, PartialEq)]
pub struct Pedido {
    pub indicativo: String,
    /// Through a proxy (the official program's internetAddress, sent only when true).
    pub por_proxy: bool,
    /// Our node type: "U", "L" or "R".
    pub tipo: String,
    /// Our country (ISO 3166, two letters; empty when unknown).
    pub pais: String,
    /// The languages accepted (ISO 639-1, and "14" Mandarin and "12" Cantonese, as the EchoLink list has them).
    pub linguas: Vec<String>,
    /// The node types accepted.
    pub tipos: Vec<String>,
    /// The countries accepted; none = any.
    pub paises: Vec<String>,
    /// The callsigns refused (the last contacts and the refusal list).
    pub recusa: Vec<String>,
}

/// The JSON of `register`, with the official program's names and order (a struct: serde_json's maps sort the keys).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Registo<'a> {
    callsign: &'a str,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    internet_address: bool,
    node_type: &'a str,
    country_code: &'a str,
    accept_language_codes: &'a [String],
    accept_node_types: &'a [String],
    accept_country_codes: &'a [String],
    decline_callsigns: &'a [String],
}

impl Pedido {
    /// The JSON of `register`.
    pub fn corpo(&self) -> String {
        let r = Registo {
            callsign: &self.indicativo,
            internet_address: self.por_proxy,
            node_type: &self.tipo,
            country_code: &self.pais,
            accept_language_codes: &self.linguas,
            accept_node_types: &self.tipos,
            accept_country_codes: &self.paises,
            decline_callsigns: &self.recusa,
        };
        serde_json::to_string(&r).unwrap_or_default()
    }
}

/// The node type of a callsign: "-L" links, "-R" repeaters, the rest users.
pub fn tipo_de(indicativo: &str) -> &'static str {
    let c = indicativo.trim().to_uppercase();
    if c.ends_with("-L") {
        "L"
    } else if c.ends_with("-R") {
        "R"
    } else {
        "U"
    }
}

/// What `find` answered.
#[derive(Clone, Debug, PartialEq)]
pub enum Resposta {
    /// Nobody yet: ask again in 15 seconds.
    Nada,
    /// A station answered.
    Par { indicativo: String, endereco: Option<Ipv4Addr> },
    /// The server no longer has the call (it ended there).
    Acabou,
    /// Anything else the server said, or an answer that can't be read.
    Erro(String),
}

/// Reads the answer of `find` as the official program does: the error first, then the match.
pub fn le_resposta(texto: &str) -> Resposta {
    let Ok(v) = serde_json::from_str::<Value>(texto) else {
        return Resposta::Erro("Parse error".into());
    };
    let campo = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").trim().to_string();
    let erro = campo("error");
    if !erro.is_empty() {
        return match erro.as_str() {
            "No match" => Resposta::Nada,
            "Callsign not registered for CQ" | "Callsign not registered" => Resposta::Acabou,
            _ => Resposta::Erro(erro),
        };
    }
    if campo("result") == "Match" {
        let indicativo = campo("matchedCallsign").to_uppercase();
        if !indicativo.is_empty() {
            return Resposta::Par { endereco: campo("matchedInternetAddress").parse().ok(), indicativo };
        }
    }
    Resposta::Nada
}

/// The password as the official program sends it: its bytes (Windows-1252, the same as Latin-1 for what a password
/// holds) in Base64.
pub fn autenticacao(senha: &str) -> String {
    let bytes: Vec<u8> = senha.chars().map(|c| if (c as u32) < 256 { c as u8 } else { b'?' }).collect();
    Base64::encode_string(&bytes)
}

fn url(operacao: &str, indicativo: &str) -> String {
    format!("{SERVIDOR}{operacao}?call={}", indicativo.trim().to_uppercase())
}

fn envia(operacao: &str, indicativo: &str, senha: &str, corpo: &str) -> Result<String, String> {
    let auth = autenticacao(senha);
    match http::post_json(&url(operacao, indicativo), &[("X-EchoLink-Auth", &auth)], corpo, ESPERA_HTTP) {
        Ok((200, texto)) => {
            crate::log!("Call CQ {operacao}: {}", texto.trim());
            Ok(texto)
        }
        Ok((estado, texto)) => {
            crate::log!("Call CQ {operacao}: HTTP {estado} {}", texto.trim());
            Err(format!("HTTP {estado}"))
        }
        Err(e) => {
            crate::log!("Call CQ {operacao}: {e:#}");
            Err(format!("{e:#}"))
        }
    }
}

fn so_indicativo(indicativo: &str) -> String {
    json!({ "callsign": indicativo.trim().to_uppercase() }).to_string()
}

/// Starts the call. What is sent goes to the activity log, beside the answer (the password goes in a header, never
/// in it). An error the server writes in the answer is told too (the official program only tells a request that
/// fails).
pub fn regista(senha: &str, p: &Pedido) -> Result<(), String> {
    let corpo = p.corpo();
    crate::log!("Call CQ register, sent: {corpo}");
    let texto = envia("register", &p.indicativo, senha, &corpo)?;
    match le_resposta(&texto) {
        Resposta::Erro(e) if e != "Parse error" => Err(e),
        _ => Ok(()),
    }
}

/// Asks whether a station answered.
pub fn procura(indicativo: &str, senha: &str) -> Resposta {
    match envia("find", indicativo, senha, &so_indicativo(indicativo)) {
        Ok(texto) => le_resposta(&texto),
        Err(e) => Resposta::Erro(e),
    }
}

/// Ends the call.
pub fn cancela(indicativo: &str, senha: &str) {
    let _ = envia("cancel", indicativo, senha, &so_indicativo(indicativo));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pedido() -> Pedido {
        Pedido {
            indicativo: "CT7DEMO".into(),
            por_proxy: false,
            tipo: "U".into(),
            pais: "PT".into(),
            linguas: vec!["pt".into(), "en".into()],
            tipos: vec!["U".into(), "L".into()],
            paises: vec![],
            recusa: vec!["CT1DEMO-R".into()],
        }
    }

    #[test]
    fn the_register_body_as_the_official_program_sends_it() {
        assert_eq!(
            pedido().corpo(),
            r#"{"callsign":"CT7DEMO","nodeType":"U","countryCode":"PT","acceptLanguageCodes":["pt","en"],"acceptNodeTypes":["U","L"],"acceptCountryCodes":[],"declineCallsigns":["CT1DEMO-R"]}"#
        );
        let p = Pedido { por_proxy: true, ..pedido() };
        assert!(p.corpo().starts_with(r#"{"callsign":"CT7DEMO","internetAddress":true,"nodeType":"U""#));
    }

    #[test]
    fn answers_of_find() {
        assert_eq!(le_resposta(r#"{"error":"No match"}"#), Resposta::Nada);
        assert_eq!(le_resposta(r#"{"error":"Callsign not registered for CQ"}"#), Resposta::Acabou);
        assert_eq!(le_resposta(r#"{"error":"Callsign not registered"}"#), Resposta::Acabou);
        assert_eq!(le_resposta(r#"{"error":"Server busy"}"#), Resposta::Erro("Server busy".into()));
        assert_eq!(le_resposta("<html>"), Resposta::Erro("Parse error".into()));
        assert_eq!(
            le_resposta(r#"{"result":"Match","matchedCallsign":"ea4demo","matchedInternetAddress":"192.0.2.7"}"#),
            Resposta::Par { indicativo: "EA4DEMO".into(), endereco: Some(Ipv4Addr::new(192, 0, 2, 7)) }
        );
        assert_eq!(
            le_resposta(r#"{"result":"Match","matchedCallsign":"EA4DEMO","matchedInternetAddress":""}"#),
            Resposta::Par { indicativo: "EA4DEMO".into(), endereco: None }
        );
        assert_eq!(le_resposta(r#"{"result":"OK"}"#), Resposta::Nada);
    }

    #[test]
    fn node_types_and_the_password() {
        assert_eq!(tipo_de("CT7DEMO"), "U");
        assert_eq!(tipo_de("ct1demo-l"), "L");
        assert_eq!(tipo_de("CT1DEMO-R"), "R");
        assert_eq!(autenticacao("abc"), "YWJj");
        // é is one byte (0xE9), as in Windows-1252
        assert_eq!(autenticacao("é"), "6Q==");
        assert_eq!(url("find", " ct7demo "), "https://www.echolink.org/cqqserver/cqq/find?call=CT7DEMO");
    }
}
