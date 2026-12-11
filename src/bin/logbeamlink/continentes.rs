// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! The countries page, by continent: the countries of the directory (how many stations each has, a mark on the
//! ones already contacted) or the countries contacted (how many QSOs, since when). A click on a country shows its
//! stations, or its QSOs.

use crate::paises;
use crate::textos::{t, tf};
use gtk::glib;
use gtk::prelude::*;
use std::rc::Rc;

/// One country on the page.
pub struct Linha {
    pub codigo: &'static str,
    pub n: usize,
    pub contactado: bool,
    /// Text under the name ("3 QSOs · desde 12/11/2026"); empty for the directory.
    pub mais: String,
}

pub struct Pagina {
    pub raiz: gtk::ScrolledWindow,
    caixa: gtk::Box,
}

pub fn pagina() -> Pagina {
    let caixa = gtk::Box::new(gtk::Orientation::Vertical, 6);
    caixa.set_margin_top(4);
    caixa.set_margin_bottom(8);
    caixa.set_margin_start(4);
    caixa.set_margin_end(4);
    let raiz = gtk::ScrolledWindow::builder().child(&caixa).vexpand(true).hscrollbar_policy(gtk::PolicyType::Never).build();
    Pagina { raiz, caixa }
}

/// For sorting names with accents ("Áustria" with the A's).
fn ordem(s: &str) -> String {
    s.chars()
        .map(|c| match c.to_lowercase().next().unwrap_or(c) {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            o => o,
        })
        .collect()
}

pub fn nome(codigo: &str) -> &str {
    paises::nome(codigo).unwrap_or(codigo)
}

/// Fills the page: `resumo` on top (its "✓" in the colour of the mark of the countries contacted), the countries by
/// continent, `escolhido` (the country chosen) marked; `clique` gets the code of a country clicked.
pub fn enche(
    p: &Pagina,
    resumo: &str,
    unidade: &'static str,
    linhas: Vec<Linha>,
    escolhido: Option<&str>,
    clique: Rc<dyn Fn(&'static str)>,
) {
    while let Some(w) = p.caixa.first_child() {
        p.caixa.remove(&w);
    }
    let topo = gtk::Label::new(None);
    topo.set_markup(&format!(
        "<b>{}</b>",
        glib::markup_escape_text(resumo).replace('✓', "<span foreground='#3c8a00'>✓</span>")
    ));
    topo.set_xalign(0.0);
    p.caixa.append(&topo);
    if linhas.is_empty() {
        let vazio = gtk::Label::new(Some(t("pa_empty")));
        vazio.add_css_class("dim-label");
        vazio.set_margin_top(24);
        p.caixa.append(&vazio);
        return;
    }
    let mut continentes: Vec<&str> = paises::CONTINENTES.to_vec();
    continentes.push("AN");
    for ct in continentes {
        let mut estes: Vec<&Linha> =
            linhas.iter().filter(|l| paises::principal(l.codigo).is_some_and(|e| e.continente == ct)).collect();
        if estes.is_empty() {
            continue;
        }
        estes.sort_by_key(|l| ordem(nome(l.codigo)));
        let total: usize = estes.iter().map(|l| l.n).sum();
        let cab = gtk::Label::new(None);
        cab.set_markup(&format!(
            "<b>{}</b>  <span alpha='60%'>{}</span>",
            glib::markup_escape_text(t(&format!("ct_{ct}"))),
            glib::markup_escape_text(&tf(unidade, &[("c", &estes.len().to_string()), ("n", &crate::milhares(total))]))
        ));
        cab.set_xalign(0.0);
        cab.set_margin_top(10);
        cab.add_css_class("pa-cab");
        p.caixa.append(&cab);
        let flow = gtk::FlowBox::new();
        flow.set_selection_mode(gtk::SelectionMode::None);
        flow.set_homogeneous(true);
        flow.set_min_children_per_line(2);
        flow.set_max_children_per_line(6);
        flow.set_column_spacing(6);
        flow.set_row_spacing(6);
        for l in estes {
            let b = gtk::Button::new();
            b.add_css_class("pa-chip");
            if escolhido == Some(l.codigo) {
                b.add_css_class("pa-escolhido");
            }
            let c = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            let band = gtk::Label::new(Some(&paises::bandeira(l.codigo)));
            band.add_css_class("bandeira");
            let textos = gtk::Box::new(gtk::Orientation::Vertical, 0);
            textos.set_hexpand(true);
            let n = gtk::Label::new(Some(nome(l.codigo)));
            n.set_xalign(0.0);
            n.set_ellipsize(gtk::pango::EllipsizeMode::End);
            textos.append(&n);
            if !l.mais.is_empty() {
                let m = gtk::Label::new(Some(&l.mais));
                m.set_xalign(0.0);
                m.add_css_class("dim-label");
                m.add_css_class("nota");
                textos.append(&m);
            }
            c.append(&band);
            c.append(&textos);
            if l.contactado {
                let v = gtk::Label::new(Some("✓"));
                v.add_css_class("pa-feito");
                v.set_tooltip_text(Some(t("pa_worked")));
                c.append(&v);
            }
            if l.mais.is_empty() {
                let conta = gtk::Label::new(Some(&crate::milhares(l.n)));
                conta.add_css_class("n-conta");
                c.append(&conta);
            }
            b.set_child(Some(&c));
            let (clique, codigo) = (clique.clone(), l.codigo);
            b.connect_clicked(move |_| clique(codigo));
            flow.insert(&b, -1);
        }
        p.caixa.append(&flow);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_with_accents_sort_with_their_letter() {
        let mut v = vec!["Zâmbia", "Áustria", "Bélgica", "Alemanha"];
        v.sort_by_key(|s| ordem(s));
        assert_eq!(v, ["Alemanha", "Áustria", "Bélgica", "Zâmbia"]);
    }
}
