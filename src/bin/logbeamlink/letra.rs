// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! The letters on Windows (CT7BFV, 06/12/2026). GTK takes the system's message font, Segoe UI 9 pt, smaller than
//! the window on LogBeamOS (Ubuntu 10): here it is one point bigger, and a bigger text chosen in Windows stays bigger.
//! And the flags: Windows has no flag emoji, so the program brings its own flags font (share\fonts, made by
//! packaging/windows/bandeiras.py). Pango loads it from the program folder, it goes after the system's font in the
//! family list, and paises::bandeira gives its private characters. Without it the flags stay as Windows shows them.

use crate::paises;
use gtk::glib::translate::{FromGlibPtrFull, ToGlibPtr};
use gtk::prelude::*;
use gtk::{glib, pango};
use std::ffi::{CString, c_char};
use std::path::PathBuf;
use std::sync::atomic::Ordering;

/// The family inside LogBeamLinkFlags.ttf.
const FAMILIA_BANDEIRAS: &str = "LogBeamLink Flags";

#[link(name = "pango-1.0")]
unsafe extern "C" {
    /// Pango 1.56 (the pango crate has it only with its v1_56 feature).
    fn pango_font_map_add_font_file(
        mapa: *mut pango::ffi::PangoFontMap,
        ficheiro: *const c_char,
        erro: *mut *mut glib::ffi::GError,
    ) -> glib::ffi::gboolean;
}

/// <program folder>\share\fonts\LogBeamLinkFlags.ttf (the program is in bin\).
fn ficheiro_bandeiras() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    Some(exe.parent()?.parent()?.join("share").join("fonts").join("LogBeamLinkFlags.ttf"))
}

/// Loads the flags font into the font map GTK draws with.
fn carrega_bandeiras() -> Result<(), String> {
    let f = ficheiro_bandeiras().ok_or("no program folder")?;
    if !f.is_file() {
        return Err(format!("{} missing", f.display()));
    }
    let mapa = gtk::Label::new(None).pango_context().font_map().ok_or("no font map")?;
    let nome = CString::new(f.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
    let mut erro = std::ptr::null_mut();
    let ok = unsafe { pango_font_map_add_font_file(mapa.to_glib_none().0, nome.as_ptr(), &mut erro) };
    if ok == glib::ffi::GFALSE {
        return Err(if erro.is_null() { "?".into() } else { unsafe { glib::Error::from_glib_full(erro) }.to_string() });
    }
    Ok(())
}

/// Before the window is built.
pub fn prepara() {
    static FEITO: std::sync::Once = std::sync::Once::new();
    FEITO.call_once(|| {
        let bandeiras = match carrega_bandeiras() {
            Ok(()) => true,
            Err(e) => {
                echolink::log!("flags font not loaded: {e}");
                false
            }
        };
        paises::BANDEIRAS_PROPRIAS.store(bandeiras, Ordering::Relaxed);
        let Some(s) = gtk::Settings::default() else {
            return;
        };
        let antes = s.gtk_font_name().map(|g| g.to_string()).unwrap_or_default();
        let mut d = pango::FontDescription::from_string(&antes);
        let familia = d.family().map(|f| f.to_string()).filter(|f| !f.trim().is_empty());
        let familia = familia.unwrap_or_else(|| "Segoe UI".into());
        if bandeiras {
            d.set_family(&format!("{familia},{FAMILIA_BANDEIRAS}"));
        } else {
            d.set_family(&familia);
        }
        d.set_size(if d.size() > 0 && !d.is_size_absolute() { d.size() + pango::SCALE } else { 10 * pango::SCALE });
        let depois = d.to_string();
        s.set_gtk_font_name(Some(depois.as_str()));
        echolink::log!("letters: {antes} -> {depois}");
    });
}
