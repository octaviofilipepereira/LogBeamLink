// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! The network test (asked by the author, 07/12/2026), done as the official EchoLink program does it: this computer
//! opens the UDP ports 5198 and 5199 and asks www.echolink.org to send a packet to each; the packets that arrive
//! show whether other stations reach this computer directly, or whether a proxy is needed (a router without the
//! ports forwarded, a firewall, carrier-grade NAT: Starlink, mobile Internet). The content of the packets is not
//! looked at, as in the official program.
//! The result is kept in a small file: by the installation for the whole computer (Linux, as root:
//! /var/lib/logbeamlink/teste-rede), or for the user (~/.local/state/logbeamlink/teste-rede;
//! %LOCALAPPDATA%\logbeamlink\teste-rede on Windows). It names the computer (/etc/machine-id), so that a result
//! made while building a system image is not taken for the computer's own.

use anyhow::{Context, Result};
use std::net::UdpSocket;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const PORTAS: [u16; 2] = [crate::qso::AUDIO_PORT, crate::qso::CTRL_PORT];
const URL: &str = "https://www.echolink.org/NetworkTest?fn=ping&port=5198&port=5199&nonce=";
const ESPERA_HTTP: Duration = Duration::from_secs(15);
/// How long the packets are waited for after the server's answer (the official program waits 2 s).
const ESPERA_PACOTES: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resultado {
    /// Both ports got the server's packet: the direct connection works.
    Directo,
    /// At least one port got nothing (`audio`: 5198 got its packet, `controlo`: 5199): other stations don't reach
    /// this computer directly, a proxy is needed.
    Bloqueado { audio: bool, controlo: bool },
    /// The ports are in use (by this program's own direct connection, or by another EchoLink program).
    Ocupadas,
    /// No answer from www.echolink.org (no Internet?).
    SemRede,
    /// The server did not do the test (it said so, or its answer was not understood).
    SemServico,
}

impl Resultado {
    /// Says how this computer is reached (the other results only say that the test could not be done).
    pub fn conclusivo(self) -> bool {
        matches!(self, Resultado::Directo | Resultado::Bloqueado { .. })
    }

    /// The ports that got nothing.
    pub fn falhadas(self) -> Vec<u16> {
        match self {
            Resultado::Bloqueado { audio, controlo } => {
                [(audio, PORTAS[0]), (controlo, PORTAS[1])].into_iter().filter(|(ok, _)| !ok).map(|(_, p)| p).collect()
            }
            _ => Vec::new(),
        }
    }

    /// In English, for the installation's output and the activity log.
    pub fn descricao(self) -> String {
        match self {
            Resultado::Directo => "direct connection works: UDP 5198 and 5199 reached this computer".into(),
            Resultado::Bloqueado { .. } => {
                let p: Vec<String> = self.falhadas().iter().map(u16::to_string).collect();
                format!("UDP {} did not reach this computer: a proxy is needed", p.join(" and "))
            }
            Resultado::Ocupadas => "UDP ports 5198 and 5199 are in use: test not done".into(),
            Resultado::SemRede => "no answer from www.echolink.org: test not done".into(),
            Resultado::SemServico => "the EchoLink server did not do the test".into(),
        }
    }

    fn nome(self) -> &'static str {
        match self {
            Resultado::Directo => "directo",
            Resultado::Bloqueado { .. } => "bloqueado",
            Resultado::Ocupadas => "ocupadas",
            Resultado::SemRede => "sem-rede",
            Resultado::SemServico => "sem-servico",
        }
    }
}

/// Does the test (up to some 20 s without an answer). Runs in its own thread.
pub fn testa() -> Resultado {
    let mut portas = Vec::new();
    for p in PORTAS {
        match UdpSocket::bind(("0.0.0.0", p)) {
            Ok(s) => portas.push(s),
            Err(e) => {
                crate::log!("network test: UDP port {p}: {e}");
                return Resultado::Ocupadas;
            }
        }
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0) as u32;
    let resposta = match crate::http::get(&format!("{URL}{nonce:X}"), ESPERA_HTTP) {
        Ok((200, corpo)) => corpo,
        Ok((estado, _)) => {
            crate::log!("network test: HTTP {estado}");
            return Resultado::SemServico;
        }
        Err(e) => {
            crate::log!("network test: {e:#}");
            return Resultado::SemRede;
        }
    };
    if !enviados(&resposta) {
        crate::log!("network test: the server did not send: {}", resposta.chars().take(200).collect::<String>());
        return Resultado::SemServico;
    }
    let chegou = espera(&portas, ESPERA_PACOTES);
    let r = if chegou == [true, true] { Resultado::Directo } else { Resultado::Bloqueado { audio: chegou[0], controlo: chegou[1] } };
    crate::log!("network test: {}", r.descricao());
    r
}

/// The server's answer: `{"pingTest":[{"sendResult":"success"},{"sendResult":"success"}]}`, one per port.
fn enviados(json: &str) -> bool {
    let Ok(j) = serde_json::from_str::<serde_json::Value>(json) else { return false };
    let Some(v) = j["pingTest"].as_array() else { return false };
    v.len() == PORTAS.len() && v.iter().all(|x| x["sendResult"].as_str() == Some("success"))
}

/// Which ports got a packet before `ate` runs out.
fn espera(portas: &[UdpSocket], ate: Duration) -> [bool; 2] {
    let fim = Instant::now() + ate;
    let mut chegou = [false; 2];
    let mut buf = [0u8; 2048];
    for s in portas {
        let _ = s.set_read_timeout(Some(Duration::from_millis(50)));
    }
    while Instant::now() < fim && !chegou.iter().all(|c| *c) {
        for (i, s) in portas.iter().enumerate() {
            if !chegou[i] && s.recv_from(&mut buf).is_ok() {
                chegou[i] = true;
            }
        }
    }
    chegou
}

/// A result as it is kept: what it was, when (seconds since 1970) and on which computer.
#[derive(Clone, Debug, PartialEq)]
pub struct Registo {
    pub resultado: Resultado,
    pub quando: u64,
    pub maquina: String,
}

impl Registo {
    pub fn agora(resultado: Resultado) -> Registo {
        let quando = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(1);
        Registo { resultado, quando, maquina: maquina() }
    }

    fn texto(&self) -> String {
        let recebidas: Vec<String> = match self.resultado {
            Resultado::Directo => PORTAS.iter().map(u16::to_string).collect(),
            Resultado::Bloqueado { audio, controlo } => {
                [(audio, PORTAS[0]), (controlo, PORTAS[1])].into_iter().filter(|(ok, _)| *ok).map(|(_, p)| p.to_string()).collect()
            }
            _ => Vec::new(),
        };
        format!(
            "# LogBeamLink: network test ({})\nresultado={}\nrecebidas={}\nquando={}\nmaquina={}\n",
            self.resultado.descricao(),
            self.resultado.nome(),
            recebidas.join(","),
            self.quando,
            self.maquina
        )
    }

    fn de_texto(texto: &str) -> Option<Registo> {
        let campo = |nome: &str| texto.lines().find_map(|l| l.trim().strip_prefix(nome)?.strip_prefix('=')).map(str::trim);
        let recebidas: Vec<u16> = campo("recebidas").unwrap_or("").split(',').filter_map(|p| p.trim().parse().ok()).collect();
        let resultado = match campo("resultado")? {
            "directo" => Resultado::Directo,
            "bloqueado" => Resultado::Bloqueado { audio: recebidas.contains(&PORTAS[0]), controlo: recebidas.contains(&PORTAS[1]) },
            "ocupadas" => Resultado::Ocupadas,
            "sem-rede" => Resultado::SemRede,
            "sem-servico" => Resultado::SemServico,
            _ => return None,
        };
        Some(Registo { resultado, quando: campo("quando")?.parse().ok()?, maquina: campo("maquina").unwrap_or("").to_string() })
    }
}

/// The installation's file, for the whole computer (none on Windows, whose installer runs as the user).
pub fn ficheiro_sistema() -> Option<PathBuf> {
    (!cfg!(windows)).then(|| PathBuf::from("/var/lib/logbeamlink/teste-rede"))
}

/// The user's file (the test done by the program, or by an installation without root).
pub fn ficheiro_utilizador() -> PathBuf {
    dirs::state_dir().or_else(dirs::data_local_dir).unwrap_or_else(|| PathBuf::from(".")).join("logbeamlink/teste-rede")
}

/// Where the installation keeps its result: for the whole computer when it can write there (root on Linux),
/// otherwise for the user (the Windows installer, a test by hand).
pub fn ficheiro_instalacao() -> PathBuf {
    ficheiro_sistema().filter(|p| gravavel(p)).unwrap_or_else(ficheiro_utilizador)
}

fn gravavel(p: &Path) -> bool {
    let Some(pasta) = p.parent() else { return false };
    if std::fs::create_dir_all(pasta).is_err() {
        return false;
    }
    let ensaio = p.with_extension("ensaio");
    let pode = std::fs::write(&ensaio, b"").is_ok();
    let _ = std::fs::remove_file(&ensaio);
    pode
}

/// The result kept in `p`, when it says how this computer is reached.
pub fn conclusivo_em(p: &Path) -> Option<Registo> {
    le(p).filter(|r| r.resultado.conclusivo() && r.maquina == maquina())
}

pub fn grava(p: &Path, r: &Registo) -> Result<()> {
    if let Some(pasta) = p.parent() {
        std::fs::create_dir_all(pasta).with_context(|| format!("{}", pasta.display()))?;
    }
    let novo = p.with_extension("novo");
    std::fs::write(&novo, r.texto()).with_context(|| format!("{}", novo.display()))?;
    std::fs::rename(&novo, p).with_context(|| format!("{}", p.display()))
}

pub fn le(p: &Path) -> Option<Registo> {
    Registo::de_texto(&std::fs::read_to_string(p).ok()?)
}

/// The newest result that says how this computer is reached (the installation's or the user's), if any.
pub fn ultimo() -> Option<Registo> {
    ficheiro_sistema().into_iter().chain([ficheiro_utilizador()]).filter_map(|p| conclusivo_em(&p)).max_by_key(|r| r.quando)
}

/// This computer's name for the results: /etc/machine-id on Linux; empty on Windows (only the user's file there).
pub fn maquina() -> String {
    if cfg!(windows) {
        return String::new();
    }
    ["/etc/machine-id", "/var/lib/dbus/machine-id"]
        .iter()
        .filter_map(|p| std::fs::read_to_string(p).ok())
        .map(|s| s.trim().to_string())
        .find(|s| !s.is_empty())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_servers_answer() {
        assert!(enviados(r#"{"pingTest":[{"sendResult":"success"},{"sendResult":"success"}]}"#));
        assert!(!enviados(r#"{"pingTest":[{"sendResult":"success"},{"sendResult":"failure"}]}"#));
        assert!(!enviados(r#"{"pingTest":[{"sendResult":"success"}]}"#));
        assert!(!enviados("<html>"));
    }

    #[test]
    fn results_kept_and_read_again() {
        for resultado in [
            Resultado::Directo,
            Resultado::Bloqueado { audio: false, controlo: false },
            Resultado::Bloqueado { audio: true, controlo: false },
            Resultado::Bloqueado { audio: false, controlo: true },
            Resultado::Ocupadas,
            Resultado::SemRede,
            Resultado::SemServico,
        ] {
            let r = Registo { resultado, quando: 1_765_100_000, maquina: "abc123".into() };
            assert_eq!(Registo::de_texto(&r.texto()), Some(r.clone()), "{}", r.texto());
        }
        assert_eq!(Resultado::Bloqueado { audio: true, controlo: false }.falhadas(), [5199]);
        assert_eq!(Resultado::Bloqueado { audio: false, controlo: false }.falhadas(), [5198, 5199]);
        assert!(Registo::de_texto("resultado=outro\nquando=1\n").is_none());
        assert!(Registo::de_texto("").is_none());
    }

    #[test]
    fn a_file_is_written_whole() {
        let p = std::env::temp_dir().join(format!("logbeamlink-teste-rede-{}", std::process::id())).join("teste-rede");
        let r = Registo::agora(Resultado::Bloqueado { audio: true, controlo: false });
        grava(&p, &r).unwrap();
        assert_eq!(le(&p), Some(r));
        let _ = std::fs::remove_dir_all(p.parent().unwrap());
    }

    /// The real test against www.echolink.org: `cargo test --release -- --ignored network_test_for_real`.
    #[test]
    #[ignore]
    fn network_test_for_real() {
        let r = testa();
        println!("{r:?}: {}", r.descricao());
        assert!(r != Resultado::SemServico, "{r:?}");
    }
}
