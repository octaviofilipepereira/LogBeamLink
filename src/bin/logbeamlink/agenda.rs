// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! The agenda: nets, meetings on the air at fixed times (a node or a station, days of the week, a UTC time), with a
//! notice some minutes before and another when it starts, and a button to connect. Kept in the settings.

use crate::textos::{t, tf};
use echolink::config::Entrada;
use gtk::glib;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

const DIA: i64 = 86_400;

/// Day of the week of a time (seconds since 1970, UTC): 0 = Monday … 6 = Sunday.
pub fn dia_semana(segundos: i64) -> u8 {
    (segundos.div_euclid(DIA) + 3).rem_euclid(7) as u8
}

/// "21:05" -> minutes since midnight.
pub fn minutos(hora: &str) -> Option<i64> {
    let (h, m) = hora.trim().split_once(':')?;
    let (h, m): (i64, i64) = (h.trim().parse().ok()?, m.trim().parse().ok()?);
    ((0..24).contains(&h) && (0..60).contains(&m)).then_some(h * 60 + m)
}

/// The starts of an entry from the day before `agora` to a week after, in order.
fn inicios(e: &Entrada, agora: i64) -> Vec<i64> {
    let Some(min) = minutos(&e.hora) else { return Vec::new() };
    let hoje = agora.div_euclid(DIA);
    (hoje - 1..=hoje + 7)
        .filter(|d| e.dias.contains(&dia_semana(d * DIA)))
        .map(|d| d * DIA + min * 60)
        .collect()
}

/// The next start at or after `agora`.
pub fn proxima(e: &Entrada, agora: i64) -> Option<i64> {
    inicios(e, agora).into_iter().find(|&s| s >= agora)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aviso {
    /// It starts in this many minutes.
    Antes(u32),
    Agora,
}

/// The notices due in this minute (minutes since 1970, UTC).
pub fn avisos(entradas: &[Entrada], minuto: i64) -> Vec<(usize, Aviso)> {
    let t0 = minuto * 60;
    let mut v = Vec::new();
    for (i, e) in entradas.iter().enumerate() {
        for s in inicios(e, t0) {
            if s == t0 {
                v.push((i, Aviso::Agora));
            } else if e.aviso_min > 0 && s - i64::from(e.aviso_min) * 60 == t0 {
                v.push((i, Aviso::Antes(e.aviso_min)));
            }
        }
    }
    v
}

/// "Seg, Qua, Sex" / "Todos os dias".
pub fn dias_texto(dias: &[u8]) -> String {
    let mut d: Vec<u8> = dias.iter().copied().filter(|d| *d < 7).collect();
    d.sort();
    d.dedup();
    if d.len() == 7 {
        return t("ag_every_day").to_string();
    }
    d.iter().map(|i| t(DIAS[*i as usize])).collect::<Vec<_>>().join(", ")
}

const DIAS: [&str; 7] = ["d_0", "d_1", "d_2", "d_3", "d_4", "d_5", "d_6"];

fn utc(segundos: i64, formato: &str) -> String {
    glib::DateTime::from_unix_utc(segundos).ok().and_then(|d| d.format(formato).ok()).map(|s| s.to_string()).unwrap_or_default()
}

/// "Dom 07/12 21:00 UTC".
pub fn quando(segundos: i64) -> String {
    format!("{} {} UTC", t(DIAS[dia_semana(segundos) as usize]), utc(segundos, "%Y-%m-%d %H:%M"))
}

fn agora() -> i64 {
    glib::DateTime::now_utc().map(|d| d.to_unix()).unwrap_or(0)
}

// ---------------------------------------------------------------------------------------------------------------
// The page

pub struct Pagina {
    pub raiz: gtk::Box,
    lista: gtk::ListBox,
    vazio: gtk::Label,
    pai: gtk::ApplicationWindow,
    entradas: RefCell<Vec<Entrada>>,
    liga: Box<dyn Fn(&str)>,
    guarda: Box<dyn Fn(Vec<Entrada>)>,
}

/// The agenda page. `liga` connects to a node number or callsign; `guarda` keeps the new agenda.
pub fn pagina(
    pai: &gtk::ApplicationWindow,
    entradas: Vec<Entrada>,
    liga: impl Fn(&str) + 'static,
    guarda: impl Fn(Vec<Entrada>) + 'static,
) -> Rc<Pagina> {
    let raiz = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let topo = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let titulo = gtk::Label::new(None);
    titulo.set_markup(&format!("<b>{}</b>", glib::markup_escape_text(t("ag_title"))));
    titulo.set_xalign(0.0);
    titulo.set_hexpand(true);
    let nova = gtk::Button::with_label(&format!("＋  {}", t("ag_new")));
    nova.add_css_class("suggested-action");
    topo.append(&titulo);
    topo.append(&nova);
    raiz.append(&topo);
    let nota = gtk::Label::new(Some(t("ag_note")));
    nota.set_xalign(0.0);
    nota.set_wrap(true);
    nota.add_css_class("dim-label");
    nota.add_css_class("nota");
    raiz.append(&nota);
    let lista = gtk::ListBox::new();
    lista.set_selection_mode(gtk::SelectionMode::None);
    lista.add_css_class("boxed-list");
    let vazio = gtk::Label::new(Some(t("ag_empty")));
    vazio.set_wrap(true);
    vazio.add_css_class("dim-label");
    vazio.set_margin_top(24);
    let rolo = gtk::ScrolledWindow::builder().child(&lista).vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).build();
    raiz.append(&vazio);
    raiz.append(&rolo);
    let p = Rc::new(Pagina {
        raiz,
        lista,
        vazio,
        pai: pai.clone(),
        entradas: RefCell::new(entradas),
        liga: Box::new(liga),
        guarda: Box::new(guarda),
    });
    {
        let p2 = Rc::downgrade(&p);
        nova.connect_clicked(move |_| {
            if let Some(p) = p2.upgrade() {
                edita(&p, None);
            }
        });
    }
    refaz(&p);
    p
}

/// The entries, soonest first.
pub fn refaz(p: &Rc<Pagina>) {
    while let Some(r) = p.lista.row_at_index(0) {
        p.lista.remove(&r);
    }
    let agora = agora();
    let entradas = p.entradas.borrow().clone();
    let mut ordem: Vec<usize> = (0..entradas.len()).collect();
    ordem.sort_by_key(|&i| proxima(&entradas[i], agora).unwrap_or(i64::MAX));
    for i in ordem {
        let e = &entradas[i];
        let linha = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        linha.set_margin_top(8);
        linha.set_margin_bottom(8);
        linha.set_margin_start(10);
        linha.set_margin_end(10);
        let textos = gtk::Box::new(gtk::Orientation::Vertical, 2);
        textos.set_hexpand(true);
        let nome = gtk::Label::new(None);
        nome.set_markup(&format!("<b>{}</b>", glib::markup_escape_text(&e.nome)));
        nome.set_xalign(0.0);
        let det = gtk::Label::new(Some(&tf(
            "ag_row",
            &[
                ("target", &e.alvo),
                ("days", &dias_texto(&e.dias)),
                ("hhmm", &e.hora),
                (
                    "notice",
                    &if e.aviso_min > 0 {
                        tf("ag_notice_min", &[("min", &e.aviso_min.to_string())])
                    } else {
                        t("ag_notice_none").to_string()
                    },
                ),
            ],
        )));
        det.set_xalign(0.0);
        det.set_wrap(true);
        let prox = gtk::Label::new(Some(&match proxima(e, agora) {
            Some(s) => tf("ag_next", &[("when", &quando(s))]),
            None => t("ag_no_days").to_string(),
        }));
        prox.set_xalign(0.0);
        prox.add_css_class("dim-label");
        prox.add_css_class("nota");
        textos.append(&nome);
        textos.append(&det);
        textos.append(&prox);
        let ligar = gtk::Button::with_label(t("b_connect"));
        ligar.set_valign(gtk::Align::Center);
        let editar = gtk::Button::from_icon_name("document-edit-symbolic");
        editar.set_tooltip_text(Some(t("ag_edit")));
        editar.set_valign(gtk::Align::Center);
        let apagar = gtk::Button::from_icon_name("user-trash-symbolic");
        apagar.set_tooltip_text(Some(t("ag_delete")));
        apagar.set_valign(gtk::Align::Center);
        linha.append(&textos);
        linha.append(&ligar);
        linha.append(&editar);
        linha.append(&apagar);
        p.lista.append(&linha);
        {
            let (p, alvo) = (Rc::downgrade(p), e.alvo.clone());
            ligar.connect_clicked(move |_| {
                if let Some(p) = p.upgrade() {
                    (p.liga)(&alvo);
                }
            });
        }
        {
            let p = Rc::downgrade(p);
            editar.connect_clicked(move |_| {
                if let Some(p) = p.upgrade() {
                    edita(&p, Some(i));
                }
            });
        }
        {
            let (p, nome) = (Rc::downgrade(p), e.nome.clone());
            apagar.connect_clicked(move |_| {
                let Some(p) = p.upgrade() else { return };
                let d = gtk::AlertDialog::builder()
                    .message(tf("ag_delete_q", &[("name", &nome)]))
                    .buttons([t("s_cancel"), t("ag_delete")])
                    .cancel_button(0)
                    .default_button(0)
                    .modal(true)
                    .build();
                let p2 = Rc::downgrade(&p);
                d.choose(Some(&p.pai), None::<&gtk::gio::Cancellable>, move |r| {
                    if matches!(r, Ok(1))
                        && let Some(p) = p2.upgrade()
                    {
                        let novas = {
                            let mut v = p.entradas.borrow_mut();
                            if i < v.len() {
                                v.remove(i);
                            }
                            v.clone()
                        };
                        (p.guarda)(novas);
                        refaz(&p);
                    }
                });
            });
        }
    }
    let vazia = p.entradas.borrow().is_empty();
    p.vazio.set_visible(vazia);
    p.lista.set_visible(!vazia);
}

/// The entries of the settings (when the station starts).
pub fn poe(p: &Rc<Pagina>, v: Vec<Entrada>) {
    *p.entradas.borrow_mut() = v;
    refaz(p);
}

/// The window to add (None) or change an entry.
fn edita(p: &Rc<Pagina>, i: Option<usize>) {
    let actual = i.and_then(|i| p.entradas.borrow().get(i).cloned()).unwrap_or_else(|| Entrada {
        nome: String::new(),
        alvo: String::new(),
        dias: vec![],
        hora: String::new(),
        aviso_min: 5,
    });
    let w = gtk::Window::builder()
        .title(if i.is_some() { t("ag_edit") } else { t("ag_new") })
        .transient_for(&p.pai)
        .modal(true)
        .resizable(false)
        .default_width(460)
        .build();
    let c = gtk::Box::new(gtk::Orientation::Vertical, 10);
    c.set_margin_top(18);
    c.set_margin_bottom(18);
    c.set_margin_start(18);
    c.set_margin_end(18);
    let g = gtk::Grid::new();
    g.set_column_spacing(12);
    g.set_row_spacing(8);
    let rot = |texto: &str| {
        let l = gtk::Label::new(Some(texto));
        l.set_xalign(1.0);
        l
    };
    let nome = gtk::Entry::new();
    nome.set_text(&actual.nome);
    nome.set_hexpand(true);
    nome.set_placeholder_text(Some(t("ag_name_ph")));
    let alvo = gtk::Entry::new();
    alvo.set_text(&actual.alvo);
    alvo.set_placeholder_text(Some(t("ag_target_ph")));
    let dias = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    dias.add_css_class("linked");
    let botoes: Vec<gtk::ToggleButton> = (0..7u8)
        .map(|d| {
            let b = gtk::ToggleButton::with_label(t(DIAS[d as usize]));
            b.set_active(actual.dias.contains(&d));
            dias.append(&b);
            b
        })
        .collect();
    let hora = gtk::Entry::new();
    hora.set_text(&actual.hora);
    hora.set_placeholder_text(Some("21:00"));
    hora.set_max_length(5);
    hora.set_width_chars(6);
    hora.set_halign(gtk::Align::Start);
    let aviso = gtk::SpinButton::with_range(0.0, 60.0, 1.0);
    aviso.set_value(actual.aviso_min as f64);
    aviso.set_halign(gtk::Align::Start);
    g.attach(&rot(t("ag_name")), 0, 0, 1, 1);
    g.attach(&nome, 1, 0, 1, 1);
    g.attach(&rot(t("ag_target")), 0, 1, 1, 1);
    g.attach(&alvo, 1, 1, 1, 1);
    g.attach(&rot(t("ag_days")), 0, 2, 1, 1);
    g.attach(&dias, 1, 2, 1, 1);
    g.attach(&rot(t("ag_time")), 0, 3, 1, 1);
    g.attach(&hora, 1, 3, 1, 1);
    g.attach(&rot(t("ag_notice")), 0, 4, 1, 1);
    g.attach(&aviso, 1, 4, 1, 1);
    c.append(&g);
    let erro = gtk::Label::new(None);
    erro.set_xalign(0.0);
    erro.set_wrap(true);
    erro.add_css_class("error");
    erro.set_visible(false);
    c.append(&erro);
    let fila = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    fila.set_halign(gtk::Align::End);
    let cancelar = gtk::Button::with_label(t("s_cancel"));
    let guardar = gtk::Button::with_label(t("s_save"));
    guardar.add_css_class("suggested-action");
    fila.append(&cancelar);
    fila.append(&guardar);
    c.append(&fila);
    w.set_child(Some(&c));
    w.set_default_widget(Some(&guardar));
    {
        let w = w.clone();
        cancelar.connect_clicked(move |_| w.close());
    }
    {
        let (w, p) = (w.clone(), Rc::downgrade(p));
        guardar.connect_clicked(move |_| {
            let Some(p) = p.upgrade() else { return };
            let falha = |texto: &str| {
                erro.set_text(texto);
                erro.set_visible(true);
            };
            let e = Entrada {
                nome: nome.text().trim().to_string(),
                alvo: alvo.text().trim().to_uppercase(),
                dias: (0..7u8).filter(|d| botoes[*d as usize].is_active()).collect(),
                hora: hora.text().trim().to_string(),
                aviso_min: aviso.value() as u32,
            };
            if e.nome.is_empty() {
                return falha(t("ag_v_name"));
            }
            if e.alvo.is_empty() {
                return falha(t("ag_v_target"));
            }
            if e.dias.is_empty() {
                return falha(t("ag_v_days"));
            }
            let Some(m) = minutos(&e.hora) else { return falha(t("ag_v_time")) };
            let e = Entrada { hora: format!("{:02}:{:02}", m / 60, m % 60), ..e };
            let novas = {
                let mut v = p.entradas.borrow_mut();
                match i {
                    Some(i) if i < v.len() => v[i] = e,
                    _ => v.push(e),
                }
                v.clone()
            };
            (p.guarda)(novas);
            refaz(&p);
            w.close();
        });
    }
    w.present();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(dias: Vec<u8>, hora: &str, aviso: u32) -> Entrada {
        Entrada { nome: "Teste".into(), alvo: "9999".into(), dias, hora: hora.into(), aviso_min: aviso }
    }

    #[test]
    fn days_and_times() {
        // 30/11/2026 is a Monday; 06/12/2026 a Sunday
        let seg = 1_795_996_800;
        assert_eq!(dia_semana(seg), 0);
        assert_eq!(dia_semana(seg + 6 * DIA + 3600), 6);
        assert_eq!(minutos("21:05"), Some(21 * 60 + 5));
        assert_eq!(minutos("9:00"), Some(540));
        assert_eq!(minutos("24:00"), None);
        assert_eq!(minutos("21h"), None);
        // Sundays at 21:00 UTC: from Monday 30/11 10:00 the next one is 06/12 21:00
        let x = e(vec![6], "21:00", 5);
        assert_eq!(proxima(&x, seg + 10 * 3600), Some(seg + 6 * DIA + 21 * 3600));
    }

    #[test]
    fn notices_before_and_at_the_start() {
        let seg = 1_795_996_800;
        let x = vec![e(vec![0], "21:00", 10), e(vec![1], "21:00", 0)];
        let antes = (seg + 20 * 3600 + 50 * 60) / 60;
        assert_eq!(avisos(&x, antes), vec![(0, Aviso::Antes(10))]);
        assert_eq!(avisos(&x, (seg + 21 * 3600) / 60), vec![(0, Aviso::Agora)]);
        assert!(avisos(&x, (seg + 21 * 3600) / 60 + 1).is_empty());
        // no notice before when it is 0; at the start on Tuesday
        assert_eq!(avisos(&x, (seg + DIA + 21 * 3600) / 60), vec![(1, Aviso::Agora)]);
        assert!(avisos(&x, (seg + DIA + 20 * 3600 + 50 * 60) / 60).is_empty());
    }
}
