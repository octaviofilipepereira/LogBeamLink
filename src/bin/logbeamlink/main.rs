// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! LogBeamLink: the window (GTK4: the desktop theme plus its own dark display) on the EchoLink engine of
//! echolink-tui by KI6UIT. Layout D (author's choice, 30/11/2026): the dark display across the top (station, RX/TX
//! segment meters, LED and QSO time); below, the navigation with counts, the station list (flags, types, users
//! connected) or the history, and on the right the node, the round talk button and the messages; a status bar at the
//! bottom (directory, proxy and its delay, sound, UTC clock).
//! 0.1.0~rc4: the ways to transmit (hold, toggle, VOX), alarms, new stations and the changes highlighted, the
//! countries by continent and the countries contacted, the map, the agenda, recording to WAV, tones, the refusal
//! list, the receive quality, and the history exported to ADIF.
//! `--demonstracao[=ligado|historico|definicoes|acerca|paises|pais|pais-paises|mapa|agenda|versao|procura|rede|rede-proxy|cq|cq-a-chamar]`
//! shows example stations with no sound or network ("procura" only reads the version file on logbeam.org; "rede"
//! and the network test in the settings do the test for real; Call CQ in the demonstration never goes to the
//! network). `--teste-rede[=instalacao]`: the installation's network test.
//! Windows (CT7BFV, 06/12/2026): no console window, the restart after the settings starts a new process, and the
//! notifications are the system's own (a toast). The letters one point bigger and the program's own flags font
//! (letra.rs).

#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod actualizacao;
mod adif;
mod agenda;
mod chamada_cq;
mod continentes;
mod definicoes;
mod demo;
mod estilo;
mod historico;
#[cfg(windows)]
mod letra;
mod mapa;
mod paises;
mod paises_nomes;
mod paises_tabela;
mod teste_rede;
mod textos;
mod vigia;

use echolink::audio;
use echolink::config::{self, Config, ModoPtt};
use echolink::directory::{Kind, Station};
use echolink::net::Route;
use echolink::qso::{PortBusy, Recusa, State, TX_LIMIT};
use echolink::session::{DirState, Entry, Filter, Notice, Notifier, Session, Update, conferencia, parece_indicativo};
use gtk::prelude::*;
use gtk::{gdk, gio, glib, pango};
use historico::Contacto;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use textos::{t, tf};

const APP_ID: &str = "org.logbeam.LogBeamLink";
const CLIENTE: &str = "LogBeamLink";
/// The desktop notifications, on unless turned off in Settings → System.
static NOTIFICAR: AtomicBool = AtomicBool::new(true);
/// How long a closing window waits for the directory to log us off.
const ESPERA_FECHO: Duration = Duration::from_secs(5);
/// Segments of the RX and TX meters; from SEG_ALTO on they are orange.
const SEGMENTOS: usize = 12;
const SEG_ALTO: usize = 8;
/// A new station list this long after connecting (the node writes us into its description).
const REFRESCA_DEPOIS: Duration = Duration::from_secs(20);
/// How long a station stays in "New" after it came into the directory.
const NOVA_DURANTE: Duration = Duration::from_secs(30 * 60);
/// VOX: no transmitting this long after receiving ends (the speaker's sound in the microphone).
const VOX_DEPOIS_RX: Duration = Duration::from_millis(600);
/// Greatest height of the "At the station" box, in pixels (about 14 lines; more scroll).
const NA_ALTURA: i32 = 340;
/// Least height of the messages, in pixels (about 6 lines), so that a long "At the station" list does not leave
/// them with two or three lines in a small window.
const MSG_ALTURA: i32 = 120;

thread_local! {
    /// The station we are connected to, for its mark in the list.
    static LIGADO: RefCell<String> = const { RefCell::new(String::new()) };
    /// Stations that came in or changed (free/busy) in the last list, drawn in the accent colour.
    static DESTAQUE: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    /// Stations in "New".
    static NOVAS: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    /// Our own callsign: its row shows our own free/busy state.
    static EU: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Whether a station is busy. Our own station is busy while we are connected, at once (1.1.0: the directory's flag
/// only changes with the next list, and the author's row stayed "busy" for minutes after disconnecting).
fn ocupada(s: &Station) -> bool {
    if EU.with(|e| e.borrow().eq_ignore_ascii_case(&s.callsign)) {
        return LIGADO.with(|l| !l.borrow().is_empty());
    }
    s.busy
}

/// What the middle of the window shows.
#[derive(Clone, PartialEq)]
enum Mostra {
    Tipo(Filter),
    /// Stations that came into the directory in the last half hour.
    Novas,
    Favoritos,
    /// Stations with an alarm.
    Alarmes,
    Historico,
    /// The QSOs with one country.
    HistPais(String),
    /// Stations of this country (ISO code), of one type.
    Pais(String, Filter),
    /// The countries of the directory, by continent.
    Paises,
    /// The countries contacted, by continent.
    Contactados,
    Mapa,
    Agenda,
}

impl Mostra {
    /// The page of the middle that shows it.
    fn pagina(&self) -> &'static str {
        match self {
            Mostra::Historico | Mostra::HistPais(_) => "historico",
            Mostra::Paises | Mostra::Contactados => "paises",
            Mostra::Mapa => "mapa",
            Mostra::Agenda => "agenda",
            _ => "estacoes",
        }
    }
}

/// The navigation choice, the country chosen, the search text, the favorites and the alarms (upper case).
struct Vista {
    mostra: Mostra,
    /// The country chosen on the countries page, on the map or in the station's own country (ISO code): the rows of
    /// the directory (All, Repeaters, Links, Conferences, Users, New) show only its stations until it is taken away
    /// (CT7BFV, 11/12/2026: before, a click on Repeaters showed the repeaters of every country again).
    pais: Option<String>,
    procura: String,
    favoritos: HashSet<String>,
    alarmes: HashSet<String>,
}

impl Vista {
    fn procura_aceita(&self, call: &str, outro: &str, no: u32) -> bool {
        let q = self.procura.trim().to_lowercase();
        q.is_empty() || call.to_lowercase().contains(&q) || outro.to_lowercase().contains(&q) || no.to_string() == q
    }

    /// The callsign is of the country chosen, or no country is chosen.
    fn do_pais(&self, call: &str) -> bool {
        self.pais.as_deref().is_none_or(|p| paises::codigo(call) == Some(p))
    }

    /// The country chosen applies to what is on screen (the rows of the directory).
    fn filtra_pais(&self) -> bool {
        self.pais.is_some() && matches!(self.mostra, Mostra::Tipo(_) | Mostra::Novas)
    }

    fn aceita(&self, s: &Station) -> bool {
        let call = s.callsign.to_uppercase();
        let tipo = match &self.mostra {
            Mostra::Tipo(f) => f.matches(s.kind()) && self.do_pais(&s.callsign),
            Mostra::Novas => NOVAS.with(|n| n.borrow().contains(&call)) && self.do_pais(&s.callsign),
            Mostra::Favoritos => self.favoritos.contains(&call),
            Mostra::Alarmes => self.alarmes.contains(&call),
            Mostra::Pais(c, f) => f.matches(s.kind()) && paises::codigo(&s.callsign) == Some(c.as_str()),
            _ => true,
        };
        tipo && self.procura_aceita(&s.callsign, &s.description, s.id)
    }

    fn aceita_contacto(&self, c: &Contacto) -> bool {
        let pais = match &self.mostra {
            Mostra::HistPais(p) => paises::codigo(&c.indicativo) == Some(p.as_str()),
            _ => true,
        };
        pais && self.procura_aceita(&c.indicativo, "", c.no)
    }
}

/// The QSO going on: with whom, since when, and whether something was received already (for the quality shown).
struct Qso {
    indicativo: String,
    no: u32,
    inicio_utc: i64,
    desde: Instant,
    ouviu: bool,
}

/// The running station and what the window keeps between updates.
struct Estado {
    sessao: Option<Session>,
    demo: bool,
    /// Lines of the session's log already in the window.
    visto: u64,
    /// When the window was asked to close (it waits for the log-off).
    a_fechar: Option<Instant>,
    /// Space bar or button held.
    premido: bool,
    qso: Option<Qso>,
    historico: Vec<Contacto>,
    /// Last text put in each label (so that nothing is redrawn for nothing).
    feito: HashMap<&'static str, String>,
    /// When to ask for a new station list (a little after connecting or disconnecting).
    refrescar_em: Option<Instant>,
    /// The info text shown in "At the station".
    info_vista: String,
    /// The last station list (callsign -> busy), for the alarms and "New".
    retrato: Option<vigia::Retrato>,
    /// Stations in "New" and since when.
    novas: HashMap<String, Instant>,
    /// Transmitting because of the VOX, and until when it goes on without voice.
    vox: bool,
    vox_ate: Option<Instant>,
    /// When the last reception ended (VOX waits a little after it).
    rx_fim: Option<Instant>,
    /// Receiving at the last update (for the tone at the end) and transmitting (toggle mode).
    recebia: bool,
    tx_antes: bool,
    /// The Space bar is down (its key repeats are ignored).
    espaco: bool,
    /// The minute of the last agenda check.
    minuto: i64,
    /// Call CQ going on (1.3.0).
    cq: Option<chamada_cq::Chamada>,
}

/// The widgets the updates touch.
#[derive(Clone)]
struct Janela {
    janela: gtk::ApplicationWindow,
    subtitulo: gtk::Label,
    // display
    v_bandeira: gtk::Label,
    v_ind: gtk::Label,
    v_sub: gtk::Label,
    v_no: gtk::Label,
    seg_rx: Vec<gtk::Box>,
    seg_tx: Vec<gtk::Box>,
    tx_tempo: gtk::Label,
    rx_info: gtk::Label,
    led: gtk::Box,
    v_estado: gtk::Label,
    v_rec: gtk::Label,
    v_tempo: gtk::Label,
    v_lbl: gtk::Label,
    // middle
    pilha: gtk::Stack,
    lista: gio::ListStore,
    filtro: gtk::CustomFilter,
    filtrada: gtk::FilterListModel,
    selecao: gtk::SingleSelection,
    lista_h: gio::ListStore,
    filtro_h: gtk::CustomFilter,
    filtrada_h: gtk::FilterListModel,
    contagem: gtk::Label,
    b_exportar: gtk::Button,
    nav: gtk::ListBox,
    mostras: Rc<RefCell<Vec<Option<Mostra>>>>,
    contas: Rc<RefCell<Vec<(Mostra, gtk::Label)>>>,
    paises_pag: Rc<continentes::Pagina>,
    mapa: mapa::Mapa,
    agenda: Rc<agenda::Pagina>,
    // right
    no: gtk::Entry,
    b_desligar: gtk::Button,
    b_gravar: gtk::Button,
    b_cq: gtk::Button,
    ptt: gtk::Button,
    ptt_txt: gtk::Label,
    ptt_dica: gtk::Label,
    na_caixa: gtk::Frame,
    na_titulo: gtk::Label,
    na_lista: gtk::ListBox,
    procura: gtk::SearchEntry,
    /// The row of the search and of the button of the country chosen.
    barra: gtk::Box,
    b_pais: gtk::Button,
    registo: gtk::TextView,
    conversa: gtk::Entry,
    b_enviar: gtk::Button,
    // status bar
    p_dir: gtk::Box,
    l_dir: gtk::Label,
    p_proxy: gtk::Box,
    l_proxy: gtk::Label,
    l_som: gtk::Label,
    l_utc: gtk::Label,
}

/// Set by the restart on Windows: the new start waits for the old one to close the UDP ports.
#[cfg(windows)]
const RECOMECO: &str = "LOGBEAMLINK_RECOMECO";

fn main() -> glib::ExitCode {
    let args: Vec<String> = std::env::args().collect();
    // the installation's network test (packages, Windows installer): no window, no activity log
    if let Some(modo) = args.iter().find_map(|a| a.strip_prefix("--teste-rede")) {
        return teste_rede_instalacao(modo.trim_start_matches('=') == "instalacao");
    }
    #[cfg(windows)]
    if std::env::var_os(RECOMECO).is_some() {
        unsafe { std::env::remove_var(RECOMECO) };
        std::thread::sleep(std::time::Duration::from_millis(1500));
    }
    echolink::log::init();
    let demo = args.iter().find_map(|a| a.strip_prefix("--demonstracao")).map(|r| r.trim_start_matches('=').to_string());
    let recomecar = Rc::new(Cell::new(false));
    // Not unique: a new start after the settings must not hand over to the window that is closing.
    let app = gtk::Application::builder().application_id(APP_ID).flags(gio::ApplicationFlags::NON_UNIQUE).build();
    {
        let recomecar = recomecar.clone();
        app.connect_activate(move |app| constroi(app, demo.clone(), recomecar.clone()));
    }
    let codigo = app.run_with_args(&args[..1]);
    if recomecar.get() {
        recomeca(&args);
    }
    codigo
}

/// `--teste-rede[=instalacao]`: the network test, kept for the whole computer when it can be (root on Linux: the
/// packages' installation) or else for the user (the Windows installer). With "instalacao" it is not done again
/// when there is already a result for this computer (an update). It always ends well: an installation never fails
/// because of it.
fn teste_rede_instalacao(so_sem_resultado: bool) -> glib::ExitCode {
    use echolink::rede;
    // only the file it keeps the result in counts (as root, not root's own results)
    let destino = rede::ficheiro_instalacao();
    if so_sem_resultado && let Some(r) = rede::conclusivo_em(&destino) {
        println!("LogBeamLink network test: already done ({})", r.resultado.descricao());
        return glib::ExitCode::SUCCESS;
    }
    let r = rede::Registo::agora(rede::testa());
    println!("LogBeamLink network test: {}", r.resultado.descricao());
    match rede::grava(&destino, &r) {
        Ok(()) => println!("kept in {}", destino.display()),
        Err(e) => eprintln!("not kept in {}: {e:#}", destino.display()),
    }
    glib::ExitCode::SUCCESS
}

/// The sockets close on exec, so the new start can open the UDP ports again.
#[cfg(not(windows))]
fn recomeca(args: &[String]) {
    use std::os::unix::process::CommandExt;
    let exe = std::env::current_exe().unwrap_or_else(|_| "logbeamlink".into());
    let e = std::process::Command::new(exe).args(&args[1..]).exec();
    eprintln!("logbeamlink: restart failed: {e}");
}

/// Windows has no exec: a new process starts and waits a moment (RECOMECO) while this one closes its ports.
#[cfg(windows)]
fn recomeca(args: &[String]) {
    let exe = std::env::current_exe().unwrap_or_else(|_| "logbeamlink.exe".into());
    if let Err(e) = std::process::Command::new(exe).args(&args[1..]).env(RECOMECO, "1").spawn() {
        echolink::log!("restart failed: {e}");
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Small helpers

fn objecto<T: Clone + 'static>(o: &glib::Object) -> Option<T> {
    o.downcast_ref::<glib::BoxedAnyObject>().and_then(|b| b.try_borrow::<T>().ok().map(|r| r.clone()))
}

fn esc(s: &str) -> String {
    glib::markup_escape_text(s).to_string()
}

/// "echoproxy33.ec5w.es:8100" -> "echoproxy33.ec5w.es".
fn servidor(p: &str) -> &str {
    p.rsplit_once(':').map(|(h, _)| h).unwrap_or(p)
}

/// Looks like a callsign (CT1ABC, EA4ABC-L, 2E0ABC, CT1ABC/P) or a conference (*NAME*).

/// What the connected node says in its info text. Formats differ from node to node (AllStar bridges, conferences,
/// repeaters): before a heading such as "Systems Linked:" or "Connected Stations:" comes its presentation; after it,
/// callsigns anywhere in the lines and groups of linked node numbers ("AllStar: 2165 2166 …"). A line that starts
/// with a callsign is a station anywhere (conferences without a heading). The node's own callsign is left out.
#[derive(Default, Debug, PartialEq)]
struct InfoNo {
    apresentacao: Vec<String>,
    /// (callsign, rest of its line)
    estacoes: Vec<(String, String)>,
    /// (network name, or "" when the text gives none; node numbers, each once)
    grupos: Vec<(String, Vec<String>)>,
}

fn limpa_token(t: &str) -> &str {
    t.trim_matches(|c: char| matches!(c, ',' | ';' | ':' | '.' | '(' | ')'))
}

fn le_info(info: &str, no: &str) -> InfoNo {
    let mut r = InfoNo::default();
    let mut na_lista = false;
    let mut rede = String::new();
    let mut vistos = HashSet::new();
    for linha in info.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if linha.ends_with(':') && linha.split_whitespace().count() <= 5 {
            na_lista = true;
            rede.clear();
            continue;
        }
        let mut partes = linha.splitn(2, char::is_whitespace);
        let primeiro = limpa_token(partes.next().unwrap_or(""));
        if primeiro.eq_ignore_ascii_case(no) {
            continue;
        }
        if parece_indicativo(primeiro) {
            if vistos.insert(primeiro.to_uppercase()) {
                r.estacoes.push((primeiro.to_string(), partes.next().unwrap_or("").trim().to_string()));
            }
            continue;
        }
        if !na_lista {
            r.apresentacao.push(linha.to_string());
            continue;
        }
        let mut tokens: Vec<&str> = linha.split_whitespace().collect();
        if let Some(p) = tokens.first()
            && p.len() > 1
            && p.ends_with(':')
        {
            rede = p.trim_end_matches(':').to_string();
            tokens.remove(0);
        }
        for tk in tokens.into_iter().map(limpa_token) {
            if parece_indicativo(tk) && !tk.eq_ignore_ascii_case(no) {
                if vistos.insert(tk.to_uppercase()) {
                    r.estacoes.push((tk.to_string(), String::new()));
                }
            } else if (3..=7).contains(&tk.len()) && tk.chars().all(|c| c.is_ascii_digit()) {
                match r.grupos.iter_mut().find(|(n, _)| *n == rede) {
                    Some((_, v)) => {
                        if !v.iter().any(|x| x == tk) {
                            v.push(tk.to_string());
                        }
                    }
                    None => r.grupos.push((rede.clone(), vec![tk.to_string()])),
                }
            }
        }
    }
    r
}

/// Draws again the row of a station (its "connected" mark). The item is replaced by a new one with the same
/// station: GTK (4.12 on) does not draw a row again when told it changed but the item is the same object.
fn refaz_linha(lista: &gio::ListStore, call: &str) {
    if call.is_empty() {
        return;
    }
    for i in 0..lista.n_items() {
        if let Some(s) = lista.item(i).and_then(|o| objecto::<Station>(&o))
            && s.callsign.eq_ignore_ascii_case(call)
        {
            lista.splice(i, 1, &[glib::BoxedAnyObject::new(s)]);
        }
    }
}

fn mmss(d: Duration) -> String {
    historico::duracao(d.as_secs())
}

fn agora_utc() -> i64 {
    glib::DateTime::now_utc().map(|d| d.to_unix()).unwrap_or(0)
}

/// A UTC time as text ("%d/%m/%Y", "%H:%M"); dates are DD/MM/YYYY on screen (author, 06/12/2026; they were ISO).
fn utc(segundos: i64, formato: &str) -> String {
    glib::DateTime::from_unix_utc(segundos).ok().and_then(|d| d.format(formato).ok()).map(|s| s.to_string()).unwrap_or_default()
}

/// 6623 -> "6 623" (narrow no-break space between thousands).
fn milhares(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('\u{202F}');
        }
        out.push(c);
    }
    out
}

fn glifo(k: Kind) -> &'static str {
    match k {
        Kind::Repeater => "▲",
        Kind::Link => "⇄",
        Kind::Conference => "⬢",
        Kind::User => "●",
    }
}

fn tipo(k: Kind) -> &'static str {
    match k {
        Kind::Repeater => t("k_rep"),
        Kind::Link => t("k_link"),
        Kind::Conference => t("k_conf"),
        Kind::User => t("k_user"),
    }
}

/// "Conferência de exemplo [3/50]" -> ("Conferência de exemplo", Some("3 / 50")).
fn ligados(desc: &str) -> (String, Option<String>) {
    if let Some(i) = desc.rfind('[')
        && let Some(j) = desc[i..].find(']')
        && let Some((a, b)) = desc[i + 1..i + j].split_once('/')
    {
        let (a, b) = (a.trim(), b.trim());
        if !a.is_empty() && !b.is_empty() && a.chars().all(|c| c.is_ascii_digit()) && b.chars().all(|c| c.is_ascii_digit()) {
            let resto = format!("{} {}", desc[..i].trim_end(), desc[i + j + 1..].trim_start());
            return (resto.trim().to_string(), Some(format!("{a} / {b}")));
        }
    }
    (desc.to_string(), None)
}

/// Sets the text only when it changed.
fn poe(feito: &mut HashMap<&'static str, String>, chave: &'static str, l: &gtk::Label, texto: &str, markup: bool) {
    if feito.get(chave).map(String::as_str) != Some(texto) {
        if markup {
            l.set_markup(texto);
        } else {
            l.set_text(texto);
        }
        feito.insert(chave, texto.to_string());
    }
}

fn classe(w: &impl IsA<gtk::Widget>, nome: &str, sim: bool) {
    if sim != w.has_css_class(nome) {
        if sim {
            w.add_css_class(nome);
        } else {
            w.remove_css_class(nome);
        }
    }
}

fn so_uma(w: &impl IsA<gtk::Widget>, todas: &[&str], esta: &str) {
    for c in todas {
        classe(w, c, *c == esta);
    }
}

fn segmentos(segs: &[gtk::Box], nivel: u32) {
    let acesos = if nivel == 0 { 0 } else { ((nivel as usize * SEGMENTOS).div_ceil(1000)).min(SEGMENTOS) };
    for (i, s) in segs.iter().enumerate() {
        classe(s, "on", i < acesos);
    }
}

fn caixa(o: gtk::Orientation, espaco: i32) -> gtk::Box {
    gtk::Box::new(o, espaco)
}

fn rotulo(texto: &str, css: &[&str]) -> gtk::Label {
    let l = gtk::Label::new(Some(texto));
    l.set_xalign(0.0);
    for c in css {
        l.add_css_class(c);
    }
    l
}

// ---------------------------------------------------------------------------------------------------------------
// Lists

/// Fills the station list: favorites first, then the others (each in callsign order, as the session keeps them).
fn enche_lista(lista: &gio::ListStore, sessao: &Session, vista: &Vista) {
    let (favs, outras): (Vec<&Station>, Vec<&Station>) =
        sessao.stations.iter().partition(|s| vista.favoritos.contains(&s.callsign.to_uppercase()));
    let objs: Vec<glib::BoxedAnyObject> = favs.into_iter().chain(outras).map(|s| glib::BoxedAnyObject::new(s.clone())).collect();
    lista.remove_all();
    lista.extend_from_slice(&objs);
}

fn enche_historico(lista: &gio::ListStore, h: &[Contacto]) {
    let objs: Vec<glib::BoxedAnyObject> = h.iter().map(|c| glib::BoxedAnyObject::new(c.clone())).collect();
    lista.remove_all();
    lista.extend_from_slice(&objs);
}

/// A column of text (or Pango markup) made from each row's value.
fn coluna<T: Clone + 'static>(
    titulo: &str,
    f: fn(&T) -> String,
    markup: bool,
    expande: bool,
    largura: i32,
    css: Option<&'static str>,
) -> gtk::ColumnViewColumn {
    let fab = gtk::SignalListItemFactory::new();
    fab.connect_setup(move |_, item| {
        let item = item.downcast_ref::<gtk::ListItem>().unwrap();
        let l = gtk::Label::new(None);
        l.set_xalign(0.0);
        l.set_ellipsize(pango::EllipsizeMode::End);
        if let Some(c) = css {
            l.add_css_class(c);
        }
        item.set_child(Some(&l));
    });
    fab.connect_bind(move |_, item| {
        let item = item.downcast_ref::<gtk::ListItem>().unwrap();
        if let (Some(o), Some(l)) = (item.item(), item.child().and_downcast::<gtk::Label>())
            && let Some(v) = objecto::<T>(&o)
        {
            if markup {
                l.set_markup(&f(&v));
            } else {
                l.set_text(&f(&v));
            }
        }
    });
    let c = gtk::ColumnViewColumn::new(Some(titulo), Some(fab));
    c.set_expand(expande);
    c.set_resizable(true);
    if largura > 0 {
        c.set_fixed_width(largura);
    }
    c
}

/// What a click on a column's title sorts by (a second click reverses it). `chave` compares two rows; rows that
/// compare equal keep the list's own order (favorites first, then the callsign).
fn ordem<T: 'static>(chave: impl Fn(&T, &T) -> std::cmp::Ordering + 'static) -> gtk::CustomSorter {
    gtk::CustomSorter::new(move |a, b| {
        let a = a.downcast_ref::<glib::BoxedAnyObject>().and_then(|x| x.try_borrow::<T>().ok());
        let b = b.downcast_ref::<glib::BoxedAnyObject>().and_then(|x| x.try_borrow::<T>().ok());
        match (a, b) {
            (Some(a), Some(b)) => chave(&a, &b).into(),
            _ => gtk::Ordering::Equal,
        }
    })
}

/// Text in alphabetical order, upper and lower case alike.
fn alfabetica(a: &str, b: &str) -> std::cmp::Ordering {
    a.trim().chars().flat_map(char::to_lowercase).cmp(b.trim().chars().flat_map(char::to_lowercase))
}

thread_local! {
    /// Callsign -> the collation key of its country's name in the session's language (the flag columns; the list
    /// has thousands of stations, and a sort compares each one many times).
    static PAIS_ORDEM: RefCell<HashMap<String, Option<Rc<glib::CollationKey>>>> = RefCell::new(HashMap::new());
}

/// The flag columns: by the country's name, as the language sorts it; conferences and unknown prefixes last.
fn ordem_pais(a: &str, b: &str) -> std::cmp::Ordering {
    fn chave(m: &mut HashMap<String, Option<Rc<glib::CollationKey>>>, call: &str) -> Option<Rc<glib::CollationKey>> {
        m.entry(call.to_uppercase())
            .or_insert_with(|| paises::codigo(call).map(|c| Rc::new(glib::CollationKey::from(continentes::nome(c)))))
            .clone()
    }
    PAIS_ORDEM.with(|m| {
        let mut m = m.borrow_mut();
        match (chave(&mut m, a), chave(&mut m, b)) {
            (Some(x), Some(y)) => x.cmp(&y),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        }
    })
}

/// The "Connected" column: empty, busy, the users connected (by their number), and the station we are connected to.
fn ordem_ligados(s: &Station) -> (u8, u32) {
    if LIGADO.with(|l| l.borrow().eq_ignore_ascii_case(&s.callsign)) {
        return (3, 0);
    }
    match ligados(&s.description) {
        (_, Some(n)) => (2, n.split('/').next().and_then(|a| a.trim().parse().ok()).unwrap_or(0)),
        _ if ocupada(s) => (1, 0),
        _ => (0, 0),
    }
}

/// The callsign with its type; in the accent colour when it came in or changed in the last list, with a mark when
/// it is new.
fn col_indicativo(s: &Station) -> String {
    let call = s.callsign.to_uppercase();
    let nova = NOVAS.with(|n| n.borrow().contains(&call));
    let mudou = DESTAQUE.with(|d| d.borrow().contains(&call));
    let nome = if mudou { format!("<span foreground='#1f9ede' weight='bold'>{}</span>", esc(&s.callsign)) } else { esc(&s.callsign) };
    let marca = if nova { format!("  <span size='small' foreground='#1f9ede'>{}</span>", esc(t("new_mark"))) } else { String::new() };
    format!("<span alpha='55%'>{}</span>  {nome}{marca}", glifo(s.kind()))
}

fn col_local(s: &Station) -> String {
    let (d, _) = ligados(&s.description);
    if ocupada(s) { format!("<span foreground='#F27835'>●</span> {}", esc(&d)) } else { esc(&d) }
}

fn col_ligados(s: &Station) -> String {
    if LIGADO.with(|l| l.borrow().eq_ignore_ascii_case(&s.callsign)) {
        return format!("<span foreground='#2ea043' weight='bold'>● {}</span>", esc(t("lig_marca")));
    }
    match ligados(&s.description) {
        (_, Some(n)) => esc(&n),
        _ if ocupada(s) => esc(t("busy")),
        _ => String::new(),
    }
}

fn col_h_indicativo(c: &Contacto) -> String {
    let k = Station { callsign: c.indicativo.clone(), description: String::new(), busy: false, id: c.no, ip: std::net::Ipv4Addr::UNSPECIFIED }.kind();
    format!("<span alpha='55%'>{}</span>  {}", glifo(k), esc(&c.indicativo))
}

// ---------------------------------------------------------------------------------------------------------------
// Messages

fn tags(buf: &gtk::TextBuffer) {
    let tabela = buf.tag_table();
    if tabela.lookup("sistema").is_none() {
        tabela.add(&gtk::TextTag::builder().name("sistema").style(pango::Style::Italic).foreground_rgba(&gdk::RGBA::new(0.4, 0.4, 0.4, 1.0)).build());
        tabela.add(&gtk::TextTag::builder().name("hora").scale(0.85).foreground_rgba(&gdk::RGBA::new(0.56, 0.56, 0.56, 1.0)).build());
        tabela.add(&gtk::TextTag::builder().name("indicativo").weight(700).foreground("#1f9ede").build());
    }
}

/// A line in the messages: system lines in italics, chat with the callsign in the accent colour.
fn escreve(registo: &gtk::TextView, linha: Result<&Entry, &str>) {
    let buf = registo.buffer();
    tags(&buf);
    let mut fim = buf.end_iter();
    if buf.char_count() > 0 {
        buf.insert(&mut fim, "\n");
    }
    buf.insert_with_tags_by_name(&mut fim, &format!("{}  ", utc(agora_utc(), "%H:%M")), &["hora"]);
    match linha {
        Ok(Entry::System(m)) => buf.insert_with_tags_by_name(&mut fim, &textos::msg(m), &["sistema"]),
        Ok(Entry::Chat(c)) => {
            let c = c.trim_end_matches(['\r', '\n', '\0']);
            match c.split_once('>') {
                Some((call, resto)) => {
                    buf.insert_with_tags_by_name(&mut fim, call, &["indicativo"]);
                    buf.insert(&mut fim, &format!("> {}", resto.trim()));
                }
                None => buf.insert(&mut fim, c),
            }
        }
        Err(texto) => buf.insert_with_tags_by_name(&mut fim, texto, &["sistema"]),
    }
    let marca = buf.mark("fim").unwrap_or_else(|| buf.create_mark(Some("fim"), &buf.end_iter(), false));
    buf.move_mark(&marca, &buf.end_iter());
    registo.scroll_mark_onscreen(&marca);
}

// ---------------------------------------------------------------------------------------------------------------
// Actions

/// The talk button or the Space bar pressed (on) or released. Holding: talks while held. Toggle: a press starts,
/// the next one ends. VOX: the button still talks while held.
fn ptt(estado: &Rc<RefCell<Estado>>, on: bool) {
    let e = &mut *estado.borrow_mut();
    let modo = e.sessao.as_ref().map(|s| s.cfg.ptt.modo).unwrap_or_default();
    if modo == ModoPtt::Tocar {
        if !on {
            return;
        }
        e.premido = !e.premido;
        let novo = e.premido;
        if let Some(s) = e.sessao.as_mut() {
            s.ptt(novo);
        }
        return;
    }
    if e.premido == on {
        return;
    }
    e.premido = on;
    if let Some(s) = e.sessao.as_mut() {
        s.ptt(on);
    }
}

/// A desktop notification (also with the window in front: alarms and the agenda are told this way).
#[cfg(not(windows))]
fn notifica(titulo: &str, corpo: &str) {
    if !NOTIFICAR.load(Ordering::Relaxed) {
        return;
    }
    let (titulo, corpo) = (titulo.to_string(), corpo.to_string());
    std::thread::spawn(move || {
        let _ = std::process::Command::new("notify-send").args(["-a", "LogBeamLink", "-i", "logbeamlink", &titulo, &corpo]).status();
    });
}

/// Windows: a toast of the system, under the program's name (the Start menu shortcut made by the installer carries
/// the same AppUserModelID). The texts go in environment variables, never inside the script: a callsign or a
/// message from the network cannot become a command.
#[cfg(windows)]
fn notifica(titulo: &str, corpo: &str) {
    use std::os::windows::process::CommandExt;
    const SEM_JANELA: u32 = 0x0800_0000;
    const SCRIPT: &str = "$ErrorActionPreference='Stop';\
        [void][Windows.UI.Notifications.ToastNotificationManager,Windows.UI.Notifications,ContentType=WindowsRuntime];\
        $x=[Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02);\
        $t=$x.GetElementsByTagName('text');\
        [void]$t.Item(0).AppendChild($x.CreateTextNode($env:LOGBEAMLINK_TITULO));\
        [void]$t.Item(1).AppendChild($x.CreateTextNode($env:LOGBEAMLINK_CORPO));\
        [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($env:LOGBEAMLINK_AUMID).Show([Windows.UI.Notifications.ToastNotification]::new($x))";
    if !NOTIFICAR.load(Ordering::Relaxed) {
        return;
    }
    let (titulo, corpo) = (titulo.to_string(), corpo.to_string());
    std::thread::spawn(move || {
        let r = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", SCRIPT])
            .env("LOGBEAMLINK_TITULO", &titulo)
            .env("LOGBEAMLINK_CORPO", &corpo)
            .env("LOGBEAMLINK_AUMID", APP_ID)
            .creation_flags(SEM_JANELA)
            .status();
        if !matches!(r, Ok(s) if s.success()) {
            echolink::log!("notification failed: {r:?}");
        }
    });
}

/// A tone of the program, when the tones are on.
fn toca(s: &Session, sequencia: &[(f32, u32)]) {
    if s.cfg.sons {
        s.audio.shared.toca(&audio::tons(sequencia));
    }
}

const TOM_LIGA: &[(f32, u32)] = &[(523.0, 90), (784.0, 140)];
const TOM_DESLIGA: &[(f32, u32)] = &[(784.0, 90), (523.0, 140)];
const TOM_FIM_RX: &[(f32, u32)] = &[(1200.0, 70)];
const TOM_ALARME: &[(f32, u32)] = &[(880.0, 90), (0.0, 50), (1175.0, 120)];
const TOM_AGENDA: &[(f32, u32)] = &[(660.0, 120), (0.0, 60), (660.0, 120), (0.0, 60), (880.0, 160)];

/// Who may not connect to us: the callsigns of the list (with or without -L/-R) and the stations of its countries
/// (two-letter ISO codes, as in the flags).
fn recusa(lista: &[String]) -> Option<Recusa> {
    if lista.is_empty() {
        return None;
    }
    let lista: Vec<String> = lista.iter().map(|x| x.trim().to_uppercase()).filter(|x| !x.is_empty()).collect();
    Some(Arc::new(move |call: &str| {
        let c = call.trim().to_uppercase();
        let base = c.split('-').next().unwrap_or("").to_string();
        let pais = paises::codigo(&c);
        lista.iter().any(|x| *x == c || *x == base || pais.is_some_and(|p| p == x))
    }))
}

/// Changes the settings now and on disk (onto whatever is there): the alarms and the agenda, changed in the window.
fn guarda_cfg(estado: &Rc<RefCell<Estado>>, j: &Janela, muda: impl Fn(&mut Config)) {
    let e = &mut *estado.borrow_mut();
    let Some(s) = e.sessao.as_mut() else { return };
    muda(&mut s.cfg);
    if e.demo {
        return;
    }
    let r = config::load().and_then(|disco| {
        let mut c = disco.unwrap_or_else(|| s.cfg.clone());
        muda(&mut c);
        config::save(&c)
    });
    if let Err(err) = r {
        escreve(&j.registo, Err(&tf("v_save", &[("detail", &format!("{err:#}"))])));
    }
}

/// Connects to a node number or a callsign (the agenda).
fn liga_alvo(estado: &Rc<RefCell<Estado>>, alvo: &str) {
    let e = &mut *estado.borrow_mut();
    let Some(s) = e.sessao.as_mut() else { return };
    if let Ok(id) = alvo.trim().parse::<u32>() {
        s.connect_node(id);
    } else if let Some(st) = s.find(alvo.trim()).cloned() {
        s.connect(&st);
    } else {
        s.push(Entry::System(echolink::msg::Msg::NoAddress { callsign: alvo.trim().to_uppercase() }));
    }
}

/// Starts or ends recording the QSO (WAV in the Music folder, LogBeamLink).
fn alterna_gravacao(estado: &Rc<RefCell<Estado>>, j: &Janela) {
    let e = &mut *estado.borrow_mut();
    let Some(s) = e.sessao.as_ref() else { return };
    let sh = s.audio.shared.clone();
    if sh.a_gravar().is_some() {
        termina_gravacao(&sh, j);
        return;
    }
    if e.demo || !s.connected() {
        return;
    }
    let pasta = dirs::audio_dir().or_else(|| dirs::home_dir().map(|h| h.join("Music"))).unwrap_or_default().join("LogBeamLink");
    let com = match &s.state {
        State::Connected { callsign, .. } => callsign.replace(['*', '/'], ""),
        _ => String::new(),
    };
    let nome = format!("{}_{}_{}UTC.wav", com, utc(agora_utc(), "%Y-%m-%d"), utc(agora_utc(), "%H%M%S"));
    let r = std::fs::create_dir_all(&pasta).and_then(|_| sh.grava_inicia(&pasta.join(&nome)));
    match r {
        Ok(()) => escreve(&j.registo, Err(&tf("rec_start", &[("file", &nome)]))),
        Err(err) => escreve(&j.registo, Err(&tf("rec_error", &[("detail", &err.to_string())]))),
    }
}

/// «Chamar CQ»: the window of choices, which are kept, then the call; pressed during the call, it is cancelled.
fn alterna_cq(j: &Janela, estado: &Rc<RefCell<Estado>>) {
    if estado.borrow_mut().cq.take().is_some() {
        escreve(&j.registo, Err(t("cq_stopped")));
        return;
    }
    let Some(actual) = estado.borrow().sessao.as_ref().map(|s| s.cfg.cq.clone()) else { return };
    let (j2, estado2) = (j.clone(), estado.clone());
    chamada_cq::abre(&j.janela, &actual, move |escolha| {
        guarda_cfg(&estado2, &j2, |c| c.cq = escolha.clone());
        let e = &mut *estado2.borrow_mut();
        let Some(s) = e.sessao.as_ref() else { return };
        if s.state != State::Idle || e.cq.is_some() {
            return;
        }
        e.cq = Some(if e.demo {
            chamada_cq::Chamada::demonstracao()
        } else {
            let p = chamada_cq::pedido(&s.cfg, matches!(s.route, Route::Proxy(..)), &e.historico);
            chamada_cq::Chamada::comeca(s.cfg.password.clone(), p)
        });
    });
}

/// Call CQ, every 60 ms: what the call told (the station that answered is connected to), the call cancelled when
/// a connection starts in any other way, and its button.
fn ve_cq(j: &Janela, e: &mut Estado) {
    use chamada_cq::Evento;
    let Some(s) = e.sessao.as_mut() else { return };
    match e.cq.as_ref().and_then(|c| c.evento()) {
        Some(Evento::Comecou) => escreve(&j.registo, Err(t("cq_calling"))),
        Some(Evento::NaoComecou(d)) => {
            e.cq = None;
            escreve(&j.registo, Err(&tf("cq_failed", &[("detail", &d)])));
        }
        Some(Evento::Par { indicativo, endereco }) => {
            e.cq = None;
            escreve(&j.registo, Err(&tf("cq_answer", &[("callsign", &indicativo)])));
            if s.state == State::Idle {
                // the station as the directory has it; when it is not in the list yet, at the address the server gave
                let st = s.find(&indicativo).cloned().unwrap_or_else(|| Station {
                    callsign: indicativo.clone(),
                    description: String::new(),
                    busy: false,
                    id: 0,
                    ip: endereco.unwrap_or(std::net::Ipv4Addr::UNSPECIFIED),
                });
                if e.demo { demo::liga_a(s, &st) } else { s.connect(&st) }
            }
        }
        Some(Evento::Acabou) => {
            e.cq = None;
            escreve(&j.registo, Err(t("cq_ended")));
        }
        Some(Evento::Erro(d)) => {
            e.cq = None;
            escreve(&j.registo, Err(&tf("cq_error", &[("detail", &d)])));
        }
        None => {}
    }
    if e.cq.is_some() && s.state != State::Idle {
        e.cq = None;
        escreve(&j.registo, Err(t("cq_busy")));
    }
    let texto = match &e.cq {
        Some(c) => format!("■  {}", tf("b_cq_stop", &[("time", &mmss(c.desde.elapsed()))])),
        None => format!("✆  {}", t("b_cq")),
    };
    if j.b_cq.label().as_deref() != Some(texto.as_str()) {
        j.b_cq.set_label(&texto);
    }
    classe(&j.b_cq, "a-chamar", e.cq.is_some());
    j.b_cq.set_sensitive(e.cq.is_some() || (s.state == State::Idle && s.dir_ok && !s.quitting));
}

fn termina_gravacao(sh: &audio::Shared, j: &Janela) {
    match sh.grava_para() {
        Some(Ok((caminho, d))) => escreve(
            &j.registo,
            Err(&tf("rec_saved", &[("file", &caminho.display().to_string()), ("dur", &mmss(d))])),
        ),
        Some(Err(err)) => escreve(&j.registo, Err(&tf("rec_error", &[("detail", &err.to_string())]))),
        None => {}
    }
}

fn liga_selecionada(j: &Janela, estado: &Rc<RefCell<Estado>>) {
    let no = j.no.text().trim().to_string();
    let e = &mut *estado.borrow_mut();
    let Some(s) = e.sessao.as_mut() else { return };
    if let Ok(id) = no.parse::<u32>() {
        s.connect_node(id);
        j.no.set_text("");
    } else if let Some(st) = j.selecao.selected_item().and_then(|o| objecto::<Station>(&o)) {
        s.connect(&st);
    }
}

fn liga_contacto(estado: &Rc<RefCell<Estado>>, c: &Contacto) {
    let e = &mut *estado.borrow_mut();
    let Some(s) = e.sessao.as_mut() else { return };
    match s.find(&c.indicativo).cloned() {
        Some(st) => s.connect(&st),
        None if c.no > 0 => s.connect_node(c.no),
        None => {}
    }
}

/// Stations of the directory by country.
fn por_pais(s: &Session) -> HashMap<&'static str, usize> {
    let mut m = HashMap::new();
    for x in &s.stations {
        if let Some(c) = paises::codigo(&x.callsign) {
            *m.entry(c).or_insert(0) += 1;
        }
    }
    m
}

/// The countries of the history: number of QSOs and the first one (UTC seconds).
fn contactados(h: &[Contacto]) -> HashMap<&'static str, (usize, i64)> {
    let mut m: HashMap<&'static str, (usize, i64)> = HashMap::new();
    for c in h {
        if let Some(p) = paises::codigo(&c.indicativo) {
            let x = m.entry(p).or_insert((0, c.inicio));
            x.0 += 1;
            x.1 = x.1.min(c.inicio);
        }
    }
    m
}

/// The counts of the navigation, after the list, the favorites, the alarms, the history or the country chosen changed
/// (the rows of the directory count only the country chosen).
fn conta_nav(j: &Janela, s: &Session, vista: &Vista, historico: &[Contacto]) {
    for (m, l) in j.contas.borrow().iter() {
        let n = match m {
            Mostra::Tipo(f) => s.stations.iter().filter(|x| f.matches(x.kind()) && vista.do_pais(&x.callsign)).count(),
            Mostra::Novas => NOVAS.with(|n| n.borrow().iter().filter(|c| vista.do_pais(c)).count()),
            Mostra::Favoritos => vista.favoritos.len(),
            Mostra::Alarmes => s.stations.iter().filter(|x| vista.alarmes.contains(&x.callsign.to_uppercase())).count(),
            Mostra::Historico => historico.len(),
            Mostra::Pais(c, f) => {
                s.stations.iter().filter(|x| f.matches(x.kind()) && paises::codigo(&x.callsign) == Some(c.as_str())).count()
            }
            Mostra::Paises => por_pais(s).len(),
            Mostra::Contactados => contactados(historico).len(),
            Mostra::Agenda => s.cfg.agenda.len(),
            Mostra::Mapa | Mostra::HistPais(_) => {
                l.set_text("");
                continue;
            }
        };
        l.set_text(&milhares(n));
    }
}

/// The click of the star and of the bell of a station: it only counts as a single click, once the system's
/// double-click time has gone by with no second press. A double click on the row connects to the station and leaves
/// the favourite and the alarm as they were (CT7BFV, 06/12/2026: before, each of its two clicks turned them over).
/// `quem` gives the station at the click; `acao` runs with it after the wait.
fn clique_simples(w: &impl IsA<gtk::Widget>, quem: impl Fn() -> Option<String> + 'static, acao: impl Fn(&str) + 'static) {
    let clique = gtk::GestureClick::new();
    let pendente: Rc<RefCell<Option<glib::SourceId>>> = Rc::default();
    {
        let pendente = pendente.clone();
        clique.connect_pressed(move |_, n, _, _| {
            if n > 1
                && let Some(id) = pendente.borrow_mut().take()
            {
                id.remove();
            }
        });
    }
    let acao = Rc::new(acao);
    clique.connect_released(move |_, n, _, _| {
        if n != 1 {
            return;
        }
        let Some(call) = quem() else { return };
        let espera = gtk::Settings::default().map(|s| s.gtk_double_click_time()).unwrap_or(400).clamp(100, 2000);
        let (acao, p) = (acao.clone(), pendente.clone());
        let id = glib::timeout_add_local_once(Duration::from_millis(espera as u64), move || {
            p.borrow_mut().take();
            acao(&call);
        });
        if let Some(antes) = pendente.borrow_mut().replace(id) {
            antes.remove();
        }
    });
    w.add_controller(clique);
}

fn alterna_favorito(estado: &Rc<RefCell<Estado>>, vista: &Rc<RefCell<Vista>>, j: &Janela, call: &str) {
    let e = &mut *estado.borrow_mut();
    let Some(s) = e.sessao.as_mut() else { return };
    s.toggle_favorite(call);
    vista.borrow_mut().favoritos = s.cfg.favorites.iter().map(|c| c.to_uppercase()).collect();
    let v = vista.borrow();
    enche_lista(&j.lista, s, &v);
    conta_nav(j, s, &v, &e.historico);
}

/// Turns the alarm of a station on or off (kept in the settings).
fn alterna_alarme(estado: &Rc<RefCell<Estado>>, vista: &Rc<RefCell<Vista>>, j: &Janela, call: &str) {
    let chave = vigia::chave(call);
    let tem = vista.borrow().alarmes.contains(&chave);
    guarda_cfg(estado, j, |c| {
        c.alarmes.retain(|x| !x.eq_ignore_ascii_case(&chave));
        if !tem {
            c.alarmes.push(chave.clone());
        }
    });
    let e = estado.borrow();
    let Some(s) = e.sessao.as_ref() else { return };
    vista.borrow_mut().alarmes = s.cfg.alarmes.iter().map(|c| vigia::chave(c)).collect();
    escreve(&j.registo, Err(&tf(if tem { "al_off" } else { "al_on" }, &[("callsign", &chave)])));
    refaz_linha(&j.lista, call);
    conta_nav(j, s, &vista.borrow(), &e.historico);
    if vista.borrow().mostra == Mostra::Alarmes {
        j.filtro.changed(gtk::FilterChange::Different);
    }
}

/// Shows the middle page of a choice (and the search only where it searches).
fn mostra(j: &Janela, vista: &Rc<RefCell<Vista>>, m: Mostra) {
    let pagina = m.pagina();
    j.pilha.set_visible_child_name(pagina);
    j.procura.set_visible(matches!(pagina, "estacoes" | "historico"));
    j.b_exportar.set_visible(pagina == "historico");
    vista.borrow_mut().mostra = m;
    j.filtro.changed(gtk::FilterChange::Different);
    j.filtro_h.changed(gtk::FilterChange::Different);
    poe_pais(j, &vista.borrow());
}

/// The button of the country chosen ("🇬🇧 England ✕"), over the list of the directory, the countries page and the
/// map: its click shows every country again.
fn poe_pais(j: &Janela, v: &Vista) {
    let ve = match &v.pais {
        Some(c) if v.filtra_pais() || matches!(v.mostra, Mostra::Paises | Mostra::Mapa) => {
            j.b_pais.set_label(&format!("{} {}  ✕", paises::bandeira(c), continentes::nome(c)));
            true
        }
        _ => false,
    };
    j.b_pais.set_visible(ve);
    j.barra.set_visible(ve || j.procura.is_visible());
}

/// Chooses the row of the navigation that shows `m` (first without a choice, so that the row's handler runs even
/// when it was already chosen).
fn seleciona(j: &Janela, m: &Mostra) {
    let i = j.mostras.borrow().iter().position(|x| x.as_ref() == Some(m));
    if let Some(r) = i.and_then(|i| j.nav.row_at_index(i as i32)) {
        j.nav.unselect_all();
        j.nav.select_row(Some(&r));
    }
}

/// A country chosen on the countries page or the map: all its stations, and the rows of the directory keep it until
/// it is taken away.
fn abre_pais(j: &Janela, vista: &Rc<RefCell<Vista>>, codigo: &str) {
    vista.borrow_mut().pais = Some(codigo.to_string());
    seleciona(j, &Mostra::Tipo(Filter::All));
}

/// The countries page and the map, from the list and the history (when one of them is on screen).
fn enche_mundo(j: &Janela, vista: &Rc<RefCell<Vista>>, s: &Session, historico: &[Contacto]) {
    let m = vista.borrow().mostra.clone();
    let feitos = contactados(historico);
    match m {
        Mostra::Paises => {
            let n = por_pais(s);
            let linhas: Vec<continentes::Linha> = n
                .iter()
                .map(|(c, n)| continentes::Linha { codigo: c, n: *n, contactado: feitos.contains_key(c), mais: String::new() })
                .collect();
            let resumo = tf(
                "pa_sum",
                &[("c", &milhares(n.len())), ("w", &milhares(n.keys().filter(|c| feitos.contains_key(*c)).count()))],
            );
            let (j2, v2) = (j.clone(), vista.clone());
            let escolhido = vista.borrow().pais.clone();
            continentes::enche(
                &j.paises_pag,
                &resumo,
                "pa_unit",
                linhas,
                escolhido.as_deref(),
                Rc::new(move |c| abre_pais(&j2, &v2, c)),
            );
        }
        Mostra::Contactados => {
            let linhas: Vec<continentes::Linha> = feitos
                .iter()
                .map(|(c, (n, desde))| continentes::Linha {
                    codigo: c,
                    n: *n,
                    contactado: false,
                    mais: tf("pa_qsos", &[("n", &n.to_string()), ("date", &utc(*desde, "%d/%m/%Y"))]),
                })
                .collect();
            let total: usize = feitos.values().map(|(n, _)| n).sum();
            let resumo = tf("pa_sum_worked", &[("c", &milhares(feitos.len())), ("n", &milhares(total))]);
            let (j2, v2) = (j.clone(), vista.clone());
            continentes::enche(
                &j.paises_pag,
                &resumo,
                "pa_unit_worked",
                linhas,
                None,
                Rc::new(move |c| {
                    j2.nav.unselect_all();
                    mostra(&j2, &v2, Mostra::HistPais(c.to_string()));
                }),
            );
        }
        Mostra::Mapa => {
            let bolhas = por_pais(s)
                .into_iter()
                .filter_map(|(c, n)| {
                    paises::principal(c).map(|e| mapa::Bolha { codigo: c, n, lat: e.lat, lon: e.lon, contactado: feitos.contains_key(c) })
                })
                .collect();
            j.mapa.poe(bolhas, paises::codigo(&s.cfg.callsign), pais_ligado(s));
        }
        _ => {}
    }
}

/// The country of the station we are connected to.
fn pais_ligado(s: &Session) -> Option<&'static str> {
    match &s.state {
        State::Connected { callsign, .. } => paises::codigo(callsign),
        _ => None,
    }
}

fn erro_dialogo(pai: &gtk::ApplicationWindow, texto: &str) {
    let d = gtk::AlertDialog::builder().message("LogBeamLink").detail(texto).modal(true).build();
    d.show(Some(pai));
}

/// The version check, in its own thread, when the program opens. A newer version is told in a window the first
/// time it is seen, and afterwards in a line in the messages at each opening. `guardar` keeps the version told in
/// the settings (not in the demonstration).
fn procura_versao(janela: &gtk::ApplicationWindow, registo: &gtk::TextView, avisada: String, guardar: bool) {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(actualizacao::publicada());
    });
    let (janela, registo) = (janela.downgrade(), registo.downgrade());
    glib::timeout_add_local(Duration::from_millis(500), move || {
        let r = match rx.try_recv() {
            Ok(r) => r,
            Err(std::sync::mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
            Err(_) => return glib::ControlFlow::Break,
        };
        let (Some(janela), Some(registo)) = (janela.upgrade(), registo.upgrade()) else { return glib::ControlFlow::Break };
        match r {
            Ok(v) if actualizacao::mais_nova(&v, &echolink::versao()) => {
                let primeira = v != avisada;
                mostra_versao(&janela, &registo, &v, actualizacao::formato(), primeira);
                if primeira && guardar {
                    if let Err(e) = config::actualiza(|c| c.versao_avisada = v.clone()) {
                        echolink::log!("version check: not saved: {e:#}");
                    }
                }
            }
            Ok(v) => echolink::log!("version check: {v} published, this is {}", echolink::versao()),
            Err(e) => echolink::log!("version check: {e:#}"),
        }
        glib::ControlFlow::Break
    });
}

/// Tells a newer version and how to update it (in the messages; also in a window when `janela_tambem`), with a
/// button to the download page (not in LogBeamOS, which updates by itself).
fn mostra_versao(janela: &gtk::ApplicationWindow, registo: &gtk::TextView, nova: &str, f: actualizacao::Formato, janela_tambem: bool) {
    let texto = format!("{} {}", tf("up_new", &[("new", nova), ("old", &echolink::versao())]), t(actualizacao::como(f)));
    escreve(registo, Err(&texto));
    if !janela_tambem {
        return;
    }
    let pagina = actualizacao::com_pagina(f);
    let botoes: Vec<&str> = if pagina { vec![t("up_page"), t("ab_close")] } else { vec![t("ab_close")] };
    let d = gtk::AlertDialog::builder()
        .message(t("up_title"))
        .detail(&texto)
        .modal(true)
        .buttons(botoes.as_slice())
        .default_button(0)
        .cancel_button(botoes.len() as i32 - 1)
        .build();
    let pai = janela.clone();
    d.choose(Some(janela), None::<&gio::Cancellable>, move |r| {
        if pagina && matches!(r, Ok(0)) {
            gtk::UriLauncher::new(actualizacao::PAGINA).launch(Some(&pai), None::<&gio::Cancellable>, |r| {
                if let Err(e) = r {
                    echolink::log!("opening the page: {e}");
                }
            });
        }
    });
}

/// The About window: our own (the GTK one has its own words, "Criado por", "Sobre"), in the user's language.
fn acerca(pai: &gtk::ApplicationWindow) {
    let w = gtk::Window::builder().title(t("b_about")).transient_for(pai).modal(true).resizable(false).default_width(480).build();
    let c = caixa(gtk::Orientation::Vertical, 6);
    c.set_margin_top(24);
    c.set_margin_bottom(18);
    c.set_margin_start(24);
    c.set_margin_end(24);
    let img = gtk::Image::from_icon_name("logbeamlink");
    img.set_pixel_size(128);
    let nome = gtk::Label::new(None);
    nome.set_markup("<span size='xx-large' weight='bold'>LogBeamLink</span>");
    let versao = gtk::Label::new(Some(&format!("{} {}", t("ab_version"), echolink::versao())));
    versao.add_css_class("dim-label");
    let desc = gtk::Label::new(Some(t("ab_desc")));
    desc.set_wrap(true);
    desc.set_justify(gtk::Justification::Center);
    for x in [img.upcast_ref::<gtk::Widget>(), nome.upcast_ref(), versao.upcast_ref(), desc.upcast_ref()] {
        c.append(x);
    }
    let g = gtk::Grid::new();
    g.set_column_spacing(12);
    g.set_row_spacing(2);
    g.set_halign(gtk::Align::Center);
    g.set_margin_top(12);
    let chave = |texto: &str| {
        let l = gtk::Label::new(Some(texto));
        l.set_xalign(1.0);
        l.add_css_class("dim-label");
        l
    };
    let ligacao = |uri: &str, texto: &str| {
        let b = gtk::LinkButton::with_label(uri, texto);
        b.set_halign(gtk::Align::Start);
        b
    };
    let autor = gtk::Label::new(Some("Octávio Filipe Pereira Gonçalves, CT7BFV"));
    autor.set_xalign(0.0);
    autor.set_margin_start(10);
    g.attach(&chave(t("ab_dev")), 0, 0, 1, 1);
    g.attach(&autor, 1, 0, 1, 1);
    g.attach(&ligacao("https://logbeam.org/logbeamlink/", "logbeam.org/logbeamlink"), 1, 1, 1, 1);
    g.attach(&chave(t("about_engine")), 0, 2, 1, 1);
    g.attach(&ligacao("https://github.com/KI6UIT/echolink-tui", "echolink-tui · KI6UIT"), 1, 2, 1, 1);
    g.attach(&chave(t("ab_countries")), 0, 3, 1, 1);
    g.attach(&ligacao("https://www.country-files.com/", "cty.dat · Jim Reisert AD1C"), 1, 3, 1, 1);
    g.attach(&chave(t("n_map")), 0, 4, 1, 1);
    g.attach(&ligacao("https://www.naturalearthdata.com/", "Natural Earth"), 1, 4, 1, 1);
    g.attach(&chave(t("s_noise")), 0, 5, 1, 1);
    g.attach(&ligacao("https://github.com/jneem/nnnoiseless", "nnnoiseless · RNNoise"), 1, 5, 1, 1);
    // Windows: the flags of the program's own font (Twemoji, CC-BY 4.0: the credit and the licence)
    #[cfg(windows)]
    {
        g.attach(&chave(t("ab_flags")), 0, 6, 1, 1);
        g.attach(&ligacao("https://creativecommons.org/licenses/by/4.0/", "Twemoji · CC-BY 4.0"), 1, 6, 1, 1);
    }
    let linha = if cfg!(windows) { 7 } else { 6 };
    g.attach(&chave(t("ab_license")), 0, linha, 1, 1);
    g.attach(&ligacao("https://www.gnu.org/licenses/gpl-3.0.html", "GPL v3"), 1, linha, 1, 1);
    c.append(&g);
    let marca = gtk::Label::new(Some(t("ab_mark")));
    marca.set_wrap(true);
    marca.set_max_width_chars(60);
    marca.set_justify(gtk::Justification::Center);
    marca.add_css_class("dim-label");
    marca.add_css_class("nota");
    marca.set_margin_top(12);
    c.append(&marca);
    let fechar = gtk::Button::with_label(t("ab_close"));
    fechar.set_halign(gtk::Align::Center);
    fechar.set_margin_top(12);
    {
        let w = w.clone();
        fechar.connect_clicked(move |_| w.close());
    }
    c.append(&fechar);
    w.set_child(Some(&c));
    w.set_default_widget(Some(&fechar));
    w.present();
}

// ---------------------------------------------------------------------------------------------------------------
// The window

/// The dark display: station on the left, RX/TX meters in the middle (the receive quality over RX), LED, recording
/// mark and QSO time on the right.
fn faz_visor() -> (gtk::Box, Vec<gtk::Label>, Vec<gtk::Box>, Vec<gtk::Box>, gtk::Label, gtk::Box) {
    let visor = caixa(gtk::Orientation::Horizontal, 18);
    visor.add_css_class("visor");
    visor.set_margin_top(10);
    visor.set_margin_start(10);
    visor.set_margin_end(10);

    let esq = caixa(gtk::Orientation::Vertical, 2);
    esq.set_hexpand(true);
    esq.set_valign(gtk::Align::Center);
    let topo = caixa(gtk::Orientation::Horizontal, 10);
    let v_bandeira = rotulo("", &["v-bandeira"]);
    let v_ind = rotulo("", &["v-ind"]);
    v_ind.set_ellipsize(pango::EllipsizeMode::End);
    topo.append(&v_bandeira);
    topo.append(&v_ind);
    let v_sub = rotulo("", &["v-sub"]);
    v_sub.set_ellipsize(pango::EllipsizeMode::End);
    let v_no = rotulo("", &["v-no"]);
    v_no.set_ellipsize(pango::EllipsizeMode::End);
    esq.append(&topo);
    esq.append(&v_sub);
    esq.append(&v_no);

    let meio = caixa(gtk::Orientation::Vertical, 6);
    meio.set_size_request(250, -1);
    meio.set_valign(gtk::Align::Center);
    let mut segs = Vec::new();
    let mut tx_tempo = None;
    let mut rx_info = None;
    for (nome, tx) in [("RX", false), ("TX", true)] {
        let m = caixa(gtk::Orientation::Vertical, 4);
        m.add_css_class("medidor");
        if tx {
            m.add_css_class("tx");
        }
        let cab = caixa(gtk::Orientation::Horizontal, 0);
        cab.append(&rotulo(nome, &["m-rot"]));
        let direita = rotulo("", &["m-rot"]);
        direita.set_hexpand(true);
        direita.set_xalign(1.0);
        cab.append(&direita);
        if tx {
            tx_tempo = Some(direita);
        } else {
            rx_info = Some(direita);
        }
        m.append(&cab);
        let linha = caixa(gtk::Orientation::Horizontal, 2);
        let mut estes = Vec::new();
        for i in 0..SEGMENTOS {
            let s = caixa(gtk::Orientation::Horizontal, 0);
            s.add_css_class("seg");
            if i >= SEG_ALTO {
                s.add_css_class("alto");
            }
            s.set_hexpand(true);
            linha.append(&s);
            estes.push(s);
        }
        m.append(&linha);
        meio.append(&m);
        segs.push(estes);
    }

    let dir = caixa(gtk::Orientation::Vertical, 2);
    dir.set_size_request(210, -1);
    dir.set_valign(gtk::Align::Center);
    let linha_led = caixa(gtk::Orientation::Horizontal, 6);
    linha_led.set_halign(gtk::Align::End);
    let led = caixa(gtk::Orientation::Horizontal, 0);
    led.add_css_class("led");
    led.set_valign(gtk::Align::Center);
    let v_estado = rotulo("", &["v-lbl"]);
    let v_rec = rotulo("", &["v-rec"]);
    v_rec.set_visible(false);
    linha_led.append(&v_rec);
    linha_led.append(&led);
    linha_led.append(&v_estado);
    let v_tempo = rotulo("", &["v-tempo"]);
    v_tempo.set_xalign(1.0);
    let v_lbl = rotulo("", &["v-lbl"]);
    v_lbl.set_xalign(1.0);
    dir.append(&linha_led);
    dir.append(&v_tempo);
    dir.append(&v_lbl);

    visor.append(&esq);
    visor.append(&meio);
    visor.append(&dir);
    let seg_tx = segs.pop().unwrap();
    let seg_rx = segs.pop().unwrap();
    (visor, vec![v_bandeira, v_ind, v_sub, v_no, v_estado, v_tempo, v_lbl, v_rec, rx_info.unwrap()], seg_rx, seg_tx, tx_tempo.unwrap(), led)
}

/// A row of the navigation: glyph, name, count.
fn linha_nav(glifo: &str, nome: &str) -> (gtk::ListBoxRow, gtk::Label) {
    let r = gtk::ListBoxRow::new();
    let b = caixa(gtk::Orientation::Horizontal, 8);
    let g = gtk::Label::new(Some(glifo));
    g.set_width_chars(2);
    let n = rotulo(nome, &[]);
    n.set_hexpand(true);
    let c = rotulo("", &["n-conta"]);
    b.append(&g);
    b.append(&n);
    b.append(&c);
    r.set_child(Some(&b));
    (r, c)
}

fn cabecalho_nav(texto: &str) -> gtk::ListBoxRow {
    let r = gtk::ListBoxRow::new();
    r.set_selectable(false);
    r.set_activatable(false);
    r.set_child(Some(&rotulo(&texto.to_uppercase(), &["n-cab"])));
    r
}

/// Builds the window and starts the station (or asks for the settings first).
fn constroi(app: &gtk::Application, demo: Option<String>, recomecar: Rc<Cell<bool>>) {
    #[cfg(windows)]
    letra::prepara();
    estilo::aplica();
    let estado = Rc::new(RefCell::new(Estado {
        sessao: None,
        demo: demo.is_some(),
        visto: 0,
        a_fechar: None,
        premido: false,
        qso: None,
        historico: Vec::new(),
        feito: HashMap::new(),
        refrescar_em: None,
        info_vista: String::new(),
        retrato: None,
        novas: HashMap::new(),
        vox: false,
        vox_ate: None,
        rx_fim: None,
        recebia: false,
        tx_antes: false,
        espaco: false,
        minuto: 0,
        cq: None,
    }));
    let vista = Rc::new(RefCell::new(Vista {
        mostra: Mostra::Tipo(Filter::All),
        pais: None,
        procura: String::new(),
        favoritos: HashSet::new(),
        alarmes: HashSet::new(),
    }));
    let ativa = Arc::new(AtomicBool::new(true));

    let janela = gtk::ApplicationWindow::builder().application(app).title("LogBeamLink").default_width(1280).default_height(820).build();
    gtk::Window::set_default_icon_name("logbeamlink");

    // Header: name, station · directory state · route; refresh, settings, about.
    let cab = gtk::HeaderBar::new();
    let titulos = caixa(gtk::Orientation::Vertical, 0);
    titulos.set_valign(gtk::Align::Center);
    let nome = gtk::Label::new(Some("LogBeamLink"));
    nome.add_css_class("title");
    let subtitulo = gtk::Label::new(Some(t("app_desc")));
    subtitulo.add_css_class("subtitle");
    titulos.append(&nome);
    titulos.append(&subtitulo);
    cab.set_title_widget(Some(&titulos));
    let b_acerca = gtk::Button::from_icon_name("help-about-symbolic");
    b_acerca.set_tooltip_text(Some(t("b_about")));
    let b_definicoes = gtk::Button::from_icon_name("emblem-system-symbolic");
    b_definicoes.set_tooltip_text(Some(t("b_settings")));
    let b_actualizar = gtk::Button::from_icon_name("view-refresh-symbolic");
    b_actualizar.set_tooltip_text(Some(t("b_refresh")));
    cab.pack_end(&b_acerca);
    cab.pack_end(&b_definicoes);
    cab.pack_start(&b_actualizar);
    janela.set_titlebar(Some(&cab));

    let raiz = caixa(gtk::Orientation::Vertical, 0);
    let (visor, rotulos_v, seg_rx, seg_tx, tx_tempo, led) = faz_visor();
    raiz.append(&visor);

    let corpo = caixa(gtk::Orientation::Horizontal, 0);
    corpo.add_css_class("corpo");
    corpo.set_margin_top(10);
    corpo.set_vexpand(true);
    raiz.append(&corpo);

    // Navigation
    let nav_caixa = caixa(gtk::Orientation::Vertical, 0);
    nav_caixa.add_css_class("nav");
    nav_caixa.set_size_request(200, -1);
    let nav = gtk::ListBox::new();
    nav.set_selection_mode(gtk::SelectionMode::Single);
    nav.set_margin_top(4);
    let mostras: Rc<RefCell<Vec<Option<Mostra>>>> = Rc::new(RefCell::new(Vec::new()));
    let contas: Rc<RefCell<Vec<(Mostra, gtk::Label)>>> = Rc::new(RefCell::new(Vec::new()));
    let mut primeira_linha = None;
    for (m, g, k) in [
        (None, "", "nav_dir"),
        (Some(Mostra::Tipo(Filter::All)), "▦", "n_all"),
        (Some(Mostra::Tipo(Filter::Repeaters)), "▲", "n_rep"),
        (Some(Mostra::Tipo(Filter::Links)), "⇄", "n_link"),
        (Some(Mostra::Tipo(Filter::Conferences)), "⬢", "n_conf"),
        (Some(Mostra::Tipo(Filter::Users)), "●", "n_user"),
        (Some(Mostra::Novas), "✦", "n_new"),
        (None, "", "nav_world"),
        (Some(Mostra::Paises), "🌍", "n_countries"),
        (Some(Mostra::Mapa), "🗺", "n_map"),
        (Some(Mostra::Contactados), "✓", "n_worked"),
        (None, "", "nav_mine"),
        (Some(Mostra::Favoritos), "★", "n_fav"),
        (Some(Mostra::Alarmes), "🔔", "n_alarms"),
        (Some(Mostra::Historico), "🕓", "n_hist"),
        (Some(Mostra::Agenda), "📅", "n_agenda"),
    ] {
        match m {
            None => nav.append(&cabecalho_nav(t(k))),
            Some(m) => {
                let (r, c) = linha_nav(g, t(k));
                nav.append(&r);
                if primeira_linha.is_none() {
                    primeira_linha = Some(r.clone());
                }
                contas.borrow_mut().push((m.clone(), c));
                mostras.borrow_mut().resize(r.index() as usize, None);
                mostras.borrow_mut().push(Some(m));
                continue;
            }
        }
        let n = mostras.borrow().len();
        mostras.borrow_mut().resize(n + 1, None);
    }
    nav_caixa.append(&gtk::ScrolledWindow::builder().child(&nav).vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).build());
    corpo.append(&nav_caixa);

    // Middle: search, stations or history, count.
    let meio = caixa(gtk::Orientation::Vertical, 8);
    meio.set_hexpand(true);
    meio.set_margin_top(12);
    meio.set_margin_bottom(12);
    meio.set_margin_start(12);
    meio.set_margin_end(12);
    let procura = gtk::SearchEntry::new();
    procura.set_placeholder_text(Some(t("search")));
    procura.set_hexpand(true);
    // The search and, when a country is chosen, its button: a click shows every country again
    let barra = caixa(gtk::Orientation::Horizontal, 8);
    let b_pais = gtk::Button::new();
    b_pais.add_css_class("pais-escolhido");
    b_pais.set_tooltip_text(Some(t("pa_clear")));
    b_pais.set_visible(false);
    barra.append(&procura);
    barra.append(&b_pais);
    meio.append(&barra);

    let lista = gio::ListStore::new::<glib::BoxedAnyObject>();
    let filtro = {
        let vista = vista.clone();
        gtk::CustomFilter::new(move |o| objecto::<Station>(o).is_some_and(|s| vista.borrow().aceita(&s)))
    };
    let filtrada = gtk::FilterListModel::new(Some(lista.clone()), Some(filtro.clone()));
    // a click on a column's title sorts the list by it (the column view's sorter); until then, the list's own order
    let ordenada = gtk::SortListModel::new(Some(filtrada.clone()), None::<gtk::Sorter>);
    let selecao = gtk::SingleSelection::new(Some(ordenada.clone()));
    selecao.set_autoselect(false);
    selecao.set_can_unselect(true);
    let colunas = gtk::ColumnView::new(Some(selecao.clone()));
    colunas.set_vexpand(true);
    ordenada.set_sorter(colunas.sorter().as_ref());

    let lista_h = gio::ListStore::new::<glib::BoxedAnyObject>();
    let filtro_h = {
        let vista = vista.clone();
        gtk::CustomFilter::new(move |o| objecto::<Contacto>(o).is_some_and(|c| vista.borrow().aceita_contacto(&c)))
    };
    let filtrada_h = gtk::FilterListModel::new(Some(lista_h.clone()), Some(filtro_h.clone()));
    let ordenada_h = gtk::SortListModel::new(Some(filtrada_h.clone()), None::<gtk::Sorter>);
    let selecao_h = gtk::SingleSelection::new(Some(ordenada_h.clone()));
    selecao_h.set_autoselect(false);
    let colunas_h = gtk::ColumnView::new(Some(selecao_h));
    colunas_h.set_vexpand(true);
    ordenada_h.set_sorter(colunas_h.sorter().as_ref());

    // The window, for the pages made before it (the agenda, the map)
    let jc: Rc<RefCell<Option<Janela>>> = Rc::new(RefCell::new(None));
    let paises_pag = Rc::new(continentes::pagina());
    let mapa = {
        let (jc, vista) = (jc.clone(), vista.clone());
        mapa::novo(move |c| {
            if let Some(j) = jc.borrow().as_ref() {
                abre_pais(j, &vista, c);
            }
        })
    };
    let mapa_caixa = caixa(gtk::Orientation::Vertical, 6);
    let mapa_moldura = gtk::Frame::new(None);
    mapa_moldura.set_child(Some(&mapa.raiz));
    mapa_moldura.set_vexpand(true);
    let legenda = gtk::Label::new(None);
    legenda.set_markup(&format!(
        "<span foreground='#1f9ede'>⬤</span> {}    <span foreground='#73d216'>◯</span> {}    <span foreground='#f27835'>◯</span> {}    <span foreground='#73d216'>◉</span> {}",
        esc(t("map_l_stations")),
        esc(t("map_l_worked")),
        esc(t("map_l_connected")),
        esc(t("map_l_me"))
    ));
    legenda.set_xalign(0.0);
    legenda.set_wrap(true);
    legenda.add_css_class("nota");
    mapa_caixa.append(&mapa_moldura);
    mapa_caixa.append(&legenda);
    let agenda_pag = {
        let (estado, jc, vista, estado2) = (estado.clone(), jc.clone(), vista.clone(), estado.clone());
        agenda::pagina(
            &janela,
            Vec::new(),
            move |alvo| liga_alvo(&estado, alvo),
            move |v| {
                if let Some(j) = jc.borrow().as_ref() {
                    guarda_cfg(&estado2, j, |c| c.agenda = v.clone());
                    let e = estado2.borrow();
                    if let Some(s) = e.sessao.as_ref() {
                        conta_nav(j, s, &vista.borrow(), &e.historico);
                    }
                }
            },
        )
    };
    agenda_pag.raiz.set_margin_top(4);

    let pilha = gtk::Stack::new();
    let moldura_e = gtk::Frame::new(None);
    moldura_e.set_child(Some(&gtk::ScrolledWindow::builder().child(&colunas).vexpand(true).build()));
    let moldura_h = gtk::Frame::new(None);
    moldura_h.set_child(Some(&gtk::ScrolledWindow::builder().child(&colunas_h).vexpand(true).build()));
    pilha.add_named(&moldura_e, Some("estacoes"));
    pilha.add_named(&moldura_h, Some("historico"));
    pilha.add_named(&paises_pag.raiz, Some("paises"));
    pilha.add_named(&mapa_caixa, Some("mapa"));
    pilha.add_named(&agenda_pag.raiz, Some("agenda"));
    pilha.set_vexpand(true);
    meio.append(&pilha);
    let rodape = caixa(gtk::Orientation::Horizontal, 8);
    let contagem = rotulo("", &["dim-label"]);
    contagem.set_hexpand(true);
    contagem.set_ellipsize(pango::EllipsizeMode::End);
    let b_exportar = gtk::Button::with_label(t("h_export"));
    b_exportar.set_tooltip_text(Some(t("h_export_tip")));
    b_exportar.set_visible(false);
    rodape.append(&contagem);
    rodape.append(&b_exportar);
    meio.append(&rodape);
    corpo.append(&meio);

    // Right: node, buttons, talk, messages.
    let lateral = caixa(gtk::Orientation::Vertical, 10);
    lateral.add_css_class("lateral");
    lateral.set_size_request(320, -1);
    // Fixed width: the entries inside would otherwise make it grow and squeeze the list.
    lateral.set_hexpand(false);
    let dentro = caixa(gtk::Orientation::Vertical, 10);
    dentro.set_margin_top(12);
    dentro.set_margin_bottom(12);
    dentro.set_margin_start(12);
    dentro.set_margin_end(12);
    dentro.set_vexpand(true);
    let l1 = caixa(gtk::Orientation::Horizontal, 6);
    let no = gtk::Entry::new();
    no.set_placeholder_text(Some(t("node_ph")));
    no.set_hexpand(true);
    no.set_input_purpose(gtk::InputPurpose::Digits);
    let b_ligar = gtk::Button::with_label(t("b_connect"));
    l1.append(&no);
    l1.append(&b_ligar);
    // The talk button with the other buttons beside it (smaller than in 1.2.0, so that the messages have more room)
    let botoes = caixa(gtk::Orientation::Vertical, 6);
    botoes.set_hexpand(true);
    botoes.set_valign(gtk::Align::Center);
    let b_desligar = gtk::Button::with_label(&format!("⏏  {}", t("b_disconnect")));
    let b_teste = gtk::Button::with_label(&format!("♪  {}", t("b_test")));
    b_teste.set_tooltip_text(Some(t("b_echotest")));
    b_teste.set_hexpand(true);
    // Recording: a small round button beside the audio test (the time recorded shows in the display)
    let b_gravar = gtk::Button::from_icon_name("media-record-symbolic");
    b_gravar.set_tooltip_text(Some(t("b_rec_tip")));
    b_gravar.add_css_class("circular");
    b_gravar.add_css_class("gravar");
    b_gravar.set_valign(gtk::Align::Center);
    b_gravar.set_focusable(false);
    let l_teste = caixa(gtk::Orientation::Horizontal, 6);
    l_teste.append(&b_teste);
    l_teste.append(&b_gravar);
    // Call CQ (1.3.0): during the call it says how long it has been going and stops it
    let b_cq = gtk::Button::with_label(&format!("✆  {}", t("b_cq")));
    b_cq.set_tooltip_text(Some(t("b_cq_tip")));
    b_cq.set_focusable(false);
    botoes.append(&b_desligar);
    botoes.append(&l_teste);
    botoes.append(&b_cq);
    let ptt_caixa = caixa(gtk::Orientation::Vertical, 0);
    ptt_caixa.set_valign(gtk::Align::Center);
    let ptt_txt = gtk::Label::new(Some("PTT"));
    ptt_txt.add_css_class("p-txt");
    let ptt_dica = gtk::Label::new(None);
    ptt_dica.add_css_class("p-dica");
    ptt_caixa.append(&ptt_txt);
    ptt_caixa.append(&ptt_dica);
    let botao_ptt = gtk::Button::new();
    botao_ptt.set_child(Some(&ptt_caixa));
    botao_ptt.add_css_class("ptt");
    botao_ptt.set_valign(gtk::Align::Center);
    botao_ptt.set_focusable(false);
    // "At the station": the callsigns the connected node lists in its info text
    let na_caixa = gtk::Frame::new(None);
    let na_dentro = caixa(gtk::Orientation::Vertical, 4);
    na_dentro.set_margin_top(6);
    na_dentro.set_margin_bottom(6);
    na_dentro.set_margin_start(8);
    na_dentro.set_margin_end(8);
    let na_titulo = rotulo("", &[]);
    let na_lista = gtk::ListBox::new();
    na_lista.set_selection_mode(gtk::SelectionMode::None);
    na_lista.set_tooltip_text(Some(t("na_dica")));
    // rc8: up to about 10 lines, and a scroll bar that is always seen when there are more (the overlay one
    // only appeared with the mouse over it)
    let na_rolo = gtk::ScrolledWindow::builder()
        .child(&na_lista)
        .max_content_height(NA_ALTURA)
        .propagate_natural_height(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .overlay_scrolling(false)
        .build();
    na_dentro.append(&na_titulo);
    na_dentro.append(&na_rolo);
    na_caixa.set_child(Some(&na_dentro));
    na_caixa.set_visible(false);
    let registo = gtk::TextView::builder()
        .editable(false)
        .cursor_visible(false)
        .wrap_mode(gtk::WrapMode::WordChar)
        .left_margin(8)
        .right_margin(8)
        .top_margin(6)
        .bottom_margin(6)
        .build();
    let moldura_msg = gtk::Frame::new(None);
    moldura_msg.set_child(Some(&gtk::ScrolledWindow::builder().child(&registo).vexpand(true).min_content_height(MSG_ALTURA).build()));
    moldura_msg.set_vexpand(true);
    let l3 = caixa(gtk::Orientation::Horizontal, 6);
    let conversa = gtk::Entry::new();
    conversa.set_placeholder_text(Some(t("chat_ph")));
    conversa.set_hexpand(true);
    let b_enviar = gtk::Button::with_label(t("b_send"));
    b_enviar.add_css_class("suggested-action");
    l3.append(&conversa);
    l3.append(&b_enviar);
    let ptt_linha = caixa(gtk::Orientation::Horizontal, 8);
    ptt_linha.append(&botao_ptt);
    ptt_linha.append(&botoes);
    for w in [l1.upcast_ref::<gtk::Widget>(), ptt_linha.upcast_ref(), na_caixa.upcast_ref(), moldura_msg.upcast_ref(), l3.upcast_ref()] {
        dentro.append(w);
    }
    lateral.append(&dentro);
    corpo.append(&lateral);

    // Status bar
    let barra = caixa(gtk::Orientation::Horizontal, 14);
    barra.add_css_class("barra-estado");
    let item = |texto: &str| {
        let b = caixa(gtk::Orientation::Horizontal, 5);
        let p = caixa(gtk::Orientation::Horizontal, 0);
        p.add_css_class("ponto");
        p.set_valign(gtk::Align::Center);
        let l = rotulo(texto, &[]);
        b.append(&p);
        b.append(&l);
        (b, p, l)
    };
    let (b_dir, p_dir, l_dir) = item(t("sb_dir"));
    let (b_proxy, p_proxy, l_proxy) = item("");
    let l_som = rotulo("", &[]);
    let l_utc = rotulo("", &[]);
    l_utc.set_hexpand(true);
    l_utc.set_xalign(1.0);
    barra.append(&b_dir);
    barra.append(&b_proxy);
    barra.append(&l_som);
    barra.append(&l_utc);
    raiz.append(&barra);
    janela.set_child(Some(&raiz));

    let [v_bandeira, v_ind, v_sub, v_no, v_estado, v_tempo, v_lbl, v_rec, rx_info]: [gtk::Label; 9] = rotulos_v.try_into().unwrap();
    let j = Janela {
        janela: janela.clone(),
        subtitulo,
        v_bandeira,
        v_ind,
        v_sub,
        v_no,
        seg_rx,
        seg_tx,
        tx_tempo,
        rx_info,
        led,
        v_estado,
        v_rec,
        v_tempo,
        v_lbl,
        pilha: pilha.clone(),
        lista: lista.clone(),
        filtro: filtro.clone(),
        filtrada,
        selecao,
        lista_h,
        filtro_h: filtro_h.clone(),
        filtrada_h,
        contagem,
        b_exportar: b_exportar.clone(),
        nav: nav.clone(),
        mostras: mostras.clone(),
        contas,
        paises_pag,
        mapa,
        agenda: agenda_pag,
        no: no.clone(),
        b_desligar: b_desligar.clone(),
        b_gravar: b_gravar.clone(),
        b_cq: b_cq.clone(),
        ptt: botao_ptt.clone(),
        ptt_txt,
        ptt_dica,
        na_caixa: na_caixa.clone(),
        na_titulo,
        na_lista: na_lista.clone(),
        procura: procura.clone(),
        barra,
        b_pais: b_pais.clone(),
        registo,
        conversa: conversa.clone(),
        b_enviar: b_enviar.clone(),
        p_dir,
        l_dir,
        p_proxy,
        l_proxy,
        l_som,
        l_utc,
    };
    *jc.borrow_mut() = Some(j.clone());

    // Station columns: star, alarm, flag, callsign (with its type), location, node, users connected.
    {
        let fab = gtk::SignalListItemFactory::new();
        {
            let (estado, vista, j) = (estado.clone(), vista.clone(), j.clone());
            fab.connect_setup(move |_, item| {
                let item = item.downcast_ref::<gtk::ListItem>().unwrap();
                let img = gtk::Image::from_icon_name("non-starred-symbolic");
                img.set_tooltip_text(Some(t("t_fav")));
                let li = item.downgrade();
                let (estado, vista, j) = (estado.clone(), vista.clone(), j.clone());
                clique_simples(
                    &img,
                    move || li.upgrade().and_then(|li| li.item()).and_then(|o| objecto::<Station>(&o)).map(|s| s.callsign),
                    move |call| alterna_favorito(&estado, &vista, &j, call),
                );
                item.set_child(Some(&img));
            });
        }
        {
            let vista = vista.clone();
            fab.connect_bind(move |_, item| {
                let item = item.downcast_ref::<gtk::ListItem>().unwrap();
                if let (Some(o), Some(img)) = (item.item(), item.child().and_downcast::<gtk::Image>())
                    && let Some(s) = objecto::<Station>(&o)
                {
                    let fav = vista.borrow().favoritos.contains(&s.callsign.to_uppercase());
                    img.set_icon_name(Some(if fav { "starred-symbolic" } else { "non-starred-symbolic" }));
                    classe(&img, "estrela-sim", fav);
                    classe(&img, "estrela-nao", !fav);
                }
            });
        }
        let c = gtk::ColumnViewColumn::new(None, Some(fab));
        c.set_fixed_width(36);
        // favorites first
        let v = vista.clone();
        c.set_sorter(Some(&ordem::<Station>(move |a, b| {
            let Ok(v) = v.try_borrow() else { return std::cmp::Ordering::Equal };
            let fora = |s: &Station| !v.favoritos.contains(&s.callsign.to_uppercase());
            fora(a).cmp(&fora(b))
        })));
        colunas.append_column(&c);
    }
    // Alarm: a bell, lit when the station's coming, going and changes are told
    {
        let fab = gtk::SignalListItemFactory::new();
        {
            let (estado, vista, j) = (estado.clone(), vista.clone(), j.clone());
            fab.connect_setup(move |_, item| {
                let item = item.downcast_ref::<gtk::ListItem>().unwrap();
                // a bell (an alarm clock where the theme has no bell)
                let img = gtk::Image::from_gicon(&gio::ThemedIcon::from_names(&["preferences-system-notifications-symbolic", "alarm-symbolic"]));
                img.set_tooltip_text(Some(t("t_alarm")));
                let li = item.downgrade();
                let (estado, vista, j) = (estado.clone(), vista.clone(), j.clone());
                clique_simples(
                    &img,
                    move || li.upgrade().and_then(|li| li.item()).and_then(|o| objecto::<Station>(&o)).map(|s| s.callsign),
                    move |call| alterna_alarme(&estado, &vista, &j, call),
                );
                item.set_child(Some(&img));
            });
        }
        {
            let vista = vista.clone();
            fab.connect_bind(move |_, item| {
                let item = item.downcast_ref::<gtk::ListItem>().unwrap();
                if let (Some(o), Some(img)) = (item.item(), item.child().and_downcast::<gtk::Image>())
                    && let Some(s) = objecto::<Station>(&o)
                {
                    let sim = vista.borrow().alarmes.contains(&vigia::chave(&s.callsign));
                    classe(&img, "estrela-sim", sim);
                    classe(&img, "estrela-nao", !sim);
                }
            });
        }
        let c = gtk::ColumnViewColumn::new(None, Some(fab));
        c.set_fixed_width(32);
        // stations with an alarm first
        let v = vista.clone();
        c.set_sorter(Some(&ordem::<Station>(move |a, b| {
            let Ok(v) = v.try_borrow() else { return std::cmp::Ordering::Equal };
            let fora = |s: &Station| !v.alarmes.contains(&vigia::chave(&s.callsign));
            fora(a).cmp(&fora(b))
        })));
        colunas.append_column(&c);
    }
    for (c, o) in [
        (
            coluna::<Station>("", |s| paises::bandeira_de(&s.callsign), false, false, 40, Some("bandeira")),
            ordem::<Station>(|a, b| ordem_pais(&a.callsign, &b.callsign)),
        ),
        (coluna::<Station>(t("c_call"), col_indicativo, true, false, 150, None), ordem::<Station>(|a, b| alfabetica(&a.callsign, &b.callsign))),
        (coluna::<Station>(t("c_place"), col_local, true, true, 0, None), ordem::<Station>(|a, b| alfabetica(&a.description, &b.description))),
        (coluna::<Station>(t("c_node"), |s| s.id.to_string(), false, false, 75, Some("dim-label")), ordem::<Station>(|a, b| a.id.cmp(&b.id))),
        (coluna::<Station>(t("c_linked"), col_ligados, true, false, 100, None), ordem::<Station>(|a, b| ordem_ligados(a).cmp(&ordem_ligados(b)))),
    ] {
        c.set_sorter(Some(&o));
        colunas.append_column(&c);
    }

    // History columns: date, time (UTC), flag, callsign, node, duration; the time sorts by the hour of the day.
    for (c, o) in [
        (coluna::<Contacto>(t("h_date"), |c| utc(c.inicio, "%d/%m/%Y"), false, false, 105, None), ordem::<Contacto>(|a, b| a.inicio.cmp(&b.inicio))),
        (
            coluna::<Contacto>(t("h_time"), |c| utc(c.inicio, "%H:%M"), false, false, 95, None),
            ordem::<Contacto>(|a, b| a.inicio.rem_euclid(86_400).cmp(&b.inicio.rem_euclid(86_400))),
        ),
        (
            coluna::<Contacto>("", |c| paises::bandeira_de(&c.indicativo), false, false, 40, Some("bandeira")),
            ordem::<Contacto>(|a, b| ordem_pais(&a.indicativo, &b.indicativo)),
        ),
        (coluna::<Contacto>(t("c_call"), col_h_indicativo, true, true, 0, None), ordem::<Contacto>(|a, b| alfabetica(&a.indicativo, &b.indicativo))),
        (
            coluna::<Contacto>(t("c_node"), |c| if c.no > 0 { c.no.to_string() } else { String::new() }, false, false, 90, Some("dim-label")),
            ordem::<Contacto>(|a, b| a.no.cmp(&b.no)),
        ),
        (coluna::<Contacto>(t("h_dur"), |c| historico::duracao(c.duracao), false, false, 90, None), ordem::<Contacto>(|a, b| a.duracao.cmp(&b.duracao))),
    ] {
        c.set_sorter(Some(&o));
        colunas_h.append_column(&c);
    }
    // The order chosen goes to the activity log, with the first rows (the tests read it): the column by its place
    // (the star, the bell and the flag have no title) and its title.
    for (cv, primeiras) in [
        (colunas.clone(), Box::new(|o: &glib::Object| objecto::<Station>(o).map(|s| s.callsign)) as Box<dyn Fn(&glib::Object) -> Option<String>>),
        (colunas_h.clone(), Box::new(|o: &glib::Object| objecto::<Contacto>(o).map(|c| format!("{} {}", c.indicativo, utc(c.inicio, "%d/%m/%Y %H:%M"))))),
    ] {
        let Some(s) = cv.sorter().and_downcast::<gtk::ColumnViewSorter>() else { continue };
        let fraca = cv.downgrade();
        s.connect_changed(move |s, _| {
            let Some(cv) = fraca.upgrade() else { return };
            let col = s.primary_sort_column();
            let colunas = cv.columns();
            let lugar = col.as_ref().and_then(|c| {
                let c: &glib::Object = c.upcast_ref();
                (0..colunas.n_items()).find(|&i| colunas.item(i).as_ref() == Some(c))
            });
            let titulo = col.and_then(|c| c.title()).map(|t| t.to_string()).unwrap_or_default();
            let sentido = if s.primary_sort_order() == gtk::SortType::Descending { "descending" } else { "ascending" };
            let linhas: Vec<String> =
                cv.model().map(|m| (0..m.n_items().min(3)).filter_map(|i| m.item(i).and_then(|o| primeiras(&o))).collect()).unwrap_or_default();
            echolink::log!("sort: column {} \"{titulo}\", {sentido}; first: {}", lugar.map(|i| i + 1).unwrap_or(0), linhas.join(" | "));
            // back to the top: by itself GTK keeps in sight the row that was at the top, wherever it went
            if !linhas.is_empty() {
                cv.scroll_to(0, None, gtk::ListScrollFlags::NONE, None);
            }
        });
    }

    // A click on a callsign of "At the station" finds it in the list (of every country: it may be of another one)
    {
        let (j, vista) = (j.clone(), vista.clone());
        na_lista.connect_row_activated(move |_, r| {
            vista.borrow_mut().pais = None;
            j.procura.set_text(&r.widget_name());
            seleciona(&j, &Mostra::Tipo(Filter::All));
        });
    }

    // Navigation and search
    {
        let (vista, j, estado) = (vista.clone(), j.clone(), estado.clone());
        nav.connect_row_selected(move |_, linha| {
            let Some(linha) = linha else { return };
            let m = j.mostras.borrow().get(linha.index() as usize).cloned().flatten();
            // The rows of the station's own country choose it, like a click on the countries page: then the row of
            // the directory of the same type
            if let Some(Mostra::Pais(c, f)) = m {
                vista.borrow_mut().pais = Some(c);
                seleciona(&j, &Mostra::Tipo(f));
                return;
            }
            if let Some(m) = m {
                mostra(&j, &vista, m);
                if let Ok(e) = estado.try_borrow()
                    && let Some(s) = e.sessao.as_ref()
                {
                    conta_nav(&j, s, &vista.borrow(), &e.historico);
                    enche_mundo(&j, &vista, s, &e.historico);
                }
                if vista.borrow().mostra == Mostra::Agenda {
                    agenda::refaz(&j.agenda);
                }
            }
        });
    }
    if let Some(r) = &primeira_linha {
        nav.select_row(Some(r));
    }
    // The button of the country chosen: every country again, on the same page
    {
        let (vista, j, estado) = (vista.clone(), j.clone(), estado.clone());
        b_pais.connect_clicked(move |_| {
            vista.borrow_mut().pais = None;
            j.filtro.changed(gtk::FilterChange::Different);
            poe_pais(&j, &vista.borrow());
            if let Ok(e) = estado.try_borrow()
                && let Some(s) = e.sessao.as_ref()
            {
                conta_nav(&j, s, &vista.borrow(), &e.historico);
                enche_mundo(&j, &vista, s, &e.historico);
            }
        });
    }
    {
        let (vista, filtro, filtro_h) = (vista.clone(), filtro.clone(), filtro_h.clone());
        procura.connect_search_changed(move |p| {
            vista.borrow_mut().procura = p.text().to_string();
            filtro.changed(gtk::FilterChange::Different);
            filtro_h.changed(gtk::FilterChange::Different);
        });
    }

    // Actions
    {
        let estado = estado.clone();
        colunas.connect_activate(move |cv, pos| {
            let st = cv.model().and_then(|m| m.item(pos)).and_then(|o| objecto::<Station>(&o));
            if let (Some(st), Some(s)) = (st, estado.borrow_mut().sessao.as_mut()) {
                s.connect(&st);
            }
        });
    }
    {
        let estado = estado.clone();
        colunas_h.connect_activate(move |cv, pos| {
            if let Some(c) = cv.model().and_then(|m| m.item(pos)).and_then(|o| objecto::<Contacto>(&o)) {
                liga_contacto(&estado, &c);
            }
        });
    }
    {
        let (j, estado) = (j.clone(), estado.clone());
        b_ligar.connect_clicked(move |_| liga_selecionada(&j, &estado));
    }
    {
        let (j, estado) = (j.clone(), estado.clone());
        no.connect_activate(move |_| liga_selecionada(&j, &estado));
    }
    {
        let estado = estado.clone();
        b_teste.connect_clicked(move |_| {
            if let Some(s) = estado.borrow_mut().sessao.as_mut() {
                s.connect_node(9999);
            }
        });
    }
    {
        let estado = estado.clone();
        b_desligar.connect_clicked(move |_| {
            if let Some(s) = estado.borrow_mut().sessao.as_mut() {
                s.disconnect();
            }
        });
    }
    {
        let (estado, j) = (estado.clone(), j.clone());
        b_gravar.connect_clicked(move |_| alterna_gravacao(&estado, &j));
    }
    {
        let (estado, j) = (estado.clone(), j.clone());
        b_cq.connect_clicked(move |_| alterna_cq(&j, &estado));
    }
    {
        // The history to an ADIF file (for any log; the band and mode of the Settings, if there are)
        let (estado, j) = (estado.clone(), j.clone());
        b_exportar.connect_clicked(move |_| {
            let d = gtk::FileDialog::builder().title(t("h_export")).initial_name("LogBeamLink.adi").modal(true).build();
            let (estado, j2) = (estado.clone(), j.clone());
            d.save(Some(&j.janela), None::<&gio::Cancellable>, move |r| {
                let Ok(f) = r else { return };
                let Some(caminho) = f.path() else { return };
                let e = estado.borrow();
                let (meu, banda, modo) = match e.sessao.as_ref() {
                    Some(s) => (s.cfg.callsign.clone(), s.cfg.adif_banda.clone(), s.cfg.adif_modo.clone()),
                    None => Default::default(),
                };
                match adif::exporta(&caminho, &e.historico, &meu, &banda, &modo) {
                    Ok(n) => escreve(&j2.registo, Err(&tf("h_exported", &[("n", &n.to_string()), ("file", &caminho.display().to_string())]))),
                    Err(err) => escreve(&j2.registo, Err(&tf("h_export_error", &[("detail", &err.to_string())]))),
                }
            });
        });
    }
    {
        let estado = estado.clone();
        b_actualizar.connect_clicked(move |_| {
            if let Some(s) = estado.borrow_mut().sessao.as_mut() {
                s.refresh();
            }
        });
    }
    let envia = {
        let (estado, conversa) = (estado.clone(), conversa.clone());
        move || {
            let texto = conversa.text().to_string();
            if let Some(s) = estado.borrow_mut().sessao.as_mut()
                && !texto.trim().is_empty()
            {
                s.chat(&texto);
                conversa.set_text("");
            }
        }
    };
    {
        let envia = envia.clone();
        b_enviar.connect_clicked(move |_| envia());
    }
    conversa.connect_activate(move |_| envia());
    {
        let janela = janela.clone();
        b_acerca.connect_clicked(move |_| acerca(&janela));
    }
    {
        let (janela, estado, recomecar) = (janela.clone(), estado.clone(), recomecar.clone());
        b_definicoes.connect_clicked(move |_| {
            let (actual, som, ficheiro) = {
                let e = estado.borrow();
                match e.sessao.as_ref() {
                    // the demonstration saves to its own file and starts again as a demonstration
                    Some(s) if e.demo => (s.cfg.clone(), None, demo::ficheiro_definicoes()),
                    Some(s) => (config::load().ok().flatten().unwrap_or_else(|| s.cfg.clone()), Some(s.audio.shared.clone()), config::path()),
                    None => (config::load().ok().flatten().unwrap_or_else(Config::blank), None, config::path()),
                }
            };
            let (janela2, recomecar) = (janela.clone(), recomecar.clone());
            definicoes::abre(&janela, actual, false, som, ficheiro, move || {
                recomecar.set(true);
                janela2.close();
            });
        });
    }

    // Talk: the button held (press and release, even if the pointer leaves it) or the Space bar.
    {
        let arrasto = gtk::GestureDrag::new();
        arrasto.set_button(gdk::BUTTON_PRIMARY);
        arrasto.set_propagation_phase(gtk::PropagationPhase::Capture);
        let e1 = estado.clone();
        arrasto.connect_drag_begin(move |_, _, _| ptt(&e1, true));
        let e2 = estado.clone();
        arrasto.connect_drag_end(move |_, _, _| ptt(&e2, false));
        let e3 = estado.clone();
        arrasto.connect_cancel(move |_, _| ptt(&e3, false));
        botao_ptt.add_controller(arrasto);
    }
    {
        let teclas = gtk::EventControllerKey::new();
        teclas.set_propagation_phase(gtk::PropagationPhase::Capture);
        let (e1, j1) = (estado.clone(), janela.clone());
        teclas.connect_key_pressed(move |_, tecla, _, _| {
            let a_escrever = GtkWindowExt::focus(&j1).is_some_and(|w| w.is::<gtk::Text>() || w.is::<gtk::TextView>());
            if tecla != gdk::Key::space || a_escrever {
                return glib::Propagation::Proceed;
            }
            // the key repeats while held: only the first press counts (in toggle mode it would start and stop)
            let primeira = !std::mem::replace(&mut e1.borrow_mut().espaco, true);
            if primeira {
                ptt(&e1, true);
            }
            glib::Propagation::Stop
        });
        let e2 = estado.clone();
        teclas.connect_key_released(move |_, tecla, _, _| {
            if tecla == gdk::Key::space {
                e2.borrow_mut().espaco = false;
                ptt(&e2, false);
            }
        });
        janela.add_controller(teclas);
    }
    {
        let (estado, ativa) = (estado.clone(), ativa.clone());
        janela.connect_is_active_notify(move |w| {
            ativa.store(w.is_active(), Ordering::Relaxed);
            if !w.is_active() {
                // the release of the Space bar may not come to an inactive window
                estado.borrow_mut().espaco = false;
                ptt(&estado, false);
            }
        });
    }

    // Closing: log off the directory first (up to ESPERA_FECHO).
    {
        let estado = estado.clone();
        janela.connect_close_request(move |_| {
            let e = &mut *estado.borrow_mut();
            match e.sessao.as_mut() {
                Some(s) => {
                    if e.a_fechar.is_none() {
                        s.quit();
                        e.a_fechar = Some(Instant::now());
                        // a Call CQ going on is cancelled on the server (its thread does it while the log-off goes on)
                        e.cq = None;
                    }
                    glib::Propagation::Stop
                }
                None => glib::Propagation::Proceed,
            }
        });
    }

    janela.present();
    // The list has the focus, so that the Space bar talks (in an entry it would type).
    colunas.grab_focus();

    // Start the station, or ask for the settings first.
    let iniciar = |cfg: Config| -> Result<Session, String> {
        let ativa = ativa.clone();
        let aviso: Notifier = Box::new(move |n: Notice| {
            if ativa.load(Ordering::Relaxed) {
                return;
            }
            let (titulo, corpo) = match n {
                Notice::Incoming(c) => (tf("n_incoming", &[("callsign", &c)]), String::new()),
                Notice::Chat(c) => ("LogBeamLink".to_string(), c.trim_end_matches(['\r', '\n', '\0']).to_string()),
            };
            notifica(&titulo, &corpo);
        });
        let nao = recusa(&cfg.recusa);
        Session::start(cfg, CLIENTE, Some(aviso), nao).map_err(|e| match e.downcast_ref::<PortBusy>() {
            Some(p) => tf("e_port_busy", &[("port", &p.0.to_string())]),
            None => tf("e_start", &[("detail", &format!("{e:#}"))]),
        })
    };
    let mut qso_demo = None;
    // a network test applied when opening, told once the window is ready
    let mut aviso_rede = None;
    let sessao = match demo.as_deref() {
        Some(modo) => {
            let mut s = Session::demo(demo::config(), demo::estacoes());
            if modo == "recusada" {
                demo::recusada(&mut s);
            }
            if modo == "rejeitada" {
                // rc12: a SvxLink node that accepts and then refuses
                demo::rejeitada(&mut s);
            }
            if modo == "portas" {
                // rc12: the warning when the router changes the ports
                demo::portas(&mut s);
            }
            if modo == "ligado" || modo == "gravar" || modo == "cheio" || modo == "conferencia" {
                demo::ligado(&mut s);
                if modo == "cheio" {
                    // rc8: a repeater with many stations, for the picture of the "At the station" box
                    demo::cheio(&mut s);
                }
                if modo == "conferencia" {
                    // rc9: a repeater in a conference, whose list came as chat
                    demo::conferencia(&mut s);
                }
                if modo == "gravar" {
                    // for the picture of a recording: a file in the temporary folder
                    let _ = s.audio.shared.grava_inicia(&std::env::temp_dir().join("logbeamlink-demonstracao.wav"));
                }
                let segundos = 252;
                qso_demo = Some(Qso {
                    indicativo: "CT1DEMO-R".into(),
                    no: 200006,
                    inicio_utc: agora_utc() - segundos as i64,
                    desde: Instant::now().checked_sub(Duration::from_secs(segundos)).unwrap_or_else(Instant::now),
                    ouviu: true,
                });
            }
            if let Some(separador) = modo.strip_prefix("definicoes") {
                // "definicoes:N" opens on tab N (for the pictures); "definicoes:N:rede" with the direct connection
                // chosen and the network test started (for real)
                let mut partes = separador.trim_start_matches(':').split(':');
                definicoes::SEPARADOR.with(|s| s.set(partes.next().and_then(|n| n.parse().ok()).unwrap_or(0)));
                let mut cfg = demo::config();
                if partes.next() == Some("rede") {
                    definicoes::TESTAR_REDE.with(|s| s.set(true));
                    cfg.proxy = None;
                }
                definicoes::abre(&janela, cfg, false, None, demo::ficheiro_definicoes(), || {});
            }
            if modo == "acerca" {
                acerca(&janela);
            }
            Some(s)
        }
        None => match config::load() {
            Ok(Some(mut cfg)) if cfg.complete() => match teste_rede::ao_abrir(&mut cfg) {
                // the network test before connecting (the direct connection would hold the UDP ports); then the
                // program starts again
                teste_rede::AoAbrir::Testar => {
                    let (janela2, recomecar) = (janela.clone(), recomecar.clone());
                    teste_rede::antes_de_ligar(&janela, true, move || {
                        recomecar.set(true);
                        janela2.close();
                    });
                    None
                }
                teste_rede::AoAbrir::Ligar(aviso) => {
                    aviso_rede = aviso;
                    match iniciar(cfg) {
                        Ok(s) => Some(s),
                        Err(texto) => {
                            erro_dialogo(&janela, &texto);
                            None
                        }
                    }
                }
            },
            outro => {
                if let Err(e) = &outro {
                    erro_dialogo(&janela, &tf("e_settings", &[("detail", &format!("{e:#}"))]));
                }
                // the first time, the network test while the settings are filled in (nothing holds the UDP ports
                // yet); its result is applied when the program opens with them
                if echolink::rede::ultimo().is_none() {
                    drop(teste_rede::em_fundo());
                }
                let actual = outro.ok().flatten().unwrap_or_else(Config::blank);
                let (janela2, recomecar) = (janela.clone(), recomecar.clone());
                definicoes::abre(&janela, actual, true, None, config::path(), move || {
                    recomecar.set(true);
                    janela2.close();
                });
                None
            }
        },
    };
    if let Some(s) = &sessao {
        NOTIFICAR.store(s.cfg.notificacoes, Ordering::Relaxed);
    }
    match (demo.as_deref(), &sessao) {
        // "versao[:os|deb|rpm|aur|windows]": the window of a new version, as each package tells it (for the pictures)
        (Some(modo), _) if modo.starts_with("versao") => {
            let f = actualizacao::de_nome(modo.trim_start_matches("versao").trim_start_matches(':')).unwrap_or_else(actualizacao::formato);
            mostra_versao(&janela, &j.registo, &actualizacao::seguinte(&echolink::versao()), f, true);
        }
        // "procura": the real check on logbeam.org, without keeping anything
        (Some("procura"), _) => procura_versao(&janela, &j.registo, String::new(), false),
        // "rede": the network test before connecting, for real, without changing the settings; "rede-proxy": what the
        // opening tells when the test turned on the automatic proxy (for the pictures)
        (Some("rede"), _) => teste_rede::antes_de_ligar(&janela, false, || {}),
        (Some("rede-proxy"), _) => teste_rede::mostra(
            &janela,
            &j.registo,
            echolink::rede::Resultado::Bloqueado { audio: false, controlo: false },
            teste_rede::Aviso::ProxyLigado,
        ),
        // "cq": the window of Call CQ (for the pictures; "cq-a-chamar", the call itself, is started below)
        (Some("cq"), Some(s)) => chamada_cq::abre(&janela, &s.cfg.cq, |_| {}),
        (None, Some(s)) if s.cfg.procurar_versoes => procura_versao(&janela, &j.registo, s.cfg.versao_avisada.clone(), true),
        _ => {}
    }
    if let (Some((r, aviso)), Some(_)) = (aviso_rede, &sessao) {
        teste_rede::mostra(&janela, &j.registo, r, aviso);
    }
    let historico = if demo.is_some() { demo::historico() } else { historico::le() };
    enche_historico(&j.lista_h, &historico);
    if let Some(s) = &sessao {
        vista.borrow_mut().favoritos = s.cfg.favorites.iter().map(|c| c.to_uppercase()).collect();
        vista.borrow_mut().alarmes = s.cfg.alarmes.iter().map(|c| vigia::chave(c)).collect();
        agenda::poe(&j.agenda, s.cfg.agenda.clone());
        if demo.is_some() {
            demo::destaques();
        }
        enche_lista(&lista, s, &vista.borrow());
        // The station's country (by its callsign): its name, then all its stations and its repeaters
        if let Some(c) = paises::codigo(&s.cfg.callsign) {
            let cab = gtk::ListBoxRow::new();
            cab.set_selectable(false);
            cab.set_activatable(false);
            let b = caixa(gtk::Orientation::Horizontal, 8);
            let g = gtk::Label::new(Some(&paises::bandeira(c)));
            g.set_width_chars(2);
            b.append(&g);
            b.append(&rotulo(paises::nome(c).unwrap_or(c), &["n-pais"]));
            cab.set_child(Some(&b));
            nav.append(&cab);
            for (f, g, k) in [(Filter::All, "▦", "n_all"), (Filter::Repeaters, "▲", "n_rep")] {
                let (r, conta) = linha_nav(g, t(k));
                if let Some(filho) = r.child() {
                    filho.set_margin_start(18);
                }
                nav.append(&r);
                mostras.borrow_mut().resize(r.index() as usize, None);
                mostras.borrow_mut().push(Some(Mostra::Pais(c.to_string(), f)));
                j.contas.borrow_mut().push((Mostra::Pais(c.to_string(), f), conta));
            }
        }
        conta_nav(&j, s, &vista.borrow(), &historico);
    }
    if let Some(q) = &qso_demo {
        // The list is already on screen: its row is drawn again with the mark
        LIGADO.with(|l| *l.borrow_mut() = q.indicativo.clone());
        refaz_linha(&lista, &q.indicativo);
    }
    {
        let mut e = estado.borrow_mut();
        // the first list of the directory is the starting point (nothing "came in" at start-up)
        e.retrato = sessao.as_ref().filter(|s| !s.stations.is_empty()).map(|s| vigia::retrato(&s.stations));
        e.sessao = sessao;
        e.historico = historico;
        e.qso = qso_demo;
        if demo.as_deref() == Some("cq-a-chamar") {
            // a call of the demonstration: EA4DEMO answers after 8 seconds and is connected to (no network)
            e.cq = Some(chamada_cq::Chamada::demonstracao());
        }
    }
    // Demonstration of a page: its row of the navigation chosen
    let pagina_demo = match demo.as_deref() {
        Some("historico") => Some(Mostra::Historico),
        Some("paises") => Some(Mostra::Paises),
        Some("contactados") => Some(Mostra::Contactados),
        Some("mapa") => Some(Mostra::Mapa),
        Some("agenda") => Some(Mostra::Agenda),
        Some("novas") => Some(Mostra::Novas),
        // Spain chosen: its repeaters, or the countries page with Spain marked
        Some("pais") => {
            vista.borrow_mut().pais = Some("ES".to_string());
            Some(Mostra::Tipo(Filter::Repeaters))
        }
        Some("pais-paises") => {
            vista.borrow_mut().pais = Some("ES".to_string());
            Some(Mostra::Paises)
        }
        _ => None,
    };
    if let Some(m) = pagina_demo {
        let n = j.mostras.borrow().iter().position(|x| x.as_ref() == Some(&m));
        if let Some(r) = n.and_then(|i| nav.row_at_index(i as i32)) {
            nav.select_row(Some(&r));
        }
    }
    actualiza(&j, &estado, &vista);
    {
        let (j, estado, vista) = (j.clone(), estado.clone(), vista.clone());
        glib::timeout_add_local(Duration::from_millis(60), move || actualiza(&j, &estado, &vista));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Every 60 ms

/// A QSO that ended: the recording ends and the QSO goes into the history (not in the demonstration). EchoLink QSOs
/// are not handed to LogBeam Uplink (author's decision, 02/12/2026): they go through the internet, not by radio.
fn fecha_qso(j: &Janela, e: &mut Estado, vista: &Vista) {
    let Some(q) = e.qso.take() else { return };
    if let Some(s) = &e.sessao {
        termina_gravacao(&s.audio.shared, j);
    }
    if e.demo {
        return;
    }
    // rc12: a station that accepted and then refused (SvxLink: "The connection was rejected") gave no QSO
    if e.sessao.as_ref().and_then(|s| s.declined_at).is_some_and(|t| t >= q.desde) {
        return;
    }
    let c = Contacto { indicativo: q.indicativo, no: q.no, inicio: q.inicio_utc, duracao: q.desde.elapsed().as_secs() };
    match historico::junta(c) {
        Ok(todos) => {
            e.historico = todos;
            enche_historico(&j.lista_h, &e.historico);
            if let Some(s) = &e.sessao {
                conta_nav(j, s, vista, &e.historico);
            }
        }
        Err(err) => escreve(&j.registo, Err(&tf("h_not_saved", &[("detail", &format!("{err:#}"))]))),
    }
}

/// The station list changed: who came in, left or changed (highlight, "New", alarms). A list much shorter than the
/// last one (the directory's short list, an error) is not compared.
fn compara_listas(j: &Janela, e: &mut Estado, vista: &Vista) {
    let Some(s) = e.sessao.as_ref() else { return };
    let novo = vigia::retrato(&s.stations);
    if novo.is_empty() {
        return;
    }
    if let Some(antes) = &e.retrato
        && novo.len() * 2 < antes.len()
    {
        return;
    }
    let agora = Instant::now();
    if let Some(antes) = e.retrato.take() {
        let mudancas = vigia::compara(&antes, &novo);
        DESTAQUE.with(|d| {
            *d.borrow_mut() = mudancas.iter().filter(|m| m.tipo != vigia::Tipo::Saiu).map(|m| m.indicativo.clone()).collect();
        });
        let mut alarmes = Vec::new();
        for m in &mudancas {
            if m.tipo == vigia::Tipo::Entrou {
                e.novas.insert(m.indicativo.clone(), agora);
            }
            if vista.alarmes.contains(&m.indicativo) {
                let chave = match m.tipo {
                    vigia::Tipo::Entrou => "al_in",
                    vigia::Tipo::Saiu => "al_out",
                    vigia::Tipo::Livre => "al_free",
                    vigia::Tipo::Ocupado => "al_busy",
                };
                alarmes.push(tf(chave, &[("callsign", &m.indicativo)]));
            }
        }
        if !alarmes.is_empty() {
            for a in &alarmes {
                escreve(&j.registo, Err(&format!("🔔 {a}")));
            }
            notifica(t("al_title"), &alarmes.join("\n"));
            toca(s, TOM_ALARME);
        }
    }
    e.novas.retain(|_, desde| agora.duration_since(*desde) < NOVA_DURANTE);
    NOVAS.with(|n| *n.borrow_mut() = e.novas.keys().cloned().collect());
    e.retrato = Some(novo);
}

/// The agenda's notices of this minute.
fn ve_agenda(j: &Janela, e: &mut Estado, agora: i64) {
    let minuto = agora.div_euclid(60);
    if minuto == e.minuto {
        return;
    }
    let primeira = e.minuto == 0;
    e.minuto = minuto;
    if vista_agenda(j) {
        agenda::refaz(&j.agenda);
    }
    let Some(s) = e.sessao.as_ref() else { return };
    if primeira {
        return;
    }
    for (i, aviso) in agenda::avisos(&s.cfg.agenda, minuto) {
        let Some(x) = s.cfg.agenda.get(i) else { continue };
        let texto = match aviso {
            agenda::Aviso::Antes(min) => tf("ag_soon", &[("name", &x.nome), ("min", &min.to_string()), ("target", &x.alvo)]),
            agenda::Aviso::Agora => tf("ag_now", &[("name", &x.nome), ("target", &x.alvo)]),
        };
        escreve(&j.registo, Err(&format!("📅 {texto}")));
        notifica(t("ag_title"), &texto);
        toca(s, TOM_AGENDA);
    }
}

fn vista_agenda(j: &Janela) -> bool {
    j.pilha.visible_child_name().as_deref() == Some("agenda")
}

/// "0,4" (or "0.4" in English): tenths as a decimal number.
fn decimal(x10: u32) -> String {
    let sep = if textos::lingua() == 1 { '.' } else { ',' };
    format!("{}{sep}{}", x10 / 10, x10 % 10)
}

/// The station's events, the display, the header, the status bar, the talk button and new messages.
fn actualiza(j: &Janela, estado: &Rc<RefCell<Estado>>, vista: &Rc<RefCell<Vista>>) -> glib::ControlFlow {
    let mut guarda = estado.borrow_mut();
    let e = &mut *guarda;
    let agora = agora_utc();
    poe(&mut e.feito, "utc", &j.l_utc, &tf("sb_utc", &[("date", &utc(agora, "%d/%m/%Y")), ("hhmm", &utc(agora, "%H:%M"))]), false);
    if e.sessao.is_none() {
        poe(&mut e.feito, "sub", &j.subtitulo, t("no_settings"), false);
        poe(&mut e.feito, "ind", &j.v_ind, t("not_connected"), false);
        poe(&mut e.feito, "vsub", &j.v_sub, t("not_connected_hint"), false);
        poe(&mut e.feito, "estado", &j.v_estado, t("v_free"), false);
        poe(&mut e.feito, "tempo", &j.v_tempo, "--:--", false);
        poe(&mut e.feito, "dica", &j.ptt_dica, t("ptt_off"), false);
        j.ptt.set_sensitive(false);
        j.b_desligar.set_sensitive(false);
        return glib::ControlFlow::Continue;
    }
    let mudou = e.sessao.as_mut().map(|s| s.poll()).unwrap_or(Update::Nothing);
    if mudou == Update::Finished || e.a_fechar.is_some_and(|t0| t0.elapsed() > ESPERA_FECHO) {
        fecha_qso(j, e, &vista.borrow());
        e.sessao = None;
        drop(guarda);
        j.janela.destroy();
        return glib::ControlFlow::Break;
    }

    // Our own callsign, for our row in the list (ocupada); the row is drawn again at once, as the list may already be
    // on screen with a connection (the demonstration starts connected)
    if let Some(s) = &e.sessao
        && EU.with(|eu| *eu.borrow() != s.cfg.callsign)
    {
        let antes = EU.with(|eu| eu.replace(s.cfg.callsign.clone()));
        refaz_linha(&j.lista, &antes);
        refaz_linha(&j.lista, &s.cfg.callsign);
    }

    // QSO start and end (for the time and the history)
    let ligado_a = match e.sessao.as_ref().map(|s| &s.state) {
        Some(State::Connected { callsign, .. }) => Some(callsign.clone()),
        _ => None,
    };
    if e.qso.as_ref().map(|q| &q.indicativo) != ligado_a.as_ref() {
        let havia = e.qso.is_some();
        fecha_qso(j, e, &vista.borrow());
        let antes = LIGADO.with(|l| l.replace(ligado_a.clone().unwrap_or_default()));
        refaz_linha(&j.lista, &antes);
        if let Some(call) = ligado_a {
            refaz_linha(&j.lista, &call);
            let no = e.sessao.as_ref().and_then(|s| s.find(&call)).map(|x| x.id).unwrap_or(0);
            e.qso = Some(Qso { indicativo: call, no, inicio_utc: agora, desde: Instant::now(), ouviu: false });
            if let Some(s) = &e.sessao {
                toca(s, TOM_LIGA);
            }
        } else if havia && let Some(s) = &e.sessao {
            toca(s, TOM_DESLIGA);
        }
        if let Some(s) = &e.sessao {
            j.mapa.liga(pais_ligado(s));
            // our own row: free or busy as we are now (ocupada)
            refaz_linha(&j.lista, &s.cfg.callsign);
        }
        // After connecting (the node writes us into its description) and, 1.1.0, after disconnecting (the others'
        // states); the directory worker skips it if the list is under a minute old
        e.refrescar_em = Some(Instant::now() + REFRESCA_DEPOIS);
    }
    if mudou == Update::StationsChanged {
        compara_listas(j, e, &vista.borrow());
    }
    ve_agenda(j, e, agora);
    ve_cq(j, e);

    let s = e.sessao.as_mut().unwrap();
    if e.refrescar_em.is_some_and(|t0| Instant::now() >= t0) {
        e.refrescar_em = None;
        s.refresh_quietly();
    }
    if mudou == Update::StationsChanged {
        let sel = j.selecao.selected_item().and_then(|o| objecto::<Station>(&o)).map(|x| x.callsign);
        let v = vista.borrow();
        enche_lista(&j.lista, s, &v);
        conta_nav(j, s, &v, &e.historico);
        enche_mundo(j, vista, s, &e.historico);
        // The new list keeps the station that was selected
        if let Some(c) = sel {
            // (in the order shown: the selection's model is the sorted one)
            let pos = (0..j.selecao.n_items())
                .find(|&i| j.selecao.item(i).and_then(|o| objecto::<Station>(&o)).is_some_and(|x| x.callsign == c));
            if let Some(i) = pos {
                j.selecao.set_selected(i);
            }
        }
    }

    // Header
    let rota = match &s.route {
        Route::Direct => t("rt_direct").to_string(),
        Route::Proxy(p, Some(ms)) => tf("rt_proxy_ms", &[("proxy", p), ("ms", &ms.to_string())]),
        Route::Proxy(p, None) => tf("rt_proxy", &[("proxy", p)]),
        Route::ProxyDown => t("rt_proxy_down").to_string(),
    };
    let estado_dir = match s.dir_state {
        DirState::LoggingIn => t("st_logging_in"),
        DirState::Online => t("st_online"),
        DirState::Busy => t("st_busy"),
        DirState::Off => t("st_off"),
        DirState::Error => t("st_error"),
        DirState::LoggingOff => t("st_logging_off"),
    };
    poe(&mut e.feito, "sub", &j.subtitulo, &format!("{} · {} · {}", s.cfg.callsign, estado_dir, rota), false);

    // Status bar
    so_uma(&j.p_dir, &["espera", "mal"], match s.dir_state {
        DirState::Online | DirState::Busy => "",
        DirState::Error | DirState::Off => "mal",
        DirState::LoggingIn | DirState::LoggingOff => "espera",
    });
    poe(&mut e.feito, "ldir", &j.l_dir, t("sb_dir"), false);
    let (cor, texto) = match &s.route {
        Route::Direct => ("", t("sb_direct").to_string()),
        Route::Proxy(p, Some(ms)) => ("", tf("sb_proxy_ms", &[("proxy", servidor(p)), ("ms", &ms.to_string())])),
        Route::Proxy(p, None) => ("", tf("sb_proxy", &[("proxy", servidor(p))])),
        Route::ProxyDown => ("espera", t("rt_proxy_down").to_string()),
    };
    so_uma(&j.p_proxy, &["espera", "mal"], cor);
    poe(&mut e.feito, "lproxy", &j.l_proxy, &texto, false);
    let som = if s.audio.description.is_empty() && !e.demo {
        t("sb_nosound").to_string()
    } else {
        let nome = |d: &Option<String>| d.as_deref().map(audio::friendly).unwrap_or_else(|| t("s_default_dev").to_string());
        tf("sb_sound", &[("mic", &nome(&s.cfg.audio.input)), ("spk", &nome(&s.cfg.audio.output))])
    };
    poe(&mut e.feito, "som", &j.l_som, &som, false);

    // Display
    let ligado = s.connected();
    let sh = s.audio.shared.clone();
    // VOX: the voice starts the transmission and its end (after the wait) stops it; never while receiving
    if s.receiving {
        e.rx_fim = Some(Instant::now());
    }
    let ptt_cfg = s.cfg.ptt.clone();
    if ptt_cfg.modo == ModoPtt::Vox && ligado && !e.premido {
        let nivel = sh.mic_level.load(Ordering::Relaxed) as f32 / 1000.0;
        let pode = !s.receiving && e.rx_fim.is_none_or(|t0| t0.elapsed() > VOX_DEPOIS_RX);
        if nivel >= ptt_cfg.vox_nivel && pode {
            e.vox_ate = Some(Instant::now() + Duration::from_millis(ptt_cfg.vox_espera_ms as u64));
            if !e.vox {
                e.vox = true;
                s.ptt(true);
            }
        } else if e.vox && e.vox_ate.is_none_or(|t0| Instant::now() >= t0) {
            e.vox = false;
            s.ptt(false);
        }
    } else if e.vox {
        e.vox = false;
        if !e.premido {
            s.ptt(false);
        }
    }
    let a_transmitir = s.transmitting();
    // Toggle: the transmission ended without a press (time limit, disconnected)
    if ptt_cfg.modo == ModoPtt::Tocar && e.premido && ((e.tx_antes && !a_transmitir) || !ligado) {
        e.premido = false;
    }
    e.tx_antes = a_transmitir;
    // The tone at the end of what is received
    if e.recebia && !s.receiving && ligado && s.cfg.som_fim_rx {
        toca(s, TOM_FIM_RX);
    }
    e.recebia = s.receiving;
    if let Some(q) = e.qso.as_mut() {
        q.ouviu |= s.receiving;
    }
    let estacao = |call: &str| s.stations.iter().find(|x| x.callsign.eq_ignore_ascii_case(call)).cloned();
    let (bandeira, ind, sub, no_txt, led, estado_txt, tempo, lbl) = match &s.state {
        State::Idle => (
            String::new(),
            t("not_connected").to_string(),
            t("not_connected_hint").to_string(),
            tf("v_me", &[("callsign", &s.cfg.callsign), ("place", &s.cfg.location)]),
            "",
            t("v_free").to_string(),
            "--:--".to_string(),
            tf("v_utc", &[("hhmm", &utc(agora, "%H:%M"))]),
        ),
        State::Connecting { label, .. } => {
            let call = label.split(' ').next().unwrap_or("").to_string();
            let sub = estacao(&call).map(|x| format!("{} · {}", tipo(x.kind()), ligados(&x.description).0)).unwrap_or_default();
            (
                paises::bandeira_de(&call),
                call,
                sub,
                String::new(),
                "chama",
                t("v_calling").to_string(),
                "--:--".to_string(),
                tf("v_utc", &[("hhmm", &utc(agora, "%H:%M"))]),
            )
        }
        State::Connected { callsign, name, .. } => {
            let st = estacao(callsign);
            let sub = match &st {
                Some(x) => format!("{} · {}", tipo(x.kind()), ligados(&x.description).0),
                None => name.clone(),
            };
            let local = st.as_ref().map(|x| ligados(&x.description).0).unwrap_or_default();
            // The presentation of the info text (what it lists goes to "At the station"), without the location
            let lido = le_info(&s.remote_info, callsign);
            let info: Vec<&str> = lido.apresentacao.iter().map(String::as_str).filter(|l| !l.eq_ignore_ascii_case(&local)).collect();
            let mut no_txt = st.map(|x| tf("v_node", &[("node", &x.id.to_string())])).unwrap_or_default();
            if !info.is_empty() {
                if !no_txt.is_empty() {
                    no_txt.push_str(" · ");
                }
                no_txt.push_str(&info.join(" · "));
            }
            let (led, est) = if a_transmitir {
                ("tx", t("v_tx"))
            } else if s.receiving {
                ("rx", t("v_rx"))
            } else {
                ("lig", t("v_connected"))
            };
            let (tempo, desde) = match &e.qso {
                Some(q) => (mmss(q.desde.elapsed()), utc(q.inicio_utc, "%H:%M")),
                None => ("0:00".into(), utc(agora, "%H:%M")),
            };
            (paises::bandeira_de(callsign), callsign.clone(), sub, no_txt, led, est.to_string(), tempo, tf("v_since", &[("hhmm", &desde)]))
        }
    };
    poe(&mut e.feito, "band", &j.v_bandeira, &bandeira, false);
    j.v_bandeira.set_visible(!bandeira.is_empty());
    poe(&mut e.feito, "ind", &j.v_ind, &ind, false);
    poe(&mut e.feito, "vsub", &j.v_sub, &sub, false);
    poe(&mut e.feito, "vno", &j.v_no, &no_txt, false);
    so_uma(&j.led, &["rx", "tx", "lig", "chama"], led);
    poe(&mut e.feito, "estado", &j.v_estado, &estado_txt, false);
    poe(&mut e.feito, "tempo", &j.v_tempo, &tempo, false);
    poe(&mut e.feito, "vlbl", &j.v_lbl, &lbl, false);
    segmentos(&j.seg_rx, sh.rx_level.load(Ordering::Relaxed));
    segmentos(&j.seg_tx, sh.tx_level.load(Ordering::Relaxed));
    let tx_passado = s.tx_since.map(|t0| t0.elapsed()).unwrap_or_default();
    poe(&mut e.feito, "txt", &j.tx_tempo, &format!("{} / {}", mmss(tx_passado), mmss(TX_LIMIT)), false);
    // Receive quality (lost packets and jitter of the last stretch of voice)
    let perda = sh.perda_x10.load(Ordering::Relaxed);
    let qualidade = if ligado && (perda > 0 || sh.jitter_ms.load(Ordering::Relaxed) > 0 || e.qso.as_ref().is_some_and(|q| q.ouviu)) {
        tf("q_rx", &[("loss", &decimal(perda)), ("jitter", &sh.jitter_ms.load(Ordering::Relaxed).to_string())])
    } else {
        String::new()
    };
    poe(&mut e.feito, "qual", &j.rx_info, &qualidade, false);
    classe(&j.rx_info, "q-mal", perda >= 50);
    // Recording
    let gravacao = sh.a_gravar();
    j.v_rec.set_visible(gravacao.is_some());
    poe(&mut e.feito, "vrec", &j.v_rec, &gravacao.map(|d| format!("● REC {}", mmss(d))).unwrap_or_default(), false);
    classe(&j.b_gravar, "a-gravar", gravacao.is_some());
    if gravacao.is_some() != (j.b_gravar.icon_name().as_deref() == Some("media-playback-stop-symbolic")) {
        j.b_gravar.set_icon_name(if gravacao.is_some() { "media-playback-stop-symbolic" } else { "media-record-symbolic" });
    }
    j.b_gravar.set_sensitive((ligado && !e.demo) || gravacao.is_some());

    // At the station
    // rc9: also the list of the conference the node is in, which comes as chat ("CONF …")
    let info_agora = if ligado { format!("{}\u{1}{}", s.remote_info, s.remote_conf) } else { String::new() };
    if e.info_vista != info_agora {
        let no_call = match &s.state {
            State::Connected { callsign, .. } => callsign.clone(),
            _ => String::new(),
        };
        let lido = le_info(if ligado { &s.remote_info } else { "" }, &no_call);
        let conf = if ligado { conferencia(&s.remote_conf) } else { None };
        let est = &lido.estacoes;
        while let Some(r) = j.na_lista.row_at_index(0) {
            j.na_lista.remove(&r);
        }
        for (call, resto) in est {
            let r = gtk::ListBoxRow::new();
            r.set_widget_name(call);
            let b = caixa(gtk::Orientation::Horizontal, 8);
            let band = rotulo(&paises::bandeira_de(call), &["bandeira"]);
            band.set_width_chars(2);
            let k = Station { callsign: call.clone(), description: String::new(), busy: false, id: 0, ip: std::net::Ipv4Addr::UNSPECIFIED }.kind();
            let nome = gtk::Label::new(None);
            nome.set_markup(&format!("<span alpha='55%'>{}</span>  <b>{}</b>", glifo(k), esc(call)));
            nome.set_xalign(0.0);
            let mais = rotulo(resto, &["dim-label"]);
            mais.set_ellipsize(pango::EllipsizeMode::End);
            mais.set_hexpand(true);
            b.append(&band);
            b.append(&nome);
            b.append(&mais);
            r.set_child(Some(&b));
            j.na_lista.append(&r);
        }
        // Linked node numbers (AllStar and the like): one line per network, the numbers in the tooltip
        for (rede, nos) in &lido.grupos {
            let r = gtk::ListBoxRow::new();
            r.set_activatable(false);
            let b = caixa(gtk::Orientation::Horizontal, 8);
            let ic = rotulo("🔗", &["bandeira"]);
            ic.set_width_chars(2);
            let nome = gtk::Label::new(None);
            let rede = if rede.is_empty() { t("na_nos").to_string() } else { rede.clone() };
            nome.set_markup(&format!("<b>{}</b>", esc(&rede)));
            let mais = rotulo(&tf("na_grupo", &[("n", &nos.len().to_string())]), &["dim-label"]);
            mais.set_hexpand(true);
            b.append(&ic);
            b.append(&nome);
            b.append(&mais);
            r.set_child(Some(&b));
            r.set_tooltip_text(Some(&nos.join(" ")));
            j.na_lista.append(&r);
        }
        // The conference: its name, then its stations (🔊 the one talking), leaving out the ones listed above
        let mut na_conf = 0;
        if let Some(c) = &conf {
            let r = gtk::ListBoxRow::new();
            r.set_activatable(false);
            let b = caixa(gtk::Orientation::Horizontal, 8);
            let ic = rotulo(glifo(Kind::Conference), &["dim-label"]);
            ic.set_width_chars(2);
            let nome = gtk::Label::new(None);
            nome.set_markup(&format!("<b>{}</b>", esc(&c.titulo)));
            nome.set_xalign(0.0);
            nome.set_ellipsize(pango::EllipsizeMode::End);
            nome.set_hexpand(true);
            b.append(&ic);
            b.append(&nome);
            r.set_child(Some(&b));
            r.set_tooltip_text(Some(&c.titulo));
            j.na_lista.append(&r);
            let ja: HashSet<String> = est.iter().map(|(call, _)| call.to_uppercase()).collect();
            for (call, resto, a_falar) in &c.estacoes {
                if ja.contains(&call.to_uppercase()) || call.eq_ignore_ascii_case(&no_call) {
                    continue;
                }
                na_conf += 1;
                let r = gtk::ListBoxRow::new();
                r.set_widget_name(call);
                let b = caixa(gtk::Orientation::Horizontal, 8);
                let band = rotulo(&paises::bandeira_de(call), &["bandeira"]);
                band.set_width_chars(2);
                let k = Station { callsign: call.clone(), description: String::new(), busy: false, id: 0, ip: std::net::Ipv4Addr::UNSPECIFIED }.kind();
                let nome = gtk::Label::new(None);
                let fala = if *a_falar { "  🔊" } else { "" };
                nome.set_markup(&format!("<span alpha='55%'>{}</span>  <b>{}</b>{fala}", glifo(k), esc(call)));
                nome.set_xalign(0.0);
                let mais = rotulo(resto, &["dim-label"]);
                mais.set_ellipsize(pango::EllipsizeMode::End);
                mais.set_hexpand(true);
                b.append(&band);
                b.append(&nome);
                b.append(&mais);
                r.set_child(Some(&b));
                j.na_lista.append(&r);
            }
        }
        let total = est.len() + lido.grupos.iter().map(|(_, v)| v.len()).sum::<usize>() + na_conf;
        j.na_titulo.set_markup(&format!("<b>{}</b>", esc(&tf("na_estacao", &[("n", &total.to_string())]))));
        j.na_caixa.set_visible(total > 0);
        e.info_vista = info_agora;
    }

    // Right column
    j.b_desligar.set_sensitive(s.state != State::Idle);
    j.conversa.set_sensitive(ligado);
    j.b_enviar.set_sensitive(ligado);
    j.ptt.set_sensitive(ligado || a_transmitir);
    so_uma(&j.ptt, &["pronto", "tx"], if a_transmitir { "tx" } else if ligado { "pronto" } else { "" });
    let dica = if a_transmitir {
        format!("{} / {}", mmss(tx_passado), mmss(TX_LIMIT))
    } else if ligado {
        match ptt_cfg.modo {
            ModoPtt::Manter => t("ptt_hint"),
            ModoPtt::Tocar => t("ptt_hint_toggle"),
            ModoPtt::Vox => t("ptt_hint_vox"),
        }
        .to_string()
    } else {
        t("ptt_off").to_string()
    };
    poe(&mut e.feito, "dica", &j.ptt_dica, &dica, false);
    poe(&mut e.feito, "ptxt", &j.ptt_txt, if ptt_cfg.modo == ModoPtt::Vox { "VOX" } else { "PTT" }, false);

    // Count under the list
    let (mostra_agora, pais_agora) = {
        let v = vista.borrow();
        (v.mostra.clone(), v.pais.clone().filter(|_| v.filtra_pais()))
    };
    let cont = match &mostra_agora {
        Mostra::Historico => tf("h_count", &[("n", &milhares(j.filtrada_h.n_items() as usize))]),
        Mostra::HistPais(c) => format!(
            "{} {} · {}",
            paises::bandeira(c),
            continentes::nome(c),
            tf("h_count", &[("n", &milhares(j.filtrada_h.n_items() as usize))])
        ),
        Mostra::Novas => tf("new_count", &[("n", &milhares(j.filtrada.n_items() as usize))]),
        Mostra::Paises | Mostra::Contactados => t("pa_hint").to_string(),
        Mostra::Mapa => t("map_hint").to_string(),
        Mostra::Agenda => t("ag_hint").to_string(),
        _ => tf("count_hint", &[("n", &milhares(j.filtrada.n_items() as usize)), ("total", &milhares(s.stations.len()))]),
    };
    // the rows of the directory with a country chosen: its flag and name first
    let cont = match &pais_agora {
        Some(c) => format!("{} {} · {}", paises::bandeira(c), continentes::nome(c), cont),
        None => cont,
    };
    poe(&mut e.feito, "cont", &j.contagem, &cont, false);

    // New messages
    let novos = (s.log_added - e.visto) as usize;
    if novos > 0 {
        let n = novos.min(s.log.len());
        for linha in s.log.iter().skip(s.log.len() - n) {
            escreve(&j.registo, Ok(linha));
        }
        e.visto = s.log_added;
    }
    let _ = &j.nav;
    glib::ControlFlow::Continue
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stations_in_the_info_text() {
        let info = "*EUROPA-DEMO*\nConferência de exemplo\nEstações ligadas:\nCT7DEMO   Faro\nEA4DEMO-L Madrid\nF4DEMO\n73 a todos";
        let lido = le_info(info, "*EUROPA-DEMO*");
        let calls: Vec<&str> = lido.estacoes.iter().map(|(c, _)| c.as_str()).collect();
        assert_eq!(calls, ["CT7DEMO", "EA4DEMO-L", "F4DEMO"]);
        assert_eq!(lido.estacoes[0].1, "Faro");
        assert_eq!(lido.apresentacao, ["Conferência de exemplo"]);
        assert!(lido.grupos.is_empty());
        assert!(!parece_indicativo("QTH"));
        assert!(!parece_indicativo("145.700"));
        assert!(parece_indicativo("2E0ABC"));
        assert_eq!(servidor("echoproxy33.ec5w.es:8100"), "echoproxy33.ec5w.es");
    }

    /// The text that 2E0EUM-R (AllStar node 555390 bridged to EchoLink) sends, as the author received it (01/12/2026).
    #[test]
    fn allstar_bridge_info_text() {
        let info = "Welcome to AllStar Node 555390\nEcholink Node 2E0EUM-R\nNumber 188282\n \nwww.radiox.network\n\nSystems Linked:\nAllStar: 2165 2166 2167 2167 2196\n     27344 286981 40063 40064 40065\n     69340 69424 69443 69444 M6LAX";
        let lido = le_info(info, "2E0EUM-R");
        assert_eq!(lido.apresentacao, ["Welcome to AllStar Node 555390", "Echolink Node 2E0EUM-R", "Number 188282", "www.radiox.network"]);
        assert_eq!(lido.estacoes, [("M6LAX".to_string(), String::new())]);
        assert_eq!(lido.grupos.len(), 1);
        assert_eq!(lido.grupos[0].0, "AllStar");
        assert_eq!(lido.grupos[0].1.len(), 13, "{:?}", lido.grupos[0].1);
    }

    /// The country chosen (CT7BFV, 11/12/2026): the rows of the directory show only its stations, conferences
    /// (no country) included out; the personal lists ignore it; with no country, everything as before.
    #[test]
    fn country_chosen_filters_the_directory_rows() {
        let st = |c: &str| Station { callsign: c.into(), description: String::new(), busy: false, id: 1, ip: std::net::Ipv4Addr::UNSPECIFIED };
        let mut v = Vista {
            mostra: Mostra::Tipo(Filter::Repeaters),
            pais: None,
            procura: String::new(),
            favoritos: HashSet::new(),
            alarmes: HashSet::new(),
        };
        assert!(v.aceita(&st("EA7DEMO-R")));
        assert!(v.aceita(&st("CT2DEMO-R")));
        assert!(!v.aceita(&st("EA4DEMO")));
        assert!(!v.filtra_pais());
        v.pais = Some("ES".into());
        assert!(v.filtra_pais());
        assert!(v.aceita(&st("EA7DEMO-R")));
        assert!(!v.aceita(&st("CT2DEMO-R")));
        assert!(!v.aceita(&st("EA4DEMO")));
        v.mostra = Mostra::Tipo(Filter::All);
        assert!(v.aceita(&st("EA4DEMO")));
        assert!(!v.aceita(&st("F4DEMO")));
        assert!(!v.aceita(&st("*IBERIA-DEMO*")));
        // the search works inside the country
        v.procura = "ea7".into();
        assert!(v.aceita(&st("EA7DEMO-R")));
        assert!(!v.aceita(&st("EA4DEMO")));
        v.procura.clear();
        // the personal lists ignore the country
        v.mostra = Mostra::Favoritos;
        v.favoritos.insert("CT2DEMO-R".into());
        assert!(!v.filtra_pais());
        assert!(v.aceita(&st("CT2DEMO-R")));
        // no country: every country again
        v.mostra = Mostra::Tipo(Filter::All);
        v.pais = None;
        assert!(v.aceita(&st("F4DEMO")));
        assert!(v.aceita(&st("*IBERIA-DEMO*")));
    }

    /// The orders of the columns (a click on a title): text with upper and lower case alike, the countries by name
    /// with conferences and unknown prefixes last, and the "Connected" column.
    #[test]
    fn column_orders() {
        use std::cmp::Ordering::*;
        assert_eq!(alfabetica("ct7apz", "CT7BFV"), Less);
        assert_eq!(alfabetica(" CT7BFV", "ct7bfv"), Equal);
        assert_eq!(alfabetica("Faro", "dreia"), Greater);
        // Germany before Portugal in the four languages (Alemanha, Germany, Alemania, Allemagne)
        assert_eq!(ordem_pais("DL1ABC", "CT7BFV"), Less);
        assert_eq!(ordem_pais("CT7BFV", "CS5ABC"), Equal);
        assert_eq!(ordem_pais("CT7BFV", "*EUROPA-DEMO*"), Less);
        assert_eq!(ordem_pais("*EUROPA-DEMO*", "CT7BFV"), Greater);
        let st = |desc: &str, busy: bool| Station { callsign: "CQ0DEMO-R".into(), description: desc.into(), busy, id: 1, ip: std::net::Ipv4Addr::UNSPECIFIED };
        assert_eq!(ordem_ligados(&st("Faro", false)), (0, 0));
        assert_eq!(ordem_ligados(&st("Faro", true)), (1, 0));
        assert_eq!(ordem_ligados(&st("Conferência [3/50]", true)), (2, 3));
        assert!(ordem_ligados(&st("Conferência [12/50]", false)) > ordem_ligados(&st("Conferência [3/50]", false)));
    }
}
