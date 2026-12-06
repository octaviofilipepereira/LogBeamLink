//! EchoLink's flavour of RTP/RTCP, following SvxLink's echolib (rtpacket.cpp).
//!
//! Audio (UDP 5198): a 12-byte RTP header with version bits 3 (0xC0), payload
//! type 3 (GSM), then four 33-byte GSM frames (80 ms). Text on the same port
//! starts with "oNDATA": "\r" + station info, or "CALL>message\r\n" for chat.
//!
//! Control (UDP 5199): RTCP with a null receiver report followed by an SDES
//! (sent every 10 s as keepalive) or a BYE (disconnect).
//!
//! LogBeamLink rc8 (05/12/2026): the SDES and the info text as the EchoLink programs of today send them, seen in
//! a capture of EchoLink for Android connecting to a node running EchoLink 2.3.121, which never answered the
//! older SvxLink layout. PHONE carries a session code (8 hex digits) that also goes after the end of the info
//! text, TOOL the program's name, two PRIV items ("P" = the audio port, "D" = "0"), and 4 bytes of RTCP padding.
//!
//! LogBeamLink rc10 (05/12/2026): the call notice. A second capture showed EchoLink for Android sending, just
//! before calling that node, a short SDES to the directory server's control port: its callsign, the address of
//! the node it calls, and "OPEN". The server passes it on, and the node, which cannot be reached otherwise,
//! opens the way to the caller and answers within a quarter of a second.
//!
//! LogBeamLink rc11 (05/12/2026): the PING. A third capture, without a proxy, showed the app sending to the same
//! server port, right after logging in and every 15 s, an SDES with "PING"; the server answers with the port it
//! sees the station on, in PHONE. Also seen there: after the END item the EchoLink programs put 1 to 4 zero bytes,
//! 4 when the item list already ends on a 32-bit boundary.

use crate::gsm::FRAME_BYTES;
use std::net::Ipv4Addr;

const VERSION: u8 = 3;
const RR: u8 = 201;
const SDES: u8 = 202;
const BYE: u8 = 203;

const SDES_END: u8 = 0;
const SDES_CNAME: u8 = 1;
const SDES_NAME: u8 = 2;
const SDES_EMAIL: u8 = 3;
const SDES_PHONE: u8 = 4;
const SDES_LOC: u8 = 5;
const SDES_TOOL: u8 = 6;
const SDES_PRIV: u8 = 8;

/// The TOOL item: this program's own name (it doesn't pass itself off as another program).
const TOOL: &str = "LogBeamLink";

pub const PT_GSM: u8 = 0x03;
pub const FRAMES_PER_PACKET: usize = 4;

fn null_rr(p: &mut Vec<u8>) {
    p.extend_from_slice(&[VERSION << 6, RR, 0, 1, 0, 0, 0, 0]);
}

fn add_text(p: &mut Vec<u8>, item: u8, text: &str) {
    let t = &text.as_bytes()[..text.len().min(255)];
    p.push(item);
    p.push(t.len() as u8);
    p.extend_from_slice(t);
}

/// Pad from `start` to a 4-byte boundary and fill in the RTCP length field.
fn finish(p: &mut Vec<u8>, start: usize) {
    while !(p.len() - start).is_multiple_of(4) {
        p.push(0);
    }
    let words = ((p.len() - start) / 4 - 1) as u16;
    p[start + 2..start + 4].copy_from_slice(&words.to_be_bytes());
}

/// A PRIV item: a one-byte prefix length, the prefix, then the value.
fn add_priv(p: &mut Vec<u8>, prefix: &str, value: &str) {
    p.push(SDES_PRIV);
    p.push((1 + prefix.len() + value.len()) as u8);
    p.push(prefix.len() as u8);
    p.extend_from_slice(prefix.as_bytes());
    p.extend_from_slice(value.as_bytes());
}

/// Zero-fill from `start` to a 4-byte boundary, then 4 bytes of RTCP padding (padding bit set, the last byte
/// says how many), and fill in the length field: the ending the EchoLink programs use.
fn finish_padded(p: &mut Vec<u8>, start: usize) {
    // rc11: as the EchoLink programs do, 4 zero bytes when already on a 32-bit boundary
    let fill = 4 - (p.len() - start) % 4;
    p.resize(p.len() + fill, 0);
    p.extend_from_slice(&[0, 0, 0, 4]);
    p[start] |= 0x20;
    let words = ((p.len() - start) / 4 - 1) as u16;
    p[start + 2..start + 4].copy_from_slice(&words.to_be_bytes());
}

/// The SDES, with this session's code (`code`, also sent after the info text).
pub fn sdes(callsign: &str, name: &str, code: u32) -> Vec<u8> {
    sdes_tool(callsign, name, code, TOOL)
}

/// The SDES with another program's name in TOOL (rc9: only for a test, see qso::TOOL_DE_ENSAIO).
pub fn sdes_tool(callsign: &str, name: &str, code: u32, tool: &str) -> Vec<u8> {
    let mut p = Vec::with_capacity(128);
    null_rr(&mut p);
    let start = p.len();
    p.extend_from_slice(&[(VERSION << 6) | 1, SDES, 0, 0, 0, 0, 0, 0]);
    add_text(&mut p, SDES_CNAME, "CALLSIGN");
    add_text(&mut p, SDES_NAME, &format!("{callsign:<15}{name}"));
    add_text(&mut p, SDES_EMAIL, "CALLSIGN");
    add_text(&mut p, SDES_PHONE, &format!("{code:08X}"));
    add_text(&mut p, SDES_TOOL, tool);
    add_priv(&mut p, "P", "5198");
    add_priv(&mut p, "D", "0");
    p.push(SDES_END);
    finish_padded(&mut p, start);
    p
}

/// The call notice for the directory server (UDP 5199): "`callsign` opens a connection to `to`".
pub fn call_notice(callsign: &str, to: Ipv4Addr) -> Vec<u8> {
    let mut p = Vec::with_capacity(80);
    null_rr(&mut p);
    let start = p.len();
    p.extend_from_slice(&[(VERSION << 6) | 1, SDES, 0, 0, 0, 0, 0, 0]);
    add_text(&mut p, SDES_CNAME, &callsign.to_uppercase());
    add_text(&mut p, SDES_NAME, "");
    add_text(&mut p, SDES_EMAIL, &to.to_string());
    add_text(&mut p, SDES_PHONE, "");
    add_text(&mut p, SDES_LOC, "OPEN");
    add_text(&mut p, SDES_TOOL, "");
    add_priv(&mut p, "P", "5198");
    add_priv(&mut p, "D", "0");
    p.push(SDES_END);
    finish_padded(&mut p, start);
    p
}

/// The PING for the directory server (UDP 5199), sent without a proxy after logging in and every 15 s.
pub fn ping(callsign: &str) -> Vec<u8> {
    let mut p = Vec::with_capacity(64);
    null_rr(&mut p);
    let start = p.len();
    p.extend_from_slice(&[(VERSION << 6) | 1, SDES, 0, 0, 0, 0, 0, 0]);
    add_text(&mut p, SDES_CNAME, &callsign.to_uppercase());
    add_text(&mut p, SDES_NAME, "");
    add_text(&mut p, SDES_EMAIL, "");
    add_text(&mut p, SDES_PHONE, "");
    add_text(&mut p, SDES_LOC, "PING");
    add_text(&mut p, SDES_TOOL, "");
    add_priv(&mut p, "P", "5198");
    add_priv(&mut p, "D", "0");
    p.push(SDES_END);
    finish_padded(&mut p, start);
    p
}

/// The directory server's answer to a PING: the UDP port it sees the station on. None for any other packet.
pub fn ping_answer_port(p: &[u8]) -> Option<u16> {
    if sdes_item(p, SDES_LOC)? != "PING" {
        return None;
    }
    sdes_item(p, SDES_PHONE)?.trim().parse().ok()
}

/// A session code: 32 bits that change from one run to the next.
pub fn session_code() -> u32 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    let x = h.finish();
    (x ^ (x >> 32)) as u32
}

/// The first bytes of a packet in hex, for the log.
pub fn hex_start(p: &[u8], max: usize) -> String {
    let mut s: String = p.iter().take(max).map(|b| format!("{b:02x}")).collect();
    if p.len() > max {
        s.push('…');
    }
    s
}

pub fn bye() -> Vec<u8> {
    let mut p = Vec::with_capacity(32);
    null_rr(&mut p);
    let start = p.len();
    p.extend_from_slice(&[(VERSION << 6) | 1, BYE, 0, 0, 0, 0, 0, 0]);
    p.push(7);
    p.extend_from_slice(b"jan2002");
    finish(&mut p, start);
    p
}

/// Iterate over the subpackets of a compound RTCP packet as (type, bytes).
fn subpackets(mut p: &[u8]) -> impl Iterator<Item = (u8, &[u8])> {
    std::iter::from_fn(move || {
        if p.len() < 4 {
            return None;
        }
        let ver = p[0] >> 6;
        if ver != VERSION && ver != 1 {
            return None;
        }
        // LogBeamLink rc10: a length longer than what is left is cut to the end of the packet. Some nodes send their
        // refusal so (PY3YC: a BYE «No route available» whose length counts the whole packet); reading it as
        // nothing made the program take a refusal for an unknown packet and keep calling.
        let len = ((u16::from_be_bytes([p[2], p[3]]) as usize + 1) * 4).min(p.len());
        let (sub, rest) = p.split_at(len);
        p = rest;
        Some((sub[1], sub))
    })
}

fn is_rtcp(p: &[u8]) -> bool {
    p.len() >= 4 && matches!(p[0] >> 6, VERSION | 1) && p[0] & 0x20 == 0 && matches!(p[1], 200 | RR)
}

pub fn is_bye(p: &[u8]) -> bool {
    is_rtcp(p) && subpackets(p).any(|(t, _)| t == BYE)
}

/// The reason a BYE gives, e.g. "No route available"; None when it gives none.
pub fn bye_reason(p: &[u8]) -> Option<String> {
    if !is_rtcp(p) {
        return None;
    }
    let (_, sub) = subpackets(p).find(|(t, _)| *t == BYE)?;
    let len = *sub.get(8)? as usize;
    let text = sub.get(9..)?;
    let text = &text[..len.min(text.len())];
    let s = String::from_utf8_lossy(text).trim_matches(|c: char| c == '\0' || c.is_whitespace()).to_string();
    (!s.is_empty()).then_some(s)
}

/// The NAME item of an SDES packet, e.g. "W1AW-L         Newington, CT".
pub fn sdes_name(p: &[u8]) -> Option<String> {
    sdes_item(p, SDES_NAME).map(|t| t.trim().to_string())
}

/// The text of one item of an SDES packet (rc11: any item, not only NAME).
fn sdes_item(p: &[u8], wanted: u8) -> Option<String> {
    if !is_rtcp(p) {
        return None;
    }
    let (_, sub) = subpackets(p).find(|(t, _)| *t == SDES)?;
    let mut items = sub.get(8..)?;
    while items.len() >= 2 && items[0] != SDES_END {
        let (kind, len) = (items[0], items[1] as usize);
        let text = items.get(2..2 + len)?;
        if kind == wanted {
            return Some(String::from_utf8_lossy(text).to_string());
        }
        items = &items[2 + len..];
    }
    None
}

/// Split an SDES name into (callsign, rest), keeping only callsign characters.
pub fn split_name(name: &str) -> (String, String) {
    let (call, rest) = name.split_once(char::is_whitespace).unwrap_or((name, ""));
    let call = call
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || "-/*_".contains(*c))
        .take(32)
        .collect();
    (call, rest.trim().to_string())
}

pub fn voice(seq: u16, frames: &[[u8; FRAME_BYTES]; FRAMES_PER_PACKET]) -> Vec<u8> {
    let mut p = Vec::with_capacity(12 + FRAMES_PER_PACKET * FRAME_BYTES);
    p.extend_from_slice(&[0xC0, PT_GSM]);
    p.extend_from_slice(&seq.to_be_bytes());
    p.extend_from_slice(&[0; 8]); // timestamp and ssrc are always zero
    for f in frames {
        p.extend_from_slice(f);
    }
    p
}

pub enum AudioPort<'a> {
    /// GSM frames of a voice packet.
    Voice(Vec<&'a [u8]>),
    Info(String),
    Chat(String),
    Other,
}

pub fn parse_audio_port(p: &[u8]) -> AudioPort<'_> {
    if p.first() == Some(&0xC0) {
        if p.len() < 12 || p[1] != PT_GSM {
            return AudioPort::Other;
        }
        return AudioPort::Voice(p[12..].as_chunks::<FRAME_BYTES>().0.iter().map(|f| f.as_slice()).collect());
    }
    if p.len() < 7 || &p[1..6] != b"NDATA" {
        return AudioPort::Other;
    }
    let (info, from) = if p[6] == b'\r' { (true, 7) } else { (false, 6) };
    let (texto, utf16) = ndata_text(&p[from..]);
    // LogBeamLink 06/12/2026: after "Ligado a CQ0UG-R." the chat showed lines with only "C". The text of UTF-16 (a
    // zero byte after each letter) is now read as such; the bytes of such a packet, or of one with more after the
    // zero than the 4 bytes of the session code, go to the activity log, to see what the station sends.
    let zero = p[from..].iter().position(|&b| b == 0);
    if utf16.is_some() || zero.is_some_and(|z| p.len() - from - z - 1 > 4) {
        crate::log!(
            "ndata {}: {} bytes{}: {}",
            if info { "info" } else { "chat" },
            p.len(),
            utf16.map(|le| if le { ", UTF-16LE" } else { ", UTF-16BE" }).unwrap_or_default(),
            p.iter().take(256).map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
    if info { AudioPort::Info(texto) } else { AudioPort::Chat(texto) }
}

/// The text of a NDATA packet: up to the first zero byte, UTF-8 or else Latin-1/Windows-1252 (nodes on Windows write
/// accents that way); or UTF-16, when it looks like it. Also says whether it was UTF-16 (Some(true): little-endian).
fn ndata_text(b: &[u8]) -> (String, Option<bool>) {
    let (s, utf16) = match utf16_text(b) {
        Some((s, le)) => (s, Some(le)),
        None => {
            let bytes = &b[..b.iter().position(|&x| x == 0).unwrap_or(b.len())];
            let s = match std::str::from_utf8(bytes) {
                Ok(s) => s.to_string(),
                Err(_) => bytes.iter().map(|&x| x as char).collect(),
            };
            (s, None)
        }
    };
    (s.replace('\r', "\n").trim_end().to_string(), utf16)
}

/// UTF-16 text (up to a zero unit): at least two units, and in at least 80 % of them the high byte is zero and the
/// low one is not (the letters of the Latin alphabet), all on the same side. None for any other text.
fn utf16_text(b: &[u8]) -> Option<(String, bool)> {
    let pares: Vec<[u8; 2]> = b.chunks_exact(2).map(|c| [c[0], c[1]]).take_while(|c| *c != [0, 0]).collect();
    if pares.len() < 2 {
        return None;
    }
    let le = pares.iter().filter(|c| c[0] != 0 && c[1] == 0).count();
    let be = pares.iter().filter(|c| c[0] == 0 && c[1] != 0).count();
    let little = le >= be;
    if le.max(be) * 5 < pares.len() * 4 {
        return None;
    }
    let unidades = pares.iter().map(|&c| if little { u16::from_le_bytes(c) } else { u16::from_be_bytes(c) });
    let s: String = char::decode_utf16(unidades).map(|r| r.unwrap_or(char::REPLACEMENT_CHARACTER)).collect();
    Some((s.trim_start_matches('\u{feff}').to_string(), little))
}

/// The info text, ended by a zero byte and the session code (4 bytes), as the EchoLink programs send it.
pub fn info(text: &str, code: u32) -> Vec<u8> {
    let mut p = format!("oNDATA\r{}", text.replace('\n', "\r")).into_bytes();
    p.push(0);
    p.extend_from_slice(&code.to_be_bytes());
    p
}

pub fn chat(callsign: &str, msg: &str) -> Vec<u8> {
    let mut p = format!("oNDATA{callsign}>{msg}\r\n").into_bytes();
    p.push(0);
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latin1_info_text() {
        let mut p = b"oNDATA\rCQ0ABC-R\rCoimbra \xe9 bonita".to_vec();
        p.push(0);
        match parse_audio_port(&p) {
            AudioPort::Info(t) => assert_eq!(t, "CQ0ABC-R\nCoimbra \u{e9} bonita"),
            _ => panic!("not info"),
        }
    }

    /// A chat line in UTF-16 (little- and big-endian, with or without BOM) is read whole, not cut at the first zero
    /// ("C" in the chat, 06/12/2026); UTF-8, Latin-1 and the info text with its session code stay as they were.
    #[test]
    fn utf16_chat_text() {
        let le = |s: &str| s.encode_utf16().flat_map(|u| u.to_le_bytes()).collect::<Vec<u8>>();
        let mut p = b"oNDATA".to_vec();
        p.extend(le("CQ0UG-R>Olá a todos\r\n"));
        p.extend([0, 0]);
        match parse_audio_port(&p) {
            AudioPort::Chat(t) => assert_eq!(t, "CQ0UG-R>Olá a todos"),
            _ => panic!("not chat"),
        }
        let mut p = b"oNDATA".to_vec();
        p.extend([0xff, 0xfe]);
        p.extend(le("CT1ABC>ok"));
        match parse_audio_port(&p) {
            AudioPort::Chat(t) => assert_eq!(t, "CT1ABC>ok"),
            _ => panic!("not chat"),
        }
        let mut p = b"oNDATA".to_vec();
        p.extend("CT1ABC>ok".encode_utf16().flat_map(|u| u.to_be_bytes()));
        match parse_audio_port(&p) {
            AudioPort::Chat(t) => assert_eq!(t, "CT1ABC>ok"),
            _ => panic!("not chat"),
        }
        assert_eq!(ndata_text(b"N0CALL>ol\xc3\xa1\r\n\0"), ("N0CALL>ol\u{e1}".into(), None));
        assert_eq!(ndata_text(b"N0CALL>ol\xe1\0"), ("N0CALL>ol\u{e1}".into(), None));
        assert_eq!(ndata_text(b"C\0"), ("C".into(), None));
        assert_eq!(ndata_text(b""), ("".into(), None));
        match parse_audio_port(&info("CQ0ABC-R\nCoimbra", 0x00410000)) {
            AudioPort::Info(t) => assert_eq!(t, "CQ0ABC-R\nCoimbra"),
            _ => panic!("not info"),
        }
    }

    fn unhex(s: &str) -> Vec<u8> {
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    }

    /// EchoLink for Android 1.8.10 calling CQ0UARC-R through a proxy (capture of 05/12/2026), and the node's answer.
    const PHONE_SDES: &str = "c0c9000100000000e1ca001a00000000010843414c4c5349474e02284354374246562020202020202020204f63746176696f2046696c69706520476f6e63616c76657320030843414c4c5349474e04083035443234343831060645312e3839440806015035313938080301443000000000000004";
    const NODE_SDES: &str = "c0c9000100000000e1ca001600000000010843414c4c5349474e0215435130554152432d52202020202020202020415243030843414c4c5349474e04083641453134453936060845322e332e313231080601503531393808030144300000000000000004";

    #[test]
    fn sdes_round_trip() {
        let p = sdes("N0CALL", "Pat", 0x1234ABCD);
        assert_eq!(p.len() % 4, 0);
        assert!(is_rtcp(&p) && !is_bye(&p));
        let name = sdes_name(&p).unwrap();
        assert_eq!(split_name(&name), ("N0CALL".into(), "Pat".into()));
        let words = u16::from_be_bytes([p[10], p[11]]) as usize;
        assert_eq!((words + 1) * 4, p.len() - 8);
    }

    #[test]
    fn sdes_matches_the_official_layout_byte_for_byte() {
        // Only the program's name differs from the app's packet.
        let p = sdes_tool("CT7BFV", "Octavio Filipe Goncalves ", 0x05D24481, "E1.89D");
        assert_eq!(hex_start(&p, 999), PHONE_SDES);
        let ours = sdes("CT7BFV", "Octavio Filipe Goncalves ", 0x05D24481);
        assert!(ours.windows(13).any(|w| w == b"\x06\x0bLogBeamLink"));
        assert_eq!(&ours[ours.len() - 4..], &[0, 0, 0, 4]);
    }

    #[test]
    fn reads_the_sdes_of_an_official_node() {
        let p = unhex(NODE_SDES);
        assert!(is_rtcp(&p) && !is_bye(&p));
        assert_eq!(split_name(&sdes_name(&p).unwrap()), ("CQ0UARC-R".into(), "ARC".into()));
        assert!(sdes_name(&unhex(PHONE_SDES)).unwrap().starts_with("CT7BFV "));
    }

    #[test]
    fn info_text_ends_with_the_session_code() {
        let p = info("Station CT7BFV", 0x05D24481);
        assert_eq!(&p[p.len() - 5..], &[0, 0x05, 0xD2, 0x44, 0x81]);
        match parse_audio_port(&p) {
            AudioPort::Info(t) => assert_eq!(t, "Station CT7BFV"),
            _ => panic!("not info"),
        }
    }

    #[test]
    fn session_codes_change() {
        let a = session_code();
        assert!((0..20).any(|_| session_code() != a));
    }

    #[test]
    fn bye_detected() {
        assert!(is_bye(&bye()));
        assert!(sdes_name(&bye()).is_none());
        assert_eq!(bye_reason(&bye()).as_deref(), Some("jan2002"));
    }

    /// The call notice EchoLink for Android sent to nasouth.echolink.org before calling CQ0UARC-R (05/12/2026).
    const PHONE_NOTICE: &str = "c0c9000100000000e1ca000f0000000001064354374246560200030f3139332e3133362e3231342e323236040005044f50454e060008060150353139380803014430000000000004";

    #[test]
    fn call_notice_matches_the_official_one_byte_for_byte() {
        let p = call_notice("CT7BFV", Ipv4Addr::new(193, 136, 214, 226));
        assert_eq!(hex_start(&p, 200), PHONE_NOTICE);
        assert!(!is_bye(&p));
    }

    /// The PING EchoLink for Android sent to nasouth.echolink.org without a proxy, and the server's answer
    /// (the phone's port 5199 seen as 40587), 05/12/2026.
    const PHONE_PING: &str = "c0c9000100000000e1ca000c000000000106435437424656020003000400050450494e47060008060150353139380803014430000000000000000004";
    const SERVER_PING_ANSWER: &str = "c0c9000100000000e1ca000d0000000001064354374246560200030004053430353837050450494e470600080601503531393808030144300000000000000004";

    #[test]
    fn ping_matches_the_official_one_byte_for_byte() {
        assert_eq!(hex_start(&ping("CT7BFV"), 200), PHONE_PING);
    }

    #[test]
    fn reads_the_port_in_the_servers_ping_answer() {
        assert_eq!(ping_answer_port(&unhex(SERVER_PING_ANSWER)), Some(40587));
        assert_eq!(ping_answer_port(&ping("CT7BFV")), None, "our own PING has no port");
        assert_eq!(ping_answer_port(&sdes("NODE-R", "Test node", 1)), None);
        assert_eq!(ping_answer_port(&call_notice("CT7BFV", Ipv4Addr::new(193, 136, 214, 226))), None);
    }

    /// The refusal PY3YC (683408) sent on 05/12/2026: padding bit, and a length that counts the whole packet.
    const PY3YC_BYE: &str = "c0c9000100000000e1cb000900000000134e6f20726f75746520617661696c61626c650000000004";

    #[test]
    fn a_bye_with_a_wrong_length_is_still_a_bye() {
        let p = unhex(PY3YC_BYE);
        assert!(is_bye(&p));
        assert_eq!(bye_reason(&p).as_deref(), Some("No route available"));
        assert!(sdes_name(&p).is_none());
    }

    #[test]
    fn audio_port_text() {
        match parse_audio_port(&chat("N0CALL", "hello")) {
            AudioPort::Chat(t) => assert_eq!(t, "N0CALL>hello"),
            _ => panic!(),
        }
        match parse_audio_port(&info("line1\nline2", 7)) {
            AudioPort::Info(t) => assert_eq!(t, "line1\nline2"),
            _ => panic!(),
        }
    }

    #[test]
    fn voice_layout() {
        let p = voice(7, &[[1; FRAME_BYTES]; 4]);
        assert_eq!(p.len(), 12 + 132);
        match parse_audio_port(&p) {
            AudioPort::Voice(f) => assert_eq!(f.len(), 4),
            _ => panic!(),
        }
    }
}
