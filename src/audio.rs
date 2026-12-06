//! Sound card I/O at EchoLink's 8 kHz mono, resampling when the device
//! can't run at 8 kHz itself.
//!
//! LogBeamLink (CT7BFV, 2026): the microphone and the speaker can be chosen (one entry per sound card, besides the
//! system default), the receive volume and the microphone gain are applied here (and can change while running), and
//! `Audio::none()` stands in when no sound can be opened. Also: the microphone level is measured all the time (for
//! VOX), received voice is levelled (all stations at about the same loudness) and its noise reduced (RNNoise, at
//! 48 kHz), the microphone's noise too, a QSO can be recorded to a WAV file, and short tones (connected,
//! disconnected) can be played. rc7: bass and treble of the microphone.

use crate::config::AudioCfg;
use anyhow::{Context, Result, anyhow};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, SampleRate, Stream, StreamConfig, SupportedStreamConfigRange};
use nnnoiseless::DenoiseState;
use std::collections::VecDeque;
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const RATE: u32 = 8000;
/// Most audio queued for playback before old audio is dropped (0.6 s).
const MAX_PLAYBACK: usize = RATE as usize * 6 / 10;
/// Audio buffered before playback starts, to ride out network jitter (0.24 s).
const PREBUFFER: usize = RATE as usize * 24 / 100;
/// Highest receive volume and microphone gain (×4).
pub const MAX_GAIN: f32 = 4.0;
/// The rate RNNoise works at; other device rates are left without noise reduction.
const RATE_RUIDO: u32 = 48000;

/// Low-pass FIR (windowed sinc) that keeps the 300-3400 Hz voice band.
struct LowPass {
    taps: Vec<f32>,
    hist: VecDeque<f32>,
}

impl LowPass {
    fn new(rate: u32, cutoff: f32) -> Self {
        // LogBeamLink rc6 (04/12/2026): 127 taps instead of 63, now that the sound runs at 48 kHz (see pick()): flat
        // to 3 kHz, -2 dB at 3.4 kHz, and -56 dB at 4.4 kHz, which would come back at 3.6 kHz (it was -23 dB).
        let n = 127;
        let fc = cutoff / rate as f32;
        let m = (n - 1) as f32 / 2.0;
        let mut taps: Vec<f32> = (0..n)
            .map(|i| {
                let x = i as f32 - m;
                let sinc = if x == 0.0 { 2.0 * fc } else { (2.0 * std::f32::consts::PI * fc * x).sin() / (std::f32::consts::PI * x) };
                let w = 0.54 - 0.46 * (2.0 * std::f32::consts::PI * i as f32 / (n - 1) as f32).cos();
                sinc * w
            })
            .collect();
        let sum: f32 = taps.iter().sum();
        taps.iter_mut().for_each(|t| *t /= sum);
        LowPass { hist: VecDeque::from(vec![0.0; n]), taps }
    }

    fn push(&mut self, x: f32) -> f32 {
        self.hist.pop_front();
        self.hist.push_back(x);
        self.hist.iter().zip(&self.taps).map(|(a, b)| a * b).sum()
    }
}

/// Linear-interpolating rate converter with a low-pass on the high-rate side.
struct Resampler {
    step: f64, // input samples per output sample
    pos: f64,
    prev: f32,
    filter: Option<LowPass>,
    filter_input: bool,
    /// Up by a whole factor (8 to 48 kHz): each sample and factor-1 zeros through the low-pass. LogBeamLink rc6
    /// (04/12/2026): the linear interpolation took 2 dB off the received voice at 2 kHz and 4 dB at 3 kHz, measured
    /// on the author's recordings of 03/12; this one is flat to 3 kHz.
    factor: Option<usize>,
}

impl Resampler {
    fn new(from: u32, to: u32) -> Self {
        let high = from.max(to);
        Resampler {
            step: from as f64 / to as f64,
            pos: 0.0,
            prev: 0.0,
            filter: (from != to).then(|| LowPass::new(high, 3600.0)),
            filter_input: from > to,
            factor: (to > from && to % from == 0).then_some((to / from) as usize),
        }
    }

    fn process(&mut self, input: &[f32], out: &mut Vec<f32>) {
        let Some(filter) = &mut self.filter else {
            out.extend_from_slice(input);
            return;
        };
        if let Some(l) = self.factor {
            for &x in input {
                out.push(filter.push(x * l as f32));
                for _ in 1..l {
                    out.push(filter.push(0.0));
                }
            }
            return;
        }
        for &raw in input {
            let x = match (&mut self.filter, self.filter_input) {
                (Some(f), true) => f.push(raw),
                _ => raw,
            };
            // Emit every output sample that falls between prev and x.
            while self.pos < 1.0 {
                let y = self.prev + (x - self.prev) * self.pos as f32;
                out.push(match (&mut self.filter, self.filter_input) {
                    (Some(f), false) => f.push(y),
                    _ => y,
                });
                self.pos += self.step;
            }
            self.pos -= 1.0;
            self.prev = x;
        }
    }
}

/// Noise reduction (RNNoise) in frames of 480 samples at 48 kHz: what goes in comes out 10 ms later.
struct Ruido {
    estado: Box<DenoiseState<'static>>,
    entrada: Vec<f32>,
    quadro: Vec<f32>,
    /// Received sound only: the voice is never cut (see `Mistura`).
    mistura: Option<Mistura>,
}

impl Ruido {
    /// For the microphone: RNNoise alone.
    fn new() -> Ruido {
        Ruido { estado: DenoiseState::new(), entrada: Vec::new(), quadro: vec![0.0; DenoiseState::FRAME_SIZE], mistura: None }
    }

    /// For the received sound (LogBeamLink 1.2.0): RNNoise with `Mistura`.
    fn recepcao() -> Ruido {
        Ruido { mistura: Some(Mistura::default()), ..Ruido::new() }
    }

    /// Samples in -1..1; the cleaned ones are added to `saida` (only whole frames).
    fn processa(&mut self, amostras: &[f32], saida: &mut Vec<f32>) {
        self.entrada.extend(amostras.iter().map(|s| s * 32767.0));
        let n = DenoiseState::FRAME_SIZE;
        while self.entrada.len() >= n {
            self.estado.process_frame(&mut self.quadro, &self.entrada[..n]);
            if let Some(m) = &mut self.mistura {
                m.mistura(&mut self.quadro, &self.entrada[..n]);
            }
            saida.extend(self.quadro.iter().map(|s| s / 32767.0));
            self.entrada.drain(..n);
        }
    }
}

/// LogBeamLink 1.2.0 (point 9, 06/12/2026): RNNoise took whole pieces of the voice off stations with much noise.
/// In the automatic recording of CQ0UARC-R of 06/12 (voice only about 10 dB over the hiss) it took 21 dB off the
/// voice (median), with 26 cuts in 5.5 s; the author: «Um pouco de ruído é normal … Mas sempre audível». Now, where
/// the sound is well over the station's own noise floor (voice), the sound as it came goes out; in the pauses,
/// RNNoise's, but never more than ×0.2 (14 dB) under what came, and the change is smooth (at once towards the voice,
/// in 150 ms back to the pauses). Measured on the recordings of 06/12 (`DESENVOLVIMENTO.md`): CQ0UARC-R 0 cuts and
/// the hiss of the pauses 13 dB down; the UHF station 10 cuts instead of 36; a clean station, no cuts. RNNoise gives
/// each frame 10 ms (one frame) later, so it is mixed with the frame before, as it came.
struct Mistura {
    /// The frame before, as it came (×32767).
    anterior: Vec<f32>,
    /// Its level, dBFS.
    db_anterior: f32,
    /// Levels of the last frames (not silence), for the noise floor: the lowest of them.
    niveis: VecDeque<f32>,
    /// How much of the sound as it came goes out now (MINIMO..1).
    m: f32,
}

impl Default for Mistura {
    fn default() -> Self {
        Mistura { anterior: vec![0.0; DenoiseState::FRAME_SIZE], db_anterior: -120.0, niveis: VecDeque::new(), m: 1.0 }
    }
}

impl Mistura {
    /// In the pauses, at least this much of the sound as it came (-14 dB): a little noise, never a dead silence.
    const MINIMO: f32 = 0.2;
    /// From this many dB over the noise floor it starts being voice, and it is all voice from ATE.
    const DE: f32 = 7.0;
    const ATE: f32 = 13.0;
    /// Frames (10 ms) from all voice down to a pause.
    const SOLTA: f32 = 15.0;
    /// Frames in the noise floor's window (2 s).
    const JANELA: usize = 200;
    /// Under this a frame is the silence between transmissions (zeros), not the station's noise.
    const SILENCIO_DB: f32 = -90.0;

    /// `limpo`: RNNoise's frame (that of `anterior`), mixed in place; `entrada`: the frame that just came in.
    fn mistura(&mut self, limpo: &mut [f32], entrada: &[f32]) {
        let n = limpo.len();
        let db = 10.0 * (entrada.iter().map(|s| (s / 32767.0).powi(2)).sum::<f32>() / n as f32 + 1e-12).log10();
        if db > Self::SILENCIO_DB {
            self.niveis.push_back(db);
            if self.niveis.len() > Self::JANELA {
                self.niveis.pop_front();
            }
        }
        // the level of the frame going out, or of the next one (10 ms ahead, so a word's start is never cut)
        let voz = match self.niveis.iter().cloned().reduce(f32::min) {
            Some(chao) => ((self.db_anterior.max(db) - chao - Self::DE) / (Self::ATE - Self::DE)).clamp(0.0, 1.0),
            None => 1.0,
        };
        let alvo = Self::MINIMO + (1.0 - Self::MINIMO) * voz;
        let novo = if alvo > self.m { alvo } else { alvo.max(self.m - (1.0 - Self::MINIMO) / Self::SOLTA) };
        for (i, (l, a)) in limpo.iter_mut().zip(&self.anterior).enumerate() {
            let k = self.m + (novo - self.m) * (i + 1) as f32 / n as f32;
            *l = *l * (1.0 - k) + a * k;
        }
        self.m = novo;
        self.db_anterior = db;
        self.anterior.copy_from_slice(entrada);
    }
}

/// Keeps the microphone's peaks under PICO without clipping them: a block whose peak would go over brings the gain
/// down at once, and it comes back to ×1 slowly (about a third of a second). LogBeamLink rc6 (04/12/2026): with the
/// microphone gain at 250 % the author's ECHOTEST had 3652 clipped samples in 11 s.
struct Limitador {
    ganho: f32,
}

impl Limitador {
    /// About -1 dBFS.
    const PICO: f32 = 0.89;
    /// Blocks of 10 ms at 8 kHz.
    const BLOCO: usize = 80;
    /// Share of the way back to ×1 at each block.
    const VOLTA: f32 = 0.03;

    fn new() -> Limitador {
        Limitador { ganho: 1.0 }
    }

    fn processa(&mut self, pcm: &mut [f32]) {
        for bloco in pcm.chunks_mut(Self::BLOCO) {
            self.ganho += (1.0 - self.ganho) * Self::VOLTA;
            let pico = bloco.iter().fold(0.0f32, |m, s| m.max(s.abs()));
            if pico * self.ganho > Self::PICO {
                self.ganho = Self::PICO / pico;
            }
            for s in bloco.iter_mut() {
                *s *= self.ganho;
            }
        }
    }
}

/// Highest bass or treble, up or down, in dB.
pub const MAX_TOM_DB: f32 = 12.0;
/// Where the bass and treble act: half the dB at these frequencies, nearly all of it an octave further out.
const GRAVES_HZ: f32 = 300.0;
const AGUDOS_HZ: f32 = 1500.0;

/// Shelving filter (Audio EQ Cookbook, R. Bristow-Johnson, slope 1), transposed direct form II.
struct Prateleira {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Prateleira {
    fn new(taxa: u32, f0: f32, db: f32, agudos: bool) -> Prateleira {
        let a = 10f32.powf(db / 40.0);
        let w0 = 2.0 * std::f32::consts::PI * f0 / taxa as f32;
        let (s, c) = w0.sin_cos();
        let r = 2.0 * a.sqrt() * s / 2.0 * std::f32::consts::SQRT_2;
        let (b0, b1, b2, a0, a1, a2) = if agudos {
            (
                a * ((a + 1.0) + (a - 1.0) * c + r),
                -2.0 * a * ((a - 1.0) + (a + 1.0) * c),
                a * ((a + 1.0) + (a - 1.0) * c - r),
                (a + 1.0) - (a - 1.0) * c + r,
                2.0 * ((a - 1.0) - (a + 1.0) * c),
                (a + 1.0) - (a - 1.0) * c - r,
            )
        } else {
            (
                a * ((a + 1.0) - (a - 1.0) * c + r),
                2.0 * a * ((a - 1.0) - (a + 1.0) * c),
                a * ((a + 1.0) - (a - 1.0) * c - r),
                (a + 1.0) + (a - 1.0) * c + r,
                -2.0 * ((a - 1.0) + (a + 1.0) * c),
                (a + 1.0) + (a - 1.0) * c - r,
            )
        };
        Prateleira { b0: b0 / a0, b1: b1 / a0, b2: b2 / a0, a1: a1 / a0, a2: a2 / a0, z1: 0.0, z2: 0.0 }
    }

    fn push(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

/// Bass and treble of the microphone (LogBeamLink rc7, 05/12/2026, asked by the author): a filter at 0 dB is left
/// out, so with both at 0 the sound is exactly as before. A muffled microphone gets more treble (the author's lacks
/// 6 to 10 dB between 1.4 and 2.4 kHz, measured on 04/12/2026); a good one stays at 0.
struct Tonalidade {
    taxa: u32,
    db: (f32, f32),
    graves: Option<Prateleira>,
    agudos: Option<Prateleira>,
}

impl Tonalidade {
    fn new(taxa: u32) -> Tonalidade {
        Tonalidade { taxa, db: (0.0, 0.0), graves: None, agudos: None }
    }

    /// Takes the current settings; the filters are made again only when they change.
    fn acerta(&mut self, graves_db: f32, agudos_db: f32) {
        if (graves_db, agudos_db) == self.db {
            return;
        }
        self.db = (graves_db, agudos_db);
        self.graves = (graves_db != 0.0).then(|| Prateleira::new(self.taxa, GRAVES_HZ, graves_db, false));
        self.agudos = (agudos_db != 0.0).then(|| Prateleira::new(self.taxa, AGUDOS_HZ, agudos_db, true));
    }

    fn activa(&self) -> bool {
        self.graves.is_some() || self.agudos.is_some()
    }

    fn processa(&mut self, pcm: &mut [f32]) {
        for s in pcm.iter_mut() {
            if let Some(f) = &mut self.graves {
                *s = f.push(*s);
            }
            if let Some(f) = &mut self.agudos {
                *s = f.push(*s);
            }
        }
    }
}

/// Levels received voice: each station at about the same loudness. The gain follows the loudness of the voice
/// (not of silence, nor of the steady noise of a radio link), slowly, between ×0.25 and ×6.
///
/// LogBeamLink 1.1.0 (06/12/2026): a block counts as voice only above the noise floor of the station (the quietest
/// block of the last 1.5 s) by NOISE_OVER, besides SILENCIO. Before, the hiss of a station coming from a repeater
/// (CQ0UARC-R, about -40 dBFS) passed for quiet voice, and the gain went up in every pause. On the author's recording
/// of the 06/12 the voice was 18.9 dB over the noise as it came, 15.3 dB after the old levelling and 17.2 dB after
/// this one (what is left is the levelling itself, which raises the quiet parts of the voice). With a clean station
/// the floor is near zero and it is levelled as before.
pub struct Nivelador {
    ganho: f32,
    /// RMS of the last blocks, for the noise floor.
    recentes: VecDeque<f32>,
    /// When the last block came: a gap starts a new stretch, whose floor is measured again.
    ultimo: Option<Instant>,
}

impl Default for Nivelador {
    fn default() -> Self {
        Nivelador { ganho: 1.0, recentes: VecDeque::new(), ultimo: None }
    }
}

impl Nivelador {
    const ALVO: f32 = 0.12; // RMS of the result, about -18 dBFS
    const SILENCIO: f32 = 0.01;
    /// Highest peak of the result, about -1 dBFS (rc5, 03/12/2026: the author's ECHOTEST recording had 7 clipped
    /// samples where the levelling raised a voice that came in loud already).
    const PICO: f32 = 0.89;
    /// Blocks of 20 ms in the noise floor's window (1.5 s).
    const JANELA: usize = 75;
    /// Voice is at least this much over the noise floor (×4, 12 dB; 8 dB let more of the hiss through).
    const NOISE_OVER: f32 = 4.0;
    /// A gap this long between blocks starts a new stretch (as qso.rs, RX_HOLD).
    const PAUSA: Duration = Duration::from_millis(400);

    pub fn processa(&mut self, pcm: &mut [i16]) {
        let agora = Instant::now();
        if self.ultimo.is_some_and(|t| agora - t > Self::PAUSA) {
            self.recentes.clear();
        }
        self.ultimo = Some(agora);
        for bloco in pcm.chunks_mut(160) {
            let rms = (bloco.iter().map(|&s| (s as f32 / 32768.0).powi(2)).sum::<f32>() / bloco.len() as f32).sqrt();
            if self.recentes.len() == Self::JANELA {
                self.recentes.pop_front();
            }
            self.recentes.push_back(rms);
            let chao = self.recentes.iter().copied().fold(f32::INFINITY, f32::min);
            if rms > Self::SILENCIO.max(chao * Self::NOISE_OVER) {
                let alvo = (Self::ALVO / rms).clamp(0.25, 6.0);
                // faster down than up, so that a loud station is not clipped
                let passo = if alvo < self.ganho { 0.3 } else { 0.05 };
                self.ganho += (alvo - self.ganho) * passo;
            }
            // limiter: a block whose peak would go over PICO brings the gain down at once (it goes up again slowly)
            let pico = bloco.iter().map(|&s| (s as f32 / 32768.0).abs()).fold(0.0f32, f32::max);
            if pico * self.ganho > Self::PICO {
                self.ganho = Self::PICO / pico;
            }
            for s in bloco.iter_mut() {
                *s = (*s as f32 * self.ganho).clamp(-32768.0, 32767.0) as i16;
            }
        }
    }
}

/// A QSO being recorded: 16-bit mono 8 kHz WAV, the header written again when it ends.
struct Gravador {
    ficheiro: std::io::BufWriter<std::fs::File>,
    caminho: PathBuf,
    amostras: u32,
    desde: Instant,
}

fn cabecalho_wav(amostras: u32) -> Vec<u8> {
    let dados = amostras * 2;
    let mut h = Vec::with_capacity(44);
    h.extend_from_slice(b"RIFF");
    h.extend_from_slice(&(36 + dados).to_le_bytes());
    h.extend_from_slice(b"WAVEfmt ");
    h.extend_from_slice(&16u32.to_le_bytes());
    h.extend_from_slice(&1u16.to_le_bytes()); // PCM
    h.extend_from_slice(&1u16.to_le_bytes()); // mono
    h.extend_from_slice(&RATE.to_le_bytes());
    h.extend_from_slice(&(RATE * 2).to_le_bytes());
    h.extend_from_slice(&2u16.to_le_bytes());
    h.extend_from_slice(&16u16.to_le_bytes());
    h.extend_from_slice(b"data");
    h.extend_from_slice(&dados.to_le_bytes());
    h
}

impl Gravador {
    fn novo(caminho: &Path) -> std::io::Result<Gravador> {
        if let Some(p) = caminho.parent() {
            std::fs::create_dir_all(p)?;
        }
        let mut f = std::io::BufWriter::new(std::fs::File::create(caminho)?);
        f.write_all(&cabecalho_wav(0))?;
        Ok(Gravador { ficheiro: f, caminho: caminho.to_path_buf(), amostras: 0, desde: Instant::now() })
    }

    fn escreve(&mut self, pcm: &[i16]) {
        let bytes: Vec<u8> = pcm.iter().flat_map(|s| s.to_le_bytes()).collect();
        if self.ficheiro.write_all(&bytes).is_ok() {
            self.amostras += pcm.len() as u32;
        }
    }

    fn fecha(mut self) -> std::io::Result<(PathBuf, Duration)> {
        self.ficheiro.flush()?;
        let f = self.ficheiro.get_mut();
        f.seek(SeekFrom::Start(0))?;
        f.write_all(&cabecalho_wav(self.amostras))?;
        f.flush()?;
        Ok((self.caminho, Duration::from_millis(self.amostras as u64 * 1000 / RATE as u64)))
    }
}

/// A tone sequence at 8 kHz: (frequency in Hz, or 0 for a pause; milliseconds).
pub fn tons(sequencia: &[(f32, u32)]) -> Vec<i16> {
    let mut out = Vec::new();
    for &(f, ms) in sequencia {
        let n = (RATE * ms / 1000) as usize;
        for i in 0..n {
            // short ramps at both ends, so that there is no click
            let rampa = ((i.min(n - i) as f32) / 40.0).min(1.0);
            let v = if f > 0.0 { (2.0 * std::f32::consts::PI * f * i as f32 / RATE as f32).sin() * 0.25 * rampa } else { 0.0 };
            out.push((v * 32767.0) as i16);
        }
    }
    out
}

/// Shared state between the audio callbacks and the rest of the app.
pub struct Shared {
    playback: Mutex<VecDeque<i16>>,
    playing: AtomicBool,
    pub rx_level: AtomicU32,
    pub tx_level: AtomicU32,
    /// Microphone level all the time (for VOX), 0..1000.
    pub mic_level: AtomicU32,
    /// f32 bits.
    rx_volume: AtomicU32,
    mic_gain: AtomicU32,
    /// Bass and treble of the microphone, dB (f32 bits).
    graves_db: AtomicU32,
    agudos_db: AtomicU32,
    reduz_ruido: AtomicBool,
    /// A tone of the program is playing: no noise reduction (RNNoise takes a steady tone for noise).
    tom: AtomicBool,
    nivela: AtomicBool,
    nivelador: Mutex<Nivelador>,
    gravador: Mutex<Option<Gravador>>,
    /// Receive quality of the last stretch of voice: lost packets in tenths of a percent, jitter in ms.
    pub perda_x10: AtomicU32,
    pub jitter_ms: AtomicU32,
}

impl Default for Shared {
    fn default() -> Self {
        Shared {
            playback: Mutex::default(),
            playing: AtomicBool::new(false),
            rx_level: AtomicU32::new(0),
            tx_level: AtomicU32::new(0),
            mic_level: AtomicU32::new(0),
            rx_volume: AtomicU32::new(1.0f32.to_bits()),
            mic_gain: AtomicU32::new(1.0f32.to_bits()),
            graves_db: AtomicU32::new(0.0f32.to_bits()),
            agudos_db: AtomicU32::new(0.0f32.to_bits()),
            reduz_ruido: AtomicBool::new(false),
            tom: AtomicBool::new(false),
            nivela: AtomicBool::new(false),
            nivelador: Mutex::default(),
            gravador: Mutex::new(None),
            perda_x10: AtomicU32::new(0),
            jitter_ms: AtomicU32::new(0),
        }
    }
}

impl Shared {
    /// Received voice: levelled (when on), recorded (when recording) and queued for the speaker.
    pub fn play(&self, pcm: &[i16]) {
        let mut pcm = pcm.to_vec();
        if self.nivela.load(Ordering::Relaxed) {
            self.nivelador.lock().unwrap().processa(&mut pcm);
        }
        self.grava(&pcm);
        self.tom.store(false, Ordering::Relaxed);
        self.queue(&pcm);
    }

    /// A tone of the program itself: not levelled, not recorded, not cleaned of noise; with silence after it up to
    /// the playback's start threshold, so that a short tone plays at once.
    pub fn toca(&self, pcm: &[i16]) {
        self.tom.store(true, Ordering::Relaxed);
        self.queue(pcm);
        let mut q = self.playback.lock().unwrap();
        if q.len() < PREBUFFER {
            q.resize(PREBUFFER, 0);
        }
    }

    fn queue(&self, pcm: &[i16]) {
        let mut q = self.playback.lock().unwrap();
        q.extend(pcm);
        let excess = q.len().saturating_sub(MAX_PLAYBACK);
        q.drain(..excess);
    }

    #[cfg(test)]
    pub fn queued(&self) -> usize {
        self.playback.lock().unwrap().len()
    }

    pub fn flush(&self) {
        self.playback.lock().unwrap().clear();
        self.playing.store(false, Ordering::Relaxed);
    }

    pub fn set_rx_volume(&self, v: f32) {
        self.rx_volume.store(v.clamp(0.0, MAX_GAIN).to_bits(), Ordering::Relaxed);
    }

    pub fn rx_volume(&self) -> f32 {
        f32::from_bits(self.rx_volume.load(Ordering::Relaxed))
    }

    pub fn set_mic_gain(&self, v: f32) {
        self.mic_gain.store(v.clamp(0.0, MAX_GAIN).to_bits(), Ordering::Relaxed);
    }

    pub fn mic_gain(&self) -> f32 {
        f32::from_bits(self.mic_gain.load(Ordering::Relaxed))
    }

    /// Bass and treble of the microphone, dB, each kept within ±MAX_TOM_DB and rounded to whole dB.
    pub fn set_tonalidade(&self, graves_db: f32, agudos_db: f32) {
        let acerta = |v: f32| if v.is_finite() { v.round().clamp(-MAX_TOM_DB, MAX_TOM_DB) } else { 0.0 };
        self.graves_db.store(acerta(graves_db).to_bits(), Ordering::Relaxed);
        self.agudos_db.store(acerta(agudos_db).to_bits(), Ordering::Relaxed);
    }

    pub fn tonalidade(&self) -> (f32, f32) {
        (f32::from_bits(self.graves_db.load(Ordering::Relaxed)), f32::from_bits(self.agudos_db.load(Ordering::Relaxed)))
    }

    pub fn set_reduz_ruido(&self, sim: bool) {
        self.reduz_ruido.store(sim, Ordering::Relaxed);
    }

    pub fn set_nivela(&self, sim: bool) {
        self.nivela.store(sim, Ordering::Relaxed);
    }

    /// Starts recording the QSO (what is received and what is sent) to a WAV file.
    pub fn grava_inicia(&self, caminho: &Path) -> std::io::Result<()> {
        let g = Gravador::novo(caminho)?;
        crate::log!("recording to {}", caminho.display());
        *self.gravador.lock().unwrap() = Some(g);
        Ok(())
    }

    /// Ends the recording: the file and how long it is.
    pub fn grava_para(&self) -> Option<std::io::Result<(PathBuf, Duration)>> {
        self.gravador.lock().unwrap().take().map(Gravador::fecha)
    }

    /// Since when it is recording.
    pub fn a_gravar(&self) -> Option<Duration> {
        self.gravador.lock().unwrap().as_ref().map(|g| g.desde.elapsed())
    }

    /// Adds sent or received voice to the recording, if there is one.
    pub fn grava(&self, pcm: &[i16]) {
        if let Some(g) = self.gravador.lock().unwrap().as_mut() {
            g.escreve(pcm);
        }
    }
}

fn peak(samples: impl Iterator<Item = f32>) -> u32 {
    (samples.fold(0.0f32, |m, s| m.max(s.abs())).min(1.0) * 1000.0) as u32
}

/// The device format: 48 kHz when the device takes it, so that the noise reduction (RNNoise) works; then 8 kHz;
/// then the highest rate it has. LogBeamLink rc6 (04/12/2026): echolink-tui took 8 kHz first, and a sound server
/// (PipeWire, PulseAudio) takes any rate, so the noise reduction never ran (seen in the author's log: "mic default
/// @ 8000 Hz").
fn pick(ranges: Vec<SupportedStreamConfigRange>) -> Result<(StreamConfig, SampleFormat)> {
    let usable = |r: &&SupportedStreamConfigRange| matches!(r.sample_format(), SampleFormat::F32 | SampleFormat::I16);
    let tem = |r: &SupportedStreamConfigRange, taxa: u32| r.min_sample_rate().0 <= taxa && taxa <= r.max_sample_rate().0;
    let best = ranges
        .iter()
        .filter(usable)
        .min_by_key(|r| (!tem(r, RATE_RUIDO), !tem(r, RATE), r.channels() != 1, r.sample_format() != SampleFormat::F32))
        .ok_or_else(|| anyhow!("no f32 or i16 audio format available"))?;
    let rate = if tem(best, RATE_RUIDO) {
        RATE_RUIDO
    } else if tem(best, RATE) {
        RATE
    } else {
        best.max_sample_rate().0
    };
    let cfg = best.clone().with_sample_rate(SampleRate(rate));
    Ok((cfg.config(), cfg.sample_format()))
}

/// The devices worth offering, besides the system default: the sound servers and one entry per sound card
/// ("sysdefault:CARD=..."). ALSA also lists every plug-in and output of every card, which means nothing to a user.
#[cfg(not(windows))]
fn worth_offering(name: &str) -> bool {
    name == "pipewire" || name == "pulse" || name.starts_with("sysdefault:CARD=")
}

/// On Windows every device the system lists is a real one, with the name the person sees in the sound settings.
#[cfg(windows)]
fn worth_offering(_name: &str) -> bool {
    true
}

/// A name a person understands ("sysdefault:CARD=CODEC" is "CODEC").
pub fn friendly(name: &str) -> String {
    match name.strip_prefix("sysdefault:CARD=") {
        Some(card) => card.to_string(),
        None => match name {
            "pipewire" => "PipeWire".into(),
            "pulse" => "PulseAudio".into(),
            other => other.to_string(),
        },
    }
}

/// The microphones and speakers that can be chosen: (inputs, outputs), by device name.
pub fn devices() -> (Vec<String>, Vec<String>) {
    let host = cpal::default_host();
    let names = |devs: Option<Vec<cpal::Device>>| -> Vec<String> {
        let mut v: Vec<String> = devs
            .unwrap_or_default()
            .iter()
            .filter_map(|d| d.name().ok())
            .filter(|n| worth_offering(n))
            .collect();
        v.dedup();
        v
    };
    let ins = names(host.input_devices().ok().map(|d| d.collect()));
    let outs = names(host.output_devices().ok().map(|d| d.collect()));
    (ins, outs)
}

fn find(devs: Option<impl Iterator<Item = cpal::Device>>, name: &str) -> Option<cpal::Device> {
    devs?.find(|d| d.name().map(|n| n == name).unwrap_or(false))
}

pub struct Audio {
    _input: Option<Stream>,
    _output: Option<Stream>,
    pub shared: Arc<Shared>,
    pub description: String,
}

impl Audio {
    /// No sound at all: nothing is captured or played.
    pub fn none() -> Audio {
        Audio { _input: None, _output: None, shared: Arc::new(Shared::default()), description: String::new() }
    }
}

/// Open the chosen (or default) microphone and speaker. Captured audio is delivered to
/// `mic` in 8 kHz chunks while `transmitting` is set. A chosen device that is gone (unplugged)
/// falls back to the system default.
pub fn open(mic: Sender<Vec<i16>>, transmitting: Arc<AtomicBool>, cfg: &AudioCfg) -> Result<Audio> {
    let host = cpal::default_host();
    let shared = Arc::new(Shared::default());
    shared.set_rx_volume(cfg.rx_volume);
    shared.set_mic_gain(cfg.mic_gain);
    shared.set_reduz_ruido(cfg.reduzir_ruido);
    shared.set_nivela(cfg.nivelar);
    shared.set_tonalidade(cfg.graves_db, cfg.agudos_db);

    let indev = match cfg.input.as_deref() {
        Some(n) => find(host.input_devices().ok(), n).or_else(|| {
            crate::log!("microphone {n} not found; using the system default");
            host.default_input_device()
        }),
        None => host.default_input_device(),
    }
    .context("no microphone found")?;
    let (incfg, infmt) = pick(indev.supported_input_configs()?.collect())?;
    let outdev = match cfg.output.as_deref() {
        Some(n) => find(host.output_devices().ok(), n).or_else(|| {
            crate::log!("speaker {n} not found; using the system default");
            host.default_output_device()
        }),
        None => host.default_output_device(),
    }
    .context("no speaker found")?;
    let (outcfg, outfmt) = pick(outdev.supported_output_configs()?.collect())?;

    let description = format!(
        "mic {} @ {} Hz, speaker {} @ {} Hz",
        indev.name().unwrap_or_default(),
        incfg.sample_rate.0,
        outdev.name().unwrap_or_default(),
        outcfg.sample_rate.0
    );
    if incfg.sample_rate.0 != RATE_RUIDO || outcfg.sample_rate.0 != RATE_RUIDO {
        crate::log!("noise reduction only works at {RATE_RUIDO} Hz: {description}");
    }

    // Capture: mix to mono, apply the gain, measure (VOX), reduce the noise, bass and treble (rc7), resample to
    // 8 kHz, keep the peaks under -1 dBFS (rc6), hand off while transmitting.
    let input = {
        let ch = incfg.channels as usize;
        let taxa = incfg.sample_rate.0;
        let mut rs = Resampler::new(taxa, RATE);
        let shared = shared.clone();
        let mut ruido = Ruido::new();
        let mut tom = Tonalidade::new(taxa);
        let mut limita = Limitador::new();
        let mut mono = Vec::new();
        let mut limpo = Vec::new();
        let mut tonal = Vec::new();
        let mut out = Vec::new();
        let mut handle = move |data: &mut dyn Iterator<Item = f32>| {
            mono.clear();
            let gain = shared.mic_gain();
            let mut acc = 0.0;
            for (i, s) in data.enumerate() {
                acc += s;
                if i % ch == ch - 1 {
                    mono.push(acc / ch as f32 * gain);
                    acc = 0.0;
                }
            }
            let nivel = peak(mono.iter().copied());
            shared.mic_level.store(nivel, Ordering::Relaxed);
            let tx = transmitting.load(Ordering::Relaxed);
            shared.tx_level.store(if tx { nivel } else { 0 }, Ordering::Relaxed);
            if !tx {
                return;
            }
            let fonte: &[f32] = if taxa == RATE_RUIDO && shared.reduz_ruido.load(Ordering::Relaxed) {
                limpo.clear();
                ruido.processa(&mono, &mut limpo);
                &limpo
            } else {
                &mono
            };
            let (graves_db, agudos_db) = shared.tonalidade();
            tom.acerta(graves_db, agudos_db);
            let fonte: &[f32] = if tom.activa() {
                tonal.clear();
                tonal.extend_from_slice(fonte);
                tom.processa(&mut tonal);
                &tonal
            } else {
                fonte
            };
            out.clear();
            rs.process(fonte, &mut out);
            limita.processa(&mut out);
            let pcm = out.iter().map(|s| (s.clamp(-1.0, 1.0) * 32767.0) as i16).collect();
            let _ = mic.send(pcm);
        };
        let err = |e| eprintln!("microphone: {e}");
        match infmt {
            SampleFormat::F32 => indev.build_input_stream(&incfg, move |d: &[f32], _: &_| handle(&mut d.iter().copied()), err, None)?,
            _ => indev.build_input_stream(
                &incfg,
                move |d: &[i16], _: &_| handle(&mut d.iter().map(|&s| s as f32 / 32768.0)),
                err,
                None,
            )?,
        }
    };

    // Playback: pull 8 kHz audio from the queue, resample, reduce the noise, apply the volume, fan out to channels.
    let output = {
        let ch = outcfg.channels as usize;
        let taxa = outcfg.sample_rate.0;
        let mut rs = Resampler::new(RATE, taxa);
        let ratio = taxa as f64 / RATE as f64;
        let shared = shared.clone();
        let mut ruido = Ruido::recepcao();
        let mut pending: VecDeque<f32> = VecDeque::new();
        let mut src = Vec::new();
        let mut res = Vec::new();
        let mut limpo = Vec::new();
        let mut fill = move |frames: usize| -> Vec<f32> {
            while pending.len() < frames {
                let need = ((frames - pending.len()) as f64 / ratio).ceil() as usize + 1;
                src.clear();
                {
                    let mut q = shared.playback.lock().unwrap();
                    if !shared.playing.load(Ordering::Relaxed) && q.len() >= PREBUFFER {
                        shared.playing.store(true, Ordering::Relaxed);
                    }
                    if shared.playing.load(Ordering::Relaxed) {
                        let take = need.min(q.len());
                        src.extend(q.drain(..take).map(|s| s as f32 / 32768.0));
                        if q.is_empty() {
                            shared.playing.store(false, Ordering::Relaxed);
                            shared.tom.store(false, Ordering::Relaxed);
                        }
                    }
                }
                src.resize(need, 0.0); // silence on underrun
                res.clear();
                rs.process(&src, &mut res);
                if taxa == RATE_RUIDO && shared.reduz_ruido.load(Ordering::Relaxed) && !shared.tom.load(Ordering::Relaxed) {
                    limpo.clear();
                    ruido.processa(&res, &mut limpo);
                    pending.extend(limpo.iter());
                } else {
                    pending.extend(res.iter());
                }
            }
            let volume = shared.rx_volume();
            let block: Vec<f32> = pending.drain(..frames).map(|s| (s * volume).clamp(-1.0, 1.0)).collect();
            shared.rx_level.store(peak(block.iter().copied()), Ordering::Relaxed);
            block
        };
        let err = |e| eprintln!("speaker: {e}");
        match outfmt {
            SampleFormat::F32 => outdev.build_output_stream(
                &outcfg,
                move |d: &mut [f32], _: &_| {
                    let block = fill(d.len() / ch);
                    for (frame, s) in d.chunks_mut(ch).zip(block) {
                        frame.fill(s);
                    }
                },
                err,
                None,
            )?,
            _ => outdev.build_output_stream(
                &outcfg,
                move |d: &mut [i16], _: &_| {
                    let block = fill(d.len() / ch);
                    for (frame, s) in d.chunks_mut(ch).zip(block) {
                        frame.fill((s.clamp(-1.0, 1.0) * 32767.0) as i16);
                    }
                },
                err,
                None,
            )?,
        }
    };

    input.play()?;
    output.play()?;
    Ok(Audio { _input: Some(input), _output: Some(output), shared, description })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resampler_ratios() {
        let input = vec![0.5f32; 48000];
        let mut out = Vec::new();
        Resampler::new(48000, 8000).process(&input, &mut out);
        assert!((out.len() as i64 - 8000).abs() <= 2, "{}", out.len());

        let input = vec![0.5f32; 8000];
        let mut out = Vec::new();
        Resampler::new(8000, 44100).process(&input, &mut out);
        assert!((out.len() as i64 - 44100).abs() <= 6, "{}", out.len());
        // DC passes through the filter at unity gain once it settles.
        assert!((out[40000] - 0.5).abs() < 0.01);

        let input = vec![0.5f32; 8000];
        let mut out = Vec::new();
        Resampler::new(8000, 48000).process(&input, &mut out);
        assert_eq!(out.len(), 48000);
        assert!(out[40000..].iter().all(|s| (s - 0.5).abs() < 0.01), "{}", out[40000]);
    }

    /// Level (dB) of the tone `f` in `s` at `rate`, from its correlation with a sine and a cosine.
    fn nivel_db(s: &[f32], rate: f32, f: f32) -> f32 {
        let w = 2.0 * std::f32::consts::PI * f / rate;
        let (mut a, mut b) = (0.0f64, 0.0f64);
        for (i, x) in s.iter().enumerate() {
            a += (*x * (w * i as f32).sin()) as f64;
            b += (*x * (w * i as f32).cos()) as f64;
        }
        let amp = 2.0 * (a * a + b * b).sqrt() / s.len() as f64;
        20.0 * amp.log10() as f32
    }

    #[test]
    fn the_received_voice_keeps_its_highs_at_48_khz() {
        // rc6: the 8 kHz voice played at 48 kHz, flat to 3 kHz, and the images above 4 kHz well down
        for (f, minimo) in [(500.0, -0.3), (1000.0, -0.3), (2000.0, -0.3), (2500.0, -0.5), (3000.0, -1.0), (3300.0, -3.0)] {
            let tom: Vec<f32> = (0..8000).map(|i| 0.5 * (2.0 * std::f32::consts::PI * f * i as f32 / 8000.0).sin()).collect();
            let mut out = Vec::new();
            Resampler::new(8000, 48000).process(&tom, &mut out);
            let parte = &out[6000..42000];
            let ganho = nivel_db(parte, 48000.0, f) - 20.0 * 0.5f32.log10();
            assert!(ganho >= minimo && ganho <= 0.3, "{f} Hz: {ganho:.2} dB");
            let imagem = nivel_db(parte, 48000.0, 8000.0 - f) - 20.0 * 0.5f32.log10();
            assert!(imagem < -40.0, "image of {f} Hz at {} Hz: {imagem:.1} dB", 8000.0 - f);
        }
    }

    /// Gain (dB) of the bass and treble of the microphone at 48 kHz for the tone `f`.
    fn ganho_tom(graves_db: f32, agudos_db: f32, f: f32) -> f32 {
        let mut t = Tonalidade::new(48000);
        t.acerta(graves_db, agudos_db);
        let mut s: Vec<f32> = (0..48000).map(|i| 0.25 * (2.0 * std::f32::consts::PI * f * i as f32 / 48000.0).sin()).collect();
        t.processa(&mut s);
        nivel_db(&s[12000..], 48000.0, f) - 20.0 * 0.25f32.log10()
    }

    #[test]
    fn bass_and_treble_at_zero_leave_the_sound_alone() {
        let mut t = Tonalidade::new(48000);
        t.acerta(0.0, 0.0);
        assert!(!t.activa());
        let s = Shared::default();
        assert_eq!(s.tonalidade(), (0.0, 0.0));
        s.set_tonalidade(30.0, -7.4);
        assert_eq!(s.tonalidade(), (12.0, -7.0));
        s.set_tonalidade(f32::NAN, 3.0);
        assert_eq!(s.tonalidade(), (0.0, 3.0));
        t.acerta(0.0, 3.0);
        assert!(t.activa());
        t.acerta(0.0, 0.0);
        assert!(!t.activa());
    }

    #[test]
    fn treble_raises_the_highs_and_bass_the_lows() {
        // treble +10 dB: half of it at 1.5 kHz, nearly all at 3 kHz, the lows left alone
        let a = |f| ganho_tom(0.0, 10.0, f);
        assert!(a(200.0).abs() < 0.3, "200 Hz: {:.2} dB", a(200.0));
        assert!((a(1500.0) - 5.0).abs() < 0.5, "1500 Hz: {:.2} dB", a(1500.0));
        assert!(a(3000.0) > 8.0 && a(3000.0) < 10.2, "3000 Hz: {:.2} dB", a(3000.0));
        // bass +10 dB: half of it at 300 Hz, the highs left alone
        let g = |f| ganho_tom(10.0, 0.0, f);
        assert!(g(100.0) > 8.0, "100 Hz: {:.2} dB", g(100.0));
        assert!((g(300.0) - 5.0).abs() < 0.5, "300 Hz: {:.2} dB", g(300.0));
        assert!(g(3000.0).abs() < 0.3, "3000 Hz: {:.2} dB", g(3000.0));
        // cutting is the mirror of raising
        assert!((ganho_tom(0.0, -10.0, 3000.0) + a(3000.0)).abs() < 0.3);
        assert!((ganho_tom(-10.0, 0.0, 100.0) + g(100.0)).abs() < 0.3);
    }

    #[test]
    fn gains_start_at_one_and_stay_in_range() {
        let s = Shared::default();
        assert_eq!((s.rx_volume(), s.mic_gain()), (1.0, 1.0));
        s.set_rx_volume(9.0);
        s.set_mic_gain(-1.0);
        assert_eq!((s.rx_volume(), s.mic_gain()), (MAX_GAIN, 0.0));
    }

    #[test]
    #[cfg(not(windows))]
    fn only_cards_and_servers_are_offered() {
        let all = ["default", "pipewire", "pulse", "sysdefault:CARD=CODEC", "front:CARD=PCH,DEV=0", "hdmi:CARD=HDMI,DEV=0", "dmix:CARD=PCH"];
        let kept: Vec<&str> = all.into_iter().filter(|n| worth_offering(n)).collect();
        assert_eq!(kept, ["pipewire", "pulse", "sysdefault:CARD=CODEC"]);
        assert_eq!(friendly("sysdefault:CARD=CODEC"), "CODEC");
        assert_eq!(friendly("pipewire"), "PipeWire");
    }

    fn rms(pcm: &[i16]) -> f32 {
        (pcm.iter().map(|&s| (s as f32 / 32768.0).powi(2)).sum::<f32>() / pcm.len() as f32).sqrt()
    }

    /// Speech-like: 160 ms of a tone and 80 ms of `pausa` (the samples of the pause, repeated), `n` samples.
    fn fala(amp: f32, n: usize, pausa: &[f32]) -> Vec<i16> {
        (0..n)
            .map(|i| {
                let v = if i % 1920 < 1280 { (i as f32 * 0.2).sin() * amp } else { pausa[i % pausa.len()] };
                (v * 32767.0) as i16
            })
            .collect()
    }

    /// Steady noise of about `rms` (a fixed pseudo-random sequence, flat).
    fn ruido(rms: f32, n: usize) -> Vec<f32> {
        let mut x: u32 = 12345;
        (0..n)
            .map(|_| {
                x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
                ((x >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0) * rms * 3f32.sqrt()
            })
            .collect()
    }

    /// RMS of the tone parts and of the pauses of `fala`, from `desde`.
    fn voz_e_pausas(pcm: &[i16], desde: usize) -> (f32, f32) {
        let (mut v, mut p) = (Vec::new(), Vec::new());
        for (i, &s) in pcm.iter().enumerate().skip(desde) {
            if i % 1920 < 1280 { v.push(s) } else { p.push(s) }
        }
        (rms(&v), rms(&p))
    }

    #[test]
    fn levelling_brings_quiet_and_loud_stations_closer() {
        let (mut baixo, mut alto) = (fala(0.03, 32000, &[0.0]), fala(0.6, 32000, &[0.0]));
        Nivelador::default().processa(&mut baixo);
        Nivelador::default().processa(&mut alto);
        let (rb, ra) = (voz_e_pausas(&baixo, 16000).0, voz_e_pausas(&alto, 16000).0);
        assert!(rb > 0.08 && ra < 0.2 && (ra / rb) < 2.0, "baixo {rb} alto {ra}");
    }

    #[test]
    fn levelling_never_clips() {
        // a quiet station (the gain goes up to the most), then a loud word with big peaks
        let mut pcm = fala(0.015, 32000, &[0.0]);
        pcm.extend((0..4000).map(|i| ((i as f32 * 0.05).sin() * 0.7 * 32767.0) as i16));
        let mut n = Nivelador::default();
        n.processa(&mut pcm);
        let pico = pcm.iter().map(|&s| (s as i32).abs()).max().unwrap();
        assert!(pico <= (32768.0 * Nivelador::PICO) as i32 + 1, "pico {pico}");
        // and the quiet part was still raised
        let r = voz_e_pausas(&pcm[..32000], 16000).0;
        assert!(r > 0.05, "{r}");
    }

    #[test]
    fn levelling_does_not_raise_the_noise_of_the_pauses() {
        // a station through a repeater: voice at -23 dBFS RMS, hiss at -38.4 dBFS in the pauses (1.1.0, near the
        // UHF station of the author's recording of 06/12/2026 through CQ0UARC-R); the old levelling took it as voice
        let chiado = ruido(0.012, 640);
        let entrada = fala(0.1, 48000, &chiado);
        let mut pcm = entrada.clone();
        Nivelador::default().processa(&mut pcm);
        let (v0, p0) = voz_e_pausas(&entrada, 16000);
        let (v1, p1) = voz_e_pausas(&pcm, 16000);
        let antes = 20.0 * (v0 / p0).log10();
        let depois = 20.0 * (v1 / p1).log10();
        assert!(depois > antes - 1.0, "voz/ruído {antes:.1} dB à entrada, {depois:.1} dB à saída");
        // and the voice was still levelled up towards ALVO
        assert!(v1 > v0 * 1.3, "voz {v0} -> {v1}");
    }

    /// Point 9 (1.2.0): a station whose voice is only 10 dB over its hiss (like CQ0UARC-R on 06/12/2026), with the
    /// silence between transmissions before and in the middle. Through the receive noise reduction the words come
    /// out whole and the hiss of the pauses goes down, but never to a dead silence.
    #[test]
    fn receive_noise_reduction_never_cuts_the_voice() {
        const T: usize = 14_400; // 300 ms at 48 kHz: a word, then a pause
        let parte = |inicio: usize, n: usize| -> Vec<f32> {
            let chiado = ruido(0.0316, inicio + n); // -30 dBFS
            (inicio..inicio + n)
                .map(|i| {
                    let t = i as f32 / 48_000.0;
                    let f0 = 140.0 + 10.0 * (std::f32::consts::TAU * 5.0 * t).sin();
                    let voz: f32 = (1..=10).map(|h| (std::f32::consts::TAU * f0 * h as f32 * t).sin() / h as f32).sum();
                    chiado[i] + if (i / T) % 2 == 0 { voz * 0.1 } else { 0.0 } // words at about -20 dBFS
                })
                .collect()
        };
        let mut entrada = vec![0.0f32; 24_000];
        entrada.extend(parte(0, 20 * T));
        entrada.extend(vec![0.0f32; 24_000]);
        let depois_do_silencio = entrada.len();
        entrada.extend(parte(0, 10 * T));
        entrada.extend(vec![0.0f32; 960]); // so the last pause also comes out
        let (mut saida, mut so_rnnoise) = (Vec::new(), Vec::new());
        Ruido::recepcao().processa(&entrada, &mut saida);
        Ruido::new().processa(&entrada, &mut so_rnnoise);
        let rms = |x: &[f32]| (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt();
        // what came in from `a` to `b`, and what went out for it (RNNoise gives it 480 samples later)
        let db = |s: &[f32], a: usize, b: usize| 20.0 * (rms(&s[a + 480..b + 480]) / rms(&entrada[a..b])).log10();
        let (mut pior, mut pior_rnnoise) = (0.0f32, 0.0f32);
        // from the third word of the first transmission; from the first word after the silence
        for (inicio, palavras) in [(24_000, 2..10), (depois_do_silencio, 0..5)] {
            for k in palavras {
                let palavra = inicio + 2 * k * T;
                let pausa = palavra + T;
                let (v, p) = (db(&saida, palavra + 2_880, pausa - 2_880), db(&saida, pausa + 9_600, pausa + T));
                pior_rnnoise = pior_rnnoise.min(db(&so_rnnoise, palavra + 2_880, pausa - 2_880));
                pior = pior.min(v);
                assert!(v > -3.0, "palavra {k}: {v:.1} dB");
                assert!(p < -6.0 && p > -15.0, "pausa {k}: {p:.1} dB");
            }
        }
        // RNNoise alone takes more off these words (what the author heard; on the real recording, 21 dB)
        assert!(pior > pior_rnnoise + 3.0, "pior palavra {pior:.1} dB; só com o RNNoise {pior_rnnoise:.1} dB");
    }

    #[test]
    fn noise_reduction_keeps_frame_count() {
        let mut r = Ruido::new();
        let mut saida = Vec::new();
        r.processa(&vec![0.01f32; 1000], &mut saida);
        assert_eq!(saida.len(), 960);
        r.processa(&vec![0.01f32; 440], &mut saida);
        assert_eq!(saida.len(), 1440);
    }

    #[test]
    fn wav_recording_has_a_right_header() {
        let p = std::env::temp_dir().join(format!("llink-teste-{}.wav", std::process::id()));
        let s = Shared::default();
        s.grava_inicia(&p).unwrap();
        s.play(&tons(&[(1000.0, 500)]));
        s.grava(&vec![0i16; 800]);
        let (caminho, duracao) = s.grava_para().unwrap().unwrap();
        let b = std::fs::read(&caminho).unwrap();
        assert_eq!(&b[..4], b"RIFF");
        assert_eq!(u32::from_le_bytes([b[40], b[41], b[42], b[43]]), 4800 * 2);
        assert_eq!(b.len(), 44 + 9600);
        assert_eq!(duracao, Duration::from_millis(600));
        let _ = std::fs::remove_file(caminho);
    }
    #[test]
    fn a_short_tone_plays_at_once_and_is_not_recorded() {
        let p = std::env::temp_dir().join(format!("llink-tom-{}.wav", std::process::id()));
        let s = Shared::default();
        s.grava_inicia(&p).unwrap();
        s.toca(&tons(&[(880.0, 80)]));
        assert_eq!(s.queued(), PREBUFFER);
        assert!(s.tom.load(Ordering::Relaxed));
        s.play(&[0i16; 160]);
        assert!(!s.tom.load(Ordering::Relaxed));
        let (caminho, duracao) = s.grava_para().unwrap().unwrap();
        assert_eq!(duracao, Duration::from_millis(20));
        let _ = std::fs::remove_file(caminho);
    }

    #[test]
    fn a_sound_server_is_opened_at_48_khz() {
        use cpal::SupportedBufferSize::Unknown;
        let r = |ch, min, max, f| SupportedStreamConfigRange::new(ch, SampleRate(min), SampleRate(max), Unknown, f);
        // PipeWire and PulseAudio through ALSA: any rate (what the author's PC gave: 8000 was taken)
        let (c, _) = pick(vec![r(1, 1, 384000, SampleFormat::I16), r(2, 1, 384000, SampleFormat::F32)]).unwrap();
        assert_eq!(c.sample_rate.0, 48000);
        // a card that only has 44.1 kHz and 8 kHz: 8 kHz, no resampling
        let (c, _) = pick(vec![r(2, 44100, 44100, SampleFormat::I16), r(1, 8000, 8000, SampleFormat::I16)]).unwrap();
        assert_eq!(c.sample_rate.0, 8000);
        // only 44.1 kHz
        let (c, _) = pick(vec![r(2, 44100, 44100, SampleFormat::I16)]).unwrap();
        assert_eq!(c.sample_rate.0, 44100);
    }

    #[test]
    fn the_microphone_limiter_never_clips_and_leaves_normal_voice_alone() {
        let seno = |amp: f32, n: usize| -> Vec<f32> { (0..n).map(|i| (i as f32 * 0.3).sin() * amp).collect() };
        // 250 % of a loud voice: peaks at 1.8
        let mut alto = seno(1.8, 8000);
        let mut l = Limitador::new();
        l.processa(&mut alto);
        let pico = alto.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(pico <= Limitador::PICO + 1e-4, "pico {pico}");
        // a normal voice (peaks at 0.5) after the loud one: back to ×1 within a second
        let mut normal = seno(0.5, 16000);
        l.processa(&mut normal);
        let pico = normal[8000..].iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!((pico - 0.5).abs() < 0.01, "pico {pico}");
        // and a normal voice on its own is not touched
        let mut so = seno(0.5, 8000);
        Limitador::new().processa(&mut so);
        assert!(so.iter().zip(seno(0.5, 8000)).all(|(a, b)| (a - b).abs() < 1e-6));
    }

    /// The receive path on a real recording, to hear and measure what the noise reduction does: an 8 kHz WAV
    /// (LLINK_WAV) goes up to 48 kHz, through RNNoise and back to 8 kHz (LLINK_SAIDA), like the speaker's path.
    #[test]
    #[ignore]
    fn noise_reduction_on_a_recording() {
        let entrada = std::env::var("LLINK_WAV").expect("LLINK_WAV");
        let saida = std::env::var("LLINK_SAIDA").expect("LLINK_SAIDA");
        let b = std::fs::read(&entrada).unwrap();
        let pcm: Vec<f32> = b[44..].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0).collect();
        // LLINK_SO_RNNOISE: RNNoise alone, as until 1.1.0, to compare
        let r = if std::env::var_os("LLINK_SO_RNNOISE").is_some() { Ruido::new() } else { Ruido::recepcao() };
        let (mut sobe, mut desce, mut r) = (Resampler::new(RATE, RATE_RUIDO), Resampler::new(RATE_RUIDO, RATE), r);
        let (mut alto, mut limpo, mut fim) = (Vec::new(), Vec::new(), Vec::new());
        sobe.process(&pcm, &mut alto);
        // LLINK_SEM_RUIDO: only the round trip of the resamplers, to tell their part from RNNoise's
        if std::env::var_os("LLINK_SEM_RUIDO").is_some() {
            limpo = alto.clone();
        } else {
            r.processa(&alto, &mut limpo);
        }
        desce.process(&limpo, &mut fim);
        let mut out = cabecalho_wav(fim.len() as u32);
        out.extend(fim.iter().flat_map(|s| ((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()));
        std::fs::write(&saida, out).unwrap();
    }

    /// The samples of a 16-bit mono WAV, wherever its "data" chunk is.
    fn amostras_wav(b: &[u8]) -> Vec<f32> {
        let mut i = 12;
        while i + 8 <= b.len() {
            let n = u32::from_le_bytes([b[i + 4], b[i + 5], b[i + 6], b[i + 7]]) as usize;
            if &b[i..i + 4] == b"data" {
                let fim = (i + 8 + n).min(b.len());
                return b[i + 8..fim].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0).collect();
            }
            i += 8 + n + (n & 1);
        }
        panic!("WAV sem dados");
    }

    /// The microphone's path of open() on a 48 kHz mono WAV (LogBeamLink 1.1.0, to tell a muffled microphone from
    /// the program): noise reduction (unless LLINK_SEM_RUIDO), down to 8 kHz, limiter, and GSM there and back as the
    /// other station hears it. The result, at 8 kHz, to LLINK_SAIDA.
    #[test]
    #[ignore]
    fn microphone_path_on_a_recording() {
        let entrada = std::env::var("LLINK_WAV").expect("LLINK_WAV");
        let saida = std::env::var("LLINK_SAIDA").expect("LLINK_SAIDA");
        let pcm = amostras_wav(&std::fs::read(&entrada).unwrap());
        let mut limpo = Vec::new();
        if std::env::var_os("LLINK_SEM_RUIDO").is_some() {
            limpo = pcm;
        } else {
            Ruido::new().processa(&pcm, &mut limpo);
        }
        let mut baixo = Vec::new();
        Resampler::new(RATE_RUIDO, RATE).process(&limpo, &mut baixo);
        Limitador::new().processa(&mut baixo);
        let a8k: Vec<i16> = baixo.iter().map(|s| (s.clamp(-1.0, 1.0) * 32767.0) as i16).collect();
        let (mut enc, mut dec) = (crate::gsm::Gsm::new(), crate::gsm::Gsm::new());
        let mut fim = Vec::new();
        for q in a8k.chunks_exact(crate::gsm::FRAME_SAMPLES) {
            let quadro = enc.encode(q.try_into().unwrap());
            fim.extend(dec.decode(&quadro).unwrap());
        }
        let mut out = cabecalho_wav(fim.len() as u32);
        out.extend(fim.iter().flat_map(|s| s.to_le_bytes()));
        std::fs::write(&saida, out).unwrap();
    }
}
