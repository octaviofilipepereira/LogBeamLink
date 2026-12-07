//! EchoLink station core (from echolink-tui by KI6UIT), used by the LogBeamLink window.

pub mod audio;
pub mod config;
pub mod cq;
pub mod directory;
pub mod gsm;
#[cfg(windows)]
pub mod hora;
pub mod http;
pub mod log;
pub mod msg;
pub mod net;
pub mod proxy;
pub mod qso;
pub mod rede;
pub mod rtp;
pub mod session;

/// The version as the package gives it, e.g. "1.0.0~rc12" (LogBeamLink rc9: test versions say which one they are).
/// It comes from Cargo.toml, where a test version is written "1.0.0-rc12".
pub fn versao() -> String {
    as_the_package(env!("CARGO_PKG_VERSION"))
}

/// 1.0.0~rc12: numbered as LogBeamOS (1.0.0, then 1.0.0-1, 1.0.0-2…; tests 1.0.0~rcN, 1.0.0-1~rcN), so only
/// "-rc" becomes "~rc" (the same rule as packaging/construir-deb.sh).
fn as_the_package(cargo: &str) -> String {
    cargo.replace("-rc", "~rc")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_as_the_package_writes_it() {
        let v = super::versao();
        // the version of Cargo.toml, whatever it is (until 1.0.0 this test named it, and failed at every new version)
        let numero = env!("CARGO_PKG_VERSION").split('-').next().unwrap();
        assert!(v.starts_with(numero) && !v.contains("-rc"), "{v}");
        for (cargo, deb) in [
            ("1.0.0-rc12", "1.0.0~rc12"),
            ("1.0.0", "1.0.0"),
            ("1.0.0-1", "1.0.0-1"),
            ("1.0.0-1-rc1", "1.0.0-1~rc1"),
        ] {
            assert_eq!(super::as_the_package(cargo), deb);
        }
    }
}
