// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! The history of connections: with whom, when (UTC) and for how long, in
//! ~/.local/share/logbeamlink/historico.toml (the last MAXIMO, newest first).

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const MAXIMO: usize = 500;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Contacto {
    pub indicativo: String,
    /// Node number (0 if unknown).
    pub no: u32,
    /// Start, in seconds since 1970 (UTC).
    pub inicio: i64,
    /// Seconds.
    pub duracao: u64,
}

#[derive(Serialize, Deserialize, Default)]
struct Ficheiro {
    #[serde(default)]
    contacto: Vec<Contacto>,
}

pub fn caminho() -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| PathBuf::from(".local/share")).join("logbeamlink/historico.toml")
}

/// The history, newest first (empty when there is none or it can't be read).
pub fn le() -> Vec<Contacto> {
    std::fs::read_to_string(caminho())
        .ok()
        .and_then(|t| toml::from_str::<Ficheiro>(&t).ok())
        .map(|f| f.contacto)
        .unwrap_or_default()
}

/// Adds a connection at the top and saves.
pub fn junta(c: Contacto) -> Result<Vec<Contacto>> {
    let mut todos = le();
    todos.insert(0, c);
    todos.truncate(MAXIMO);
    let p = caminho();
    std::fs::create_dir_all(p.parent().unwrap())?;
    let tmp = p.with_extension("toml.novo");
    std::fs::write(&tmp, toml::to_string(&Ficheiro { contacto: todos.clone() })?)?;
    std::fs::rename(&tmp, &p)?;
    Ok(todos)
}

/// "4:12" or "1:04:12".
pub fn duracao(s: u64) -> String {
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations() {
        assert_eq!(duracao(0), "0:00");
        assert_eq!(duracao(252), "4:12");
        assert_eq!(duracao(3852), "1:04:12");
    }

    #[test]
    fn file_round_trip() {
        let f = Ficheiro { contacto: vec![Contacto { indicativo: "CT1DEMO-R".into(), no: 200006, inicio: 1_796_000_000, duracao: 252 }] };
        let back: Ficheiro = toml::from_str(&toml::to_string(&f).unwrap()).unwrap();
        assert_eq!(back.contacto, f.contacto);
    }
}
