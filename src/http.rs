// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! HTTPS, for the version check (logbeam.org), the network test and Call CQ (www.echolink.org): ureq on rustls
//! with the ring cryptography (no OpenSSL to install, the same on Linux and Windows) and the Mozilla root
//! certificates built in. Only the program's name and version go in the User-Agent.

use anyhow::{Context, Result};
use std::sync::Once;
use std::time::Duration;

static CRIPTOGRAFIA: Once = Once::new();

fn agente(espera: Duration) -> ureq::Agent {
    CRIPTOGRAFIA.call_once(|| {
        // only fails when another one is already installed, which is just as good. ring has no post-quantum key
        // exchange (hence the warning), but the other one, aws-lc-rs, needs cmake and nasm to build on Windows;
        // the servers asked here all speak the usual TLS 1.2/1.3
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::Rustls)
        .root_certs(ureq::tls::RootCerts::WebPki)
        .build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_global(Some(espera))
        .http_status_as_error(false)
        .user_agent(format!("LogBeamLink/{}", crate::versao()))
        .build()
        .into()
}

/// A page, with the HTTP status (an error status is not an error here: the caller decides).
pub fn get(url: &str, espera: Duration) -> Result<(u16, String)> {
    let mut r = agente(espera).get(url).call().with_context(|| format!("GET {url}"))?;
    let estado = r.status().as_u16();
    let corpo = r.body_mut().read_to_string().with_context(|| format!("GET {url}: reading the answer"))?;
    Ok((estado, corpo))
}

/// A JSON body sent with POST, with extra headers; the answer and its HTTP status.
pub fn post_json(url: &str, cabecalhos: &[(&str, &str)], corpo: &str, espera: Duration) -> Result<(u16, String)> {
    let mut pedido = agente(espera).post(url);
    for (nome, valor) in cabecalhos {
        pedido = pedido.header(*nome, *valor);
    }
    let mut r = pedido.content_type("application/json").send(corpo).with_context(|| format!("POST {url}"))?;
    let estado = r.status().as_u16();
    let texto = r.body_mut().read_to_string().with_context(|| format!("POST {url}: reading the answer"))?;
    Ok((estado, texto))
}
