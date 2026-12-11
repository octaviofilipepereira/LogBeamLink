// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! The window's own look, on top of the desktop theme: the dark display (like the front of a radio) with its
//! segment meters and LED, the round talk button, the navigation column and the status bar. Everything else
//! follows the theme (@borders, @theme_selected_bg_color).

pub const CSS: &str = r#"
.visor { background-color: #1d2730; border-radius: 8px; padding: 12px 18px; }
.visor label { color: #d8e6f0; }
.visor .v-ind { font-size: 24pt; font-weight: bold; color: #ffffff; }
.visor .v-bandeira { font-size: 22pt; }
.visor .v-sub { color: #9fb5c6; }
.visor .v-no { color: #7dc6f0; font-size: 9pt; }
.visor .v-tempo { font-size: 22pt; font-weight: bold; color: #ffffff; }
.visor .v-lbl { color: #9fb5c6; font-size: 8pt; }
.medidor { background-color: #121920; border-radius: 6px; padding: 5px 10px 7px 10px; }
.medidor .m-rot { color: #7f95a6; font-size: 8pt; }
.seg { min-width: 12px; min-height: 12px; background-color: #2b3a46; border-radius: 2px; }
.seg.on { background-color: #73d216; }
.seg.on.alto { background-color: #f27835; }
.medidor.tx .seg.on { background-color: #fc4138; }
.led { min-width: 10px; min-height: 10px; border-radius: 5px; background-color: #5a6a78; }
.led.rx { background-color: #73d216; box-shadow: 0 0 6px #73d216; }
.led.tx { background-color: #fc4138; box-shadow: 0 0 6px #fc4138; }
.led.lig { background-color: #1f9ede; box-shadow: 0 0 6px #1f9ede; }
.led.chama { background-color: #f27835; box-shadow: 0 0 6px #f27835; }
.corpo { border-top: 1px solid @borders; }
.nav { background-color: alpha(@borders, 0.18); border-right: 1px solid @borders; }
.nav list { background-color: transparent; }
.nav row { border-radius: 4px; margin: 1px 8px; padding: 5px 8px; }
.nav .n-cab { font-size: 8pt; font-weight: bold; opacity: 0.6; margin: 10px 8px 2px 8px; }
.nav .n-conta { font-size: 8pt; opacity: 0.65; }
.nav .n-pais { font-weight: bold; }
.nota { font-size: 9pt; }
.lateral { background-color: alpha(@borders, 0.18); border-left: 1px solid @borders; }
.ptt { min-width: 108px; min-height: 108px; border-radius: 9999px; border: 5px solid alpha(@borders, 0.9); background-image: none; background-color: #ffffff; padding: 0; box-shadow: none; }
.ptt .p-txt { font-size: 15pt; font-weight: bold; color: #a8a8a8; }
.ptt .p-dica { font-size: 7pt; color: #909090; }
.ptt.pronto { border-color: #73d216; box-shadow: 0 2px 8px alpha(black, 0.15); }
.ptt.pronto .p-txt { color: #3c8a00; }
.ptt.tx { border-color: #fc4138; background-color: #fc4138; }
.ptt.tx .p-txt, .ptt.tx .p-dica { color: #ffffff; }
.bandeira { font-size: 11pt; }
.estrela-sim { color: @theme_selected_bg_color; }
.estrela-nao { opacity: 0.35; }
.barra-estado { border-top: 1px solid @borders; background-color: alpha(@borders, 0.3); padding: 3px 12px; }
.barra-estado label { font-size: 8pt; }
.ponto { min-width: 8px; min-height: 8px; border-radius: 4px; background-color: #73d216; }
.ponto.espera { background-color: #f27835; }
.ponto.mal { background-color: #fc4138; }
.visor .v-rec { color: #fc4138; font-size: 8pt; font-weight: bold; }
.gravar { min-width: 34px; min-height: 34px; padding: 0; }
.gravar image { color: #fc4138; }
.gravar:disabled image { color: alpha(#fc4138, 0.35); }
.gravar.a-gravar { background-image: none; background-color: #fc4138; }
.gravar.a-gravar image { color: #ffffff; }
.a-chamar { background-image: none; background-color: #73d216; color: #ffffff; }
.medidor .m-rot.q-mal { color: #f27835; }
.pa-cab { font-size: 10pt; }
.pa-chip { padding: 4px 8px; }
.pa-chip .pa-feito { color: #3c8a00; font-weight: bold; }
.pa-chip .n-conta { font-size: 8pt; opacity: 0.65; }
.pa-chip.pa-escolhido, .pais-escolhido { box-shadow: inset 0 0 0 2px @theme_selected_bg_color; }
"#;

/// Windows only (CT7BFV, 06/12/2026): the navigation column with bigger letters, because Segoe UI looks smaller than
/// the Ubuntu font at the same size. The names (with their glyphs and the country's name) at 11 pt, the section titles
/// and the counts at 9 pt. ".nav .n-cab" and ".nav .n-conta" are more specific than ".nav row label", so they win.
#[cfg(windows)]
const CSS_WINDOWS: &str = r#"
.nav row label { font-size: 11pt; }
.nav .n-cab, .nav .n-conta { font-size: 9pt; }
"#;

pub fn aplica() {
    let p = gtk::CssProvider::new();
    #[cfg(windows)]
    p.load_from_string(&format!("{CSS}{CSS_WINDOWS}"));
    #[cfg(not(windows))]
    p.load_from_string(CSS);
    if let Some(d) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(&d, &p, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    }
}
