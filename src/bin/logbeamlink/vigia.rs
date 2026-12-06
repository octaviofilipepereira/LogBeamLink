// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! What changed from one station list to the next: who came in, who left, who became free or busy. For the
//! alarms (the stations the user watches), the "New" folder and the highlight of the changes in the list.

use echolink::directory::Station;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tipo {
    Entrou,
    Saiu,
    Livre,
    Ocupado,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mudanca {
    pub indicativo: String,
    pub tipo: Tipo,
}

/// The list as kept between updates: callsign (upper case) -> busy.
pub type Retrato = HashMap<String, bool>;

pub fn retrato(lista: &[Station]) -> Retrato {
    lista.iter().map(|s| (s.callsign.to_uppercase(), s.busy)).collect()
}

/// The changes from `antes` to `depois`, in callsign order.
pub fn compara(antes: &Retrato, depois: &Retrato) -> Vec<Mudanca> {
    let mut v = Vec::new();
    for (call, &ocupado) in depois {
        let tipo = match antes.get(call) {
            None => Some(Tipo::Entrou),
            Some(&antes) if antes && !ocupado => Some(Tipo::Livre),
            Some(&antes) if !antes && ocupado => Some(Tipo::Ocupado),
            _ => None,
        };
        if let Some(tipo) = tipo {
            v.push(Mudanca { indicativo: call.clone(), tipo });
        }
    }
    for call in antes.keys() {
        if !depois.contains_key(call) {
            v.push(Mudanca { indicativo: call.clone(), tipo: Tipo::Saiu });
        }
    }
    v.sort_by(|a, b| a.indicativo.cmp(&b.indicativo));
    v
}

/// The callsign as the alarms keep it: upper case, with "-L"/"-R" (they are other stations).
pub fn chave(call: &str) -> String {
    call.trim().to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(v: &[(&str, bool)]) -> Retrato {
        v.iter().map(|(c, b)| (c.to_string(), *b)).collect()
    }

    #[test]
    fn changes_between_lists() {
        let antes = r(&[("CT1ABC", false), ("CT2ABC-R", true), ("EA4ABC", false), ("F4ABC", false)]);
        let depois = r(&[("CT1ABC", false), ("CT2ABC-R", false), ("EA4ABC", true), ("G4ABC", false)]);
        let m = compara(&antes, &depois);
        assert_eq!(
            m,
            vec![
                Mudanca { indicativo: "CT2ABC-R".into(), tipo: Tipo::Livre },
                Mudanca { indicativo: "EA4ABC".into(), tipo: Tipo::Ocupado },
                Mudanca { indicativo: "F4ABC".into(), tipo: Tipo::Saiu },
                Mudanca { indicativo: "G4ABC".into(), tipo: Tipo::Entrou },
            ]
        );
        assert!(compara(&depois, &depois).is_empty());
    }
}
