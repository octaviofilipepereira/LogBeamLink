// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! The map: the stations of the directory by country, as circles on the world (dark, like the display). The land
//! is Natural Earth 1:110m (public domain, data/terra.bin); each country is at the place cty.dat gives its main
//! entity. A click on a circle shows the stations of that country; the tooltip says how many there are.
//! Zoom (author, 02/12/2026): the mouse wheel and a touchpad pinch zoom where the pointer is, up to 8×; a drag moves
//! the map; a double click or a button shows the whole map again. The circles keep their size, so they draw apart.

use crate::paises;
use crate::textos::{t, tf};
use gtk::cairo;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::OnceLock;

const TERRA: &[u8] = include_bytes!("../../../data/terra.bin");
/// The latitudes shown (Antarctica and the far north are left out).
const LAT_MAX: f64 = 84.0;
const LAT_MIN: f64 = -58.0;
/// The map in degrees: x from 0 (180° W) to 360, y from 0 (LAT_MAX) to the height.
const LARGURA: f64 = 360.0;
const ALTURA: f64 = LAT_MAX - LAT_MIN;
/// The closest zoom; the step of a wheel notch and of a button.
const ZOOM_MAX: f64 = 8.0;
const PASSO_RODA: f64 = 1.25;
const PASSO_BOTAO: f64 = 1.5;
/// A press that moves more than this (pixels) is a drag, not a click.
const ARRASTO_MIN: f64 = 4.0;

/// The rings of land, (longitude, latitude) in degrees.
fn terra() -> &'static Vec<Vec<(f32, f32)>> {
    static T: OnceLock<Vec<Vec<(f32, f32)>>> = OnceLock::new();
    T.get_or_init(|| {
        let mut v = Vec::new();
        let mut i = 0;
        let le = |i: usize| i16::from_le_bytes([TERRA[i], TERRA[i + 1]]);
        while i + 2 <= TERRA.len() {
            let n = u16::from_le_bytes([TERRA[i], TERRA[i + 1]]) as usize;
            i += 2;
            if i + n * 4 > TERRA.len() {
                break;
            }
            v.push((0..n).map(|k| (le(i + k * 4) as f32 / 10.0, le(i + k * 4 + 2) as f32 / 10.0)).collect());
            i += n * 4;
        }
        v
    })
}

/// A country on the map.
#[derive(Clone, Debug)]
pub struct Bolha {
    pub codigo: &'static str,
    pub n: usize,
    pub lat: f32,
    pub lon: f32,
    /// There is a QSO with this country in the history.
    pub contactado: bool,
}

struct Dados {
    bolhas: Vec<Bolha>,
    /// The station's own country, and the country of the station it is connected to.
    meu: Option<&'static str>,
    ligado: Option<&'static str>,
    /// 1 = the whole map.
    zoom: f64,
    /// The map point at the centre of the area (map degrees).
    centro: (f64, f64),
    /// Where the pointer is, for the wheel.
    ponteiro: (f64, f64),
    /// The centre when a drag began; whether the press became a drag (then it is not a click).
    arrasto: Option<(f64, f64)>,
    arrastou: bool,
    /// The zoom when a pinch began.
    zoom_pinca: f64,
}

impl Default for Dados {
    fn default() -> Self {
        Dados {
            bolhas: Vec::new(),
            meu: None,
            ligado: None,
            zoom: 1.0,
            centro: (LARGURA / 2.0, ALTURA / 2.0),
            ponteiro: (0.0, 0.0),
            arrasto: None,
            arrastou: false,
            zoom_pinca: 1.0,
        }
    }
}

#[derive(Clone)]
pub struct Mapa {
    /// The map with its zoom buttons, to place in the window.
    pub raiz: gtk::Overlay,
    area: gtk::DrawingArea,
    dados: Rc<RefCell<Dados>>,
}

/// The scale of the whole map in an area of w×h, keeping the proportions (pixels per degree).
fn base(w: f64, h: f64) -> f64 {
    (w / LARGURA).min(h / ALTURA)
}

/// The centre kept on the map: the middle of the area always shows the map, and beyond its edges there is only the
/// dark sea (so the place under the pointer stays there while zooming, even near the edges: Europe is close to the
/// top). The whole map is always in the middle.
fn prende(centro: (f64, f64), zoom: f64) -> (f64, f64) {
    if zoom <= 1.0 + 1e-9 {
        return (LARGURA / 2.0, ALTURA / 2.0);
    }
    (centro.0.clamp(0.0, LARGURA), centro.1.clamp(0.0, ALTURA))
}

/// Where the map is drawn in an area of w×h: (x0, y0, scale).
fn vista(d: &Dados, w: f64, h: f64) -> (f64, f64, f64) {
    let k = base(w, h) * d.zoom;
    let c = prende(d.centro, d.zoom);
    (w / 2.0 - c.0 * k, h / 2.0 - c.1 * k, k)
}

fn ponto(v: (f64, f64, f64), lon: f64, lat: f64) -> (f64, f64) {
    let (x0, y0, k) = v;
    (x0 + (lon + 180.0) * k, y0 + (LAT_MAX - lat.clamp(LAT_MIN, LAT_MAX)) * k)
}

/// Zooms to `zoom` (kept between 1 and ZOOM_MAX), keeping the map point under (px, py) where it is.
fn zoom_em(d: &mut Dados, zoom: f64, px: f64, py: f64, w: f64, h: f64) {
    let (x0, y0, k) = vista(d, w, h);
    let (u, v) = ((px - x0) / k, (py - y0) / k);
    let z = zoom.clamp(1.0, ZOOM_MAX);
    let k2 = base(w, h) * z;
    d.zoom = z;
    d.centro = prende((u + (w / 2.0 - px) / k2, v + (h / 2.0 - py) / k2), z);
}

/// The circle's radius; `k` is the scale of the whole map, so that zooming doesn't make the circles bigger.
fn raio(n: usize, k: f64) -> f64 {
    ((2.0 + 1.6 * (n as f64).sqrt()) * (k / 3.0).clamp(0.7, 1.6)).min(30.0)
}

/// The country under a point of the area, the smallest circle first.
fn em(d: &Dados, w: f64, h: f64, x: f64, y: f64) -> Option<Bolha> {
    let v = vista(d, w, h);
    let k = base(w, h);
    d.bolhas
        .iter()
        .filter(|b| {
            let (bx, by) = ponto(v, b.lon as f64, b.lat as f64);
            ((bx - x).powi(2) + (by - y).powi(2)).sqrt() <= raio(b.n, k) + 3.0
        })
        .min_by_key(|b| b.n)
        .cloned()
}

fn rgb(cr: &cairo::Context, cor: u32, alfa: f64) {
    cr.set_source_rgba(((cor >> 16) & 255) as f64 / 255.0, ((cor >> 8) & 255) as f64 / 255.0, (cor & 255) as f64 / 255.0, alfa);
}

fn desenha(d: &Dados, cr: &cairo::Context, w: f64, h: f64) {
    rgb(cr, 0x16202a, 1.0);
    cr.paint().ok();
    let v = vista(d, w, h);
    let k = base(w, h);
    // meridians and parallels every 30 degrees
    rgb(cr, 0x22303c, 1.0);
    cr.set_line_width(1.0);
    for lon in (-180..=180).step_by(30) {
        let (x, y1) = ponto(v, lon as f64, LAT_MAX);
        let (_, y2) = ponto(v, lon as f64, LAT_MIN);
        cr.move_to(x, y1);
        cr.line_to(x, y2);
    }
    for lat in [-30, 0, 30, 60] {
        let (x1, y) = ponto(v, -180.0, lat as f64);
        let (x2, _) = ponto(v, 180.0, lat as f64);
        cr.move_to(x1, y);
        cr.line_to(x2, y);
    }
    cr.stroke().ok();
    // land
    rgb(cr, 0x2e3d4a, 1.0);
    for anel in terra().iter().filter(|a| a.iter().any(|p| p.1 as f64 > LAT_MIN)) {
        for (i, (lon, lat)) in anel.iter().enumerate() {
            let (x, y) = ponto(v, *lon as f64, *lat as f64);
            if i == 0 {
                cr.move_to(x, y);
            } else {
                cr.line_to(x, y);
            }
        }
        cr.close_path();
    }
    cr.fill().ok();
    // countries: the biggest first, so the small ones stay on top
    let mut bolhas: Vec<&Bolha> = d.bolhas.iter().collect();
    bolhas.sort_by(|a, b| b.n.cmp(&a.n));
    for b in bolhas {
        let (x, y) = ponto(v, b.lon as f64, b.lat as f64);
        let r = raio(b.n, k);
        cr.arc(x, y, r, 0.0, std::f64::consts::TAU);
        rgb(cr, 0x1f9ede, 0.45);
        cr.fill_preserve().ok();
        cr.set_line_width(1.2);
        if b.contactado {
            rgb(cr, 0x73d216, 0.95);
        } else {
            rgb(cr, 0x7dc6f0, 0.8);
        }
        cr.stroke().ok();
        if d.ligado == Some(b.codigo) {
            cr.set_line_width(2.5);
            rgb(cr, 0xf27835, 1.0);
            cr.arc(x, y, r + 4.0, 0.0, std::f64::consts::TAU);
            cr.stroke().ok();
        }
    }
    // the station's own country: a white dot with a green ring
    if let Some(e) = d.meu.and_then(paises::principal) {
        let (x, y) = ponto(v, e.lon as f64, e.lat as f64);
        cr.arc(x, y, 4.0, 0.0, std::f64::consts::TAU);
        rgb(cr, 0xffffff, 1.0);
        cr.fill_preserve().ok();
        cr.set_line_width(2.0);
        rgb(cr, 0x73d216, 1.0);
        cr.stroke().ok();
    }
}

/// The zoom buttons, greyed out at the limits.
#[derive(Clone)]
struct Botoes {
    mais: gtk::Button,
    menos: gtk::Button,
    tudo: gtk::Button,
}

impl Botoes {
    fn acerta(&self, zoom: f64) {
        self.mais.set_sensitive(zoom < ZOOM_MAX - 1e-6);
        self.menos.set_sensitive(zoom > 1.0 + 1e-6);
        self.tudo.set_sensitive(zoom > 1.0 + 1e-6);
    }
}

fn botao(icone: &str, dica: &str) -> gtk::Button {
    let b = gtk::Button::from_icon_name(icone);
    b.set_tooltip_text(Some(dica));
    b.add_css_class("osd");
    b
}

/// Changes the view (`f` gets the data and the area's size), then draws again and greys the buttons out.
fn muda(area: &gtk::DrawingArea, dados: &Rc<RefCell<Dados>>, botoes: &Botoes, f: impl FnOnce(&mut Dados, f64, f64)) {
    let (w, h) = (area.width() as f64, area.height() as f64);
    if w < 1.0 || h < 1.0 {
        return;
    }
    let zoom = {
        let mut d = dados.borrow_mut();
        f(&mut d, w, h);
        d.zoom
    };
    botoes.acerta(zoom);
    area.queue_draw();
}

fn mapa_inteiro(d: &mut Dados) {
    d.zoom = 1.0;
    d.centro = (LARGURA / 2.0, ALTURA / 2.0);
}

/// The map; `clique` gets the country code of a circle clicked.
pub fn novo(clique: impl Fn(&str) + 'static) -> Mapa {
    let area = gtk::DrawingArea::new();
    area.set_hexpand(true);
    area.set_vexpand(true);
    area.set_content_height(300);
    let dados = Rc::new(RefCell::new(Dados::default()));
    {
        let dados = dados.clone();
        area.set_draw_func(move |_, cr, w, h| desenha(&dados.borrow(), cr, w as f64, h as f64));
    }
    area.set_has_tooltip(true);
    {
        let dados = dados.clone();
        area.connect_query_tooltip(move |a, x, y, _, dica| {
            let Some(b) = em(&dados.borrow(), a.width() as f64, a.height() as f64, x as f64, y as f64) else { return false };
            let nome = paises::nome(b.codigo).unwrap_or(b.codigo);
            dica.set_text(Some(&tf("map_tip", &[("flag", &paises::bandeira(b.codigo)), ("country", nome), ("n", &b.n.to_string())])));
            true
        });
    }
    let botoes = Botoes {
        mais: botao("zoom-in-symbolic", t("map_zoom_in")),
        menos: botao("zoom-out-symbolic", t("map_zoom_out")),
        tudo: botao("zoom-fit-best-symbolic", t("map_zoom_all")),
    };
    botoes.acerta(1.0);

    // a click on a circle shows its country (unless the press was a drag); a double click, the whole map
    let gesto = gtk::GestureClick::new();
    {
        let (dados, area2, b) = (dados.clone(), area.clone(), botoes.clone());
        gesto.connect_pressed(move |_, n, _, _| {
            if n == 2 {
                muda(&area2, &dados, &b, |d, _, _| mapa_inteiro(d));
            }
        });
    }
    {
        let (dados, area2) = (dados.clone(), area.clone());
        gesto.connect_released(move |_, n, x, y| {
            if n != 1 || dados.borrow().arrastou {
                return;
            }
            let b = em(&dados.borrow(), area2.width() as f64, area2.height() as f64, x, y);
            if let Some(b) = b {
                clique(b.codigo);
            }
        });
    }
    area.add_controller(gesto);

    // a drag moves the map
    let arrasto = gtk::GestureDrag::new();
    {
        let dados = dados.clone();
        arrasto.connect_drag_begin(move |_, _, _| {
            let mut d = dados.borrow_mut();
            d.arrasto = Some(d.centro);
            d.arrastou = false;
        });
    }
    {
        let (dados, area2, b) = (dados.clone(), area.clone(), botoes.clone());
        arrasto.connect_drag_update(move |_, dx, dy| {
            muda(&area2, &dados, &b, |d, w, h| {
                if dx.hypot(dy) > ARRASTO_MIN {
                    d.arrastou = true;
                }
                if let Some(c0) = d.arrasto {
                    let k = base(w, h) * d.zoom;
                    let c0 = prende(c0, d.zoom);
                    d.centro = prende((c0.0 - dx / k, c0.1 - dy / k), d.zoom);
                }
            });
        });
    }
    {
        let dados = dados.clone();
        arrasto.connect_drag_end(move |_, _, _| dados.borrow_mut().arrasto = None);
    }
    area.add_controller(arrasto);

    // the wheel zooms where the pointer is
    let movimento = gtk::EventControllerMotion::new();
    {
        let dados = dados.clone();
        movimento.connect_motion(move |_, x, y| dados.borrow_mut().ponteiro = (x, y));
    }
    area.add_controller(movimento);
    let roda = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    {
        let (dados, area2, b) = (dados.clone(), area.clone(), botoes.clone());
        roda.connect_scroll(move |_, _, dy| {
            muda(&area2, &dados, &b, |d, w, h| {
                let (px, py) = d.ponteiro;
                let z = d.zoom * PASSO_RODA.powf(-dy);
                zoom_em(d, z, px, py, w, h);
            });
            gtk::glib::Propagation::Stop
        });
    }
    area.add_controller(roda);

    // a pinch (touchpad or screen) zooms around the fingers
    let pinca = gtk::GestureZoom::new();
    {
        let dados = dados.clone();
        pinca.connect_begin(move |_, _| {
            let mut d = dados.borrow_mut();
            d.zoom_pinca = d.zoom;
        });
    }
    {
        let (dados, area2, b) = (dados.clone(), area.clone(), botoes.clone());
        pinca.connect_scale_changed(move |g, escala| {
            let meio = g.bounding_box_center();
            muda(&area2, &dados, &b, |d, w, h| {
                let (px, py) = meio.unwrap_or((w / 2.0, h / 2.0));
                let z = d.zoom_pinca * escala;
                zoom_em(d, z, px, py, w, h);
            });
        });
    }
    area.add_controller(pinca);

    // the buttons zoom around the middle of the map
    for (botao, passo) in [(&botoes.mais, PASSO_BOTAO), (&botoes.menos, 1.0 / PASSO_BOTAO)] {
        let (dados, area2, b) = (dados.clone(), area.clone(), botoes.clone());
        botao.connect_clicked(move |_| {
            muda(&area2, &dados, &b, |d, w, h| {
                let z = d.zoom * passo;
                zoom_em(d, z, w / 2.0, h / 2.0, w, h);
            });
        });
    }
    {
        let (dados, area2, b) = (dados.clone(), area.clone(), botoes.clone());
        botoes.tudo.connect_clicked(move |_| muda(&area2, &dados, &b, |d, _, _| mapa_inteiro(d)));
    }
    let coluna = gtk::Box::new(gtk::Orientation::Vertical, 0);
    coluna.add_css_class("linked");
    coluna.set_halign(gtk::Align::End);
    coluna.set_valign(gtk::Align::Start);
    coluna.set_margin_top(8);
    coluna.set_margin_end(8);
    coluna.append(&botoes.mais);
    coluna.append(&botoes.menos);
    coluna.append(&botoes.tudo);

    let raiz = gtk::Overlay::new();
    raiz.set_child(Some(&area));
    raiz.add_overlay(&coluna);
    Mapa { raiz, area, dados }
}

impl Mapa {
    pub fn poe(&self, bolhas: Vec<Bolha>, meu: Option<&'static str>, ligado: Option<&'static str>) {
        let mut d = self.dados.borrow_mut();
        d.bolhas = bolhas;
        d.meu = meu;
        d.ligado = ligado;
        drop(d);
        self.area.queue_draw();
    }

    /// Only the connected country changed.
    pub fn liga(&self, ligado: Option<&'static str>) {
        if self.dados.borrow().ligado != ligado {
            self.dados.borrow_mut().ligado = ligado;
            self.area.queue_draw();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_land_is_read() {
        let t = terra();
        assert!(t.len() > 100, "{}", t.len());
        assert!(t.iter().map(Vec::len).sum::<usize>() > 4000);
        assert!(t.iter().flatten().all(|(lon, lat)| lon.abs() <= 180.0 && lat.abs() <= 90.0));
    }

    #[test]
    fn a_click_finds_the_country() {
        let pt = paises::principal("PT").unwrap();
        let d = Dados { bolhas: vec![Bolha { codigo: "PT", n: 40, lat: pt.lat, lon: pt.lon, contactado: false }], ..Default::default() };
        let (x, y) = ponto(vista(&d, 1000.0, 400.0), pt.lon as f64, pt.lat as f64);
        assert_eq!(em(&d, 1000.0, 400.0, x + 2.0, y - 2.0).map(|b| b.codigo), Some("PT"));
        assert!(em(&d, 1000.0, 400.0, x + 200.0, y).is_none());
    }

    #[test]
    fn the_whole_map_is_the_same_as_before_the_zoom() {
        // at zoom 1 the map is centred in the area, as it was drawn before there was a zoom
        let d = Dados::default();
        let (w, h) = (1000.0, 400.0);
        let k = (w / 360.0f64).min(h / ALTURA);
        let (x0, y0, k2) = vista(&d, w, h);
        assert!((k - k2).abs() < 1e-9);
        assert!((x0 - (w - 360.0 * k) / 2.0).abs() < 1e-9 && (y0 - (h - ALTURA * k) / 2.0).abs() < 1e-9);
    }

    #[test]
    fn the_wheel_keeps_the_place_under_the_pointer() {
        let mut d = Dados::default();
        let (w, h, px, py) = (1000.0, 400.0, 600.0, 250.0);
        let antes = vista(&d, w, h);
        let lugar = ((px - antes.0) / antes.2, (py - antes.1) / antes.2);
        zoom_em(&mut d, 2.0, px, py, w, h);
        let depois = vista(&d, w, h);
        assert!((d.zoom - 2.0).abs() < 1e-9);
        assert!((depois.0 + lugar.0 * depois.2 - px).abs() < 1e-6, "x");
        assert!((depois.1 + lugar.1 * depois.2 - py).abs() < 1e-6, "y");
    }

    #[test]
    fn seven_wheel_notches_over_france_keep_france_under_the_pointer() {
        // the author's window: the map area is 735×550, France near the top of the map (its edge is at 84° N)
        let mut d = Dados::default();
        let (w, h, px, py) = (735.0, 550.0, 367.0, 203.0);
        let antes = vista(&d, w, h);
        let lugar = ((px - antes.0) / antes.2, (py - antes.1) / antes.2);
        for _ in 0..7 {
            let z = d.zoom * PASSO_RODA;
            zoom_em(&mut d, z, px, py, w, h);
            let v = vista(&d, w, h);
            assert!((v.0 + lugar.0 * v.2 - px).abs() < 1e-6 && (v.1 + lugar.1 * v.2 - py).abs() < 1e-6, "zoom {}", d.zoom);
        }
    }

    #[test]
    fn the_zoom_stays_in_its_limits_and_the_map_in_the_middle_of_the_area() {
        let mut d = Dados::default();
        let (w, h) = (1000.0, 400.0);
        zoom_em(&mut d, 100.0, 0.0, 0.0, w, h);
        assert_eq!(d.zoom, ZOOM_MAX);
        // however far it is dragged, the middle of the area still shows the map
        d.centro = prende((-1000.0, 5000.0), d.zoom);
        assert_eq!(d.centro, (0.0, ALTURA));
        let (x0, y0, k) = vista(&d, w, h);
        assert!((x0 - w / 2.0).abs() < 1e-9 && (y0 + ALTURA * k - h / 2.0).abs() < 1e-9, "{x0} {y0}");
        zoom_em(&mut d, 0.1, 500.0, 200.0, w, h);
        assert_eq!(d.zoom, 1.0);
        let (x0, _, k) = vista(&d, w, h);
        assert!((x0 - (w - 360.0 * k) / 2.0).abs() < 1e-9);
    }

    #[test]
    fn circles_keep_their_size_when_zooming() {
        let pt = paises::principal("PT").unwrap();
        let mut d = Dados { bolhas: vec![Bolha { codigo: "PT", n: 40, lat: pt.lat, lon: pt.lon, contactado: false }], ..Default::default() };
        let (w, h) = (1000.0, 400.0);
        zoom_em(&mut d, 4.0, 500.0, 200.0, w, h);
        let (x, y) = ponto(vista(&d, w, h), pt.lon as f64, pt.lat as f64);
        let r = raio(40, base(w, h));
        assert!(em(&d, w, h, x + r, y).is_some());
        assert!(em(&d, w, h, x + r + 10.0, y).is_none());
    }
}
