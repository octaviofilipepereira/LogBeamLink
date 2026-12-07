// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! The network test in the window (the test itself is echolink::rede). When the program opens, a newer result
//! (the installation's, or one done in Settings → System) is applied once: the direct connection blocked and no
//! proxy chosen, the automatic proxy is turned on and the user is told. The test is done before connecting (the
//! direct connection would hold the UDP ports) when it was asked for in the settings, or when there is no result
//! at all (no Internet when installing, a build from the code); then the program starts again.

use crate::textos::{t, tf};
use echolink::config::{self, Config};
use echolink::rede::{self, Registo, Resultado};
use gtk::prelude::*;
use gtk::{gio, glib};
use std::sync::mpsc;
use std::time::Duration;

/// What the program tells after applying a result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aviso {
    /// Direct works, and it is the connection chosen.
    Directo,
    /// Direct works, but a proxy is chosen (it stays: the user may want it).
    DirectoComProxy,
    /// Direct blocked: the automatic proxy was turned on.
    ProxyLigado,
    /// Direct blocked, and a proxy was already chosen.
    ProxyMantido,
}

/// The result in words.
pub fn texto(r: Resultado) -> String {
    match r {
        Resultado::Directo => t("nt_direct").into(),
        Resultado::Bloqueado { .. } => match r.falhadas().as_slice() {
            [p] => tf("nt_blocked_one", &[("port", &p.to_string())]),
            _ => t("nt_blocked_both").into(),
        },
        Resultado::Ocupadas => t("nt_busy").into(),
        Resultado::SemRede => t("nt_no_net").into(),
        Resultado::SemServico => t("nt_no_service").into(),
    }
}

/// The result and what was done with it, in words.
fn texto_com_aviso(r: Resultado, aviso: Option<Aviso>) -> String {
    let mais = match aviso {
        Some(Aviso::DirectoComProxy) => t("nt_direct_possible"),
        Some(Aviso::ProxyLigado) => t("nt_proxy_on"),
        Some(Aviso::ProxyMantido) => t("nt_proxy_kept"),
        _ => "",
    };
    if mais.is_empty() { texto(r) } else { format!("{} {mais}", texto(r)) }
}

/// Applies a result to the settings (the direct connection blocked and no proxy chosen: the automatic proxy).
pub fn aplica(c: &mut Config, r: &Registo) -> Option<Aviso> {
    c.rede_vista = r.quando;
    match r.resultado {
        Resultado::Directo if c.proxy.is_none() => Some(Aviso::Directo),
        Resultado::Directo => Some(Aviso::DirectoComProxy),
        Resultado::Bloqueado { .. } if c.proxy.is_none() => {
            c.proxy = Some("auto".into());
            Some(Aviso::ProxyLigado)
        }
        Resultado::Bloqueado { .. } => Some(Aviso::ProxyMantido),
        _ => None,
    }
}

pub enum AoAbrir {
    /// Do the test before connecting (`antes_de_ligar`).
    Testar,
    /// Connect; tell this, if anything.
    Ligar(Option<(Resultado, Aviso)>),
}

/// When the program opens with complete settings: apply a newer result to `cfg` (and to the saved settings), or
/// say that the test is due.
pub fn ao_abrir(cfg: &mut Config) -> AoAbrir {
    let ultimo = rede::ultimo();
    if cfg.testar_rede || (ultimo.is_none() && cfg.rede_vista == 0) {
        cfg.testar_rede = false;
        cfg.rede_vista = cfg.rede_vista.max(1);
        let vista = cfg.rede_vista;
        // kept before the test, so that a test that can't be done is not tried again at every opening
        return match config::actualiza(|c| {
            c.testar_rede = false;
            c.rede_vista = vista;
        }) {
            Ok(()) => AoAbrir::Testar,
            Err(e) => {
                echolink::log!("network test: the settings were not saved, so no test: {e:#}");
                AoAbrir::Ligar(None)
            }
        };
    }
    match ultimo {
        Some(r) if r.quando > cfg.rede_vista => {
            let aviso = aplica(cfg, &r);
            echolink::log!("network test of {}: {}", hora_do_teste(r.quando), r.resultado.descricao());
            let (vista, proxy) = (cfg.rede_vista, cfg.proxy.clone());
            if let Err(e) = config::actualiza(|c| {
                c.rede_vista = vista;
                if aviso == Some(Aviso::ProxyLigado) {
                    c.proxy = proxy;
                }
            }) {
                echolink::log!("network test: the settings were not saved: {e:#}");
            }
            AoAbrir::Ligar(aviso.map(|a| (r.resultado, a)))
        }
        _ => AoAbrir::Ligar(None),
    }
}

/// Tells an applied result: in the messages, and in a window when the automatic proxy was turned on.
pub fn mostra(janela: &gtk::ApplicationWindow, registo: &gtk::TextView, r: Resultado, aviso: Aviso) {
    let texto = texto_com_aviso(r, Some(aviso));
    crate::escreve(registo, Err(&format!("{}: {texto}", t("s_net"))));
    if aviso == Aviso::ProxyLigado {
        let botoes = [t("ab_close")];
        let d = gtk::AlertDialog::builder().message(t("s_net")).detail(&texto).modal(true).buttons(&botoes[..]).build();
        d.show(Some(janela));
    }
}

/// The time of a test, for the activity log: "07/12/2026 19:48:11 UTC" (the number itself if it can't be read).
fn hora_do_teste(segundos: u64) -> String {
    i64::try_from(segundos)
        .ok()
        .and_then(|s| glib::DateTime::from_unix_utc(s).ok())
        .and_then(|d| d.format("%d/%m/%Y %H:%M:%S UTC").ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| segundos.to_string())
}

/// The test in its own thread; its result (also kept in the user's file) comes on the channel.
pub fn em_fundo() -> mpsc::Receiver<Registo> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let r = Registo::agora(rede::testa());
        if let Err(e) = rede::grava(&rede::ficheiro_utilizador(), &r) {
            echolink::log!("network test: not kept: {e:#}");
        }
        let _ = tx.send(r);
    });
    rx
}

/// The test before connecting: a small window while it runs, then the result, applied to the saved settings when
/// `guardar` (not in the demonstration); «Continuar» calls `depois` (the program starts again and connects).
pub fn antes_de_ligar(janela: &gtk::ApplicationWindow, guardar: bool, depois: impl Fn() + 'static) {
    let espera = gtk::Window::builder().title("LogBeamLink").transient_for(janela).modal(true).resizable(false).deletable(false).build();
    let caixa = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    caixa.set_margin_top(22);
    caixa.set_margin_bottom(22);
    caixa.set_margin_start(24);
    caixa.set_margin_end(24);
    let roda = gtk::Spinner::new();
    roda.start();
    caixa.append(&roda);
    caixa.append(&gtk::Label::new(Some(t("nt_testing_start"))));
    espera.set_child(Some(&caixa));
    espera.present();
    let rx = em_fundo();
    let janela = janela.downgrade();
    let depois = std::rc::Rc::new(depois);
    glib::timeout_add_local(Duration::from_millis(200), move || {
        let r = match rx.try_recv() {
            Ok(r) => r,
            Err(mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
            Err(_) => return glib::ControlFlow::Break,
        };
        espera.close();
        let Some(janela) = janela.upgrade() else { return glib::ControlFlow::Break };
        let mut aviso = None;
        if guardar && r.resultado.conclusivo() {
            if let Err(e) = config::actualiza(|c| aviso = aplica(c, &r)) {
                echolink::log!("network test: the settings were not saved: {e:#}");
            }
        }
        let botoes = [t("nt_continue")];
        let d = gtk::AlertDialog::builder()
            .message(t("s_net"))
            .detail(texto_com_aviso(r.resultado, aviso))
            .modal(true)
            .buttons(&botoes[..])
            .build();
        let depois = depois.clone();
        d.choose(Some(&janela), None::<&gio::Cancellable>, move |_| depois());
        glib::ControlFlow::Break
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blocked_direct_connection_turns_on_the_automatic_proxy() {
        let bloqueado = Registo { resultado: Resultado::Bloqueado { audio: true, controlo: false }, quando: 50, maquina: String::new() };
        let directo = Registo { resultado: Resultado::Directo, ..bloqueado.clone() };
        let mut c = Config::blank();
        assert_eq!(aplica(&mut c, &directo), Some(Aviso::Directo));
        assert_eq!((c.proxy.as_deref(), c.rede_vista), (None, 50));
        assert_eq!(aplica(&mut c, &bloqueado), Some(Aviso::ProxyLigado));
        assert_eq!(c.proxy.as_deref(), Some("auto"));
        // a proxy chosen by the user stays, whatever the test says
        c.proxy = Some("proxy.example.org:8100".into());
        assert_eq!(aplica(&mut c, &bloqueado), Some(Aviso::ProxyMantido));
        assert_eq!(aplica(&mut c, &directo), Some(Aviso::DirectoComProxy));
        assert_eq!(c.proxy.as_deref(), Some("proxy.example.org:8100"));
        // a test that could not be done changes nothing
        let ocupadas = Registo { resultado: Resultado::Ocupadas, ..bloqueado };
        assert_eq!(aplica(&mut c, &ocupadas), None);
    }

    #[test]
    fn every_result_in_words() {
        for r in [
            Resultado::Directo,
            Resultado::Bloqueado { audio: false, controlo: false },
            Resultado::Bloqueado { audio: true, controlo: false },
            Resultado::Ocupadas,
            Resultado::SemRede,
            Resultado::SemServico,
        ] {
            let s = texto(r);
            assert!(!s.is_empty() && !s.starts_with("nt_") && !s.contains('{'), "{r:?}: {s}");
        }
        assert!(texto(Resultado::Bloqueado { audio: true, controlo: false }).contains("5199"));
    }

    #[test]
    fn the_log_gives_the_time_of_the_test_as_a_date() {
        assert_eq!(hora_do_teste(1_796_672_891), "07/12/2026 19:48:11 UTC");
        assert_eq!(hora_do_teste(0), "01/01/1970 00:00:00 UTC");
    }
}
