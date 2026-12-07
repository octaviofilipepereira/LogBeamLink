//! The station's settings, in ~/.config/logbeamlink/config.toml, readable only by the user.
//!
//! LogBeamLink (CT7BFV, 2026): own folder (the settings of echolink-tui are brought over once, if there are any),
//! the sound settings, and `load()` says when there are no settings yet, for the window to ask for them. Also: the
//! way to talk (hold, toggle, VOX), alarms, the info text, sounds, the refusal list, the band and mode of the
//! exported ADIF file, and the nets of the agenda.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AudioCfg {
    /// Microphone device name; none = the system default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    /// Speaker device name; none = the system default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    /// Receive volume, 1.0 = as received.
    #[serde(default = "one")]
    pub rx_volume: f32,
    /// Microphone gain, 1.0 = as captured.
    #[serde(default = "one")]
    pub mic_gain: f32,
    /// Noise reduction (RNNoise) on what is received and on the microphone.
    #[serde(default = "yes")]
    pub reduzir_ruido: bool,
    /// Every station received at about the same loudness.
    #[serde(default = "yes")]
    pub nivelar: bool,
    /// LogBeamLink rc7 (05/12/2026, asked by the author): bass and treble of the microphone, in dB (-12 to +12);
    /// 0 leaves the sound as it is.
    #[serde(default)]
    pub graves_db: f32,
    #[serde(default)]
    pub agudos_db: f32,
}

impl Default for AudioCfg {
    fn default() -> Self {
        AudioCfg {
            input: None,
            output: None,
            rx_volume: 1.0,
            mic_gain: 1.0,
            reduzir_ruido: true,
            nivelar: true,
            graves_db: 0.0,
            agudos_db: 0.0,
        }
    }
}

/// How the talk button and the Space bar work.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ModoPtt {
    /// Talk while held.
    #[default]
    Manter,
    /// One press starts, the next one ends.
    Tocar,
    /// The voice starts and ends the transmission.
    Vox,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PttCfg {
    #[serde(default)]
    pub modo: ModoPtt,
    /// Microphone level (0..1) that starts transmitting in VOX.
    #[serde(default = "vox_nivel")]
    pub vox_nivel: f32,
    /// How long the transmission goes on after the voice stops (ms).
    #[serde(default = "vox_espera")]
    pub vox_espera_ms: u32,
}

impl Default for PttCfg {
    fn default() -> Self {
        PttCfg { modo: ModoPtt::Manter, vox_nivel: vox_nivel(), vox_espera_ms: vox_espera() }
    }
}

/// One net of the agenda: a meeting on the air at a fixed time.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Entrada {
    pub nome: String,
    /// Node number or callsign to connect to.
    pub alvo: String,
    /// Days of the week, 0 = Monday … 6 = Sunday.
    pub dias: Vec<u8>,
    /// "HH:MM", UTC.
    pub hora: String,
    /// Minutes of notice before it starts.
    #[serde(default = "cinco")]
    pub aviso_min: u32,
}

/// Call CQ (1.3.0, cq.rs): whom the server may match us with. The defaults are the official program's: no language
/// chosen (the window then takes the program's language), every node type, any country, the last 3 contacts refused.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CqCfg {
    /// ISO 639-1 codes (and "14" Mandarin, "12" Cantonese, as the EchoLink list has them).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linguas: Vec<String>,
    /// "U", "L", "R"; none = all three.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tipos: Vec<String>,
    /// ISO 3166 codes; none = any country.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paises: Vec<String>,
    /// The stations of the last N contacts are refused (with the callsigns of the refusal list).
    #[serde(default = "tres")]
    pub recusar_ultimos: u32,
}

impl Default for CqCfg {
    fn default() -> Self {
        CqCfg { linguas: Vec::new(), tipos: Vec::new(), paises: Vec::new(), recusar_ultimos: tres() }
    }
}

impl CqCfg {
    fn padrao(&self) -> bool {
        *self == CqCfg::default()
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Config {
    /// Your validated EchoLink callsign, without -L/-R for a personal station.
    pub callsign: String,
    pub password: String,
    pub name: String,
    /// Shown in the directory, at most 27 characters.
    pub location: String,
    #[serde(default = "default_servers")]
    pub servers: Vec<String>,
    /// Let other stations connect to you while you're idle.
    #[serde(default = "yes")]
    pub accept_incoming: bool,
    /// EchoLink proxy for networks where UDP 5198-5199 can't reach this
    /// computer (Starlink, cellular, carrier-grade NAT): "auto" picks the fastest
    /// public proxy, or give "host" / "host:port". Leave out to connect directly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy: Option<String>,
    /// Password for a private proxy; public proxies use "PUBLIC".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy_password: Option<String>,
    /// Starred stations (callsigns), shown first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub favorites: Vec<String>,
    #[serde(default)]
    pub audio: AudioCfg,
    #[serde(default)]
    pub ptt: PttCfg,
    /// Stations whose coming, going and changes (free/busy) are told.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alarmes: Vec<String>,
    /// The info text other stations see when they connect (empty = name and location).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub info_texto: String,
    /// Tones when connecting and disconnecting.
    #[serde(default = "yes")]
    pub sons: bool,
    /// A short tone when the other station stops talking.
    #[serde(default)]
    pub som_fim_rx: bool,
    /// Callsigns, or countries (two-letter ISO codes), that may not connect to us.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recusa: Vec<String>,
    /// Band and mode written in the exported ADIF file (an EchoLink QSO has neither; some logging programs
    /// won't import a QSO without them). Empty = left out.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub adif_banda: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub adif_modo: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agenda: Vec<Entrada>,
    /// The desktop notifications (alarms, calls, messages, the agenda); can be turned off in Settings → System.
    #[serde(default = "yes")]
    pub notificacoes: bool,
    /// Look for a new version when the program opens (it reads https://logbeam.org/logbeamlink/version.json).
    #[serde(default = "yes")]
    pub procurar_versoes: bool,
    /// The newest version already told in a window; the next openings tell it only in the messages.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub versao_avisada: String,
    /// When the newest network test already applied was made (seconds since 1970; 0 = none yet): a newer one, from
    /// the installation or the settings, is applied once when the program opens (rede.rs).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rede_vista: u64,
    /// Do the network test at the next opening, before connecting (asked in Settings → System while the direct
    /// connection holds the UDP ports).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub testar_rede: bool,
    #[serde(default, skip_serializing_if = "CqCfg::padrao")]
    pub cq: CqCfg,
}

impl Config {
    /// Settings for a new station, before the user fills them in.
    pub fn blank() -> Config {
        Config {
            callsign: String::new(),
            password: String::new(),
            name: String::new(),
            location: String::new(),
            servers: default_servers(),
            accept_incoming: true,
            proxy: None,
            proxy_password: None,
            favorites: Vec::new(),
            audio: AudioCfg::default(),
            ptt: PttCfg::default(),
            alarmes: Vec::new(),
            info_texto: String::new(),
            sons: true,
            som_fim_rx: false,
            recusa: Vec::new(),
            adif_banda: String::new(),
            adif_modo: String::new(),
            agenda: Vec::new(),
            notificacoes: true,
            procurar_versoes: true,
            versao_avisada: String::new(),
            rede_vista: 0,
            testar_rede: false,
            cq: CqCfg::default(),
        }
    }

    /// Enough to log in to the directory.
    pub fn complete(&self) -> bool {
        !self.callsign.trim().is_empty() && !self.password.is_empty()
    }
}

/// Write the settings, readable only by you. On Windows the folder (%APPDATA%) is already the user's own.
pub fn save(cfg: &Config) -> Result<()> {
    save_to(&path(), cfg)
}

/// Write the settings to a file of your choice (the demonstration writes its own, not the real one), the same way.
pub fn save_to(p: &std::path::Path, cfg: &Config) -> Result<()> {
    if let Some(pasta) = p.parent() {
        std::fs::create_dir_all(pasta)?;
    }
    let mut opcoes = std::fs::OpenOptions::new();
    opcoes.write(true).create(true).truncate(true);
    #[cfg(unix)]
    opcoes.mode(0o600);
    let mut f = opcoes.open(p)?;
    #[cfg(unix)]
    f.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    f.write_all(toml::to_string(cfg)?.as_bytes())?;
    Ok(())
}

fn default_servers() -> Vec<String> {
    ["servers.echolink.org", "naeast.echolink.org", "nasouth.echolink.org", "backup.echolink.org"]
        .map(String::from)
        .to_vec()
}

fn yes() -> bool {
    true
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

fn one() -> f32 {
    1.0
}

fn vox_nivel() -> f32 {
    0.10
}

fn vox_espera() -> u32 {
    800
}

fn cinco() -> u32 {
    5
}

fn tres() -> u32 {
    3
}

pub fn path() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| PathBuf::from(".config")).join("logbeamlink/config.toml")
}

/// Where echolink-tui keeps its settings (brought over once).
fn old_path() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| PathBuf::from(".config")).join("echolink-tui/config.toml")
}

fn read(p: &PathBuf) -> Result<Config> {
    let text = std::fs::read_to_string(p).with_context(|| format!("reading {}", p.display()))?;
    #[cfg(unix)]
    {
        let mode = std::fs::metadata(p)?.permissions().mode();
        if mode & 0o077 != 0 {
            std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o600))?;
        }
    }
    let mut c: Config = toml::from_str(&text).with_context(|| format!("reading {}", p.display()))?;
    c.callsign = c.callsign.trim().to_uppercase();
    Ok(c)
}

/// The saved settings, or None when there are none yet. The first time, the settings of echolink-tui are
/// brought over (and saved here) if there are any. LOGBEAMLINK_PASSWORD, when set, replaces the password.
pub fn load() -> Result<Option<Config>> {
    let p = path();
    let mut c = if p.exists() {
        read(&p)?
    } else if old_path().exists() {
        let c = read(&old_path())?;
        save(&c)?;
        crate::log!("settings brought over from {}", old_path().display());
        c
    } else {
        return Ok(None);
    };
    if let Ok(pw) = std::env::var("LOGBEAMLINK_PASSWORD") {
        c.password = pw;
    }
    Ok(Some(c))
}

/// Changes the saved settings as they are in the file (never with LOGBEAMLINK_PASSWORD in place of the password),
/// for what the program keeps by itself (the version told, the network test). Nothing when there are none yet.
pub fn actualiza(muda: impl FnOnce(&mut Config)) -> Result<()> {
    let p = path();
    if !p.exists() {
        return Ok(());
    }
    let mut c = read(&p)?;
    muda(&mut c);
    save(&c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_settings_without_sound_still_load() {
        let old = "callsign = \"n0call\"\npassword = \"x\"\nname = \"Test\"\nlocation = \"Faro\"\n";
        let c: Config = toml::from_str(old).unwrap();
        assert_eq!(c.audio, AudioCfg::default());
        assert!(c.audio.reduzir_ruido && c.audio.nivelar);
        assert_eq!(c.ptt.modo, ModoPtt::Manter);
        assert!(c.accept_incoming && c.sons);
        assert!(c.adif_banda.is_empty() && c.adif_modo.is_empty());
        assert_eq!(c.servers, default_servers());
        // settings from before the System tab: notifications and the version check on
        assert!(c.notificacoes && c.procurar_versoes && c.versao_avisada.is_empty());
        // and before the network test: none applied, none asked for
        assert!(c.rede_vista == 0 && !c.testar_rede);
        // and before Call CQ: the official program's defaults, and nothing of it written
        assert_eq!(c.cq, CqCfg::default());
        assert_eq!(c.cq.recusar_ultimos, 3);
        assert!(!toml::to_string(&c).unwrap().contains("cq"));
    }

    #[test]
    fn round_trip_keeps_everything() {
        let mut c = Config::blank();
        c.callsign = "N0CALL".into();
        c.password = "x".into();
        c.proxy = Some("auto".into());
        c.audio.input = Some("sysdefault:CARD=CODEC".into());
        c.audio.rx_volume = 1.5;
        c.audio.graves_db = -3.0;
        c.audio.agudos_db = 8.0;
        c.favorites = vec!["*ECHOTEST*".into()];
        c.ptt.modo = ModoPtt::Vox;
        c.alarmes = vec!["CT1ABC".into()];
        c.info_texto = "QTH Faro".into();
        c.recusa = vec!["XX".into(), "N0BAD".into()];
        c.adif_banda = "2m".into();
        c.adif_modo = "FM".into();
        c.agenda = vec![Entrada { nome: "Teste".into(), alvo: "9999".into(), dias: vec![6], hora: "21:00".into(), aviso_min: 5 }];
        c.notificacoes = false;
        c.procurar_versoes = false;
        c.versao_avisada = "1.3.0".into();
        c.rede_vista = 1_765_100_000;
        c.testar_rede = true;
        c.cq = CqCfg { linguas: vec!["pt".into(), "14".into()], tipos: vec!["U".into()], paises: vec!["ES".into()], recusar_ultimos: 0 };
        let back: Config = toml::from_str(&toml::to_string(&c).unwrap()).unwrap();
        assert_eq!(back, c);
        assert!(back.complete());
        assert!(!Config::blank().complete());
    }
}
