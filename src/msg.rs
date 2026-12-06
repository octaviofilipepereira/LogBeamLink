// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! Messages from the engine for a front end to show. Each one has a key, so that a window can show it in the
//! user's language, and English text (Display), the same words the engine used before it had keys.

use std::fmt;

/// Why a QSO was ended on our side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    Quit,
    Switching,
    ByUser,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    /// The sound devices in use (technical description).
    Audio(String),
    /// The sound devices could not be opened; the station works without sound.
    AudioError(String),
    Calling { label: String, ip: String },
    ChatNotSent,
    Disconnected(Why),
    PeerDisconnected,
    Incoming { callsign: String, ip: String },
    Refused { callsign: String },
    /// Refused because the callsign or its country is on the refusal list.
    Denied { callsign: String },
    Connected { callsign: String },
    TxLimit,
    NoAnswer { label: String },
    /// The station called sent BYE before answering: busy, not taking this kind of station, or called again just
    /// after a disconnection.
    Declined { label: String },
    /// rc12: without a proxy, the directory server sees this computer on another UDP port than 5199 (the router
    /// changes the ports): some stations will answer only through a proxy.
    PortsChanged { port: u16 },
    LostContact { callsign: String },
    Stations(usize),
    /// The directory could not be reached or answered badly (technical detail, in English).
    DirectoryError(String),
    /// The directory refused the login (its reply: wrong password, callsign not validated...).
    LoginRefused(String),
    /// Only the short list for an IP whose login isn't validated; maybe a station of ours at that IP.
    StubList { count: usize, culprit: Option<(String, String)> },
    ProxyLost,
    ConnectFirst,
    NoAddress { callsign: String },
    NodeOffline(u32),
    Refreshing,
    FavoritesNotSaved(String),
}

impl Msg {
    /// A stable key for translations.
    pub fn key(&self) -> &'static str {
        match self {
            Msg::Audio(_) => "m_audio",
            Msg::AudioError(_) => "m_audio_error",
            Msg::Calling { .. } => "m_calling",
            Msg::ChatNotSent => "m_chat_not_sent",
            Msg::Disconnected(Why::Quit) => "m_disc_quit",
            Msg::Disconnected(Why::Switching) => "m_disc_switching",
            Msg::Disconnected(Why::ByUser) => "m_disc_user",
            Msg::PeerDisconnected => "m_peer_disc",
            Msg::Incoming { .. } => "m_incoming",
            Msg::Refused { .. } => "m_refused",
            Msg::Denied { .. } => "m_denied",
            Msg::Connected { .. } => "m_connected",
            Msg::TxLimit => "m_tx_limit",
            Msg::NoAnswer { .. } => "m_no_answer",
            Msg::Declined { .. } => "m_declined",
            Msg::PortsChanged { .. } => "m_ports_changed",
            Msg::LostContact { .. } => "m_lost",
            Msg::Stations(_) => "m_stations",
            Msg::DirectoryError(_) => "m_dir_error",
            Msg::LoginRefused(_) => "m_login_refused",
            Msg::StubList { culprit: None, .. } => "m_stub",
            Msg::StubList { culprit: Some(_), .. } => "m_stub_culprit",
            Msg::ProxyLost => "m_proxy_lost",
            Msg::ConnectFirst => "m_connect_first",
            Msg::NoAddress { .. } => "m_no_address",
            Msg::NodeOffline(_) => "m_node_offline",
            Msg::Refreshing => "m_refreshing",
            Msg::FavoritesNotSaved(_) => "m_fav_not_saved",
        }
    }

    /// The values that go into the text, by name ({label}, {ip}, ...).
    pub fn args(&self) -> Vec<(&'static str, String)> {
        match self {
            Msg::Audio(d) | Msg::AudioError(d) | Msg::DirectoryError(d) | Msg::LoginRefused(d) => {
                vec![("detail", d.clone())]
            }
            Msg::FavoritesNotSaved(d) => vec![("detail", d.clone())],
            Msg::Calling { label, ip } => vec![("label", label.clone()), ("ip", ip.clone())],
            Msg::Incoming { callsign, ip } => vec![("callsign", callsign.clone()), ("ip", ip.clone())],
            Msg::Refused { callsign } | Msg::Denied { callsign } | Msg::Connected { callsign } | Msg::LostContact { callsign } => {
                vec![("callsign", callsign.clone())]
            }
            Msg::NoAddress { callsign } => vec![("callsign", callsign.clone())],
            Msg::NoAnswer { label } | Msg::Declined { label } => vec![("label", label.clone())],
            Msg::Stations(n) => vec![("n", n.to_string())],
            Msg::PortsChanged { port } => vec![("port", port.to_string())],
            Msg::NodeOffline(id) => vec![("node", id.to_string())],
            Msg::StubList { count, culprit } => {
                let mut v = vec![("n", count.to_string())];
                if let Some((call, ip)) = culprit {
                    v.push(("callsign", call.clone()));
                    v.push(("ip", ip.clone()));
                }
                v
            }
            _ => Vec::new(),
        }
    }

    /// Text with {name} replaced by the values of args().
    pub fn fill(&self, template: &str) -> String {
        let mut out = template.to_string();
        for (k, v) in self.args() {
            out = out.replace(&format!("{{{k}}}"), &v);
        }
        out
    }
}

impl fmt::Display for Msg {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let t = match self {
            Msg::Audio(_) => "Audio: {detail}",
            Msg::AudioError(_) => "No sound: {detail}",
            Msg::Calling { .. } => "Calling {label} ({ip})…",
            Msg::ChatNotSent => "Not connected; chat not sent.",
            Msg::Disconnected(Why::Quit) => "Disconnected (quit).",
            Msg::Disconnected(Why::Switching) => "Disconnected (switching stations).",
            Msg::Disconnected(Why::ByUser) => "Disconnected (disconnected).",
            Msg::PeerDisconnected => "The other station disconnected.",
            Msg::Incoming { .. } => "Incoming connection from {callsign} ({ip}).",
            Msg::Refused { .. } => "Refused a connection from {callsign}.",
            Msg::Denied { .. } => "Refused a connection from {callsign} (refusal list).",
            Msg::Connected { .. } => "Connected to {callsign}.",
            Msg::TxLimit => "Transmit time limit (3 min) reached; unkeyed.",
            Msg::NoAnswer { .. } => {
                "{label} didn't answer. It may be offline or busy, or it may not see this computer logged in yet; try again in a minute."
            }
            Msg::Declined { .. } => {
                "{label} refused the connection. It may be busy or not take this kind of station, or a connection to it ended a moment ago; try again in a minute."
            }
            Msg::PortsChanged { .. } => {
                "Your router changes the ports: the directory server sees this computer on UDP port {port}, not 5199. Some stations answer only through a proxy; if one doesn't answer, choose \"Automatic proxy\" in Settings → Internet connection."
            }
            Msg::LostContact { .. } => "Lost contact with {callsign}.",
            Msg::Stations(_) => "Directory: {n} stations.",
            Msg::DirectoryError(_) => "Directory: {detail}",
            Msg::LoginRefused(_) => "Directory: directory refused login: {detail}",
            Msg::StubList { culprit: None, .. } => {
                "The directory sent only {n} stations, the short list it gives an IP whose login isn't validated. Check the callsign and the password in Settings."
            }
            Msg::StubList { culprit: Some(_), .. } => {
                "The directory sent only {n} stations, the short list it gives an IP whose login isn't validated. It lists {callsign} at your IP {ip} with no node number, so that station isn't validated: turn off EchoLink on that device, or validate the callsign at echolink.org."
            }
            Msg::ProxyLost => "Proxy connection lost; reconnecting…",
            Msg::ConnectFirst => "Connect to a station before talking.",
            Msg::NoAddress { .. } => "{callsign} has no address in the directory.",
            Msg::NodeOffline(_) => "Node {node} isn't online in the directory.",
            Msg::Refreshing => "Refreshing the station list…",
            Msg::FavoritesNotSaved(_) => "Couldn't save favorites: {detail}",
        };
        f.write_str(&self.fill(t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_text_is_the_old_one() {
        let m = Msg::StubList { count: 2, culprit: Some(("N0CALL-L".into(), "198.51.100.7".into())) };
        assert!(m.to_string().contains("It lists N0CALL-L at your IP 198.51.100.7 with no node number"));
        assert_eq!(Msg::Connected { callsign: "N0CALL".into() }.to_string(), "Connected to N0CALL.");
        assert_eq!(Msg::Stations(6623).to_string(), "Directory: 6623 stations.");
    }
}
