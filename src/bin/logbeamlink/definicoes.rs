// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! The Settings window, in tabs: the station (callsign, password, name, location, info text, band and mode of the
//! exported ADIF file), the Internet connection (direct, the fastest public proxy, or a proxy of the user's choice)
//! and incoming calls, the sound (devices, volume, gain, noise reduction, levelling, tones), how to transmit (hold,
//! toggle, VOX), the alarms and the refusal list, and the system (notifications on or off, the version check when
//! the program opens, the network test). Saving writes the file it is given (readable only by the user:
//! ~/.config/logbeamlink/config.toml; the demonstration's own file in the temporary folder, so that a demonstration
//! never changes the real settings, 1.1.0) and calls `guardado`.

use crate::textos::{t, tf};
use echolink::audio::{self, Shared};
use echolink::config::{self, Config, ModoPtt};
use echolink::rede::Resultado;
use gtk::glib;
use gtk::prelude::*;
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

thread_local! {
    /// The tab the window opens on (the demonstration, for the pictures).
    pub static SEPARADOR: Cell<u32> = const { Cell::new(0) };
    /// The network test started as the window opens (the demonstration, for the pictures).
    pub static TESTAR_REDE: Cell<bool> = const { Cell::new(false) };
}

fn rotulo(texto: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(texto));
    l.set_xalign(1.0);
    l
}

fn nota(texto: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(texto));
    l.set_xalign(0.0);
    l.set_wrap(true);
    l.set_max_width_chars(64);
    // wide enough that GTK does not size the window for a narrow, very tall text
    l.set_width_chars(48);
    l.add_css_class("dim-label");
    l.add_css_class("nota");
    l
}

fn campo(texto: &str) -> gtk::Entry {
    let e = gtk::Entry::new();
    e.set_text(texto);
    e.set_hexpand(true);
    e
}

fn segredo(texto: &str) -> gtk::PasswordEntry {
    let e = gtk::PasswordEntry::new();
    e.set_text(texto);
    e.set_show_peek_icon(true);
    e.set_hexpand(true);
    e
}

/// A switch with its text on the right (the long texts do not widen the column of names).
fn com_texto(s: &gtk::Switch, texto: &str) -> gtk::Box {
    let b = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let l = gtk::Label::new(Some(texto));
    l.set_xalign(0.0);
    l.set_wrap(true);
    b.append(s);
    b.append(&l);
    b
}

fn interruptor(sim: bool) -> gtk::Switch {
    gtk::Switch::builder().active(sim).halign(gtk::Align::Start).valign(gtk::Align::Center).build()
}

fn grelha() -> gtk::Grid {
    let g = gtk::Grid::new();
    g.set_column_spacing(12);
    g.set_row_spacing(8);
    g.set_margin_top(14);
    g.set_margin_bottom(14);
    g.set_margin_start(14);
    g.set_margin_end(14);
    g
}

/// A text of several lines (info text, lists), in a frame.
fn texto_longo(texto: &str, altura: i32) -> (gtk::Frame, gtk::TextView) {
    let v = gtk::TextView::builder().wrap_mode(gtk::WrapMode::WordChar).left_margin(6).right_margin(6).top_margin(4).bottom_margin(4).build();
    v.buffer().set_text(texto);
    let rolo = gtk::ScrolledWindow::builder().child(&v).min_content_height(altura).hscrollbar_policy(gtk::PolicyType::Never).build();
    let f = gtk::Frame::new(None);
    f.set_child(Some(&rolo));
    f.set_hexpand(true);
    (f, v)
}

fn le_texto(v: &gtk::TextView) -> String {
    let b = v.buffer();
    b.text(&b.start_iter(), &b.end_iter(), false).to_string()
}

/// One callsign or code per line (or separated by commas or spaces), upper case, each once.
pub fn le_lista(texto: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for x in texto.split(|c: char| c == ',' || c == ';' || c.is_whitespace()).map(|x| x.trim().to_uppercase()) {
        if !x.is_empty() && !v.contains(&x) {
            v.push(x);
        }
    }
    v
}

/// The device names offered, with the one in the settings kept even if it is unplugged now.
fn com_actual(mut nomes: Vec<String>, actual: &Option<String>) -> Vec<String> {
    if let Some(a) = actual
        && !nomes.contains(a)
    {
        nomes.push(a.clone());
    }
    nomes
}

fn escolha_som(nomes: &[String], actual: &Option<String>) -> gtk::DropDown {
    let mut textos: Vec<String> = vec![t("s_default_dev").to_string()];
    textos.extend(nomes.iter().map(|n| audio::friendly(n)));
    let refs: Vec<&str> = textos.iter().map(String::as_str).collect();
    let d = gtk::DropDown::from_strings(&refs);
    let i = actual.as_ref().and_then(|a| nomes.iter().position(|n| n == a)).map(|i| i + 1).unwrap_or(0);
    d.set_selected(i as u32);
    d.set_hexpand(true);
    d
}

/// A list to choose from, with "—" (nothing) first; the value in the settings kept even if it is not in the list.
fn escolha(opcoes: &[&str], actual: &str) -> (gtk::DropDown, Vec<String>) {
    let mut v: Vec<String> = vec![String::new()];
    v.extend(opcoes.iter().map(|s| s.to_string()));
    if !actual.is_empty() && !v.iter().any(|x| x.eq_ignore_ascii_case(actual)) {
        v.push(actual.to_string());
    }
    let textos: Vec<&str> = v.iter().map(|s| if s.is_empty() { "—" } else { s.as_str() }).collect();
    let d = gtk::DropDown::from_strings(&textos);
    d.set_selected(v.iter().position(|x| x.eq_ignore_ascii_case(actual)).unwrap_or(0) as u32);
    d.set_halign(gtk::Align::Start);
    (d, v)
}

fn escala(valor: f32) -> gtk::Scale {
    let s = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, audio::MAX_GAIN as f64, 0.05);
    s.set_value(valor as f64);
    s.set_hexpand(true);
    s.set_draw_value(true);
    s.set_value_pos(gtk::PositionType::Right);
    s.add_mark(1.0, gtk::PositionType::Bottom, None);
    s.set_format_value_func(|_, v| format!("{:.0} %", v * 100.0));
    s
}

/// Bass or treble of the microphone (rc7): whole dB from -12 to +12, 0 marked.
fn escala_db(valor: f32) -> gtk::Scale {
    let m = audio::MAX_TOM_DB as f64;
    let s = gtk::Scale::with_range(gtk::Orientation::Horizontal, -m, m, 1.0);
    s.set_round_digits(0);
    s.set_value(valor as f64);
    s.set_hexpand(true);
    s.set_draw_value(true);
    s.set_value_pos(gtk::PositionType::Right);
    s.add_mark(0.0, gtk::PositionType::Bottom, None);
    s.set_format_value_func(|_, v| if v.round() == 0.0 { "0 dB".to_string() } else { format!("{:+.0} dB", v.round()) });
    s
}

/// The bands offered for the exported ADIF file (ADIF names).
const BANDAS: &[&str] = &["2m", "70cm", "6m", "4m", "10m", "1.25m", "23cm", "12m", "15m", "17m", "20m", "40m", "80m"];
const MODOS: &[&str] = &["FM", "SSB", "AM"];

fn separador(nb: &gtk::Notebook, titulo: &str, conteudo: &impl IsA<gtk::Widget>) {
    nb.append_page(conteudo, Some(&gtk::Label::new(Some(titulo))));
}

/// Opens the window. `primeira`: the first time (no settings yet), with a welcome line. `som`: the running sound,
/// for the microphone level next to the VOX threshold. `ficheiro`: where «Guardar» writes.
pub fn abre(
    pai: &gtk::ApplicationWindow,
    actual: Config,
    primeira: bool,
    som: Option<Arc<Shared>>,
    ficheiro: PathBuf,
    guardado: impl Fn() + 'static,
) {
    // the program is connected directly: its UDP ports are not free for the network test
    let directo_a_correr = som.is_some() && actual.proxy.is_none();
    let janela = gtk::Window::builder().title(t("s_title")).transient_for(pai).modal(true).default_width(640).resizable(false).build();
    let caixa = gtk::Box::new(gtk::Orientation::Vertical, 10);
    caixa.set_margin_top(14);
    caixa.set_margin_bottom(14);
    caixa.set_margin_start(14);
    caixa.set_margin_end(14);
    if primeira {
        let boas = gtk::Label::new(Some(t("s_first")));
        boas.set_xalign(0.0);
        boas.set_wrap(true);
        caixa.append(&boas);
    }
    let nb = gtk::Notebook::new();
    caixa.append(&nb);

    // Station
    let g = grelha();
    let indicativo = campo(&actual.callsign);
    let password = segredo(&actual.password);
    let nome = campo(&actual.name);
    let local = campo(&actual.location);
    local.set_max_length(27);
    let (info_f, info) = texto_longo(&actual.info_texto, 70);
    g.attach(&rotulo(t("s_call")), 0, 0, 1, 1);
    g.attach(&indicativo, 1, 0, 1, 1);
    g.attach(&nota(t("s_call_hint")), 1, 1, 1, 1);
    g.attach(&rotulo(t("s_password")), 0, 2, 1, 1);
    g.attach(&password, 1, 2, 1, 1);
    g.attach(&rotulo(t("s_name")), 0, 3, 1, 1);
    g.attach(&nome, 1, 3, 1, 1);
    g.attach(&rotulo(t("s_place")), 0, 4, 1, 1);
    g.attach(&local, 1, 4, 1, 1);
    let r_info = rotulo(t("s_info"));
    r_info.set_valign(gtk::Align::Start);
    g.attach(&r_info, 0, 5, 1, 1);
    g.attach(&info_f, 1, 5, 1, 1);
    g.attach(&nota(t("s_info_hint")), 1, 6, 1, 1);
    // band and mode of the exported ADIF file (optional)
    let (banda, bandas) = escolha(BANDAS, &actual.adif_banda);
    let (modo_adif, modos) = escolha(MODOS, &actual.adif_modo);
    g.attach(&rotulo(t("s_adif_band")), 0, 7, 1, 1);
    g.attach(&banda, 1, 7, 1, 1);
    g.attach(&rotulo(t("s_adif_mode")), 0, 8, 1, 1);
    g.attach(&modo_adif, 1, 8, 1, 1);
    g.attach(&nota(t("s_adif_hint")), 1, 9, 1, 1);
    separador(&nb, t("s_station"), &g);

    // Internet connection
    let g = grelha();
    let modo = gtk::DropDown::from_strings(&[t("s_direct"), t("s_proxy_auto"), t("s_proxy_fixed")]);
    modo.set_hexpand(true);
    let proxy_actual = actual.proxy.clone().unwrap_or_default();
    let fixo = !proxy_actual.is_empty() && !proxy_actual.eq_ignore_ascii_case("auto") && !proxy_actual.eq_ignore_ascii_case("none");
    modo.set_selected(if fixo { 2 } else if proxy_actual.eq_ignore_ascii_case("auto") { 1 } else { 0 });
    let proxy = campo(if fixo { proxy_actual.as_str() } else { "" });
    let proxy_pw = segredo(&actual.proxy_password.clone().unwrap_or_default());
    let acerta_proxy = {
        let (proxy, proxy_pw) = (proxy.clone(), proxy_pw.clone());
        move |m: &gtk::DropDown| {
            let f = m.selected() == 2;
            proxy.set_sensitive(f);
            proxy_pw.set_sensitive(f);
        }
    };
    acerta_proxy(&modo);
    modo.connect_selected_notify(acerta_proxy);
    let entrada = interruptor(actual.accept_incoming);
    g.attach(&modo, 0, 0, 2, 1);
    g.attach(&nota(t("s_proxy_hint")), 0, 1, 2, 1);
    g.attach(&rotulo(t("s_proxy_host")), 0, 2, 1, 1);
    g.attach(&proxy, 1, 2, 1, 1);
    g.attach(&rotulo(t("s_proxy_pw")), 0, 3, 1, 1);
    g.attach(&proxy_pw, 1, 3, 1, 1);
    g.attach(&com_texto(&entrada, t("s_incoming")), 1, 4, 1, 1);
    separador(&nb, t("s_connection"), &g);

    // Sound
    let g = grelha();
    let (ins, outs) = audio::devices();
    let ins = com_actual(ins, &actual.audio.input);
    let outs = com_actual(outs, &actual.audio.output);
    let mic = escolha_som(&ins, &actual.audio.input);
    let alti = escolha_som(&outs, &actual.audio.output);
    let volume = escala(actual.audio.rx_volume);
    let ganho = escala(actual.audio.mic_gain);
    let graves = escala_db(actual.audio.graves_db);
    let agudos = escala_db(actual.audio.agudos_db);
    let ruido = interruptor(actual.audio.reduzir_ruido);
    let nivela = interruptor(actual.audio.nivelar);
    let sons = interruptor(actual.sons);
    let fim_rx = interruptor(actual.som_fim_rx);
    g.attach(&rotulo(t("s_mic")), 0, 0, 1, 1);
    g.attach(&mic, 1, 0, 1, 1);
    g.attach(&rotulo(t("s_speaker")), 0, 1, 1, 1);
    g.attach(&alti, 1, 1, 1, 1);
    g.attach(&rotulo(t("s_volume")), 0, 2, 1, 1);
    g.attach(&volume, 1, 2, 1, 1);
    g.attach(&rotulo(t("s_gain")), 0, 3, 1, 1);
    g.attach(&ganho, 1, 3, 1, 1);
    g.attach(&rotulo(t("s_bass")), 0, 4, 1, 1);
    g.attach(&graves, 1, 4, 1, 1);
    g.attach(&rotulo(t("s_treble")), 0, 5, 1, 1);
    g.attach(&agudos, 1, 5, 1, 1);
    g.attach(&nota(t("s_tone_hint")), 1, 6, 1, 1);
    g.attach(&com_texto(&ruido, t("s_noise")), 1, 7, 1, 1);
    g.attach(&nota(t("s_noise_hint")), 1, 8, 1, 1);
    g.attach(&com_texto(&nivela, t("s_level")), 1, 9, 1, 1);
    g.attach(&nota(t("s_level_hint")), 1, 10, 1, 1);
    g.attach(&com_texto(&sons, t("s_tones")), 1, 11, 1, 1);
    g.attach(&com_texto(&fim_rx, t("s_end_tone")), 1, 12, 1, 1);
    separador(&nb, t("s_sound"), &g);

    // Transmitting
    let g = grelha();
    let ptt = gtk::DropDown::from_strings(&[t("s_ptt_hold"), t("s_ptt_toggle"), t("s_ptt_vox")]);
    ptt.set_hexpand(true);
    ptt.set_selected(match actual.ptt.modo {
        ModoPtt::Manter => 0,
        ModoPtt::Tocar => 1,
        ModoPtt::Vox => 2,
    });
    let vox = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.02, 0.6, 0.01);
    vox.set_value(actual.ptt.vox_nivel as f64);
    vox.set_hexpand(true);
    vox.set_draw_value(true);
    vox.set_value_pos(gtk::PositionType::Right);
    vox.set_format_value_func(|_, v| format!("{:.0} %", v * 100.0));
    let nivel = gtk::LevelBar::for_interval(0.0, 1.0);
    nivel.set_mode(gtk::LevelBarMode::Continuous);
    nivel.set_hexpand(true);
    nivel.set_tooltip_text(Some(t("s_vox_meter")));
    let espera = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.3, 3.0, 0.1);
    espera.set_value(actual.ptt.vox_espera_ms as f64 / 1000.0);
    espera.set_hexpand(true);
    espera.set_draw_value(true);
    espera.set_value_pos(gtk::PositionType::Right);
    espera.set_format_value_func(|_, v| {
        let s = format!("{v:.1}");
        tf("s_seconds", &[("s", &if crate::textos::lingua() == 1 { s } else { s.replace('.', ",") })])
    });
    let acerta_vox = {
        let (vox, espera, nivel) = (vox.clone(), espera.clone(), nivel.clone());
        move |m: &gtk::DropDown| {
            let v = m.selected() == 2;
            vox.set_sensitive(v);
            espera.set_sensitive(v);
            nivel.set_sensitive(v);
        }
    };
    acerta_vox(&ptt);
    ptt.connect_selected_notify(acerta_vox);
    g.attach(&rotulo(t("s_ptt")), 0, 0, 1, 1);
    g.attach(&ptt, 1, 0, 1, 1);
    g.attach(&nota(t("s_ptt_hint")), 1, 1, 1, 1);
    g.attach(&rotulo(t("s_vox_level")), 0, 2, 1, 1);
    g.attach(&vox, 1, 2, 1, 1);
    g.attach(&rotulo(t("s_vox_mic")), 0, 3, 1, 1);
    g.attach(&nivel, 1, 3, 1, 1);
    g.attach(&rotulo(t("s_vox_hang")), 0, 4, 1, 1);
    g.attach(&espera, 1, 4, 1, 1);
    g.attach(&nota(t("s_vox_hint")), 1, 5, 1, 1);
    separador(&nb, t("s_tx"), &g);
    // the microphone level, live, next to the threshold
    if let Some(som) = som {
        let (nivel, janela) = (nivel.downgrade(), janela.downgrade());
        glib::timeout_add_local(Duration::from_millis(80), move || {
            let (Some(n), Some(_)) = (nivel.upgrade(), janela.upgrade()) else { return glib::ControlFlow::Break };
            let v = som.mic_level.load(Ordering::Relaxed) as f64 / 1000.0;
            n.set_value(v.max(n.value() * 0.8));
            glib::ControlFlow::Continue
        });
    }

    // Alarms and refusal
    let g = grelha();
    let (alarmes_f, alarmes) = texto_longo(&actual.alarmes.join("\n"), 90);
    let (recusa_f, recusa) = texto_longo(&actual.recusa.join("\n"), 90);
    let r1 = rotulo(t("s_alarms"));
    r1.set_valign(gtk::Align::Start);
    g.attach(&r1, 0, 0, 1, 1);
    g.attach(&alarmes_f, 1, 0, 1, 1);
    g.attach(&nota(t("s_alarms_hint")), 1, 1, 1, 1);
    let r2 = rotulo(t("s_refuse"));
    r2.set_valign(gtk::Align::Start);
    g.attach(&r2, 0, 2, 1, 1);
    g.attach(&recusa_f, 1, 2, 1, 1);
    g.attach(&nota(t("s_refuse_hint")), 1, 3, 1, 1);
    separador(&nb, t("s_lists"), &g);

    // System: the notifications and the version check
    let g = grelha();
    let notificacoes = interruptor(actual.notificacoes);
    let versoes = interruptor(actual.procurar_versoes);
    g.attach(&com_texto(&notificacoes, t("s_notify")), 0, 0, 1, 1);
    g.attach(&nota(t("s_notify_hint")), 0, 1, 1, 1);
    g.attach(&com_texto(&versoes, t("s_updates")), 0, 2, 1, 1);
    g.attach(&nota(t("s_updates_hint")), 0, 3, 1, 1);
    // the network test: the result here; the direct connection blocked, the automatic proxy is chosen in the
    // Internet connection tab
    let b_rede = gtk::Button::with_label(t("s_net_button"));
    b_rede.set_halign(gtk::Align::Start);
    b_rede.set_margin_top(6);
    let r_rede = gtk::Label::new(None);
    r_rede.set_xalign(0.0);
    r_rede.set_wrap(true);
    r_rede.set_max_width_chars(64);
    r_rede.set_width_chars(48);
    r_rede.set_visible(false);
    g.attach(&b_rede, 0, 4, 1, 1);
    g.attach(&nota(t("s_net_hint")), 0, 5, 1, 1);
    g.attach(&r_rede, 0, 6, 1, 1);
    // asked for at the next opening (this program's direct connection holds the ports), and the result seen here
    let testar_ao_abrir = Rc::new(Cell::new(false));
    let rede_vista = Rc::new(Cell::new(0u64));
    {
        let (modo, testar_ao_abrir, rede_vista) = (modo.clone(), testar_ao_abrir.clone(), rede_vista.clone());
        b_rede.connect_clicked(move |b| {
            b.set_sensitive(false);
            r_rede.set_text(t("nt_testing"));
            r_rede.set_visible(true);
            let rx = crate::teste_rede::em_fundo();
            let (b, r_rede, modo, testar_ao_abrir, rede_vista) = (b.clone(), r_rede.clone(), modo.clone(), testar_ao_abrir.clone(), rede_vista.clone());
            glib::timeout_add_local(Duration::from_millis(200), move || {
                let r = match rx.try_recv() {
                    Ok(r) => r,
                    Err(std::sync::mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
                    Err(_) => {
                        b.set_sensitive(true);
                        return glib::ControlFlow::Break;
                    }
                };
                b.set_sensitive(true);
                let mut texto = crate::teste_rede::texto(r.resultado);
                match r.resultado {
                    Resultado::Bloqueado { .. } if modo.selected() == 0 => {
                        modo.set_selected(1);
                        texto = format!("{texto} {}", t("nt_proxy_chosen"));
                    }
                    Resultado::Directo if modo.selected() != 0 => texto = format!("{texto} {}", t("nt_direct_possible")),
                    Resultado::Ocupadas if directo_a_correr => {
                        texto = t("nt_busy_self").to_string();
                        testar_ao_abrir.set(true);
                    }
                    _ => {}
                }
                if r.resultado.conclusivo() {
                    rede_vista.set(r.quando);
                }
                r_rede.set_text(&texto);
                glib::ControlFlow::Break
            });
        });
    }
    if TESTAR_REDE.with(Cell::get) {
        b_rede.emit_clicked();
    }
    separador(&nb, t("s_system"), &g);

    nb.set_current_page(Some(SEPARADOR.with(Cell::get)));
    if !primeira {
        caixa.append(&nota(t("s_restart_note")));
    }
    let erro = gtk::Label::new(None);
    erro.set_xalign(0.0);
    erro.set_wrap(true);
    erro.add_css_class("error");
    erro.set_visible(false);
    caixa.append(&erro);

    let botoes = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    botoes.set_halign(gtk::Align::End);
    botoes.set_margin_top(6);
    let cancelar = gtk::Button::with_label(t("s_cancel"));
    let guardar = gtk::Button::with_label(t("s_save"));
    guardar.add_css_class("suggested-action");
    botoes.append(&cancelar);
    botoes.append(&guardar);
    caixa.append(&botoes);
    janela.set_child(Some(&caixa));
    janela.set_default_widget(Some(&guardar));

    {
        let janela = janela.clone();
        cancelar.connect_clicked(move |_| janela.close());
    }
    {
        let (janela, nb) = (janela.clone(), nb.clone());
        guardar.connect_clicked(move |_| {
            let mut c = actual.clone();
            c.callsign = indicativo.text().trim().to_uppercase();
            c.password = password.text().to_string();
            c.name = nome.text().trim().to_string();
            c.location = local.text().trim().chars().take(27).collect();
            c.info_texto = le_texto(&info).trim().to_string();
            let falha = |texto: &str, pagina: u32| {
                erro.set_text(texto);
                erro.set_visible(true);
                nb.set_current_page(Some(pagina));
            };
            if c.callsign.is_empty() {
                return falha(t("v_call"), 0);
            }
            if c.password.is_empty() {
                return falha(t("v_password"), 0);
            }
            let host = proxy.text().trim().to_string();
            c.proxy = match modo.selected() {
                0 => None,
                1 => Some("auto".into()),
                _ => {
                    if host.is_empty() {
                        return falha(t("v_proxy"), 1);
                    }
                    Some(host)
                }
            };
            let pw = proxy_pw.text().to_string();
            c.proxy_password = (modo.selected() == 2 && !pw.is_empty()).then_some(pw);
            c.accept_incoming = entrada.is_active();
            let qual = |d: &gtk::DropDown, nomes: &[String]| -> Option<String> {
                (d.selected() as usize).checked_sub(1).and_then(|i| nomes.get(i).cloned())
            };
            c.audio.input = qual(&mic, &ins);
            c.audio.output = qual(&alti, &outs);
            c.audio.rx_volume = volume.value() as f32;
            c.audio.mic_gain = ganho.value() as f32;
            c.audio.graves_db = graves.value().round() as f32;
            c.audio.agudos_db = agudos.value().round() as f32;
            c.audio.reduzir_ruido = ruido.is_active();
            c.audio.nivelar = nivela.is_active();
            c.sons = sons.is_active();
            c.som_fim_rx = fim_rx.is_active();
            c.ptt.modo = match ptt.selected() {
                1 => ModoPtt::Tocar,
                2 => ModoPtt::Vox,
                _ => ModoPtt::Manter,
            };
            c.ptt.vox_nivel = vox.value() as f32;
            c.ptt.vox_espera_ms = (espera.value() * 1000.0).round() as u32;
            c.alarmes = le_lista(&le_texto(&alarmes));
            c.recusa = le_lista(&le_texto(&recusa));
            c.adif_banda = bandas.get(banda.selected() as usize).cloned().unwrap_or_default();
            c.adif_modo = modos.get(modo_adif.selected() as usize).cloned().unwrap_or_default();
            c.notificacoes = notificacoes.is_active();
            c.procurar_versoes = versoes.is_active();
            // the test seen here is not told again when the program opens; asked for, it is done before connecting
            if rede_vista.get() > 0 {
                c.rede_vista = rede_vista.get();
            }
            if testar_ao_abrir.get() {
                c.testar_rede = true;
            }
            match config::save_to(&ficheiro, &c) {
                Ok(()) => {
                    janela.close();
                    guardado();
                }
                Err(e) => falha(&tf("v_save", &[("detail", &format!("{e:#}"))]), 0),
            }
        });
    }
    janela.present();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_one_per_line_or_with_commas() {
        assert_eq!(le_lista("ct1abc\n EA4ABC-L, xx;\n\nct1abc"), ["CT1ABC", "EA4ABC-L", "XX"]);
        assert!(le_lista(" \n ").is_empty());
    }
}
