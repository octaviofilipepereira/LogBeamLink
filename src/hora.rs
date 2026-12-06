// Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
// © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
// Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
//! The local time on Windows, where there is no `date` command: the offset from UTC as Windows gives it
//! (kernel32, no extra library). On Linux the engine keeps asking `date`.

#[repr(C)]
#[derive(Default)]
struct HoraSistema {
    ano: u16,
    mes: u16,
    dia_semana: u16,
    dia: u16,
    hora: u16,
    minuto: u16,
    segundo: u16,
    ms: u16,
}

#[repr(C)]
#[derive(Default)]
struct HoraFicheiro {
    baixo: u32,
    alto: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetLocalTime(t: *mut HoraSistema);
    fn GetSystemTime(t: *mut HoraSistema);
    fn SystemTimeToFileTime(t: *const HoraSistema, f: *mut HoraFicheiro) -> i32;
}

/// A SYSTEMTIME in 100 ns steps.
fn em_passos(t: &HoraSistema) -> Option<i64> {
    let mut f = HoraFicheiro::default();
    if unsafe { SystemTimeToFileTime(t, &mut f) } == 0 {
        return None;
    }
    Some(((f.alto as i64) << 32) | f.baixo as i64)
}

/// Seconds east of UTC now (3600 in Lisbon in summer), to the minute.
pub fn desvio_utc() -> i64 {
    let (mut local, mut utc) = (HoraSistema::default(), HoraSistema::default());
    unsafe {
        GetSystemTime(&mut utc);
        GetLocalTime(&mut local);
    }
    match (em_passos(&local), em_passos(&utc)) {
        (Some(l), Some(u)) => ((l - u) as f64 / 1e7 / 60.0).round() as i64 * 60,
        _ => 0,
    }
}

/// The local time, "HH:MM".
pub fn local_hhmm() -> String {
    let mut t = HoraSistema::default();
    unsafe { GetLocalTime(&mut t) };
    format!("{:02}:{:02}", t.hora, t.minuto)
}

#[cfg(test)]
mod tests {
    #[test]
    fn offset_is_whole_minutes_within_a_day() {
        let d = super::desvio_utc();
        assert_eq!(d % 60, 0);
        assert!(d.abs() <= 14 * 3600, "{d}");
        let h = super::local_hhmm();
        assert_eq!(h.len(), 5, "{h}");
        assert_eq!(&h[2..3], ":");
    }

    /// With LOGBEAMLINK_DESVIO_ESPERADO (seconds), the offset must be that one: the build sets the time zone of
    /// Paris (3600 in winter, 7200 in summer) and gives what Windows says.
    #[test]
    fn offset_is_the_one_windows_gives() {
        let esperado = std::env::var("LOGBEAMLINK_DESVIO_ESPERADO").unwrap_or_default();
        if esperado.trim().is_empty() {
            return;
        }
        let desvio = super::desvio_utc();
        println!("desvio lido: {desvio} s; hora local: {}", super::local_hhmm());
        assert_eq!(desvio, esperado.trim().parse::<i64>().unwrap());
    }
}
