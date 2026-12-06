//! One EchoLink QSO at a time: connection state, keepalives, voice and chat.
//! Runs on its own thread; the UI talks to it through `Cmd` and `Event`.
//!
//! LogBeamLink (CT7BFV, 2026): log events are `Msg` values, and a busy UDP port is its own error (`PortBusy`),
//! so that a window can say both in the user's language.

use crate::audio::Shared;
use crate::gsm::{FRAME_BYTES, FRAME_SAMPLES, Gsm};
use crate::msg::{Msg, Why};
use crate::net::{Net, ProxyManager};
use crate::proxy::Udp;
use crate::rtp::{self, AudioPort, FRAMES_PER_PACKET};
use anyhow::{Result, anyhow};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::cell::Cell;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const AUDIO_PORT: u16 = 5198;
pub const CTRL_PORT: u16 = 5199;
const KEEPALIVE: Duration = Duration::from_secs(10);
/// While calling, the call goes out again this often. LogBeamLink rc6 (04/12/2026): most nodes (SvxLink, EchoLink,
/// the conference servers) look a new caller up in the directory and answer only its next call; the author's log
/// showed every first call answered 0.1 s after the second one, which went out 10 s later.
const CONNECT_RETRY: Duration = Duration::from_secs(2);
/// rc11: the PING to the directory server, without a proxy, as EchoLink for Android does.
const PING_EVERY: Duration = Duration::from_secs(15);
/// No answer after this long: given up ("didn't answer"), as before (5 calls 10 s apart).
const CONNECT_TIMEOUT: Duration = Duration::from_secs(50);
/// rc13: a station that refused while being called (SvxLink: "The connection was rejected" before its SDES) gets
/// this long to play its voice message and send its BYE; then the call ends without it.
const DECLINED_HOLD: Duration = Duration::from_secs(15);
const LINK_TIMEOUT: Duration = Duration::from_secs(50);
const RX_HOLD: Duration = Duration::from_millis(400);
pub const TX_LIMIT: Duration = Duration::from_secs(180);
const PACKET_SAMPLES: usize = FRAME_SAMPLES * FRAMES_PER_PACKET;

pub enum Cmd {
    Connect { ip: Ipv4Addr, label: String },
    Disconnect,
    Chat(String),
    Ptt(bool),
    Quit,
}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Idle,
    Connecting { ip: Ipv4Addr, label: String },
    Connected { ip: Ipv4Addr, callsign: String, name: String },
}

pub enum Event {
    State(State),
    Info(String),
    Chat(String),
    Receiving(bool),
    Transmitting(bool),
    Log(Msg),
    /// Another station connected to us; its callsign.
    Incoming(String),
}

enum Input {
    Cmd(Cmd),
    Ctrl(Ipv4Addr, Vec<u8>),
    Audio(Ipv4Addr, Vec<u8>),
}

/// Says whether a callsign may not connect to us (LogBeamLink: the refusal list).
pub type Recusa = Arc<dyn Fn(&str) -> bool + Send + Sync>;

pub struct Station {
    pub callsign: String,
    pub name: String,
    pub info: String,
    pub accept_incoming: bool,
    pub recusa: Option<Recusa>,
}

pub struct Handle {
    pub cmds: Sender<Cmd>,
    pub events: Receiver<Event>,
    pub transmitting: Arc<AtomicBool>,
}

/// A UDP port of EchoLink is taken, most likely by another EchoLink program (Qtel, SvxLink).
#[derive(Debug)]
pub struct PortBusy(pub u16);

impl std::fmt::Display for PortBusy {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "can't open UDP port {}; is another EchoLink program (Qtel, SvxLink) running?", self.0)
    }
}

impl std::error::Error for PortBusy {}

fn bind(port: u16) -> Result<UdpSocket> {
    UdpSocket::bind(("0.0.0.0", port)).map_err(|e| {
        crate::log!("UDP port {port}: {e}");
        anyhow::Error::new(PortBusy(port))
    })
}

fn reader(sock: UdpSocket, tx: Sender<Input>, audio: bool) {
    std::thread::spawn(move || {
        let mut buf = [0u8; 2048];
        loop {
            let Ok((n, SocketAddr::V4(from))) = sock.recv_from(&mut buf) else {
                continue;
            };
            let data = buf[..n].to_vec();
            let msg = if audio { Input::Audio(*from.ip(), data) } else { Input::Ctrl(*from.ip(), data) };
            if tx.send(msg).is_err() {
                return;
            }
        }
    });
}

/// Where station traffic goes: our own UDP ports, or an EchoLink proxy.
enum Transport {
    Sockets { audio: UdpSocket, ctrl: UdpSocket },
    Proxy(Arc<ProxyManager>),
}

/// Start the engine. `mic` delivers 8 kHz audio while `transmitting` is set.
/// With a proxy, its station traffic arrives on `proxy_udp`.
pub fn spawn(
    me: Station,
    shared: Arc<Shared>,
    mic: Receiver<Vec<i16>>,
    transmitting: Arc<AtomicBool>,
    net: &Net,
    proxy_udp: Receiver<Udp>,
) -> Result<Handle> {
    let (in_tx, in_rx) = channel();
    let (ev_tx, ev_rx) = channel();
    let transport = match net {
        Net::Direct => {
            let audio = bind(AUDIO_PORT)?;
            let ctrl = bind(CTRL_PORT)?;
            crate::log!("listening on UDP {AUDIO_PORT} (audio) and {CTRL_PORT} (control) as {}", me.callsign);
            reader(audio.try_clone()?, in_tx.clone(), true);
            reader(ctrl.try_clone()?, in_tx.clone(), false);
            Transport::Sockets { audio, ctrl }
        }
        Net::Proxy(m) => {
            let in_tx = in_tx.clone();
            std::thread::spawn(move || {
                for u in proxy_udp {
                    let msg = match u {
                        Udp::Audio(ip, d) => Input::Audio(ip, d),
                        Udp::Ctrl(ip, d) => Input::Ctrl(ip, d),
                    };
                    if in_tx.send(msg).is_err() {
                        return;
                    }
                }
            });
            Transport::Proxy(m.clone())
        }
    };

    let (cmd_tx, cmd_rx) = channel::<Cmd>();
    {
        let in_tx = in_tx.clone();
        std::thread::spawn(move || {
            for c in cmd_rx {
                if in_tx.send(Input::Cmd(c)).is_err() {
                    return;
                }
            }
        });
    }

    let mut engine = Engine::new(me, transport, ev_tx, shared, transmitting.clone());
    std::thread::spawn(move || engine.run(in_rx, mic));

    Ok(Handle { cmds: cmd_tx, events: ev_rx, transmitting })
}

struct Engine {
    me: Station,
    transport: Transport,
    events: Sender<Event>,
    shared: Arc<Shared>,
    transmitting: Arc<AtomicBool>,
    state: State,
    sdes: Vec<u8>,
    /// The info text as sent (rc8: also with every call attempt, as the EchoLink programs do).
    info: Vec<u8>,
    /// Packets of an unknown kind logged during this call (rc8: only the first few).
    unknown_logged: u32,
    /// rc10: the call notice still has to go to the directory server (once per call, before the first attempt).
    notice_pending: bool,
    /// rc12: the label of the station called ("CQ0VAL-R (513479)"), when it refused with a chat line (SvxLink:
    /// "The connection was rejected"; rc13: often before its SDES, so while still being called), and the station
    /// whose stray BYE was already logged.
    call_label: String,
    declined_by_peer: Option<Instant>,
    stray_bye_from: Option<Ipv4Addr>,
    /// rc10: a directory server set by a test; otherwise the one that took the last login.
    server_for_tests: Option<Ipv4Addr>,
    /// rc11: the PING for the directory server, when it is next due, and the port the server last saw us on.
    ping: Vec<u8>,
    next_ping: Instant,
    ping_logged: bool,
    seen_port: Option<u16>,
    next_keepalive: Instant,
    /// When the call now going on began (Connecting).
    calling_since: Instant,
    last_heard: Instant,
    last_voice: Option<Instant>,
    tx_started: Option<Instant>,
    tx_buf: Vec<i16>,
    seq: u16,
    enc: Gsm,
    dec: Gsm,
    rx_packets: Cell<u32>,
    tx_packets: Cell<u32>,
    // receive quality (LogBeamLink)
    q_seq: Option<u16>,
    q_recebidos: u32,
    q_perdidos: u32,
    q_chegada: Option<Instant>,
    q_jitter: f32,
}

/// rc9, only for a test asked by the author (05/12/2026): the program name to send in the SDES in place of
/// "LogBeamLink", e.g. LOGBEAMLINK_TOOL=E1.89D (the one EchoLink for Android sends), to see whether a node turns
/// away other programs. Not set: "LogBeamLink".
pub const TOOL_DE_ENSAIO: &str = "LOGBEAMLINK_TOOL";

fn tool_de_ensaio() -> Option<String> {
    std::env::var(TOOL_DE_ENSAIO).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty() && t.len() <= 32 && t.is_ascii())
}

fn kind(p: &[u8]) -> &'static str {
    if rtp::is_bye(p) {
        "BYE"
    } else if rtp::sdes_name(p).is_some() {
        "SDES"
    } else {
        "unknown"
    }
}

impl Engine {
    fn new(me: Station, transport: Transport, events: Sender<Event>, shared: Arc<Shared>, transmitting: Arc<AtomicBool>) -> Engine {
        // rc8: one session code for the whole run, in the SDES and after the info text
        let code = rtp::session_code();
        let sdes = match tool_de_ensaio() {
            Some(t) => {
                crate::log!("test: SDES with the program name {t:?} ({TOOL_DE_ENSAIO})");
                rtp::sdes_tool(&me.callsign, &me.name, code, &t)
            }
            None => rtp::sdes(&me.callsign, &me.name, code),
        };
        let info = rtp::info(&me.info, code);
        let ping = rtp::ping(&me.callsign);
        Engine {
            me,
            transport,
            events,
            shared,
            transmitting,
            state: State::Idle,
            sdes,
            info,
            unknown_logged: 0,
            notice_pending: false,
            call_label: String::new(),
            declined_by_peer: None,
            stray_bye_from: None,
            server_for_tests: None,
            ping,
            next_ping: Instant::now(),
            ping_logged: false,
            seen_port: None,
            next_keepalive: Instant::now(),
            calling_since: Instant::now(),
            last_heard: Instant::now(),
            last_voice: None,
            tx_started: None,
            tx_buf: Vec::new(),
            seq: 0,
            enc: Gsm::new(),
            dec: Gsm::new(),
            rx_packets: Cell::new(0),
            tx_packets: Cell::new(0),
            q_seq: None,
            q_recebidos: 0,
            q_perdidos: 0,
            q_chegada: None,
            q_jitter: 0.0,
        }
    }

    fn emit(&self, e: Event) {
        match &e {
            Event::State(s) => crate::log!("state: {s:?}"),
            Event::Log(t) => crate::log!("{t}"),
            Event::Info(t) => crate::log!("info text received: {:?}", t),
            Event::Chat(t) => crate::log!("chat: {t}"),
            Event::Receiving(true) => crate::log!("RX start"),
            Event::Receiving(false) => crate::log!("RX end: {} voice packets", self.rx_packets.replace(0)),
            Event::Transmitting(true) => crate::log!("TX start"),
            Event::Transmitting(false) => crate::log!("TX end: {} voice packets sent", self.tx_packets.replace(0)),
            Event::Incoming(_) => {}
        }
        let _ = self.events.send(e);
    }

    fn peer(&self) -> Option<Ipv4Addr> {
        match &self.state {
            State::Idle => None,
            State::Connecting { ip, .. } | State::Connected { ip, .. } => Some(*ip),
        }
    }

    fn set_state(&mut self, s: State) {
        if s != self.state {
            self.state = s.clone();
            self.emit(Event::State(s));
        }
    }

    fn send_to(&self, ip: Ipv4Addr, p: &[u8], ctrl: bool) -> Result<()> {
        match &self.transport {
            Transport::Sockets { audio, ctrl: c } => {
                let (sock, port) = if ctrl { (c, CTRL_PORT) } else { (audio, AUDIO_PORT) };
                sock.send_to(p, (IpAddr::V4(ip), port)).map(drop).map_err(Into::into)
            }
            Transport::Proxy(m) => {
                let proxy = m.current().ok_or_else(|| anyhow!("proxy not connected"))?;
                if ctrl { proxy.udp_ctrl(ip, p) } else { proxy.udp_audio(ip, p) }
            }
        }
    }

    fn send_ctrl(&self, ip: Ipv4Addr, p: &[u8]) {
        let r = self.send_to(ip, p, true);
        crate::log!("-> {ip}:{CTRL_PORT} {} ({} bytes){}", kind(p), p.len(), r.err().map(|e| format!(" FAILED: {e}")).unwrap_or_default());
    }

    /// The directory server that took the last login (rc10), or the one a test set.
    fn directory_server(&self) -> Option<Ipv4Addr> {
        self.server_for_tests.or_else(crate::directory::last_server)
    }

    /// Without a proxy (rc11: the PING and the second SDES are only for this case, as with EchoLink for Android).
    fn direct(&self) -> bool {
        matches!(self.transport, Transport::Sockets { .. })
    }

    /// rc11: without a proxy, EchoLink for Android sends each call's SDES also from its audio port (5198).
    fn send_ctrl_from_audio_port(&self, ip: Ipv4Addr, p: &[u8]) {
        if let Transport::Sockets { audio, .. } = &self.transport {
            let r = audio.send_to(p, (IpAddr::V4(ip), CTRL_PORT));
            crate::log!("-> {ip}:{CTRL_PORT} {} ({} bytes) from port {AUDIO_PORT}{}", kind(p), p.len(), r.err().map(|e| format!(" FAILED: {e}")).unwrap_or_default());
        }
    }

    /// rc11: the PING to the directory server, without a proxy, every 15 s (logged the first time and on failure).
    fn send_ping(&mut self, now: Instant) {
        let Some(server) = self.directory_server() else { return };
        let r = self.send_to(server, &self.ping, true);
        if !self.ping_logged || r.is_err() {
            crate::log!("-> {server}:{CTRL_PORT} PING (every {} s){}", PING_EVERY.as_secs(), r.err().map(|e| format!(" FAILED: {e}")).unwrap_or_default());
            self.ping_logged = true;
        }
        self.next_ping = now + PING_EVERY;
    }

    /// rc10: tell the directory server that we are calling `to` (through the proxy when there is one).
    fn send_notice(&self, to: Ipv4Addr) {
        match self.directory_server() {
            Some(server) => {
                let r = self.send_to(server, &rtp::call_notice(&self.me.callsign, to), true);
                crate::log!("-> {server}:{CTRL_PORT} call notice for {to}{}", r.err().map(|e| format!(" FAILED: {e}")).unwrap_or_default());
            }
            None => crate::log!("call notice for {to} not sent: no directory login yet"),
        }
    }

    fn send_audio(&self, ip: Ipv4Addr, p: &[u8]) {
        let r = self.send_to(ip, p, false);
        if p.first() == Some(&0xC0) {
            self.tx_packets.set(self.tx_packets.get() + 1);
            if let Err(e) = r {
                crate::log!("-> {ip}:{AUDIO_PORT} voice FAILED: {e}");
            }
        } else {
            let text = String::from_utf8_lossy(&p[..p.len().min(60)]).replace(['\r', '\0'], " ");
            crate::log!("-> {ip}:{AUDIO_PORT} text {text:?}{}", r.err().map(|e| format!(" FAILED: {e}")).unwrap_or_default());
        }
    }

    fn run(&mut self, input: Receiver<Input>, mic: Receiver<Vec<i16>>) {
        loop {
            match input.recv_timeout(Duration::from_millis(10)) {
                Ok(Input::Cmd(Cmd::Quit)) => {
                    self.hang_up(Why::Quit);
                    return;
                }
                Ok(Input::Cmd(c)) => self.command(c),
                Ok(Input::Ctrl(ip, p)) => self.ctrl(ip, &p),
                Ok(Input::Audio(ip, p)) => self.audio(ip, &p),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(_) => return,
            }
            while let Ok(pcm) = mic.try_recv() {
                self.mic(&pcm);
            }
            self.timers();
        }
    }

    fn command(&mut self, c: Cmd) {
        match c {
            Cmd::Connect { ip, label } => {
                self.hang_up(Why::Switching);
                self.set_state(State::Connecting { ip, label: label.clone() });
                self.unknown_logged = 0;
                self.notice_pending = true;
                self.call_label = label.clone();
                self.declined_by_peer = None;
                self.stray_bye_from = None;
                self.calling_since = Instant::now();
                self.next_keepalive = Instant::now();
                self.emit(Event::Log(Msg::Calling { label, ip: ip.to_string() }));
            }
            Cmd::Disconnect => self.hang_up(Why::ByUser),
            Cmd::Chat(msg) => {
                if let State::Connected { ip, .. } = self.state {
                    self.send_audio(ip, &rtp::chat(&self.me.callsign, &msg));
                    self.emit(Event::Chat(format!("{}>{msg}", self.me.callsign)));
                } else {
                    self.emit(Event::Log(Msg::ChatNotSent));
                }
            }
            Cmd::Ptt(on) => self.ptt(on),
            Cmd::Quit => {}
        }
    }

    fn ptt(&mut self, on: bool) {
        let connected = matches!(self.state, State::Connected { .. });
        let on = on && connected;
        if on == self.transmitting.load(Ordering::Relaxed) {
            return;
        }
        if on {
            self.tx_buf.clear();
            self.tx_started = Some(Instant::now());
        } else {
            // Send the last partial packet, padded with silence.
            if !self.tx_buf.is_empty() {
                self.tx_buf.resize(PACKET_SAMPLES, 0);
                self.flush_tx();
            }
            self.tx_started = None;
        }
        self.transmitting.store(on, Ordering::Relaxed);
        self.emit(Event::Transmitting(on));
    }

    fn hang_up(&mut self, why: Why) {
        self.ptt(false);
        if let Some(ip) = self.peer() {
            self.send_ctrl(ip, &rtp::bye());
            self.emit(Event::Log(Msg::Disconnected(why)));
        }
        self.end_rx();
        self.set_state(State::Idle);
    }

    fn end_rx(&mut self) {
        if self.last_voice.take().is_some() {
            self.emit(Event::Receiving(false));
        }
        self.shared.flush();
    }

    fn ctrl(&mut self, ip: Ipv4Addr, p: &[u8]) {
        // rc11: the directory server's answer to the PING, with the port it sees us on; logged when it changes,
        // and never taken for a call
        if let Some(port) = rtp::ping_answer_port(p) {
            if self.seen_port != Some(port) {
                self.seen_port = Some(port);
                crate::log!(
                    "<- {ip}:{CTRL_PORT} PING answer: the directory server sees this computer on UDP port {port}{}",
                    if port == CTRL_PORT {
                        ""
                    } else {
                        " (not 5199: the router changes the ports, so stations behind a firewall, such as CQ0UARC-R, may answer only through a proxy)"
                    }
                );
                if port != CTRL_PORT {
                    // rc12: also in the window, in the user's language (rc13: after the line of the answer)
                    self.emit(Event::Log(Msg::PortsChanged { port }));
                }
            }
            return;
        }
        let from_peer = self.peer() == Some(ip);
        // rc12: a station we already left may send its BYE many times (an AllStar node sent 20 in a row); only the
        // first is logged
        if !from_peer && rtp::is_bye(p) {
            if self.stray_bye_from == Some(ip) {
                return;
            }
            self.stray_bye_from = Some(ip);
        }
        let k = kind(p);
        crate::log!(
            "<- {ip}:{CTRL_PORT} {k} ({} bytes){}{}{}{}",
            p.len(),
            rtp::sdes_name(p).map(|n| format!(" name {n:?}")).unwrap_or_default(),
            // rc10: the reason the station gives for hanging up or refusing
            rtp::bye_reason(p).map(|r| format!(" reason {r:?}")).unwrap_or_default(),
            // rc8: what an unknown packet holds, to see what a node answers
            if k == "unknown" { format!(" {}", rtp::hex_start(p, 48)) } else { String::new() },
            if from_peer { "" } else { " [not our peer]" }
        );
        if rtp::is_bye(p) {
            if from_peer {
                self.ptt(false);
                self.end_rx();
                // LogBeamLink rc6: a BYE before the station answered is a refusal (busy, not taking this kind of
                // station, or called again just after a disconnection), not the end of a QSO
                let m = match &self.state {
                    // rc12: it refused with a chat line, while being called or after accepting; that was already said
                    _ if self.declined_by_peer.is_some() => None,
                    State::Connecting { label, .. } => Some(Msg::Declined { label: label.clone() }),
                    _ => Some(Msg::PeerDisconnected),
                };
                if let Some(m) = m {
                    self.emit(Event::Log(m));
                }
                self.set_state(State::Idle);
            }
            return;
        }
        let Some(name) = rtp::sdes_name(p) else { return };
        let (callsign, rest) = rtp::split_name(&name);
        match &self.state {
            _ if from_peer => {
                self.last_heard = Instant::now();
                // rc13: after a refusal while being called, its SDES does not make a QSO (no "Connected to", no
                // tone, nothing in the history); its voice message still plays until its BYE
                if let State::Connecting { .. } = self.state
                    && self.declined_by_peer.is_none()
                {
                    self.connected(ip, callsign, rest);
                }
            }
            _ if self.me.recusa.as_ref().is_some_and(|f| f(&callsign)) => {
                // On the refusal list: told we are not available, as when busy
                self.send_ctrl(ip, &rtp::bye());
                self.emit(Event::Log(Msg::Denied { callsign: callsign.clone() }));
            }
            State::Idle if self.me.accept_incoming => {
                self.emit(Event::Log(Msg::Incoming { callsign: callsign.clone(), ip: ip.to_string() }));
                self.emit(Event::Incoming(callsign.clone()));
                self.connected(ip, callsign, rest);
            }
            _ => {
                // Busy or not accepting: tell the caller we're not available.
                self.send_ctrl(ip, &rtp::bye());
                self.emit(Event::Log(Msg::Refused { callsign: callsign.clone() }));
            }
        }
    }

    fn connected(&mut self, ip: Ipv4Addr, callsign: String, name: String) {
        self.last_heard = Instant::now();
        self.set_state(State::Connected { ip, callsign: callsign.clone(), name });
        self.send_ctrl(ip, &self.sdes);
        self.next_keepalive = Instant::now() + KEEPALIVE;
        self.send_audio(ip, &self.info);
        self.emit(Event::Log(Msg::Connected { callsign }));
    }

    fn audio(&mut self, ip: Ipv4Addr, p: &[u8]) {
        if self.peer() != Some(ip) {
            crate::log!("<- {ip}:{AUDIO_PORT} {} bytes from a station we're not connected to; ignored", p.len());
            return;
        }
        self.last_heard = Instant::now();
        match rtp::parse_audio_port(p) {
            AudioPort::Voice(frames) => {
                if self.transmitting.load(Ordering::Relaxed) {
                    return; // half duplex, like the radio on the other end
                }
                self.qualidade(p);
                let mut pcm = Vec::with_capacity(PACKET_SAMPLES);
                for f in frames {
                    if let Some(s) = self.dec.decode(f) {
                        pcm.extend_from_slice(&s);
                    }
                }
                self.rx_packets.set(self.rx_packets.get() + 1);
                self.shared.play(&pcm);
                if self.last_voice.replace(Instant::now()).is_none() {
                    self.emit(Event::Receiving(true));
                }
            }
            AudioPort::Info(t) => self.emit(Event::Info(t)),
            AudioPort::Chat(t) => {
                // rc12: SvxLink accepts and then refuses with this chat line, a voice message and a BYE
                let refused = t.split_once('>').is_some_and(|(_, m)| m.trim() == "The connection was rejected");
                self.emit(Event::Chat(t));
                if refused && self.declined_by_peer.is_none() {
                    self.declined_by_peer = Some(Instant::now());
                    self.emit(Event::Log(Msg::Declined { label: self.call_label.clone() }));
                }
            }
            AudioPort::Other => {
                // rc8: the first few, to see what a node sends that this program doesn't know
                if self.unknown_logged < 5 {
                    self.unknown_logged += 1;
                    crate::log!("<- {ip}:{AUDIO_PORT} unknown ({} bytes) {}", p.len(), rtp::hex_start(p, 48));
                }
            }
        }
    }

    /// Lost packets and jitter of the voice being received (LogBeamLink): from the RTP sequence numbers and the
    /// arrival times (a packet every 80 ms, 4 GSM frames of 20 ms). Counted again at each stretch of voice.
    fn qualidade(&mut self, p: &[u8]) {
        let agora = Instant::now();
        if self.last_voice.is_none_or(|t| agora - t > RX_HOLD) {
            self.q_seq = None;
            self.q_recebidos = 0;
            self.q_perdidos = 0;
            self.q_chegada = None;
            self.q_jitter = 0.0;
        }
        if p.len() >= 4 {
            let seq = u16::from_be_bytes([p[2], p[3]]);
            if let Some(antes) = self.q_seq {
                let salto = seq.wrapping_sub(antes);
                if (2..100).contains(&salto) {
                    self.q_perdidos += (salto - 1) as u32;
                }
            }
            self.q_seq = Some(seq);
        }
        self.q_recebidos += 1;
        if let Some(t) = self.q_chegada {
            let d = (agora - t).as_secs_f32() * 1000.0;
            self.q_jitter += ((d - 80.0).abs() - self.q_jitter) / 16.0;
        }
        self.q_chegada = Some(agora);
        let total = (self.q_recebidos + self.q_perdidos).max(1);
        self.shared.perda_x10.store(self.q_perdidos * 1000 / total, Ordering::Relaxed);
        self.shared.jitter_ms.store(self.q_jitter as u32, Ordering::Relaxed);
    }

    fn mic(&mut self, pcm: &[i16]) {
        if !self.transmitting.load(Ordering::Relaxed) {
            return;
        }
        self.shared.grava(pcm);
        self.tx_buf.extend_from_slice(pcm);
        while self.tx_buf.len() >= PACKET_SAMPLES {
            self.flush_tx();
        }
    }

    fn flush_tx(&mut self) {
        let Some(ip) = self.peer() else { return };
        let mut frames = [[0u8; FRAME_BYTES]; FRAMES_PER_PACKET];
        for (i, f) in frames.iter_mut().enumerate() {
            let mut block = [0i16; FRAME_SAMPLES];
            block.copy_from_slice(&self.tx_buf[i * FRAME_SAMPLES..(i + 1) * FRAME_SAMPLES]);
            *f = self.enc.encode(&block);
        }
        self.tx_buf.drain(..PACKET_SAMPLES);
        self.send_audio(ip, &rtp::voice(self.seq, &frames));
        self.seq = self.seq.wrapping_add(1);
    }

    fn timers(&mut self) {
        let now = Instant::now();
        if self.last_voice.is_some_and(|t| now - t > RX_HOLD) {
            self.last_voice = None;
            self.emit(Event::Receiving(false));
        }
        if self.tx_started.is_some_and(|t| now - t > TX_LIMIT) {
            self.emit(Event::Log(Msg::TxLimit));
            self.ptt(false);
        }
        if self.direct() && now >= self.next_ping {
            self.send_ping(now);
        }
        match self.state.clone() {
            State::Idle => {}
            State::Connecting { ip, label } => {
                // rc13: refused while being called: no more calls; without its BYE, the call ends after a while
                if let Some(t) = self.declined_by_peer {
                    if now - t >= DECLINED_HOLD {
                        self.end_rx();
                        self.send_ctrl(ip, &rtp::bye());
                        self.set_state(State::Idle);
                    }
                    return;
                }
                if now >= self.next_keepalive {
                    if now - self.calling_since >= CONNECT_TIMEOUT {
                        self.emit(Event::Log(Msg::NoAnswer { label }));
                        self.send_ctrl(ip, &rtp::bye());
                        self.set_state(State::Idle);
                        return;
                    }
                    // rc10: before the first attempt, the call notice to the directory server, as EchoLink for
                    // Android does; nodes that cannot be reached otherwise answer only so
                    if std::mem::take(&mut self.notice_pending) {
                        self.send_notice(ip);
                    }
                    // rc8: the info text first, then the SDES, at every attempt, as EchoLink for Android does
                    self.send_audio(ip, &self.info);
                    if self.direct() {
                        self.send_ctrl_from_audio_port(ip, &self.sdes);
                    }
                    self.send_ctrl(ip, &self.sdes);
                    self.next_keepalive = now + CONNECT_RETRY;
                }
            }
            State::Connected { ip, callsign, .. } => {
                if now - self.last_heard > LINK_TIMEOUT {
                    self.ptt(false);
                    self.end_rx();
                    self.emit(Event::Log(Msg::LostContact { callsign: callsign.clone() }));
                    self.set_state(State::Idle);
                } else if now >= self.next_keepalive {
                    self.send_ctrl(ip, &self.sdes);
                    self.next_keepalive = now + KEEPALIVE;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// End-to-end against tests/peer.py, a simulated station at $PEER_IP.
    /// Needs its own network namespace; run through tests/run-peer-test.sh.
    #[test]
    #[ignore]
    fn qso_with_simulated_peer() {
        let ip: Ipv4Addr = std::env::var("PEER_IP").expect("PEER_IP").parse().unwrap();
        let shared = Arc::new(Shared::default());
        let (mic_tx, mic_rx) = channel();
        let me = Station { callsign: "TEST1".into(), name: "Tester".into(), info: "test info".into(), accept_incoming: false, recusa: None };
        let (_udp_tx, udp_rx) = channel();
        let h = spawn(me, shared.clone(), mic_rx, Arc::new(AtomicBool::new(false)), &Net::Direct, udp_rx).unwrap();

        let wait_for = |what: &str, f: &dyn Fn(&Event) -> bool| {
            let deadline = Instant::now() + Duration::from_secs(15);
            while Instant::now() < deadline {
                if let Ok(e) = h.events.recv_timeout(Duration::from_millis(100))
                    && f(&e)
                {
                    return;
                }
            }
            panic!("timed out waiting for {what}");
        };

        // peer.py, like the real nodes, ignores the first call: the second one must go out within seconds
        let t0 = Instant::now();
        h.cmds.send(Cmd::Connect { ip, label: "PEER-L".into() }).unwrap();
        wait_for("connected", &|e| matches!(e, Event::State(State::Connected { callsign, .. }) if callsign == "PEER-L"));
        assert!(t0.elapsed() < Duration::from_secs(5), "connected after {:?}", t0.elapsed());
        wait_for("info", &|e| matches!(e, Event::Info(t) if t == "peer info\nline 2"));
        wait_for("chat", &|e| matches!(e, Event::Chat(t) if t == "PEER-L>hi there"));
        wait_for("rx start", &|e| matches!(e, Event::Receiving(true)));
        std::thread::sleep(Duration::from_millis(300));
        assert!(shared.queued() >= 4 * PACKET_SAMPLES, "queued {}", shared.queued());
        wait_for("rx end", &|e| matches!(e, Event::Receiving(false)));

        h.cmds.send(Cmd::Chat("hello back".into())).unwrap();
        h.cmds.send(Cmd::Ptt(true)).unwrap();
        wait_for("tx on", &|e| matches!(e, Event::Transmitting(true)));
        // 8.5 packets of a tone; the half packet is padded on unkey.
        let tone: Vec<i16> = (0..PACKET_SAMPLES * 17 / 2).map(|i| ((i as f32 * 0.785).sin() * 8000.0) as i16).collect();
        for chunk in tone.chunks(160) {
            mic_tx.send(chunk.to_vec()).unwrap();
        }
        std::thread::sleep(Duration::from_millis(300));
        h.cmds.send(Cmd::Ptt(false)).unwrap();
        wait_for("tx off", &|e| matches!(e, Event::Transmitting(false)));
        std::thread::sleep(Duration::from_millis(300));
        h.cmds.send(Cmd::Disconnect).unwrap();
        wait_for("idle", &|e| matches!(e, Event::State(State::Idle)));
        std::thread::sleep(Duration::from_millis(500));
    }

    /// An engine on loopback sockets, driven by hand (no thread), and a "node" listening on the control port of
    /// a loopback address of its own, to see what the engine sends.
    fn engine_and_node(last: u8) -> (Engine, Receiver<Event>, UdpSocket, Ipv4Addr) {
        let ip = Ipv4Addr::new(127, 0, 0, last);
        let node = UdpSocket::bind((ip, CTRL_PORT)).unwrap();
        node.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
        let transport = Transport::Sockets {
            audio: UdpSocket::bind("127.0.0.1:0").unwrap(),
            ctrl: UdpSocket::bind("127.0.0.1:0").unwrap(),
        };
        let me = Station { callsign: "TEST1".into(), name: "Tester".into(), info: "test info".into(), accept_incoming: false, recusa: None };
        let (ev_tx, ev_rx) = channel();
        let e = Engine::new(me, transport, ev_tx, Arc::new(Shared::default()), Arc::new(AtomicBool::new(false)));
        (e, ev_rx, node, ip)
    }

    fn received(node: &UdpSocket) -> Option<&'static str> {
        let mut buf = [0u8; 2048];
        node.recv(&mut buf).ok().map(|n| kind(&buf[..n]))
    }

    /// Everything waiting on a socket (rc11: a call now sends two SDES without a proxy).
    fn all_received(sock: &UdpSocket) -> Vec<Vec<u8>> {
        let mut buf = [0u8; 2048];
        let mut out = Vec::new();
        while let Ok(n) = sock.recv(&mut buf) {
            out.push(buf[..n].to_vec());
        }
        out
    }

    fn kinds(packets: &[Vec<u8>]) -> Vec<&'static str> {
        packets.iter().map(|p| kind(p)).collect()
    }

    fn logs(ev: &Receiver<Event>) -> Vec<Msg> {
        ev.try_iter().filter_map(|e| if let Event::Log(m) = e { Some(m) } else { None }).collect()
    }

    #[test]
    fn a_call_goes_out_every_2_s_and_is_given_up_after_50_s() {
        let (mut e, ev, node, ip) = engine_and_node(71);
        e.command(Cmd::Connect { ip, label: "NODE-R".into() });
        e.timers();
        // rc11: without a proxy, the SDES of a call goes from both ports, as with EchoLink for Android
        assert_eq!(kinds(&all_received(&node)), ["SDES", "SDES"], "first call");
        let falta = e.next_keepalive - Instant::now();
        assert!(falta > Duration::from_millis(1500) && falta <= CONNECT_RETRY, "next call in {falta:?}");
        e.timers();
        assert_eq!(received(&node), None, "no second call before 2 s");

        e.next_keepalive = Instant::now(); // 2 s later
        e.timers();
        assert_eq!(kinds(&all_received(&node)), ["SDES", "SDES"], "second call");
        assert!(matches!(e.state, State::Connecting { .. }));

        e.calling_since = Instant::now().checked_sub(CONNECT_TIMEOUT).unwrap(); // 50 s later
        e.next_keepalive = Instant::now();
        e.timers();
        assert_eq!(received(&node), Some("BYE"));
        assert_eq!(e.state, State::Idle);
        assert!(logs(&ev).contains(&Msg::NoAnswer { label: "NODE-R".into() }));
    }

    #[test]
    fn the_directory_server_gets_the_call_notice_once_before_the_first_call() {
        let (mut e, _ev, node, ip) = engine_and_node(73);
        let server_ip = Ipv4Addr::new(127, 0, 0, 74);
        let server = UdpSocket::bind((server_ip, CTRL_PORT)).unwrap();
        server.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
        e.server_for_tests = Some(server_ip);
        e.command(Cmd::Connect { ip, label: "NODE-R".into() });
        e.timers();
        let notice = rtp::call_notice("TEST1", ip);
        let ping = rtp::ping("TEST1");
        let at_server = all_received(&server);
        assert_eq!(at_server.iter().filter(|p| **p == notice).count(), 1, "one call notice");
        assert_eq!(at_server.iter().filter(|p| **p == ping).count(), 1, "the PING (no proxy here)");
        assert_eq!(at_server.len(), 2);
        assert_eq!(kinds(&all_received(&node)), ["SDES", "SDES"], "first call");

        e.next_keepalive = Instant::now(); // 2 s later
        e.timers();
        assert_eq!(kinds(&all_received(&node)), ["SDES", "SDES"], "second call");
        assert!(all_received(&server).is_empty(), "only one notice per call, and no PING before 15 s");

        e.command(Cmd::Connect { ip, label: "NODE-R".into() }); // a new call: a new notice
        e.timers();
        assert_eq!(all_received(&server), [notice], "notice for the new call");
    }

    #[test]
    fn the_ping_goes_every_15_s_and_its_answer_is_never_a_call() {
        let (mut e, ev, _node, _ip) = engine_and_node(75);
        let server_ip = Ipv4Addr::new(127, 0, 0, 76);
        let server = UdpSocket::bind((server_ip, CTRL_PORT)).unwrap();
        server.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
        e.server_for_tests = Some(server_ip);
        e.me.accept_incoming = true;
        e.timers();
        assert_eq!(all_received(&server), [rtp::ping("TEST1")]);
        e.timers();
        assert!(all_received(&server).is_empty(), "not again before 15 s");
        e.next_ping = Instant::now(); // 15 s later
        e.timers();
        assert_eq!(all_received(&server), [rtp::ping("TEST1")]);

        // The server's answer, as captured (the port it sees: 40587): logged, and told in the window once
        let hex = "c0c9000100000000e1ca000d0000000001064354374246560200030004053430353837050450494e470600080601503531393808030144300000000000000004";
        let answer = (0..hex.len() / 2).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap()).collect::<Vec<u8>>();
        e.ctrl(server_ip, &answer);
        e.ctrl(server_ip, &answer);
        assert_eq!(e.seen_port, Some(40587));
        assert_eq!(e.state, State::Idle, "not taken for an incoming call");
        let events: Vec<Event> = ev.try_iter().collect();
        assert!(!events.iter().any(|x| matches!(x, Event::Incoming(_))));
        let avisos = events.iter().filter(|x| matches!(x, Event::Log(Msg::PortsChanged { port: 40587 }))).count();
        assert_eq!(avisos, 1, "the warning once, not at every PING");
    }

    #[test]
    fn a_svxlink_refusal_after_accepting_is_a_refusal() {
        let (mut e, ev, _node, ip) = engine_and_node(77);
        e.command(Cmd::Connect { ip, label: "NODE-R (1234)".into() });
        e.ctrl(ip, &rtp::sdes("NODE-R", "Test node", 1));
        assert!(matches!(&e.state, State::Connected { .. }));
        e.audio(ip, &rtp::chat("NODE-R", "The connection was rejected"));
        e.ctrl(ip, &rtp::bye());
        assert_eq!(e.state, State::Idle);
        let m = logs(&ev);
        assert_eq!(m.iter().filter(|x| **x == Msg::Declined { label: "NODE-R (1234)".into() }).count(), 1, "{m:?}");
        assert!(!m.contains(&Msg::PeerDisconnected), "{m:?}");

        // an ordinary chat line is not a refusal
        e.command(Cmd::Connect { ip, label: "NODE-R (1234)".into() });
        e.ctrl(ip, &rtp::sdes("NODE-R", "Test node", 1));
        e.audio(ip, &rtp::chat("NODE-R", "Welcome"));
        e.ctrl(ip, &rtp::bye());
        let m = logs(&ev);
        assert!(m.contains(&Msg::PeerDisconnected), "{m:?}");
        assert!(!m.iter().any(|x| matches!(x, Msg::Declined { .. })), "{m:?}");
    }

    #[test]
    fn a_svxlink_refusal_before_its_sdes_is_no_qso() {
        // rc13: the order of the author's log (CQ0UARS-R twice, CQ0VAL-R; 05/12/2026): the info text and the chat
        // line while still being called, then its SDES, its voice message and its BYE
        let (mut e, ev, node, ip) = engine_and_node(80);
        e.command(Cmd::Connect { ip, label: "CQ0UARS-R (209473)".into() });
        e.timers();
        assert_eq!(kinds(&all_received(&node)), ["SDES", "SDES"], "first call");
        e.audio(ip, &rtp::info("You have connected to a SvxLink node", 1));
        e.audio(ip, &rtp::chat("CQ0UARS-R", "The connection was rejected"));
        e.ctrl(ip, &rtp::sdes("CQ0UARS-R", "439.100/145.450 A.I.R.A - Arestal", 1));
        assert!(matches!(e.state, State::Connecting { .. }), "not connected: {:?}", e.state);
        e.audio(ip, &rtp::voice(0, &[[0u8; FRAME_BYTES]; FRAMES_PER_PACKET]));
        e.next_keepalive = Instant::now(); // 2 s later
        e.timers();
        assert!(all_received(&node).is_empty(), "no more calls, and its SDES not answered");
        e.ctrl(ip, &rtp::bye());
        assert_eq!(e.state, State::Idle);
        let todos: Vec<Event> = ev.try_iter().collect();
        assert!(!todos.iter().any(|x| matches!(x, Event::State(State::Connected { .. }))), "never connected");
        assert!(todos.iter().any(|x| matches!(x, Event::Receiving(true))), "its voice message plays");
        let m: Vec<&Msg> = todos.iter().filter_map(|x| if let Event::Log(m) = x { Some(m) } else { None }).collect();
        assert_eq!(m.iter().filter(|x| matches!(x, Msg::Declined { .. })).count(), 1, "{m:?}");
        assert!(!m.iter().any(|x| matches!(x, Msg::Connected { .. } | Msg::PeerDisconnected)), "{m:?}");

        // without its BYE, the call ends after a while: a BYE from us, and nothing more said
        e.command(Cmd::Connect { ip, label: "CQ0UARS-R (209473)".into() });
        e.audio(ip, &rtp::chat("CQ0UARS-R", "The connection was rejected"));
        e.timers();
        assert!(all_received(&node).is_empty(), "no call after the refusal");
        e.declined_by_peer = Instant::now().checked_sub(DECLINED_HOLD); // 15 s later
        e.timers();
        assert_eq!(kinds(&all_received(&node)), ["BYE"]);
        assert_eq!(e.state, State::Idle);
        let m = logs(&ev);
        assert_eq!(m.iter().filter(|x| matches!(x, Msg::Declined { .. })).count(), 1, "{m:?}");
        assert!(!m.iter().any(|x| matches!(x, Msg::NoAnswer { .. } | Msg::Connected { .. })), "{m:?}");
    }

    #[test]
    fn repeated_byes_of_a_station_left_are_logged_once() {
        let (mut e, _ev, _node, ip) = engine_and_node(78);
        let left = Ipv4Addr::new(127, 0, 0, 79);
        e.command(Cmd::Connect { ip, label: "NODE-R".into() });
        e.ctrl(left, &rtp::bye());
        assert_eq!(e.stray_bye_from, Some(left));
        e.ctrl(left, &rtp::bye());
        e.ctrl(left, &rtp::bye());
        assert_eq!(e.stray_bye_from, Some(left));
        assert!(matches!(e.state, State::Connecting { .. }), "the call goes on");
        e.command(Cmd::Connect { ip, label: "NODE-R".into() });
        assert_eq!(e.stray_bye_from, None, "a new call logs again");
    }

    #[test]
    fn a_bye_while_calling_is_a_refusal_and_after_answering_a_disconnection() {
        let (mut e, ev, _node, ip) = engine_and_node(72);
        e.command(Cmd::Connect { ip, label: "NODE-R".into() });
        e.ctrl(ip, &rtp::bye());
        assert_eq!(e.state, State::Idle);
        let m = logs(&ev);
        assert!(m.contains(&Msg::Declined { label: "NODE-R".into() }), "{m:?}");
        assert!(!m.contains(&Msg::PeerDisconnected), "{m:?}");

        e.command(Cmd::Connect { ip, label: "NODE-R".into() });
        e.ctrl(ip, &rtp::sdes("NODE-R", "Test node", 1));
        assert!(matches!(&e.state, State::Connected { callsign, .. } if callsign == "NODE-R"), "{:?}", e.state);
        e.ctrl(ip, &rtp::bye());
        assert_eq!(e.state, State::Idle);
        let m = logs(&ev);
        assert!(m.contains(&Msg::PeerDisconnected), "{m:?}");
        assert!(!m.iter().any(|x| matches!(x, Msg::Declined { .. })), "{m:?}");
    }
}
