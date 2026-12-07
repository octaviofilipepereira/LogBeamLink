//! A running EchoLink station, independent of any user interface: the
//! directory worker, the station list, call state, and the message log.
//! Front ends call `poll()` regularly and the action methods on input.
//!
//! LogBeamLink (CT7BFV, 2026): messages are `Msg` values (so that a window can show them in the user's language),
//! the directory state and the route are values, a station whose sound can't be opened still lists and chats,
//! favorites live here, and `demo()` gives a station with no sound or network, to look at a front end.

use crate::audio::{self, Audio};
use crate::config::{self, Config};
use crate::directory::{self, Kind, Station, Status};
use crate::msg::Msg;
use crate::net::{Net, Route};
use crate::qso::{self, Cmd, Event, Recusa, State};
use anyhow::Result;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

const RELOGIN: Duration = Duration::from_secs(5 * 60);
/// How soon to try again after a login that never got an answer.
const RETRY: Duration = Duration::from_secs(15);
/// How often to check that the proxy connection is still up.
const TICK: Duration = Duration::from_secs(10);
/// A quiet refresh (refresh_quietly) is skipped when the last list is younger than this.
const QUIET_LIST_MIN: Duration = Duration::from_secs(60);
const LOG_LINES: usize = 500;

/// The times of the directory worker; a test uses short ones.
struct Times {
    relogin: Duration,
    retry: Duration,
    tick: Duration,
    quiet_list_min: Duration,
}

const TIMES: Times = Times { relogin: RELOGIN, retry: RETRY, tick: TICK, quiet_list_min: QUIET_LIST_MIN };

enum DirCmd {
    Status(Status),
    /// A new station list; `quiet`: not asked by the user (see Session::refresh_quietly).
    Refresh { quiet: bool },
    Quit,
}

enum DirEvent {
    LoggedIn(Status, Route),
    Stations(Vec<Station>),
    Error(Msg),
    Done,
}

/// The directory as the worker sees it; a test puts a counting one in its place.
trait Directory: Send + 'static {
    fn login(&mut self, status: Status) -> Result<()>;
    fn stations(&mut self) -> Result<Vec<Station>>;
    fn route(&self) -> Route;
    /// Through a proxy whose connection went down.
    fn proxy_down(&self) -> bool;
    /// No answer from the directory: through a proxy, try another one.
    fn give_up_proxy(&self);
}

struct RealDirectory {
    cfg: Config,
    net: Net,
}

impl Directory for RealDirectory {
    fn login(&mut self, status: Status) -> Result<()> {
        let c = &self.cfg;
        let result = directory::login(&self.net, &c.servers, &c.callsign, &c.password, &c.location, status);
        crate::log!("directory login as {} ({status:?}): {}", c.callsign, result.as_ref().map(|k| format!("OK ({k} login)")).unwrap_or_else(|e| format!("{e:#}")));
        result.map(|_| ())
    }

    fn stations(&mut self) -> Result<Vec<Station>> {
        directory::stations(&self.net, &self.cfg.servers)
    }

    fn route(&self) -> Route {
        self.net.route()
    }

    fn proxy_down(&self) -> bool {
        matches!(&self.net, Net::Proxy(m) if m.is_down())
    }

    fn give_up_proxy(&self) {
        if let Net::Proxy(m) = &self.net {
            m.abandon("couldn't reach the directory");
        }
    }
}

/// Keeps us registered with the directory and fetches the station list.
/// With a proxy, a dropped connection is replaced and we log in again
/// through the new one (other stations see us at the proxy's IP).
fn directory_worker(cfg: Config, net: Net) -> (Sender<DirCmd>, Receiver<DirEvent>) {
    let (cmd_tx, cmd_rx) = channel();
    let (ev_tx, ev_rx) = channel();
    std::thread::spawn(move || directory_loop(RealDirectory { cfg, net }, cmd_rx, ev_tx, &TIMES));
    (cmd_tx, ev_rx)
}

/// Fetch the station list and pass it on; whether it came.
fn fetch_list(dir: &mut impl Directory, ev_tx: &Sender<DirEvent>) -> bool {
    match dir.stations() {
        Ok(s) => {
            crate::log!("station list: {} stations", s.len());
            if let Some(w) = directory::stub_warning(&s) {
                crate::log!("WARNING: {w}");
                let _ = ev_tx.send(DirEvent::Error(w));
            }
            let _ = ev_tx.send(DirEvent::Stations(s));
            true
        }
        Err(e) => {
            crate::log!("station list failed: {e:#}");
            let _ = ev_tx.send(DirEvent::Error(Msg::DirectoryError(format!("{e:#}"))));
            false
        }
    }
}

/// LogBeamLink rc6 (04/12/2026): the author's log showed 30 logins and 30 station lists in under 6 minutes: a
/// login at every change of the call state (even the "Online" of a call while already online), a list at every
/// login, and a list 20 s after every connection and disconnection. Now:
/// - a login when the status really changes (Online, Busy), and every RELOGIN to stay listed;
/// - the station list at the first login (until it comes), every RELOGIN, when the user asks for it, and after
///   a new proxy; a quiet refresh is only the list, no login, and not when the last list is under a minute old.
fn directory_loop(mut dir: impl Directory, cmd_rx: Receiver<DirCmd>, ev_tx: Sender<DirEvent>, t: &Times) {
    let mut status = Status::Online;
    let mut want_list = true;
    let mut list_at: Option<Instant> = None;
    loop {
        let mut wait = t.relogin;
        let logged_in = match dir.login(status) {
            Ok(()) => {
                let _ = ev_tx.send(DirEvent::LoggedIn(status, dir.route()));
                // also when the logins of status changes keep putting the periodic one off
                let stale = list_at.is_none_or(|at| at.elapsed() >= t.relogin);
                if (want_list || stale) && fetch_list(&mut dir, &ev_tx) {
                    want_list = false;
                    list_at = Some(Instant::now());
                }
                true
            }
            Err(e) => {
                match e.downcast_ref::<directory::Refused>() {
                    Some(r) => {
                        let _ = ev_tx.send(DirEvent::Error(Msg::LoginRefused(r.0.clone())));
                    }
                    None => {
                        let _ = ev_tx.send(DirEvent::Error(Msg::DirectoryError(format!("{e:#}"))));
                        // No answer at all: try another proxy, and soon.
                        dir.give_up_proxy();
                        wait = t.retry;
                    }
                }
                false
            }
        };
        let next_login = Instant::now() + wait;
        loop {
            match cmd_rx.recv_timeout(t.tick) {
                Ok(DirCmd::Status(s)) => {
                    if s != status {
                        status = s;
                        break;
                    }
                }
                Ok(DirCmd::Refresh { quiet: false }) => {
                    // asked by the user: the list now, and the login again if it failed
                    if !logged_in {
                        want_list = true;
                        break;
                    }
                    if fetch_list(&mut dir, &ev_tx) {
                        list_at = Some(Instant::now());
                    }
                }
                Ok(DirCmd::Refresh { quiet: true }) => {
                    if logged_in
                        && list_at.is_none_or(|at| at.elapsed() >= t.quiet_list_min)
                        && fetch_list(&mut dir, &ev_tx)
                    {
                        list_at = Some(Instant::now());
                    }
                }
                Ok(DirCmd::Quit) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    let _ = dir.login(Status::Off);
                    let _ = ev_tx.send(DirEvent::Done);
                    return;
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            }
            if dir.proxy_down() {
                crate::log!("proxy connection is down; reconnecting");
                let _ = ev_tx.send(DirEvent::Error(Msg::ProxyLost));
                want_list = true;
                break;
            }
            if Instant::now() >= next_login {
                want_list = true;
                break;
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Filter {
    All,
    Repeaters,
    Links,
    Conferences,
    Users,
}

impl Filter {
    pub const ALL: [Filter; 5] = [Filter::All, Filter::Repeaters, Filter::Links, Filter::Conferences, Filter::Users];

    pub fn matches(self, k: Kind) -> bool {
        match self {
            Filter::All => true,
            Filter::Repeaters => k == Kind::Repeater,
            Filter::Links => k == Kind::Link,
            Filter::Conferences => k == Kind::Conference,
            Filter::Users => k == Kind::User,
        }
    }
}

/// Where we stand with the directory.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DirState {
    LoggingIn,
    Online,
    Busy,
    Off,
    Error,
    LoggingOff,
}

/// What `Session::poll` found.
#[derive(PartialEq)]
pub enum Update {
    Nothing,
    StationsChanged,
    /// Logged off after `quit()`; safe to exit.
    Finished,
}

/// One line of the message log.
#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    System(Msg),
    /// "CALLSIGN>text", ours or the other station's.
    Chat(String),
}

/// For the desktop notifications of a front end.
#[derive(Clone, Debug)]
pub enum Notice {
    /// Another station connected to us; its callsign.
    Incoming(String),
    /// Chat from the other station ("CALLSIGN>text").
    Chat(String),
}

/// Called from a background thread for incoming calls and chat from others,
/// so it works even while the front end isn't drawing (e.g. window hidden).
pub type Notifier = Box<dyn Fn(Notice) + Send>;

pub struct Session {
    pub cfg: Config,
    pub audio: Audio,
    cmds: Sender<Cmd>,
    events: Receiver<Event>,
    transmitting: Arc<AtomicBool>,
    dir_cmds: Sender<DirCmd>,
    dir_events: Receiver<DirEvent>,
    demo: bool,

    /// Sorted by callsign.
    pub stations: Vec<Station>,
    pub dir_state: DirState,
    pub route: Route,
    pub dir_ok: bool,
    pub state: State,
    pub remote_info: String,
    /// The last list of a conference that came as chat ("CONF …", rc9), without the "CALL>" in front; read it
    /// with `conferencia()`. Empty when there is none.
    pub remote_conf: String,
    /// rc12: when the last refusal came, so that a station that accepted and then refused (SvxLink: "The connection
    /// was rejected") doesn't go into the history as a QSO.
    pub declined_at: Option<Instant>,
    pub log: VecDeque<Entry>,
    /// Lines ever added to `log` (it keeps only the last LOG_LINES), so a front end can add just the new ones.
    pub log_added: u64,
    pub receiving: bool,
    pub tx_since: Option<Instant>,
    pub quitting: bool,
    /// The next station list is told in the log ("Directory: n stations."): the first one and the ones asked for
    /// with refresh(); the lists of every login and of refresh_quietly() are not.
    tell_list: bool,
}

impl Session {
    /// Open the sound card, start the network engine, and log in.
    /// `client` names the program in the info text other stations see.
    /// Sound that can't be opened is told in the log; the station still lists and chats.
    /// `recusa` says which callsigns may not connect to us (the refusal list).
    pub fn start(cfg: Config, client: &str, notifier: Option<Notifier>, recusa: Option<Recusa>) -> Result<Session> {
        crate::log!("{client} {} starting as {}", crate::versao(), cfg.callsign);
        let transmitting = Arc::new(AtomicBool::new(false));
        let (mic_tx, mic_rx) = channel();
        let (audio, audio_msg) = match audio::open(mic_tx, transmitting.clone(), &cfg.audio) {
            Ok(a) => {
                let m = Msg::Audio(a.description.clone());
                (a, m)
            }
            Err(e) => {
                crate::log!("audio: {e:#}");
                (Audio::none(), Msg::AudioError(format!("{e:#}")))
            }
        };
        crate::log!("audio: {}", audio.description);
        let me = qso::Station {
            callsign: cfg.callsign.clone(),
            name: cfg.name.clone(),
            // the station's own text when it has one, else name and location; the program's line at the end
            info: if cfg.info_texto.trim().is_empty() {
                format!("{}\n{}\n{}\n{client} {} (Linux)", cfg.callsign, cfg.name, cfg.location, crate::versao())
            } else {
                format!("{}\n{}\n{client} {} (Linux)", cfg.callsign, cfg.info_texto.trim(), crate::versao())
            },
            accept_incoming: cfg.accept_incoming,
            recusa,
        };
        let (udp_tx, udp_rx) = channel();
        let net = Net::from_config(&cfg, udp_tx);
        if let Net::Proxy(_) = net {
            crate::log!("using an EchoLink proxy ({})", cfg.proxy.as_deref().unwrap_or(""));
        }
        let qso = qso::spawn(me, audio.shared.clone(), mic_rx, transmitting, &net, udp_rx)?;
        let route = if let Net::Proxy(_) = net { Route::ProxyDown } else { Route::Direct };
        let (dir_cmds, dir_events) = directory_worker(cfg.clone(), net);
        let (ev_tx, events) = channel();
        let mine = format!("{}>", cfg.callsign);
        let qso_events = qso.events;
        std::thread::spawn(move || {
            for e in qso_events {
                if let Some(n) = &notifier {
                    match &e {
                        Event::Incoming(call) => n(Notice::Incoming(call.clone())),
                        Event::Chat(t) if notifies(t, &mine) => n(Notice::Chat(t.clone())),
                        _ => {}
                    }
                }
                if ev_tx.send(e).is_err() {
                    return;
                }
            }
        });
        let mut s = Session {
            cfg,
            audio,
            cmds: qso.cmds,
            events,
            transmitting: qso.transmitting,
            dir_cmds,
            dir_events,
            demo: false,
            stations: Vec::new(),
            dir_state: DirState::LoggingIn,
            route,
            dir_ok: false,
            state: State::Idle,
            remote_info: String::new(),
            remote_conf: String::new(),
            declined_at: None,
            log: VecDeque::new(),
            log_added: 0,
            receiving: false,
            tx_since: None,
            quitting: false,
            tell_list: true,
        };
        s.push(Entry::System(audio_msg));
        Ok(s)
    }

    /// A station with no sound and no network that shows `stations`, to look at a front end (screenshots).
    /// Nothing is sent anywhere and favorites are not saved.
    pub fn demo(cfg: Config, mut stations: Vec<Station>) -> Session {
        let (cmds, _) = channel();
        let (_, events) = channel();
        let (dir_cmds, _) = channel();
        let (_, dir_events) = channel();
        stations.sort_by(|a, b| a.callsign.cmp(&b.callsign));
        let n = stations.len();
        let mut s = Session {
            cfg,
            audio: Audio::none(),
            cmds,
            events,
            transmitting: Arc::new(AtomicBool::new(false)),
            dir_cmds,
            dir_events,
            demo: true,
            stations,
            dir_state: DirState::Online,
            route: Route::Proxy("elp-12.example.org:8100".into(), Some(38)),
            dir_ok: true,
            state: State::Idle,
            remote_info: String::new(),
            remote_conf: String::new(),
            declined_at: None,
            log: VecDeque::new(),
            log_added: 0,
            receiving: false,
            tx_since: None,
            quitting: false,
            tell_list: false,
        };
        s.push(Entry::System(Msg::Stations(n)));
        s
    }

    pub fn push(&mut self, e: Entry) {
        if let Entry::System(m) = &e {
            crate::log!("ui: {m}");
        }
        self.log.push_back(e);
        self.log_added += 1;
        while self.log.len() > LOG_LINES {
            self.log.pop_front();
        }
    }

    fn msg(&mut self, m: Msg) {
        if matches!(m, Msg::Declined { .. }) {
            self.declined_at = Some(Instant::now());
        }
        self.push(Entry::System(m));
    }

    /// Handle background events.
    pub fn poll(&mut self) -> Update {
        let mut list_changed = false;
        while let Ok(e) = self.dir_events.try_recv() {
            match e {
                DirEvent::LoggedIn(s, route) => {
                    self.dir_ok = true;
                    self.dir_state = match s {
                        Status::Online => DirState::Online,
                        Status::Busy => DirState::Busy,
                        Status::Off => DirState::Off,
                    };
                    self.route = route;
                }
                DirEvent::Stations(mut list) => {
                    list.sort_by(|a, b| a.callsign.cmp(&b.callsign));
                    let n = list.len();
                    self.stations = list;
                    list_changed = true;
                    if std::mem::take(&mut self.tell_list) {
                        self.msg(Msg::Stations(n));
                    }
                }
                DirEvent::Error(m) => {
                    self.dir_ok = false;
                    self.dir_state = DirState::Error;
                    self.msg(m);
                }
                DirEvent::Done => return Update::Finished,
            }
        }
        while let Ok(e) = self.events.try_recv() {
            match e {
                Event::State(s) => {
                    let connected = matches!(s, State::Connected { .. });
                    if !connected {
                        self.remote_info.clear();
                        self.remote_conf.clear();
                    }
                    let _ = self.dir_cmds.send(DirCmd::Status(if connected { Status::Busy } else { Status::Online }));
                    self.state = s;
                }
                Event::Info(t) => self.remote_info = t,
                // rc9: a conference's list goes to "At the station", not to the chat; only the text after the
                // list (e.g. the welcome of *ECHOTEST*) stays in the chat
                Event::Chat(t) => match (conferencia_texto(&t), conferencia(&t)) {
                    (Some(corpo), Some(c)) => {
                        self.remote_conf = corpo.to_string();
                        if !c.resto.is_empty() {
                            self.push(Entry::Chat(c.resto));
                        }
                    }
                    _ => self.push(Entry::Chat(t)),
                },
                Event::Receiving(r) => self.receiving = r,
                Event::Transmitting(t) => self.tx_since = t.then(Instant::now),
                Event::Log(m) => self.msg(m),
                Event::Incoming(_) => {}
            }
        }
        if self.demo && self.quitting {
            return Update::Finished;
        }
        if list_changed { Update::StationsChanged } else { Update::Nothing }
    }

    /// Indices into `stations` matching a filter and search text
    /// (callsign, location, or exact node number).
    pub fn matching(&self, filter: Filter, query: &str) -> Vec<usize> {
        let q = query.trim().to_lowercase();
        (0..self.stations.len())
            .filter(|&i| {
                let s = &self.stations[i];
                filter.matches(s.kind())
                    && (q.is_empty()
                        || s.callsign.to_lowercase().contains(&q)
                        || s.description.to_lowercase().contains(&q)
                        || s.id.to_string() == q)
            })
            .collect()
    }

    pub fn find(&self, callsign: &str) -> Option<&Station> {
        self.stations.iter().find(|s| s.callsign.eq_ignore_ascii_case(callsign))
    }

    pub fn connected(&self) -> bool {
        matches!(self.state, State::Connected { .. })
    }

    pub fn transmitting(&self) -> bool {
        self.transmitting.load(Ordering::Relaxed)
    }

    pub fn connect(&mut self, s: &Station) {
        if s.ip.is_unspecified() {
            self.msg(Msg::NoAddress { callsign: s.callsign.clone() });
            return;
        }
        let label = format!("{} ({})", s.callsign, s.id);
        let _ = self.cmds.send(Cmd::Connect { ip: s.ip, label });
    }

    pub fn connect_node(&mut self, id: u32) {
        match self.stations.iter().find(|s| s.id == id).cloned() {
            Some(s) => self.connect(&s),
            None => self.msg(Msg::NodeOffline(id)),
        }
    }

    pub fn disconnect(&mut self) {
        if self.demo {
            // no network: the demonstration's QSO just ends (1.1.0, to see the window after a QSO)
            self.state = State::Idle;
            self.remote_info.clear();
            self.remote_conf.clear();
            self.receiving = false;
            self.audio.shared.rx_level.store(0, Ordering::Relaxed);
            return;
        }
        let _ = self.cmds.send(Cmd::Disconnect);
    }

    pub fn ptt(&mut self, on: bool) {
        if on && !self.connected() {
            self.msg(Msg::ConnectFirst);
            return;
        }
        let _ = self.cmds.send(Cmd::Ptt(on));
    }

    pub fn chat(&mut self, text: &str) {
        let text = text.trim();
        if !text.is_empty() {
            let _ = self.cmds.send(Cmd::Chat(text.into()));
        }
    }

    pub fn refresh(&mut self) {
        self.msg(Msg::Refreshing);
        self.tell_list = true;
        let _ = self.dir_cmds.send(DirCmd::Refresh { quiet: false });
    }

    /// A new station list without a word in the log (e.g. a little after connecting, for the users connected);
    /// not when the last one is under a minute old.
    pub fn refresh_quietly(&mut self) {
        let _ = self.dir_cmds.send(DirCmd::Refresh { quiet: true });
    }

    pub fn is_favorite(&self, callsign: &str) -> bool {
        self.cfg.favorites.iter().any(|c| c.eq_ignore_ascii_case(callsign))
    }

    /// Star or unstar a station, and save just the favorites onto whatever is on disk.
    pub fn toggle_favorite(&mut self, callsign: &str) {
        let favs = &mut self.cfg.favorites;
        match favs.iter().position(|c| c.eq_ignore_ascii_case(callsign)) {
            Some(i) => {
                favs.remove(i);
            }
            None => favs.push(callsign.to_string()),
        }
        if self.demo {
            return;
        }
        let favorites = self.cfg.favorites.clone();
        let saved = config::load().and_then(|on_disk| {
            let mut c = on_disk.unwrap_or_else(|| self.cfg.clone());
            c.favorites = favorites;
            config::save(&c)
        });
        if let Err(e) = saved {
            self.msg(Msg::FavoritesNotSaved(format!("{e:#}")));
        }
    }

    /// Disconnect and log off; `poll()` returns `Finished` when that's done.
    pub fn quit(&mut self) {
        if !self.quitting {
            self.quitting = true;
            let _ = self.cmds.send(Cmd::Quit);
            let _ = self.dir_cmds.send(DirCmd::Quit);
            self.dir_state = DirState::LoggingOff;
        }
    }
}

/// Whether a word looks like a callsign ("CT7BFV", "CQ0UG-R", "G4ABC/P") or a conference ("*ECHOTEST*").
pub fn parece_indicativo(t: &str) -> bool {
    if t.len() > 2 && t.starts_with('*') && t.ends_with('*') {
        return true;
    }
    let base = t.split(['-', '/']).next().unwrap_or("");
    (3..=8).contains(&base.len())
        && base.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        && base.chars().any(|c| c.is_ascii_digit())
        && base.chars().any(|c| c.is_ascii_uppercase())
        && base.chars().last().is_some_and(|c| c.is_ascii_uppercase())
}

/// A conference's list of stations (LogBeamLink rc9). Conference servers send it as a chat message every time the
/// one talking changes, and the repeaters linked to a conference pass it on with their callsign in front:
/// "CONF LUSOFONA *Rede Global* [30/500] <SB>", a blank line, one station per line ("->" in front of the one
/// talking), and sometimes a blank line and other text (the welcome of *ECHOTEST*). A long list comes cut (about
/// 500 characters): the last line can be a piece of a callsign ("C", "CS5"), which is not chat and is left out.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Conferencia {
    /// The first line without "CONF " and "<SB>", e.g. "LUSOFONA *Rede Global* [30/500]".
    pub titulo: String,
    /// (callsign, the rest of the line, talking now)
    pub estacoes: Vec<(String, String, bool)>,
    /// The text after the list, if any.
    pub resto: String,
}

/// The part of a chat message that is a conference's list, without the "CALL>" in front; None if it isn't one.
pub fn conferencia_texto(t: &str) -> Option<&str> {
    let t = t.trim_start();
    let corpo = match t.split_once('>') {
        Some((quem, resto)) if !quem.is_empty() && !quem.contains(char::is_whitespace) && resto.starts_with("CONF ") => resto,
        _ => t,
    };
    corpo.starts_with("CONF ").then_some(corpo)
}

/// A conference's list read from a chat message (see `Conferencia`); None if the message isn't one.
pub fn conferencia(t: &str) -> Option<Conferencia> {
    let corpo = conferencia_texto(t)?.replace("\r\n", "\n").replace('\r', "\n");
    let mut linhas = corpo.lines();
    let primeira = linhas.next()?;
    let mut c = Conferencia { titulo: primeira["CONF ".len()..].replace("<SB>", "").trim().to_string(), ..Default::default() };
    let (mut na_lista, mut acabou) = (false, false);
    let mut resto = Vec::new();
    for linha in linhas {
        let l = linha.trim_matches(|ch: char| ch == '\0' || ch.is_whitespace());
        if acabou {
            resto.push(l);
            continue;
        }
        if l.is_empty() {
            acabou = na_lista;
            continue;
        }
        let (a_falar, l2) = match l.strip_prefix("->") {
            Some(r) => (true, r.trim_start()),
            None => (false, l),
        };
        let (call, mais) = l2.split_once(char::is_whitespace).unwrap_or((l2, ""));
        if parece_indicativo(call) {
            na_lista = true;
            c.estacoes.push((call.to_string(), mais.trim().to_string(), a_falar));
        } else if na_lista {
            // inside the list, with no blank line before it: a piece of a callsign where the message was cut
            continue;
        } else {
            acabou = true;
            resto.push(l);
        }
    }
    c.resto = resto.join("\n").trim().to_string();
    Some(c)
}

/// Whether a chat message gets a desktop notification: not our own, and not a conference's list (rc9: those
/// came one after another, every time the one talking changed).
fn notifies(t: &str, mine: &str) -> bool {
    !t.starts_with(mine) && conferencia_texto(t).is_none()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// As CQ0UG-R passed on the list of *LUSOFONA* (activity.log of 05/12/2026), shortened.
    const LUSOFONA: &str = "CQ0UG-R>CONF LUSOFONA *Rede Global* [30/500]\n\n->CQ0UMAR-R 438.825 T131.8FOIA\nCQ0UMJ-R 439.35 MONTEJUNTO\nCS5GEL-L 430.100 Elvas\nCQ0UG-R UHF Serra da Gardunha\nCQ0USDV";
    const ECHOTEST: &str = "CONF Audio test server [9]\n\nCT7BFV Octavio Filipe Pereira\n\nThis test server simply records\nand plays back transmissions\nfor testing purposes.\nUse it all you like.";

    #[test]
    fn reads_a_conference_list_passed_on_by_a_repeater() {
        let c = conferencia(LUSOFONA).unwrap();
        assert_eq!(c.titulo, "LUSOFONA *Rede Global* [30/500]");
        assert_eq!(c.estacoes.len(), 5);
        assert_eq!(c.estacoes[0], ("CQ0UMAR-R".into(), "438.825 T131.8FOIA".into(), true));
        assert_eq!(c.estacoes[1], ("CQ0UMJ-R".into(), "439.35 MONTEJUNTO".into(), false));
        assert_eq!(c.estacoes[4].0, "CQ0USDV");
        assert!(c.resto.is_empty());
        let sb = conferencia("CQ0UG-R>CONF LUSOFONA *Rede Global* [30/500] <SB>\n\nCQ0UMAR-R 438.825").unwrap();
        assert_eq!(sb.titulo, "LUSOFONA *Rede Global* [30/500]");
        assert!(!sb.estacoes[0].2);
    }

    /// A long list comes cut (07/12/2026: the list of *LUSOFONA* passed on by CQ0UG-R ended in "C" and in "CS5",
    /// which showed up in the chat): the piece of a callsign at the end is left out, and the stations stay.
    #[test]
    fn a_cut_list_leaves_out_the_piece_at_the_end() {
        for fim in ["C", "CS5", "->CS"] {
            let t = format!("{LUSOFONA}\n{fim}");
            let c = conferencia(&t).unwrap();
            assert_eq!(c.estacoes.len(), 5, "{fim}");
            assert_eq!(c.estacoes[4].0, "CQ0USDV", "{fim}");
            assert!(c.resto.is_empty(), "{fim}: {:?}", c.resto);
        }
        // a piece that looks like a callsign, or a station with its description cut, stays in the list as it came
        let c = conferencia(&format!("{LUSOFONA}\nCQ0UMAR-R 438.8\nCQ0UMJ-")).unwrap();
        assert_eq!(c.estacoes.len(), 7);
        assert_eq!(c.estacoes[5], ("CQ0UMAR-R".into(), "438.8".into(), false));
        assert_eq!(c.estacoes[6].0, "CQ0UMJ-");
        assert!(c.resto.is_empty());
        // text after a blank line is still chat
        let c = conferencia(&format!("{LUSOFONA}\nCS5\n\nBem-vindos à rede")).unwrap();
        assert_eq!(c.estacoes.len(), 5);
        assert_eq!(c.resto, "Bem-vindos à rede");
    }

    #[test]
    fn reads_the_echotest_welcome() {
        let c = conferencia(ECHOTEST).unwrap();
        assert_eq!(c.titulo, "Audio test server [9]");
        assert_eq!(c.estacoes, vec![("CT7BFV".to_string(), "Octavio Filipe Pereira".to_string(), false)]);
        assert!(c.resto.starts_with("This test server simply records\nand plays back"));
    }

    #[test]
    fn ordinary_chat_is_not_a_conference_and_notifies() {
        for t in ["CT1ABC>bom dia", "CT1ABC>CONFirmado, 73", "CT1ABC>a CONF está cheia", "texto solto"] {
            assert!(conferencia(t).is_none(), "{t}");
            assert!(notifies(t, "CT7BFV>"), "{t}");
        }
        assert!(!notifies(LUSOFONA, "CT7BFV>"));
        assert!(!notifies(ECHOTEST, "CT7BFV>"));
        assert!(!notifies("CT7BFV>olá", "CT7BFV>"));
    }

    /// A directory that writes down what it is asked.
    struct Counting(Arc<Mutex<Vec<String>>>);

    impl Directory for Counting {
        fn login(&mut self, status: Status) -> Result<()> {
            self.0.lock().unwrap().push(format!("login {status:?}"));
            Ok(())
        }
        fn stations(&mut self) -> Result<Vec<Station>> {
            self.0.lock().unwrap().push("list".into());
            Ok(Vec::new())
        }
        fn route(&self) -> Route {
            Route::Direct
        }
        fn proxy_down(&self) -> bool {
            false
        }
        fn give_up_proxy(&self) {}
    }

    fn worker(t: Times) -> (Sender<DirCmd>, Receiver<DirEvent>, Arc<Mutex<Vec<String>>>, std::thread::JoinHandle<()>) {
        let asked = Arc::new(Mutex::new(Vec::new()));
        let (cmd_tx, cmd_rx) = channel();
        let (ev_tx, ev_rx) = channel();
        let d = Counting(asked.clone());
        let h = std::thread::spawn(move || directory_loop(d, cmd_rx, ev_tx, &t));
        (cmd_tx, ev_rx, asked, h)
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn the_directory_is_asked_only_what_is_needed() {
        let t = Times { relogin: ms(3000), retry: ms(100), tick: ms(10), quiet_list_min: ms(600) };
        let (cmd, ev, asked, h) = worker(t);
        let seen = || std::mem::take(&mut *asked.lock().unwrap());
        let pause = || std::thread::sleep(ms(100));
        let nothing: Vec<String> = Vec::new();

        pause();
        assert_eq!(seen(), ["login Online", "list"], "start");
        // a call: Calling (Online, as already), Connected (Busy), and the quiet refresh a little after
        cmd.send(DirCmd::Status(Status::Online)).unwrap();
        pause();
        assert_eq!(seen(), nothing, "same status");
        cmd.send(DirCmd::Status(Status::Busy)).unwrap();
        pause();
        assert_eq!(seen(), ["login Busy"], "busy: a login, no list");
        cmd.send(DirCmd::Refresh { quiet: true }).unwrap();
        pause();
        assert_eq!(seen(), nothing, "quiet refresh with a list under QUIET_LIST_MIN old");
        std::thread::sleep(ms(500));
        cmd.send(DirCmd::Refresh { quiet: true }).unwrap();
        pause();
        assert_eq!(seen(), ["list"], "quiet refresh: the list, no login");
        // the end of the call, and the user's refresh
        cmd.send(DirCmd::Status(Status::Online)).unwrap();
        pause();
        assert_eq!(seen(), ["login Online"], "online again: a login, no list");
        cmd.send(DirCmd::Refresh { quiet: false }).unwrap();
        pause();
        assert_eq!(seen(), ["list"], "the user's refresh: the list");
        // the periodic login, 3 s after the last one, with the list
        std::thread::sleep(ms(3200));
        assert_eq!(seen(), ["login Online", "list"], "periodic");

        cmd.send(DirCmd::Quit).unwrap();
        h.join().unwrap();
        assert_eq!(seen(), ["login Off"]);
        assert!(ev.try_iter().any(|e| matches!(e, DirEvent::Done)));
    }

    #[test]
    fn status_changes_dont_keep_the_list_from_coming() {
        // every login of a status change puts the periodic one off; the list still comes once it's RELOGIN old
        let t = Times { relogin: ms(600), retry: ms(100), tick: ms(10), quiet_list_min: ms(600) };
        let (cmd, _ev, asked, h) = worker(t);
        for i in 0..6 {
            std::thread::sleep(ms(400));
            cmd.send(DirCmd::Status(if i % 2 == 0 { Status::Busy } else { Status::Online })).unwrap();
        }
        std::thread::sleep(ms(100));
        cmd.send(DirCmd::Quit).unwrap();
        h.join().unwrap();
        let a = asked.lock().unwrap();
        let logins = a.iter().filter(|x| x.starts_with("login")).count();
        let lists = a.iter().filter(|x| *x == "list").count();
        assert_eq!(logins, 8, "{a:?}"); // the first, 6 changes, and Off
        assert!((3..=4).contains(&lists), "{a:?}");
    }
}
