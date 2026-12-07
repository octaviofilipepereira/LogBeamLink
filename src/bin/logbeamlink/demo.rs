// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! Demonstration (`logbeamlink --demonstracao`, `--demonstracao=ligado`, `=historico`, `=paises`, `=contactados`,
//! `=mapa`, `=agenda`, `=novas`, `=acerca` or `=definicoes:N`, N the tab): the window with example stations and no
//! sound or network, to look at it
//! (screenshots). The callsigns have real prefixes (so the flags are right) and a four-letter "DEMO" suffix that no
//! real callsign has; the addresses are documentation ones (192.0.2.0/24, RFC 5737).

use crate::historico::Contacto;
use echolink::config::{Config, Entrada};
use echolink::directory::Station;
use echolink::msg::Msg;
use echolink::qso::State;
use echolink::session::{Entry, Session};
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::atomic::Ordering;

const EXEMPLOS: &[(&str, &str, u32, bool)] = &[
    ("*ECHOTEST*", "Audio test server", 9999, false),
    ("*EUROPA-DEMO*", "Conferência de exemplo [3/50]", 100100, false),
    ("*IBERIA-DEMO*", "Conferencia de ejemplo [7/100]", 100101, false),
    ("*FRANCE-DEMO*", "Conférence d'exemple [2/40]", 100102, false),
    ("*DX-NET-DEMO*", "DX net, every Sunday [12/200]", 100103, false),
    ("CT7DEMO", "Faro", 200001, false),
    ("CT1DEMO-L", "Lisboa, link 145.500", 200002, false),
    ("CT2DEMO-R", "Porto, 145.600 -0.6", 200003, true),
    ("CT4DEMO", "Coimbra", 200004, false),
    ("CT2DEMO-L", "Braga, link 438.500", 200005, false),
    ("CT1DEMO-R", "Lisboa, 145.700 -0.6", 200006, false),
    ("EA4DEMO", "Madrid", 200007, false),
    ("EA7DEMO-R", "Sevilla, 145.625 -0.6", 200008, false),
    ("F4DEMO", "Paris", 200009, true),
    ("F1DEMO-L", "Lyon, link 144.575", 200010, false),
    ("F5DEMO-R", "Marseille, 145.725 -0.6", 200011, false),
    ("CT5DEMO", "Évora", 200012, false),
    ("CT3DEMO-R", "Funchal, 145.650 -0.6", 200013, false),
    ("CU2DEMO", "Ponta Delgada", 200014, false),
    ("CS7DEMO-L", "Aveiro, link 145.550", 200015, false),
    ("EA3DEMO", "Barcelona", 200016, false),
    ("EA5DEMO-R", "Valencia, 145.775 -0.6", 200017, false),
    ("F6DEMO", "Bordeaux", 200018, false),
    ("F5DEMO-L", "Toulouse, 145.687 -0.6", 200019, true),
    ("DL1DEMO", "Berlin", 200020, false),
    ("G4DEMO-R", "London, 145.700 -0.6", 200021, false),
    ("GM4DEMO", "Glasgow", 200022, false),
    ("EA2DEMO-R", "Bilbao, 145.600 -0.6", 200023, false),
];

/// Where «Guardar» writes in the demonstration: a file of its own in the temporary folder, never the real settings
/// (1.1.0; in 1.0.0 the demonstration's settings replaced the user's own).
pub fn ficheiro_definicoes() -> PathBuf {
    std::env::temp_dir().join("logbeamlink-demonstracao.toml")
}

pub fn config() -> Config {
    let mut c = Config::blank();
    c.callsign = "CT7DEMO".into();
    c.name = "Demo".into();
    c.location = "Faro".into();
    c.favorites = vec!["*ECHOTEST*".into(), "CT1DEMO-R".into()];
    c.alarmes = vec!["CT2DEMO-R".into(), "F4DEMO".into(), "EA7DEMO-R".into()];
    c.info_texto = "Demo · Faro\nIC-7300 · 145.500 FM".into();
    c.recusa = vec!["N0DEMO".into()];
    c.adif_banda = "2m".into();
    c.adif_modo = "FM".into();
    // Call CQ: three countries chosen (the program's language is the language accepted, as when none was chosen)
    c.cq.paises = vec!["BR".into(), "ES".into(), "PT".into()];
    c.agenda = vec![
        Entrada { nome: "Rede semanal".into(), alvo: "100100".into(), dias: vec![6], hora: "21:00".into(), aviso_min: 10 },
        Entrada { nome: "Rede ibérica".into(), alvo: "*IBERIA-DEMO*".into(), dias: vec![1, 3], hora: "19:30".into(), aviso_min: 5 },
        Entrada { nome: "Repetidor de exemplo".into(), alvo: "CT1DEMO-R".into(), dias: vec![0, 1, 2, 3, 4, 5, 6], hora: "08:00".into(), aviso_min: 0 },
    ];
    c
}

/// Two stations that just came in and two that changed, for the pictures of the highlight and "New".
pub fn destaques() {
    crate::NOVAS.with(|n| *n.borrow_mut() = ["EA2DEMO-R", "GM4DEMO"].map(String::from).into());
    crate::DESTAQUE.with(|d| *d.borrow_mut() = ["EA2DEMO-R", "GM4DEMO", "CT2DEMO-R", "F4DEMO"].map(String::from).into());
}

pub fn estacoes() -> Vec<Station> {
    EXEMPLOS
        .iter()
        .enumerate()
        .map(|(i, (call, desc, id, busy))| Station {
            callsign: call.to_string(),
            description: desc.to_string(),
            busy: *busy,
            id: *id,
            ip: Ipv4Addr::new(192, 0, 2, (i + 10) as u8),
        })
        .collect()
}

/// Example history, newest first (30/11/2026).
pub fn historico() -> Vec<Contacto> {
    let dia = 1_795_996_800; // 30/11/2026 00:00 UTC
    vec![
        Contacto { indicativo: "CT1DEMO-R".into(), no: 200006, inicio: dia + 23 * 3600 + 12 * 60, duracao: 252 },
        Contacto { indicativo: "*EUROPA-DEMO*".into(), no: 100100, inicio: dia + 21 * 3600 + 40 * 60, duracao: 1825 },
        Contacto { indicativo: "*ECHOTEST*".into(), no: 9999, inicio: dia + 21 * 3600 + 35 * 60, duracao: 41 },
        Contacto { indicativo: "EA7DEMO-R".into(), no: 200008, inicio: dia - 86400 + 19 * 3600 + 5 * 60, duracao: 713 },
        Contacto { indicativo: "G4DEMO-R".into(), no: 200021, inicio: dia - 2 * 86400 + 9 * 3600 + 50 * 60, duracao: 3902 },
    ]
}

/// The station that answered the demonstration's Call CQ, connected to (no network).
pub fn liga_a(s: &mut Session, st: &Station) {
    s.push(Entry::System(Msg::Calling { label: format!("{} ({})", st.callsign, st.id), ip: st.ip.to_string() }));
    s.push(Entry::System(Msg::Connected { callsign: st.callsign.clone() }));
    s.state = State::Connected { ip: st.ip, callsign: st.callsign.clone(), name: st.description.clone() };
    s.remote_info = format!("{}\n{}", st.callsign, st.description);
}

/// A call that the station called refused (rc6), for its picture.
pub fn recusada(s: &mut Session) {
    let label = "EA7DEMO-R (200008)".to_string();
    s.push(Entry::System(Msg::Calling { label: label.clone(), ip: "192.0.2.28".into() }));
    s.push(Entry::System(Msg::Declined { label }));
}

/// rc12: a SvxLink node that refuses the call ("The connection was rejected"), for its picture. rc13: in the order
/// of the author's log (CQ0UARS-R, CQ0VAL-R): the chat line comes while still calling, so never "Connected to".
pub fn rejeitada(s: &mut Session) {
    let label = "CT2DEMO-R (200012)".to_string();
    s.push(Entry::System(Msg::Calling { label: label.clone(), ip: "192.0.2.12".into() }));
    s.push(Entry::Chat("CT2DEMO-R>The connection was rejected".into()));
    s.push(Entry::System(Msg::Declined { label }));
}

/// rc12: without a proxy, the router changes the ports and a station that answers only through a proxy stays
/// silent; for the picture of the warning.
pub fn portas(s: &mut Session) {
    s.route = echolink::net::Route::Direct; // the warning comes only without a proxy
    s.push(Entry::System(Msg::PortsChanged { port: 11251 }));
    let label = "CQ0DEMO-R (200030)".to_string();
    s.push(Entry::System(Msg::Calling { label: label.clone(), ip: "192.0.2.30".into() }));
    s.push(Entry::System(Msg::NoAnswer { label }));
}

/// The station as if connected to a repeater for 4 min 12 s, receiving, with a few lines of chat.
pub fn ligado(s: &mut Session) {
    let ip = Ipv4Addr::new(192, 0, 2, 20);
    s.push(Entry::System(Msg::Calling { label: "CT1DEMO-R (200006)".into(), ip: ip.to_string() }));
    s.push(Entry::System(Msg::Connected { callsign: "CT1DEMO-R".into() }));
    s.state = State::Connected { ip, callsign: "CT1DEMO-R".into(), name: "Lisboa".into() };
    s.remote_info = "CT1DEMO-R\nRepetidor de exemplo\nLisboa, 145.700 -0.6\nEstações ligadas:\nCT7DEMO   Faro\nEA4DEMO   Madrid\nCU2DEMO   Ponta Delgada\nG4DEMO-L  London\nAllStar: 2165 2166 2196 27344\n     40063 40064 M6DEMO".into();
    s.push(Entry::Chat("CT1DEMO-R>Bom dia, bem-vindo ao repetidor".into()));
    s.push(Entry::Chat("CT7DEMO>Bom dia, obrigado. 73".into()));
    s.receiving = true;
    s.audio.shared.rx_level.store(640, Ordering::Relaxed);
    s.audio.shared.perda_x10.store(4, Ordering::Relaxed);
    s.audio.shared.jitter_ms.store(12, Ordering::Relaxed);
}

/// The same repeater in a conference (rc9): the conference's list came as chat, as *LUSOFONA*'s does through
/// CQ0UG-R; it goes to the "At the station" box and not to the chat.
pub fn conferencia(s: &mut Session) {
    s.remote_conf = "CONF EUROPA-DEMO *Conferência de exemplo* [12/50]\n\n->F5DEMO-R Paris 439.100\nCT7DEMO Faro\n\
        DL1DEMO-L Berlin 430.125\nI2DEMO Milano\nON4DEMO-R Bruxelles\nPA3DEMO Amsterdam\nEA7DEMO-L Sevilla 430.200\n\
        CT2DEMO-R Porto 145.600\nCS5DEMO-L Elvas 430.100\nCQ0DEMO-R Montejunto 439.350"
        .into();
}

/// The same repeater with 15 stations and a linked group (rc8), for the picture of the "At the station" box.
pub fn cheio(s: &mut Session) {
    s.remote_info = "CT1DEMO-R\nRepetidor de exemplo\nLisboa, 145.700 -0.6\nEstações ligadas:\n\
        CT7DEMO   Faro\nEA4DEMO   Madrid\nCU2DEMO   Ponta Delgada\nG4DEMO-L  London\nCT1ABC    Porto\n\
        CT2DEF    Coimbra\nCT4GHI    Braga\nEA1JKL    Vigo\nEA7MNO    Sevilla\nF5PQR     Paris\n\
        DL1STU    Berlin\nI2VWX     Milano\nON4YZA    Bruxelles\nPA3BCD    Amsterdam\nCT3EFG    Funchal\n\
        AllStar: 2165 2166 2196 27344\n     40063 40064 M6DEMO"
        .into();
}
