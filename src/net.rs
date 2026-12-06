//! How we reach the EchoLink network: directly (UDP 5198-5199 and TCP 5200
//! from this computer) or through an EchoLink proxy.
//!
//! LogBeamLink (CT7BFV, 2026): the automatic proxy is the one that answers fastest (it was the same state first,
//! then North America, which adds delay from Europe), and the route is a value a front end can show translated.

use crate::config::Config;
use crate::proxy::{self, Listed, Proxy, Udp};
use anyhow::{Result, bail};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Proxies tried, fastest first, before giving up.
const AUTO_TRIES: usize = 10;
/// Public proxies timed (in parallel) to find the fastest.
const PROBE: usize = 30;
const PROBE_TIMEOUT: Duration = Duration::from_secs(2);

pub struct ProxyManager {
    /// None picks a Ready proxy from echolink.org's public list.
    fixed: Option<(String, u16)>,
    password: String,
    callsign: String,
    udp: Sender<Udp>,
    current: Mutex<Option<Proxy>>,
    /// How long a TCP connection to the current proxy took (ms), when measured.
    ms: Mutex<Option<u32>>,
    /// Public proxies that failed us this run; auto mode skips them.
    bad: Mutex<Vec<String>>,
}

#[derive(Clone)]
pub enum Net {
    Direct,
    Proxy(Arc<ProxyManager>),
}

/// How we are reaching the network right now.
#[derive(Clone, Debug, PartialEq)]
pub enum Route {
    Direct,
    /// Through this proxy ("host:port"), and how long a connection to it took (ms), when measured.
    Proxy(String, Option<u32>),
    /// A proxy is set but not connected yet (or lost).
    ProxyDown,
}

impl Net {
    /// From the config's `proxy` setting: absent/"" or "none" = direct,
    /// "auto" = public list, otherwise "host" or "host:port".
    /// Station traffic from a proxy goes to `udp`.
    pub fn from_config(cfg: &Config, udp: Sender<Udp>) -> Net {
        let setting = cfg.proxy.as_deref().unwrap_or("").trim();
        if setting.is_empty() || setting.eq_ignore_ascii_case("none") {
            return Net::Direct;
        }
        let fixed = (!setting.eq_ignore_ascii_case("auto")).then(|| match setting.rsplit_once(':') {
            Some((h, p)) if p.parse::<u16>().is_ok() => (h.to_string(), p.parse().unwrap()),
            _ => (setting.to_string(), proxy::DEFAULT_PORT),
        });
        Net::Proxy(Arc::new(ProxyManager {
            fixed,
            password: cfg.proxy_password.clone().filter(|p| !p.is_empty()).unwrap_or_else(|| "PUBLIC".into()),
            callsign: cfg.callsign.clone(),
            udp,
            current: Mutex::new(None),
            ms: Mutex::new(None),
            bad: Mutex::new(Vec::new()),
        }))
    }

    /// For the activity log.
    pub fn describe(&self) -> String {
        match self.route() {
            Route::Direct => "direct".into(),
            Route::Proxy(p, _) => format!("via proxy {p}"),
            Route::ProxyDown => "proxy not connected".into(),
        }
    }

    pub fn route(&self) -> Route {
        match self {
            Net::Direct => Route::Direct,
            Net::Proxy(m) => match m.current() {
                Some(p) => Route::Proxy(p.name().to_string(), *m.ms.lock().unwrap()),
                None => Route::ProxyDown,
            },
        }
    }
}

/// How long a TCP connection to the proxy takes, or None if it doesn't answer in time.
fn connect_time(host: &str, port: u16) -> Option<Duration> {
    let addr: SocketAddr = (host, port).to_socket_addrs().ok()?.find(SocketAddr::is_ipv4)?;
    let t0 = Instant::now();
    let s = TcpStream::connect_timeout(&addr, PROBE_TIMEOUT).ok()?;
    let took = t0.elapsed();
    drop(s);
    Some(took)
}

/// The proxies that answered, fastest first.
fn by_speed(timed: Vec<(Listed, Option<Duration>)>) -> Vec<(Listed, Duration)> {
    let mut ok: Vec<(Listed, Duration)> = timed.into_iter().filter_map(|(l, t)| t.map(|t| (l, t))).collect();
    ok.sort_by_key(|(_, t)| *t);
    ok
}

/// Times up to PROBE proxies at once.
fn probe(list: Vec<Listed>) -> Vec<(Listed, Duration)> {
    let handles: Vec<_> = list
        .into_iter()
        .take(PROBE)
        .map(|l| {
            std::thread::spawn(move || {
                let t = connect_time(&l.host, l.port);
                (l, t)
            })
        })
        .collect();
    by_speed(handles.into_iter().filter_map(|h| h.join().ok()).collect())
}

impl ProxyManager {
    /// The live proxy connection, if there is one. Never blocks.
    pub fn current(&self) -> Option<Proxy> {
        self.current.lock().unwrap().clone().filter(|p| p.dead().is_none())
    }

    pub fn is_down(&self) -> bool {
        self.current().is_none()
    }

    /// Drop the current proxy (e.g. it can't reach the directory), so the
    /// next `get()` connects to a different one.
    pub fn abandon(&self, why: &str) {
        if let Some(p) = self.current.lock().unwrap().take() {
            crate::log!("abandoning proxy {}: {why}", p.name());
            if self.fixed.is_none() {
                self.bad.lock().unwrap().push(p.name().to_string());
            }
            p.close(why);
        }
    }

    /// The live connection, connecting (or reconnecting) first if needed.
    pub fn get(&self) -> Result<Proxy> {
        if let Some(p) = self.current() {
            return Ok(p);
        }
        // (host, port, location for the log, ms of a TCP connection when measured)
        let candidates: Vec<(String, u16, String, Option<u32>)> = match &self.fixed {
            Some((h, p)) => vec![(h.clone(), *p, String::new(), connect_time(h, *p).map(|t| t.as_millis() as u32))],
            None => {
                let mut list = proxy::public_list()?;
                let bad = self.bad.lock().unwrap().clone();
                list.retain(|l| !bad.contains(&format!("{}:{}", l.host, l.port)));
                // Shuffled first, so that no proxy is always the one timed (and tried) when there are many.
                proxy::shuffle(&mut list);
                let ready = list.len();
                let fallback: Vec<(String, u16, String, Option<u32>)> =
                    list.iter().take(AUTO_TRIES).map(|l| (l.host.clone(), l.port, l.location.clone(), None)).collect();
                let fastest = probe(list);
                crate::log!("proxy list: {ready} public proxies ready, {} answered in time", fastest.len());
                if fastest.is_empty() {
                    fallback
                } else {
                    fastest
                        .into_iter()
                        .take(AUTO_TRIES)
                        .map(|(l, t)| {
                            let ms = t.as_millis() as u32;
                            (l.host, l.port, format!("{} ({ms} ms)", l.location), Some(ms))
                        })
                        .collect()
                }
            }
        };
        let mut errors = Vec::new();
        for (host, port, location, ms) in candidates {
            match Proxy::connect(&host, port, &self.callsign, &self.password, self.udp.clone()) {
                Ok(p) => {
                    crate::log!("proxy connected: {host}:{port} {location}");
                    *self.ms.lock().unwrap() = ms;
                    *self.current.lock().unwrap() = Some(p.clone());
                    return Ok(p);
                }
                Err(e) => {
                    crate::log!("proxy {host}:{port} failed: {e:#}");
                    errors.push(format!("{e:#}"));
                }
            }
        }
        bail!("couldn't connect to an EchoLink proxy: {}", errors.last().map(String::as_str).unwrap_or("none to try"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(host: &str) -> Listed {
        Listed { host: host.into(), port: 8100, location: String::new() }
    }

    #[test]
    fn fastest_first_and_silent_ones_left_out() {
        let ms = Duration::from_millis;
        let r = by_speed(vec![
            (listed("far"), Some(ms(180))),
            (listed("silent"), None),
            (listed("near"), Some(ms(25))),
            (listed("middle"), Some(ms(70))),
        ]);
        let order: Vec<&str> = r.iter().map(|(l, _)| l.host.as_str()).collect();
        assert_eq!(order, ["near", "middle", "far"]);
    }
}
