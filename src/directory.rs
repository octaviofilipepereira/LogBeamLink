//! EchoLink directory servers (TCP 5200), following SvxLink's EchoLinkDirectory.
//!
//! Each command uses its own connection. A station has to log in (and refresh
//! the login every few minutes) to be listed, to get the full station list, and
//! for other nodes to accept its connections: they check the caller's IP
//! against the directory.

use crate::msg::Msg;
use crate::net::Net;
use anyhow::{Context, Result, bail};
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

const PORT: u16 = 5200;
const TIMEOUT: Duration = Duration::from_secs(20);
pub const MAX_DESCRIPTION: usize = 27;

/// LogBeamLink rc10: the directory server that took the last login (0 = none yet). The call notice goes to it.
static LAST_SERVER: AtomicU32 = AtomicU32::new(0);

/// The directory server that took the last login, if any.
pub fn last_server() -> Option<Ipv4Addr> {
    let v = LAST_SERVER.load(Ordering::Relaxed);
    (v != 0).then(|| Ipv4Addr::from(v))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Online,
    Busy,
    Off,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Repeater,
    Link,
    Conference,
    User,
}

#[derive(Clone, Debug)]
pub struct Station {
    pub callsign: String,
    pub description: String,
    pub busy: bool,
    pub id: u32,
    pub ip: Ipv4Addr,
}

impl Station {
    pub fn kind(&self) -> Kind {
        let c = &self.callsign;
        if c.starts_with('*') {
            Kind::Conference
        } else if c.ends_with("-R") {
            Kind::Repeater
        } else if c.ends_with("-L") {
            Kind::Link
        } else {
            Kind::User
        }
    }
}

fn connect(servers: &[String]) -> Result<TcpStream> {
    let mut last = None;
    for host in servers {
        let addrs = match (host.as_str(), PORT).to_socket_addrs() {
            Ok(a) => a,
            Err(e) => {
                last = Some(anyhow::Error::from(e).context(format!("looking up {host}")));
                continue;
            }
        };
        for addr in addrs {
            match TcpStream::connect_timeout(&addr, TIMEOUT) {
                Ok(s) => {
                    s.set_read_timeout(Some(TIMEOUT))?;
                    s.set_write_timeout(Some(TIMEOUT))?;
                    return Ok(s);
                }
                Err(e) => last = Some(anyhow::Error::from(e).context(format!("connecting to {host}"))),
            }
        }
    }
    Err(last.unwrap_or_else(|| anyhow::anyhow!("no directory servers configured")))
}

#[cfg(windows)]
fn local_hhmm() -> String {
    crate::hora::local_hhmm()
}

#[cfg(not(windows))]
fn local_hhmm() -> String {
    // libc-free local time: ask the system's `date`, falling back to UTC.
    std::process::Command::new("date")
        .arg("+%H:%M")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| s.len() == 5)
        .unwrap_or_else(|| {
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            format!("{:02}:{:02}", secs / 3600 % 24, secs / 60 % 60)
        })
}

/// Register (or refresh) our status with the directory; says which login took it ("RSA", or "old" when the
/// server didn't send a key).
///
/// LogBeamLink 1.2.0: the login of the official Windows program (EchoLink 2.4.142, read from its code on
/// 06/12/2026). We send "L1"; the server answers with its RSA public key (PEM, PKCS#1) and, on the next line, a
/// random value. The password goes out encrypted with that key (RSA, PKCS#1 v1.5) together with the value,
/// "password|value", in base64: never in clear. Then the status, the location, an e-mail (left empty: the server
/// takes it so) and the station's own id. The server answers "OK…" even to a wrong password: the check shows in the
/// station list, which that IP then gets short (06/12/2026, through a public proxy: 0 stations with a wrong
/// password, 6828 with the right one; from an IP already validated for the callsign, any login is taken). Until
/// 1.1.0 the password went in clear (the old login, "l…", as SvxLink), which stays for a server that doesn't
/// answer "L1" with a key.
pub fn login(net: &Net, servers: &[String], callsign: &str, password: &str, description: &str, status: Status) -> Result<&'static str> {
    let desc: String = description.chars().take(MAX_DESCRIPTION).collect();
    let state = match status {
        Status::Online => format!("ONLINE3.38({})", local_hhmm()),
        Status::Busy => format!("BUSY3.40({})", local_hhmm()),
        Status::Off => "OFF-V3.40".to_string(),
    };
    let callsign = callsign.to_uppercase();
    let id = station_id();
    let talk = login_talk(&callsign, password, &state, &desc, &id);
    let x = exchange(net, servers, b"L1", &talk)?;
    let raw = match x.sent_at {
        Some(n) => &x.data[n..],
        None => {
            crate::log!("directory: no key in the answer to L1 ({} bytes); the old login", x.data.len());
            return old_login(net, servers, &callsign, password, &state, &desc).map(|_| "old");
        }
    };
    let reply = String::from_utf8_lossy(raw);
    if !reply.starts_with("OK") {
        return Err(Refused(reply.trim().to_string()).into());
    }
    if let Some(ip) = x.server {
        LAST_SERVER.store(u32::from(ip), Ordering::Relaxed);
    }
    Ok("RSA")
}

/// The login until 1.1.0 (SvxLink's): the password in clear.
fn old_login(net: &Net, servers: &[String], callsign: &str, password: &str, state: &str, desc: &str) -> Result<()> {
    let mut cmd = Vec::new();
    cmd.push(b'l');
    cmd.extend_from_slice(callsign.as_bytes());
    cmd.extend_from_slice(&[0xAC, 0xAC]);
    cmd.extend_from_slice(password.as_bytes());
    cmd.extend_from_slice(format!("\r{state}\r{desc}\r").as_bytes());

    let x = exchange(net, servers, &cmd, &|r, _| if r.len() >= 2 { Next::Done } else { Next::More })?;
    let reply = String::from_utf8_lossy(&x.data);
    if !reply.starts_with("OK") {
        return Err(Refused(reply.trim().to_string()).into());
    }
    if let Some(ip) = x.server {
        LAST_SERVER.store(u32::from(ip), Ordering::Relaxed);
    }
    Ok(())
}

/// The login's conversation after "L1": when the key and the value are in, the login line; then the answer.
fn login_talk<'a>(callsign: &'a str, password: &'a str, state: &'a str, desc: &'a str, id: &'a str) -> impl Fn(&[u8], Option<usize>) -> Next + 'a {
    move |r: &[u8], sent_at: Option<usize>| match sent_at {
        None => match key_and_value(r) {
            Some((key, value)) => match login_line(callsign, &key, password, &value, state, desc, id) {
                Ok(line) => Next::Send(line),
                Err(e) => {
                    crate::log!("directory: {e:#}");
                    Next::Done
                }
            },
            None => Next::More,
        },
        Some(n) if r.len() >= n + 2 => Next::Done,
        Some(_) => Next::More,
    }
}

const KEY_BEGIN: &str = "-----BEGIN RSA PUBLIC KEY-----";
const KEY_END: &str = "-----END RSA PUBLIC KEY-----";

/// The answer to "L1", once whole: the server's key (PEM) and the value on the line after it.
fn key_and_value(r: &[u8]) -> Option<(String, String)> {
    let text = std::str::from_utf8(r).ok()?;
    let begin = text.find(KEY_BEGIN)?;
    let end = text.find(KEY_END)? + KEY_END.len();
    let rest = text[end..].strip_prefix("\r\n").or_else(|| text[end..].strip_prefix('\n'))?;
    let line = &rest[..rest.find('\n')?];
    let value = line.trim();
    (!value.is_empty()).then(|| (format!("{}\n", &text[begin..end]), value.to_string()))
}

/// What goes after "L1": callsign, 0xAC 0xAC, base64(RSA(password|value)), status, location, e-mail (empty), id.
fn login_line(callsign: &str, key: &str, password: &str, value: &str, state: &str, desc: &str, id: &str) -> Result<Vec<u8>> {
    use base64ct::Encoding;
    use rsa::pkcs1::DecodeRsaPublicKey;
    // The server's PEM has lines of 76 characters, which the PEM reader (RFC 7468, 64) refuses: the base64 is read
    // here, whatever its lines.
    let b64: String = key.lines().filter(|l| !l.starts_with("-----")).map(str::trim).collect();
    let der = base64ct::Base64::decode_vec(&b64).map_err(|e| anyhow::anyhow!("{e}")).context("the directory's key")?;
    let key = rsa::RsaPublicKey::from_pkcs1_der(&der).context("the directory's key")?;
    let secret = format!("{password}|{value}");
    let cipher = key
        .encrypt(&mut rsa::rand_core::OsRng, rsa::Pkcs1v15Encrypt, secret.as_bytes())
        .context("encrypting the password")?;
    let mut line = Vec::new();
    line.extend_from_slice(callsign.as_bytes());
    line.extend_from_slice(&[0xAC, 0xAC]);
    line.extend_from_slice(base64ct::Base64::encode_string(&cipher).as_bytes());
    line.extend_from_slice(format!("\r{state}\r{desc}\r\r{id}\r").as_bytes());
    Ok(line)
}

/// The station's own id in the login, made once like the official program's (16 random bytes, base64 without
/// "=="; it keeps its own in the Windows registry) and kept next to the settings, in `estacao.id`.
fn station_id() -> String {
    static ID: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ID.get_or_init(|| {
        use base64ct::Encoding;
        use rsa::rand_core::RngCore;
        let p = crate::config::path().with_file_name("estacao.id");
        if let Ok(s) = std::fs::read_to_string(&p) {
            let s = s.trim();
            if s.len() == 22 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/') {
                return s.to_string();
            }
        }
        let mut b = [0u8; 16];
        rsa::rand_core::OsRng.fill_bytes(&mut b);
        let id = base64ct::Base64Unpadded::encode_string(&b);
        let gravado = p.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&p, &id));
        if let Err(e) = gravado {
            crate::log!("station id not saved in {}: {e}", p.display());
        }
        id
    })
    .clone()
}

/// The directory answered a login with something other than OK (bad
/// password, unvalidated callsign, ...). Retrying soon won't help.
#[derive(Debug)]
pub struct Refused(pub String);

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "directory refused login: {}", self.0)
    }
}

impl std::error::Error for Refused {}

/// Fetch the station list, as AllStarLink's chan_echolink does ("F" plus an
/// empty snapshot id). An IP whose login isn't validated gets only a short
/// stub list instead.
pub fn stations(net: &Net, servers: &[String]) -> Result<Vec<Station>> {
    let x = exchange(net, servers, b"F\r", &|_, _| Next::More)?;
    parse_list(&decompress(&x.data)?)
}

/// What to do after each piece of a directory's reply.
pub enum Next {
    /// Wait for more (or for the server to close).
    More,
    /// The reply is complete.
    Done,
    /// Send this and go on (LogBeamLink 1.2.0: the login takes two steps).
    Send(Vec<u8>),
}

/// Looks at the reply so far and at where in it our last message went out (`None`: only the request).
pub type Talk<'a> = &'a dyn Fn(&[u8], Option<usize>) -> Next;

/// A directory's reply, the server that gave it and where in it our last message went out.
struct Reply {
    data: Vec<u8>,
    server: Option<Ipv4Addr>,
    sent_at: Option<usize>,
}

/// Send the request and go on as `talk` says, until it's done or the server closes the connection.
fn converse(s: &mut (impl Read + Write), request: &[u8], talk: Talk) -> Result<(Vec<u8>, Option<usize>)> {
    s.write_all(request)?;
    let mut reply = Vec::new();
    let mut sent_at = None;
    let mut buf = vec![0u8; 65536];
    loop {
        match s.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                reply.extend_from_slice(&buf[..n]);
                match talk(&reply, sent_at) {
                    Next::More => {}
                    Next::Done => break,
                    Next::Send(b) => {
                        s.write_all(&b)?;
                        sent_at = Some(reply.len());
                    }
                }
            }
            Err(e) if reply.is_empty() => return Err(e).context("waiting for the directory's reply"),
            Err(_) => break,
        }
    }
    Ok((reply, sent_at))
}

/// Send one command to a directory server and collect the reply, as `talk` says or until the server closes the
/// connection. (LogBeamLink rc10: also the address of the server that answered.)
fn exchange(net: &Net, servers: &[String], request: &[u8], talk: Talk) -> Result<Reply> {
    let proxy = match net {
        Net::Direct => {
            let mut s = connect(servers)?;
            let server = match s.peer_addr().map(|a| a.ip()) {
                Ok(IpAddr::V4(ip)) => Some(ip),
                _ => None,
            };
            let (data, sent_at) = converse(&mut s, request, talk)?;
            return Ok(Reply { data, server, sent_at });
        }
        Net::Proxy(m) => m.get()?,
    };
    let mut last = None;
    for host in servers {
        let addrs = match (host.as_str(), PORT).to_socket_addrs() {
            Ok(a) => a,
            Err(e) => {
                last = Some(anyhow::Error::from(e).context(format!("looking up {host}")));
                continue;
            }
        };
        for addr in addrs {
            let std::net::SocketAddr::V4(v4) = addr else { continue };
            match proxy.tcp_exchange(*v4.ip(), request, talk) {
                // Closed without a word: the proxy isn't really getting through.
                Ok((r, _)) if r.is_empty() => last = Some(anyhow::anyhow!("no reply from directory {host} via proxy {}", proxy.name())),
                Ok((data, sent_at)) => return Ok(Reply { data, server: Some(*v4.ip()), sent_at }),
                Err(e) => last = Some(e.context(format!("directory {host} via proxy {}", proxy.name()))),
            }
        }
    }
    Err(last.unwrap_or_else(|| anyhow::anyhow!("no directory servers configured")))
}

/// The full list has thousands of entries. A short one means the directory
/// doesn't consider this IP validated; it names the station it thinks is here.
/// (LogBeamLink: a `Msg`, so that a window can say it in the user's language.)
pub fn stub_warning(list: &[Station]) -> Option<Msg> {
    if list.len() >= 100 {
        return None;
    }
    let culprit = list
        .iter()
        .find(|s| s.id == 0 && !s.ip.is_unspecified())
        .map(|s| (s.callsign.clone(), s.ip.to_string()));
    Some(Msg::StubList { count: list.len(), culprit })
}

/// Plain lists start with "@@@"; otherwise there's a 4-byte little-endian
/// uncompressed length followed by a zlib stream.
fn decompress(raw: &[u8]) -> Result<Vec<u8>> {
    if raw.starts_with(b"@@@") || raw.starts_with(b"DDD") {
        return Ok(raw.to_vec());
    }
    let body = raw.get(4..).context("station list: empty reply")?;
    let mut out = Vec::new();
    flate2::read::ZlibDecoder::new(body)
        .read_to_end(&mut out)
        .context("station list: can't decompress")?;
    Ok(out)
}

pub fn parse_list(raw: &[u8]) -> Result<Vec<Station>> {
    // The directory sends Windows-1252/Latin-1 text ("España" as 0xF1).
    let text: String = match std::str::from_utf8(raw) {
        Ok(t) => t.to_string(),
        Err(_) => raw.iter().map(|&b| b as char).collect(),
    };
    let body = text.strip_prefix("@@@\n").context("station list: missing @@@ header")?;
    let mut lines = body.split('\n');
    // "6617" or, for compressed lists, "6617:snapshot-id".
    let count: usize = lines.next().unwrap_or("").split(':').next().unwrap_or("").trim().parse().context("station list: bad count")?;
    let mut out = Vec::with_capacity(count);
    let mut messages = Vec::new();
    for _ in 0..count {
        let (Some(call), Some(data), Some(id), Some(ip)) = (lines.next(), lines.next(), lines.next(), lines.next())
        else {
            break;
        };
        if call.trim().is_empty() || call == "." {
            // Server messages are sent as entries with a blank callsign.
            if !data.trim().is_empty() {
                messages.push(data.trim().to_string());
            }
            continue;
        }
        let (description, flags) = match data.rfind('[') {
            Some(i) => (&data[..i], &data[i..]),
            None => (data, ""),
        };
        out.push(Station {
            callsign: call.trim().to_string(),
            description: description.trim().to_string(),
            busy: flags.contains("BUSY"),
            id: id.trim().parse().unwrap_or(0),
            ip: ip.trim().parse().unwrap_or(Ipv4Addr::UNSPECIFIED),
        });
    }
    if let Some(m) = messages.iter().find(|m| m.contains("INCORRECT PASSWORD")) {
        bail!("{m}");
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_live_sample() {
        let raw = b"@@@\n3\n*ECHOTEST*\nAudio test server          [ON 21:24]\n9999\n13.57.14.183\n \nEchoLink Server v2.6.160             \n    \n127.0.0.1\nN0CALL-R\nExample Repeater           [BUSY 10:00]\n400000\n203.0.113.10\n+++";
        let s = parse_list(raw).unwrap();
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].callsign, "*ECHOTEST*");
        assert_eq!(s[0].id, 9999);
        assert_eq!(s[0].kind(), Kind::Conference);
        assert_eq!(s[0].description, "Audio test server");
        assert!(!s[0].busy);
        assert_eq!(s[1].kind(), Kind::Repeater);
        assert!(s[1].busy);
        assert_eq!(s[1].ip, Ipv4Addr::new(203, 0, 113, 10));
    }

    /// Run with DIR_SAMPLE=<raw reply saved from a validated IP>.
    #[test]
    #[ignore]
    fn parses_saved_reply() {
        let raw = std::fs::read(std::env::var("DIR_SAMPLE").unwrap()).unwrap();
        let s = parse_list(&decompress(&raw).unwrap()).unwrap();
        println!("{} stations; first {:?}", s.len(), s.first());
        assert!(s.len() > 1000);
        assert!(stub_warning(&s).is_none());
        assert!(s.iter().any(|x| x.callsign == "*ECHOTEST*" && x.id == 9999));
    }

    #[test]
    fn warns_on_stub_list() {
        let raw = b"@@@\n2\nN0CALL-L\nAnytown, ST [0/20]       [ON 17:24]\n0\n198.51.100.7\n*ECHOTEST*\nAudio test server          [ON 22:24]\n9999\n13.57.14.183\n+++";
        let w = stub_warning(&parse_list(raw).unwrap()).unwrap().to_string();
        assert!(w.contains("N0CALL-L at your IP 198.51.100.7"), "{w}");
    }

    #[test]
    fn parses_compressed_reply() {
        use std::io::Write;
        let plain = b"@@@\n1:12345\n*ECHOTEST*\nAudio test server          [ON 21:24]\n9999\n13.57.14.183\n+++";
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(plain).unwrap();
        let mut raw = (plain.len() as u32).to_le_bytes().to_vec();
        raw.extend(z.finish().unwrap());
        let s = parse_list(&decompress(&raw).unwrap()).unwrap();
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].id, 9999);
    }

    /// The answer to "L1" captured from a directory server on 06/12/2026 (its public key and value).
    const L1_ANSWER: &str = "-----BEGIN RSA PUBLIC KEY-----\nMIGJAoGBAK57uDy5++qDXH0EjQzcTC4Ug+1X3J3VRM2HTixcj8GKPI0PCK0n0CFwpfdb/k9S7Sfn\ngceBIqHIbrbi21dxSOelM+e9bpXJEFRgeaJ1l3ba2/oOoS3QdB90jpJQmh/AHq1FItc+7Qq8en8k\nDiOKbOeoB7NF3cWNp60L57jRbjzvAgMBAAE=\n-----END RSA PUBLIC KEY-----\nSzxepFQ0AERab2Rq3Ma69A==\n";

    #[test]
    fn reads_the_key_and_the_value_once_whole() {
        let (key, value) = key_and_value(L1_ANSWER.as_bytes()).unwrap();
        assert!(key.starts_with(KEY_BEGIN) && key.ends_with("-----END RSA PUBLIC KEY-----\n"));
        assert_eq!(value, "SzxepFQ0AERab2Rq3Ma69A==");
        // Pieces of it are not enough: wait for the value's whole line.
        for n in [10, 200, L1_ANSWER.len() - 25, L1_ANSWER.len() - 1] {
            assert!(key_and_value(&L1_ANSWER.as_bytes()[..n]).is_none(), "{n}");
        }
        // The real server key is read and makes a login line of the official program's size.
        let line = login_line("CT7BFV", &key, "segredo", &value, "ONLINE3.38(17:05)", "Coimbra", "AAAAAAAAAAAAAAAAAAAAAA").unwrap();
        let campos: Vec<&[u8]> = line.split(|&b| b == b'\r').collect();
        assert_eq!(campos.len(), 6, "callsign+cipher, status, location, e-mail, id, nothing after the last \\r");
        assert!(campos[0].starts_with(b"CT7BFV\xac\xac"));
        assert_eq!(campos[0].len() - 8, 172, "128 bytes of RSA in base64");
        assert_eq!(&campos[1..5], &[&b"ONLINE3.38(17:05)"[..], b"Coimbra", b"", b"AAAAAAAAAAAAAAAAAAAAAA"]);
        assert!(!line.windows(7).any(|w| w == b"segredo"), "never the password in clear");
    }

    /// The whole login against a directory of our own (on this computer) holding the private key: it decrypts the
    /// password and the value, as a real server.
    #[test]
    fn rsa_login_end_to_end() {
        use rsa::Pkcs1v15Encrypt;
        use rsa::pkcs1::{EncodeRsaPublicKey, LineEnding};
        let privada = rsa::RsaPrivateKey::new(&mut rsa::rand_core::OsRng, 1024).unwrap();
        let pem = privada.to_public_key().to_pkcs1_pem(LineEnding::LF).unwrap();
        let ouvinte = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        let servidor = std::thread::spawn(move || {
            let (mut s, _) = ouvinte.accept().unwrap();
            let mut l1 = [0u8; 2];
            s.read_exact(&mut l1).unwrap();
            assert_eq!(&l1, b"L1");
            // in two pieces, as a network may deliver it
            s.write_all(pem.as_bytes()).unwrap();
            std::thread::sleep(Duration::from_millis(50));
            s.write_all(b"VALOR123+/==\n").unwrap();
            let mut linha = Vec::new();
            let mut b = [0u8; 1];
            while linha.iter().filter(|&&c| c == b'\r').count() < 5 {
                s.read_exact(&mut b).unwrap();
                linha.push(b[0]);
            }
            let campos: Vec<&[u8]> = linha.split(|&c| c == b'\r').collect();
            let (call, cifra) = campos[0].split_at(campos[0].windows(2).position(|w| w == [0xAC, 0xAC]).unwrap());
            use base64ct::Encoding;
            let cifra = base64ct::Base64::decode_vec(std::str::from_utf8(&cifra[2..]).unwrap()).unwrap();
            let claro = privada.decrypt(Pkcs1v15Encrypt, &cifra).unwrap();
            s.write_all(b"OK2.5").unwrap();
            (String::from_utf8(call.to_vec()).unwrap(), String::from_utf8(claro).unwrap(), campos[1].to_vec(), campos[4].to_vec())
        });
        let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
        let talk = login_talk("CT7BFV", "Palavra Passe", "BUSY3.40(12:34)", "Faro", "IDIDIDIDIDIDIDIDIDIDID");
        let (resposta, enviado) = converse(&mut s, b"L1", &talk).unwrap();
        let (call, claro, estado, id) = servidor.join().unwrap();
        assert_eq!(call, "CT7BFV");
        assert_eq!(claro, "Palavra Passe|VALOR123+/==");
        assert_eq!(estado, b"BUSY3.40(12:34)");
        assert_eq!(id, b"IDIDIDIDIDIDIDIDIDIDID");
        assert_eq!(&resposta[enviado.unwrap()..], b"OK2.5");
    }
}

#[cfg(test)]
mod live {
    use super::*;

    /// The new login on the real network, through a public proxy (an IP the directory doesn't know for this
    /// callsign): LLINK_CONFIG=<config.toml> [LLINK_WRONG=1] cargo test --lib directory::live -- --ignored
    /// --nocapture. With the right password the list must come whole; with LLINK_WRONG (the password with an extra
    /// letter) the directory must say so. The password is never printed.
    #[test]
    #[ignore]
    fn rsa_login_through_a_proxy() {
        let texto = std::fs::read_to_string(std::env::var("LLINK_CONFIG").unwrap()).unwrap();
        let mut c: crate::config::Config = toml::from_str(&texto).unwrap();
        if std::env::var("LLINK_WRONG").is_ok() {
            c.password.push('x');
            println!("password: WRONG on purpose");
        }
        c.proxy = Some("auto".into());
        let (udp, _rx) = std::sync::mpsc::channel();
        let net = Net::from_config(&c, udp);
        let k = login(&net, &c.servers, &c.callsign, &c.password, &c.location, Status::Online);
        println!("login: {:?}", k.as_ref().map_err(|e| format!("{e:#}")));
        match stations(&net, &c.servers) {
            Ok(l) => println!("list: {} stations; stub warning: {:?}", l.len(), stub_warning(&l).map(|m| m.to_string())),
            Err(e) => println!("list refused: {e:#}"),
        }
    }
}
