//! Códigos de verificação que chegam nas notificações do Windows. Só funciona com a opção ligada;
//! o texto é lido na memória, nada é gravado nem enviado, e o código só é copiado se você clicar.
use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;
use windows::UI::Notifications::Management::{UserNotificationListener as Ouvinte, UserNotificationListenerAccessStatus as Acesso};
use windows::UI::Notifications::NotificationKinds;
use windows::Win32::System::Com::*;
use windows::core::{HSTRING, Result};

pub static LIGADO: AtomicBool = AtomicBool::new(false);
pub static CHEGOU: Mutex<Option<String>> = Mutex::new(None);

pub fn iniciar(avisar: impl Fn() + Send + 'static) {
    std::thread::spawn(move || {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        let mut vistos: Option<HashSet<u32>> = None;
        loop {
            std::thread::sleep(Duration::from_millis(1500));
            if !LIGADO.load(Relaxed) { vistos = None; continue; }
            if let Ok(Some(c)) = novas(&mut vistos) && LIGADO.load(Relaxed) { *CHEGOU.lock().unwrap() = Some(c); avisar(); }
        }
    });
}

fn novas(vistos: &mut Option<HashSet<u32>>) -> Result<Option<String>> {
    let o = Ouvinte::Current()?;
    if o.GetAccessStatus()? != Acesso::Allowed && o.RequestAccessAsync()?.join()? != Acesso::Allowed { return Ok(None); }
    let (mut ids, mut achado) = (HashSet::new(), None);
    for n in o.GetNotificationsAsync(NotificationKinds::Toast)?.join()? {
        let id = n.Id()?;
        ids.insert(id);
        // As que já estavam lá quando a opção foi ligada ficam de fora, sem nem abrir o texto.
        if vistos.as_ref().is_none_or(|v| v.contains(&id)) { continue; }
        let texto = || -> Result<String> {
            let v = n.Notification()?.Visual()?.GetBinding(&HSTRING::from("ToastGeneric"))?.GetTextElements()?;
            Ok(v.into_iter().filter_map(|t| t.Text().ok()).map(|t| t.to_string_lossy()).collect::<Vec<_>>().join("\n"))
        };
        if let Ok(t) = texto() { achado = codigo(&t).or(achado); }
    }
    *vistos = Some(ids);
    Ok(achado)
}

/// O código em um texto que fala de código. Preços, datas, horas e telefones não contam.
pub fn codigo(texto: &str) -> Option<String> {
    let c: Vec<char> = texto.chars().collect();
    let baixo: Vec<char> = c.iter().map(|x| match x.to_ascii_lowercase() { 'ó' | 'Ó' => 'o', 'ç' | 'Ç' => 'c', 'ã' | 'Ã' => 'a', x => x }).collect();
    let chaves = ["codigo", "code", "verificacao", "verification", "otp", "token", "2fa", "autenticacao"];
    let onde: Vec<usize> = chaves.iter().flat_map(|k| { let k: Vec<char> = k.chars().collect(); let n = k.len(); baixo.windows(n).enumerate().filter(move |(_, w)| *w == k.as_slice()).map(|x| x.0).collect::<Vec<_>>() }).collect();
    if onde.is_empty() { return None; }
    let mut melhor: Option<(usize, String)> = None;
    let mut i = 0;
    while i < c.len() {
        if !c[i].is_ascii_digit() { i += 1; continue; }
        let de = i;
        while i < c.len() && c[i].is_ascii_digit() { i += 1; }
        let mut s: String = c[de..i].iter().collect();
        // "123 456" e "123-456" são um código só.
        if s.len() == 3 && i + 3 < c.len() && matches!(c[i], ' ' | '-') && c[i + 1..i + 4].iter().all(|x| x.is_ascii_digit()) && c.get(i + 4).is_none_or(|x| !x.is_ascii_digit()) { s.extend(&c[i + 1..i + 4]); i += 4; }
        if !(4..=8).contains(&s.len()) { continue; }
        let antes = c[..de].iter().rev().find(|x| **x != ' ');
        let colado = |x: Option<&char>, y: Option<&char>| x.is_some_and(|x| ",./:-".contains(*x)) && y.is_some_and(|y| y.is_ascii_digit());
        if antes == Some(&'$') || colado(c.get(i), c.get(i + 1)) || (de > 1 && colado(c.get(de - 1), c.get(de - 2))) { continue; }
        let longe = onde.iter().map(|o| o.abs_diff(de)).min().unwrap_or(usize::MAX);
        if melhor.as_ref().is_none_or(|m| longe < m.0) { melhor = Some((longe, s)); }
    }
    melhor.map(|m| m.1)
}

#[cfg(test)]
mod testes {
    use super::codigo;
    #[test]
    fn codigos() {
        for (t, r) in [("Seu código é 482913", "482913"), ("Use 123-456 como código de verificação", "123456"), ("G-551200 is your verification code", "551200"), ("Compra de R$ 1500 aprovada. Código: 9081", "9081"), ("CÓDIGO 77 12 e 4410", "4410")] { assert_eq!(codigo(t).as_deref(), Some(r), "{t}"); }
        for t in ["Reunião às 15:00 na sala 4021", "Código promocional", "Código válido até 12/05/2027", "Seu código expira em 10 minutos", ""] { assert_eq!(codigo(t), None, "{t}"); }
    }
}
