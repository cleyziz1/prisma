//! Português ou inglês. O texto do código é o português; em inglês, `tr` troca cada um pelo par em
//! `ingles.txt`. Só troca o que nasceu no programa: o que você escreve, nomes de arquivos e avisos dos
//! outros programas passam como vieram. Textos com valores no meio usam `f!`, com as duas frases.
use std::collections::HashMap;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use windows::Win32::Globalization::*;

/// Como `format!`, com a frase em português e em inglês.
macro_rules! f {
    ($pt:literal, $en:literal $(, $($a:tt)*)?) => { if $crate::idioma::ingles() { format!($en $(, $($a)*)?) } else { format!($pt $(, $($a)*)?) } };
}

/// 0: ainda não se sabe; 1: português; 2: inglês.
static QUAL: AtomicU8 = AtomicU8::new(0);
/// Cada linha: o texto em português, `¦` e o texto em inglês.
static PARES: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| include_str!("ingles.txt").lines().filter_map(|l| l.split_once('¦')).collect());
/// Onde o programa está na memória; os textos escritos no código ficam aqui dentro.
static IMAGEM: LazyLock<std::ops::Range<usize>> = LazyLock::new(|| unsafe {
    let b = windows::Win32::System::LibraryLoader::GetModuleHandleW(None).map_or(0, |h| h.0 as usize);
    if b == 0 { return 0..0; }
    // Tamanho da imagem, no cabeçalho do executável.
    let pe = b + *((b + 0x3C) as *const u32) as usize;
    b..b + *((pe + 0x50) as *const u32) as usize
});

/// Português vale para quem tem o Windows ou o formato da região em português.
fn do_windows() -> u8 { unsafe { if [GetUserDefaultUILanguage(), GetUserDefaultLCID() as u16].iter().any(|l| l & 0x3FF == 0x16) { 1 } else { 2 } } }
/// A escolha dos ajustes: 0 segue o Windows, 1 é português e 2 é inglês.
pub fn usar(op: u8) { QUAL.store(if op == 0 { do_windows() } else { op.min(2) }, Relaxed); }
pub fn ingles() -> bool {
    #[cfg(test)]
    return TESTE.get();
    #[cfg(not(test))]
    {
    if QUAL.load(Relaxed) == 0 { usar(crate::config::Config::ler().op(crate::config::Op::Idioma)); }
    QUAL.load(Relaxed) == 2
    }
}
/// O texto do programa no idioma em uso.
pub fn tr(s: &str) -> &str { if ingles() && IMAGEM.contains(&(s.as_ptr() as usize)) { em_ingles(s) } else { s } }
/// Para textos do programa que já foram copiados para uma `String`.
pub fn em_ingles(s: &str) -> &str { PARES.get(s).copied().unwrap_or(s) }

/// O separador decimal na escrita.
pub fn decimal() -> char { if ingles() { '.' } else { ',' } }
/// "1,234.5" em inglês e "1.234,5" em português viram "1234.5".
pub fn numero_puro(s: &str) -> String {
    if ingles() { s.replace(',', "") } else if s.contains(',') { s.replace('.', "").replace(',', ".") } else { s.into() }
}
/// Em inglês a data curta depende da região: 5/1 é 5 de janeiro em Londres e 1º de maio em Nova York.
pub fn mes_primeiro() -> bool {
    static M: LazyLock<bool> = LazyLock::new(|| { let mut b = [0u16; 80]; let n = unsafe { GetLocaleInfoEx(None, LOCALE_SSHORTDATE, Some(&mut b)) }; String::from_utf16_lossy(&b[..n.max(0) as usize]).trim_start().starts_with(['M', 'm']) });
    ingles() && *M
}
/// Dia e mês de uma data curta, na ordem da região.
pub fn dia_e_mes<T>(a: T, b: T) -> (T, T) { if mes_primeiro() { (b, a) } else { (a, b) } }

/// Palavras de data e hora em inglês, com a palavra em português que a agenda já entende.
pub fn palavra_de_tempo(s: &str) -> Option<&'static str> {
    const DIAS: [(&str, &str); 7] = [("sunday", "domingo"), ("monday", "segunda"), ("tuesday", "terca"), ("wednesday", "quarta"), ("thursday", "quinta"), ("friday", "sexta"), ("saturday", "sabado")];
    Some(match s {
        "today" => "hoje", "tomorrow" => "amanha", "every" | "each" => "todo", "day" => "dia", "days" => "dias", "week" => "semana", "weeks" => "semanas",
        "month" => "mes", "months" => "meses", "year" => "ano", "years" => "anos", "noon" => "meio-dia", "midnight" => "meia-noite", "in" => "em", "at" => "as", "on" => "no", "by" => "ate", "next" => "proximo",
        "min" | "mins" | "minute" | "minutes" => "min", "h" | "hr" | "hrs" | "hour" | "hours" => "horas",
        _ => return DIAS.iter().find(|d| s == d.0 || s.strip_suffix('s') == Some(d.0) || (s.len() == 3 && d.0.starts_with(s)) || matches!((s, d.0), ("tues", "tuesday") | ("thurs", "thursday"))).map(|d| d.1),
    })
}
/// "january", "jan" ou "jan." é 1.
pub fn mes_ingles(s: &str) -> Option<i32> {
    const M: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
    let s = s.trim_end_matches('.');
    M.iter().position(|m| *m == s || (s.len() == 3 && m.starts_with(s)) || (s == "sept" && *m == "september")).map(|i| i as i32 + 1)
}
/// "3pm", "3:30pm", "12am" em minutos do dia.
pub fn hora_12(s: &str) -> Option<i32> {
    let (n, tarde) = s.strip_suffix("pm").map(|n| (n, true)).or(s.strip_suffix("am").map(|n| (n, false)))?;
    let (h, m) = n.split_once(':').unwrap_or((n, "0"));
    let (h, m) = (h.parse::<i32>().ok()?, m.parse::<i32>().ok()?);
    ((1..=12).contains(&h) && (0..60).contains(&m)).then_some((h % 12 + if tarde { 12 } else { 0 }) * 60 + m)
}
/// "5", "5th", "1st".
pub fn ordinal(s: &str) -> Option<i32> { ["st", "nd", "rd", "th"].iter().find_map(|f| s.strip_suffix(f)).unwrap_or(s).parse().ok().filter(|d| (1..=31).contains(d)) }

/// Deixa a linha do teste em inglês; volta ao português no fim, mesmo se ele falhar.
#[cfg(test)]
pub struct EmIngles(());
#[cfg(test)]
thread_local!(static TESTE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
#[cfg(test)]
impl EmIngles { pub fn novo() -> EmIngles { TESTE.set(true); EmIngles(()) } }
#[cfg(test)]
impl Drop for EmIngles { fn drop(&mut self) { TESTE.set(false); } }

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn so_o_que_e_do_programa() {
        assert_eq!(tr("Fechar"), "Fechar");
        let _en = EmIngles::novo();
        let meu = String::from("Fechar");
        assert_eq!((tr("Fechar"), tr(&meu), em_ingles(&meu), tr("Nada disso existe")), ("Close", "Fechar", "Close", "Nada disso existe"));
        assert_eq!(f!("{} de {}", "{} of {}", 1, 2), "1 of 2");
        assert_eq!((numero_puro("1,234.5"), hora_12("12am"), hora_12("3:30pm"), hora_12("13pm"), ordinal("22nd"), mes_ingles("sept")), ("1234.5".into(), Some(0), Some(930), None, Some(22), Some(9)));
    }
    #[test]
    fn dicionario_em_ordem() {
        let linhas: Vec<_> = include_str!("ingles.txt").lines().collect();
        assert_eq!(PARES.len(), linhas.len(), "linha repetida ou sem separador");
        for (pt, en) in PARES.iter() {
            assert!(!en.is_empty() && pt != en, "{pt}");
            assert!(!en.chars().any(|c| "ãõçáéíóúâêôà".contains(c)), "{pt}: {en}");
            assert_eq!((pt.starts_with(' '), pt.ends_with(' ')), (en.starts_with(' '), en.ends_with(' ')), "{pt}");
        }
    }
}
