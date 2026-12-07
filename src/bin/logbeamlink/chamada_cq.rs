// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! Call CQ in the window (1.3.0; the protocol is echolink::cq). The window where the station says whom it accepts
//! (languages, node types, countries) and refuses (the last contacts, and the callsigns of the refusal list), as in
//! the official program; then the call itself, in a thread: register, find every 15 seconds until a station
//! answers, the call ends on the server or the user stops it (then cancel). The window connects to the station that
//! answers. The demonstration answers by itself, without the network.

use crate::historico::Contacto;
use crate::paises;
use crate::textos::{lingua, t};
use echolink::config::{Config, CqCfg};
use echolink::cq::{self, Pedido, Resposta};
use gtk::glib;
use gtk::prelude::*;
use std::net::Ipv4Addr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

/// The languages of the official program's list (https://www.echolink.org/downloads/ISO-639-1-language.json):
/// ISO 639-1, with Mandarin and Cantonese as "14" and "12". Names [pt, en, es, fr].
pub const LINGUAS: &[(&str, [&str; 4])] = &[
    ("ar", ["Árabe", "Arabic", "Árabe", "Arabe"]),
    ("bg", ["Búlgaro", "Bulgarian", "Búlgaro", "Bulgare"]),
    ("14", ["Mandarim", "Mandarin", "Mandarín", "Mandarin"]),
    ("12", ["Cantonês", "Cantonese", "Cantonés", "Cantonais"]),
    ("da", ["Dinamarquês", "Danish", "Danés", "Danois"]),
    ("nl", ["Neerlandês", "Dutch", "Neerlandés", "Néerlandais"]),
    ("en", ["Inglês", "English", "Inglés", "Anglais"]),
    ("et", ["Estónio", "Estonian", "Estonio", "Estonien"]),
    ("fi", ["Finlandês", "Finnish", "Finés", "Finnois"]),
    ("fr", ["Francês", "French", "Francés", "Français"]),
    ("de", ["Alemão", "German", "Alemán", "Allemand"]),
    ("el", ["Grego", "Greek", "Griego", "Grec"]),
    ("he", ["Hebraico", "Hebrew", "Hebreo", "Hébreu"]),
    ("hi", ["Hindi", "Hindi", "Hindi", "Hindi"]),
    ("hu", ["Húngaro", "Hungarian", "Húngaro", "Hongrois"]),
    ("id", ["Indonésio", "Indonesian", "Indonesio", "Indonésien"]),
    ("it", ["Italiano", "Italian", "Italiano", "Italien"]),
    ("ja", ["Japonês", "Japanese", "Japonés", "Japonais"]),
    ("ko", ["Coreano", "Korean", "Coreano", "Coréen"]),
    ("lt", ["Lituano", "Lithuanian", "Lituano", "Lituanien"]),
    ("lv", ["Letão", "Latvian", "Letón", "Letton"]),
    ("no", ["Norueguês", "Norwegian", "Noruego", "Norvégien"]),
    ("pa", ["Panjabi", "Punjabi", "Panyabí", "Pendjabi"]),
    ("fa", ["Persa", "Persian (Farsi)", "Persa", "Persan"]),
    ("pl", ["Polaco", "Polish", "Polaco", "Polonais"]),
    ("pt", ["Português", "Portuguese", "Portugués", "Portugais"]),
    ("ro", ["Romeno", "Romanian", "Rumano", "Roumain"]),
    ("ru", ["Russo", "Russian", "Ruso", "Russe"]),
    ("sr", ["Sérvio", "Serbian", "Serbio", "Serbe"]),
    ("sk", ["Eslovaco", "Slovak", "Eslovaco", "Slovaque"]),
    ("sl", ["Esloveno", "Slovenian", "Esloveno", "Slovène"]),
    ("es", ["Espanhol", "Spanish", "Español", "Espagnol"]),
    ("sw", ["Suaíli", "Swahili", "Suajili", "Swahili"]),
    ("sv", ["Sueco", "Swedish", "Sueco", "Suédois"]),
    ("tl", ["Tagalo", "Tagalog", "Tagalo", "Tagalog"]),
    ("th", ["Tailandês", "Thai", "Tailandés", "Thaï"]),
    ("tr", ["Turco", "Turkish", "Turco", "Turc"]),
    ("uk", ["Ucraniano", "Ukrainian", "Ucraniano", "Ukrainien"]),
    ("vi", ["Vietnamita", "Vietnamese", "Vietnamita", "Vietnamien"]),
    ("cy", ["Galês", "Welsh", "Galés", "Gallois"]),
];

/// The program's languages, as codes of that list.
const DO_PROGRAMA: [&str; 4] = ["pt", "en", "es", "fr"];

/// Finds that fail in a row before the call is given up.
const FALHAS: u32 = 3;

/// The station that answers in the demonstration (a user in Madrid, in the example list).
pub const RESPOSTA_DEMO: &str = "EA4DEMO";

/// What the call tells the window.
pub enum Evento {
    /// Registered: the server is asked every 15 seconds from now on.
    Comecou,
    /// The register failed (the detail).
    NaoComecou(String),
    /// A station answered.
    Par { indicativo: String, endereco: Option<Ipv4Addr> },
    /// The server no longer has the call.
    Acabou,
    /// The finds failed FALHAS times in a row (the last detail).
    Erro(String),
}

/// A call going on. Dropping it stops it (the thread then sends cancel).
pub struct Chamada {
    parar: Arc<AtomicBool>,
    rx: mpsc::Receiver<Evento>,
    pub desde: Instant,
}

impl Chamada {
    pub fn comeca(senha: String, pedido: Pedido) -> Chamada {
        let parar = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel();
        let p = parar.clone();
        std::thread::spawn(move || corre(&senha, &pedido, &p, &tx));
        Chamada { parar, rx, desde: Instant::now() }
    }

    /// The demonstration: registered at once, and RESPOSTA_DEMO answers after 8 seconds.
    pub fn demonstracao() -> Chamada {
        let parar = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel();
        let p = parar.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Evento::Comecou);
            if !espera(&p, Duration::from_secs(8)) {
                let _ = tx.send(Evento::Par { indicativo: RESPOSTA_DEMO.into(), endereco: None });
            }
        });
        Chamada { parar, rx, desde: Instant::now() }
    }

    pub fn evento(&self) -> Option<Evento> {
        self.rx.try_recv().ok()
    }
}

impl Drop for Chamada {
    fn drop(&mut self) {
        self.parar.store(true, Ordering::Relaxed);
    }
}

/// Waits `d`, or less if the call is stopped; true = stopped.
fn espera(parar: &AtomicBool, d: Duration) -> bool {
    let fim = Instant::now() + d;
    while Instant::now() < fim {
        if parar.load(Ordering::Relaxed) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    parar.load(Ordering::Relaxed)
}

fn corre(senha: &str, p: &Pedido, parar: &AtomicBool, tx: &mpsc::Sender<Evento>) {
    if let Err(e) = cq::regista(senha, p) {
        let _ = tx.send(Evento::NaoComecou(e));
        return;
    }
    let _ = tx.send(Evento::Comecou);
    let mut falhas = 0;
    loop {
        if espera(parar, cq::INTERVALO) {
            cq::cancela(&p.indicativo, senha);
            return;
        }
        match cq::procura(&p.indicativo, senha) {
            Resposta::Nada => falhas = 0,
            Resposta::Par { indicativo, endereco } => {
                let _ = tx.send(Evento::Par { indicativo, endereco });
                return;
            }
            Resposta::Acabou => {
                let _ = tx.send(Evento::Acabou);
                return;
            }
            Resposta::Erro(e) => {
                falhas += 1;
                if falhas >= FALHAS {
                    cq::cancela(&p.indicativo, senha);
                    let _ = tx.send(Evento::Erro(e));
                    return;
                }
            }
        }
    }
}

/// The country sent for a callsign: the two-letter ISO code (England, Scotland and Wales as the United Kingdom, as
/// the official program has them); empty when unknown.
pub fn pais_de(indicativo: &str) -> String {
    match paises::codigo(indicativo) {
        Some(c) if c.starts_with("GB-") => "GB".into(),
        Some(c) => c.into(),
        None => String::new(),
    }
}

/// The languages chosen, or the program's language when none was ever chosen.
pub fn linguas(c: &CqCfg) -> Vec<String> {
    if c.linguas.is_empty() { vec![DO_PROGRAMA[lingua()].into()] } else { c.linguas.clone() }
}

/// What the call sends: the settings, the stations of the last contacts and the callsigns of the refusal list (its
/// countries can't be sent: the server only takes the countries accepted).
pub fn pedido(cfg: &Config, por_proxy: bool, historico: &[Contacto]) -> Pedido {
    let c = &cfg.cq;
    let mut recusa: Vec<String> = Vec::new();
    for h in historico {
        if recusa.len() >= c.recusar_ultimos as usize {
            break;
        }
        let x = h.indicativo.trim().to_uppercase();
        if !x.is_empty() && !recusa.contains(&x) {
            recusa.push(x);
        }
    }
    for x in &cfg.recusa {
        let x = x.trim().to_uppercase();
        if echolink::session::parece_indicativo(&x) && !recusa.contains(&x) {
            recusa.push(x);
        }
    }
    Pedido {
        indicativo: cfg.callsign.trim().to_uppercase(),
        por_proxy,
        tipo: cq::tipo_de(&cfg.callsign).into(),
        pais: pais_de(&cfg.callsign),
        linguas: linguas(c),
        tipos: if c.tipos.is_empty() { cq::TIPOS.map(String::from).to_vec() } else { c.tipos.clone() },
        paises: c.paises.clone(),
        recusa,
    }
}

/// The ones chosen first (so that the choice shows when the window opens), each part by name, as the program's
/// language sorts it.
fn ordena(v: &mut [(&str, String)], escolhidos: &[String]) {
    v.sort_by_cached_key(|(codigo, nome)| (!escolhidos.iter().any(|x| x == codigo), glib::CollationKey::from(nome.as_str())));
}

fn titulo(texto: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(texto));
    l.set_xalign(0.0);
    l.add_css_class("heading");
    l
}

fn nota(texto: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(texto));
    l.set_xalign(0.0);
    l.set_wrap(true);
    l.set_max_width_chars(60);
    l.add_css_class("dim-label");
    l
}

fn rolo(filho: &impl IsA<gtk::Widget>, altura: i32) -> gtk::Frame {
    let r = gtk::ScrolledWindow::builder()
        .child(filho)
        .min_content_height(altura)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .hexpand(true)
        .build();
    let f = gtk::Frame::new(None);
    f.set_child(Some(&r));
    f
}

/// The window of Call CQ: `chamar` gets the choices when «Chamar CQ» is pressed.
pub fn abre(pai: &impl IsA<gtk::Window>, actual: &CqCfg, chamar: impl Fn(CqCfg) + 'static) {
    let janela = gtk::Window::builder()
        .title(t("cq_title"))
        .transient_for(pai)
        .modal(true)
        .default_width(820)
        .default_height(600)
        .build();
    let caixa = gtk::Box::new(gtk::Orientation::Vertical, 10);
    caixa.set_margin_top(14);
    caixa.set_margin_bottom(14);
    caixa.set_margin_start(14);
    caixa.set_margin_end(14);
    caixa.append(&nota(t("cq_intro")));
    let colunas = gtk::Box::new(gtk::Orientation::Horizontal, 18);
    colunas.set_vexpand(true);
    caixa.append(&colunas);

    // Left: languages, node types, refused stations
    let esq = gtk::Box::new(gtk::Orientation::Vertical, 6);
    esq.set_hexpand(true);
    esq.append(&titulo(t("cq_languages")));
    let escolhidas = linguas(actual);
    let mut ls: Vec<(&str, String)> = LINGUAS.iter().map(|(c, n)| (*c, n[lingua()].to_string())).collect();
    ordena(&mut ls, &escolhidas);
    let fluxo = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .homogeneous(true)
        .min_children_per_line(3)
        .max_children_per_line(3)
        .row_spacing(0)
        .column_spacing(6)
        .valign(gtk::Align::Start)
        .build();
    let mut c_linguas = Vec::new();
    for (codigo, nome) in ls {
        let b = gtk::CheckButton::with_label(&nome);
        b.set_active(escolhidas.iter().any(|x| x == codigo));
        fluxo.insert(&b, -1);
        c_linguas.push((codigo, b));
    }
    esq.append(&rolo(&fluxo, 220));
    esq.append(&titulo(t("cq_types")));
    let tipos_caixa = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let mut c_tipos = Vec::new();
    for (codigo, chave) in [("U", "n_user"), ("L", "n_link"), ("R", "n_rep")] {
        let b = gtk::CheckButton::with_label(t(chave));
        b.set_active(actual.tipos.is_empty() || actual.tipos.iter().any(|x| x == codigo));
        tipos_caixa.append(&b);
        c_tipos.push((codigo, b));
    }
    esq.append(&tipos_caixa);
    esq.append(&titulo(t("cq_refuse")));
    let ultimos_caixa = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let l_ultimos = gtk::Label::new(Some(t("cq_last")));
    l_ultimos.set_xalign(0.0);
    let ultimos = gtk::SpinButton::with_range(0.0, 20.0, 1.0);
    ultimos.set_value(actual.recusar_ultimos as f64);
    ultimos_caixa.append(&l_ultimos);
    ultimos_caixa.append(&ultimos);
    esq.append(&ultimos_caixa);
    esq.append(&nota(t("cq_refuse_hint")));
    colunas.append(&esq);

    // Right: the countries
    let dir = gtk::Box::new(gtk::Orientation::Vertical, 6);
    dir.set_hexpand(true);
    dir.append(&titulo(t("cq_countries")));
    let qualquer = gtk::CheckButton::with_label(t("cq_any"));
    qualquer.set_active(actual.paises.is_empty());
    dir.append(&qualquer);
    let procura = gtk::SearchEntry::new();
    procura.set_placeholder_text(Some(t("cq_search_country")));
    dir.append(&procura);
    let mut ps: Vec<(&str, String)> = crate::paises_nomes::NOMES
        .iter()
        .filter(|(c, _)| c.len() == 2)
        .map(|(c, n)| (*c, n[lingua()].to_string()))
        .collect();
    ordena(&mut ps, &actual.paises);
    let lista = gtk::ListBox::new();
    lista.set_selection_mode(gtk::SelectionMode::None);
    let mut c_paises = Vec::new();
    for (codigo, nome) in ps {
        let b = gtk::CheckButton::with_label(&format!("{}  {}", paises::bandeira(codigo), nome));
        b.set_active(actual.paises.iter().any(|x| x == codigo));
        let linha = gtk::ListBoxRow::new();
        linha.set_activatable(false);
        linha.set_child(Some(&b));
        lista.append(&linha);
        c_paises.push((codigo, b, linha, nome.to_lowercase()));
    }
    let lista_rolo = rolo(&lista, 300);
    dir.append(&lista_rolo);
    colunas.append(&dir);
    let linhas: Vec<(gtk::ListBoxRow, String)> = c_paises.iter().map(|(_, _, l, n)| (l.clone(), n.clone())).collect();
    procura.connect_search_changed(move |p| {
        let texto = p.text().to_lowercase();
        for (l, n) in &linhas {
            l.set_visible(texto.is_empty() || n.contains(texto.trim()));
        }
    });
    let livre = !qualquer.is_active();
    lista_rolo.set_sensitive(livre);
    procura.set_sensitive(livre);
    {
        let (lista_rolo, procura) = (lista_rolo.clone(), procura.clone());
        qualquer.connect_toggled(move |q| {
            lista_rolo.set_sensitive(!q.is_active());
            procura.set_sensitive(!q.is_active());
        });
    }

    let erro = gtk::Label::new(None);
    erro.set_xalign(0.0);
    erro.add_css_class("error");
    erro.set_visible(false);
    caixa.append(&erro);
    let botoes = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    botoes.set_halign(gtk::Align::End);
    let cancelar = gtk::Button::with_label(t("s_cancel"));
    let comecar = gtk::Button::with_label(t("cq_start"));
    comecar.add_css_class("suggested-action");
    botoes.append(&cancelar);
    botoes.append(&comecar);
    caixa.append(&botoes);
    janela.set_child(Some(&caixa));
    janela.set_default_widget(Some(&comecar));
    {
        let janela = janela.clone();
        cancelar.connect_clicked(move |_| janela.close());
    }
    {
        let janela = janela.clone();
        comecar.connect_clicked(move |_| {
            // in the order of the official list, so that the same choice is always written the same way
            let linguas: Vec<String> = LINGUAS
                .iter()
                .filter(|(c, _)| c_linguas.iter().any(|(x, b)| x == c && b.is_active()))
                .map(|(c, _)| c.to_string())
                .collect();
            let tipos: Vec<String> = c_tipos.iter().filter(|(_, b)| b.is_active()).map(|(c, _)| c.to_string()).collect();
            let falha = |texto: &str| {
                erro.set_text(texto);
                erro.set_visible(true);
            };
            if linguas.is_empty() {
                return falha(t("cq_need_language"));
            }
            if tipos.is_empty() {
                return falha(t("cq_need_type"));
            }
            let mut paises: Vec<String> = if qualquer.is_active() {
                Vec::new()
            } else {
                c_paises.iter().filter(|(_, b, _, _)| b.is_active()).map(|(c, ..)| c.to_string()).collect()
            };
            paises.sort();
            let escolha = CqCfg {
                linguas,
                // all three is written as none, as the official program's default
                tipos: if tipos.len() == cq::TIPOS.len() { Vec::new() } else { tipos },
                paises,
                recusar_ultimos: ultimos.value() as u32,
            };
            janela.close();
            chamar(escolha);
        });
    }
    janela.present();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contacto(c: &str) -> Contacto {
        Contacto { indicativo: c.into(), no: 0, inicio: 0, duracao: 0 }
    }

    #[test]
    fn what_the_call_sends() {
        let mut cfg = Config::blank();
        cfg.callsign = "ct7demo".into();
        cfg.recusa = vec!["XX".into(), "N0DEMO".into(), "EA4DEMO".into()];
        let h = [contacto("CT1DEMO-R"), contacto("ea4demo"), contacto("CT1DEMO-R"), contacto("*ECHOTEST*"), contacto("F4DEMO")];
        let p = pedido(&cfg, true, &h);
        assert_eq!(p.indicativo, "CT7DEMO");
        assert!(p.por_proxy);
        assert_eq!((p.tipo.as_str(), p.pais.as_str()), ("U", "PT"));
        // the official program's defaults: every node type, any country, the last 3 contacts (each once), and the
        // callsigns of the refusal list (not its countries)
        assert_eq!(p.tipos, ["U", "L", "R"]);
        assert!(p.paises.is_empty());
        assert_eq!(p.recusa, ["CT1DEMO-R", "EA4DEMO", "*ECHOTEST*", "N0DEMO"]);
        assert_eq!(p.linguas, [DO_PROGRAMA[lingua()]]);
        cfg.cq = CqCfg { linguas: vec!["en".into()], tipos: vec!["R".into()], paises: vec!["ES".into()], recusar_ultimos: 0 };
        cfg.callsign = "G4DEMO-L".into();
        let p = pedido(&cfg, false, &h);
        assert_eq!((p.tipo.as_str(), p.pais.as_str()), ("L", "GB"));
        assert_eq!((p.linguas, p.tipos, p.paises), (vec!["en".to_string()], vec!["R".to_string()], vec!["ES".to_string()]));
        assert_eq!(p.recusa, ["N0DEMO", "EA4DEMO"]);
    }

    #[test]
    fn every_language_once_with_its_four_names() {
        let mut codigos: Vec<&str> = LINGUAS.iter().map(|(c, _)| *c).collect();
        assert_eq!(codigos.len(), 40);
        codigos.sort();
        codigos.dedup();
        assert_eq!(codigos.len(), 40);
        for (c, n) in LINGUAS {
            assert!(n.iter().all(|x| !x.trim().is_empty()), "{c}");
        }
        for c in DO_PROGRAMA {
            assert!(LINGUAS.iter().any(|(x, _)| *x == c), "{c}");
        }
        assert_eq!(pais_de("GM4DEMO"), "GB");
        assert_eq!(pais_de("*ECHOTEST*"), "");
    }
}
