//! Quais aplicativos você usa de verdade. O próprio Windows anota isso no registro (é o que alimenta
//! os "mais usados" dele); aqui é só leitura, e nada sai do computador.
use crate::apps::{AppInst, simples};
use std::collections::HashMap;
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows::core::{HSTRING, PWSTR};

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Uso { vezes: u32, focos: u32, minutos: f32, ultimo: u64 }
const DIA: u64 = 864_000_000_000; // em passos de 100 ns

/// Os nomes ficam gravados com as letras trocadas (ROT13).
fn rot13(s: &str) -> String {
    s.chars().map(|c| match c { 'a'..='m' | 'A'..='M' => (c as u8 + 13) as char, 'n'..='z' | 'N'..='Z' => (c as u8 - 13) as char, c => c }).collect()
}
fn decifrar(b: &[u8]) -> Option<Uso> {
    let n = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()));
    let ultimo = u64::from_le_bytes(b.get(60..68)?.try_into().ok()?);
    Some(Uso { vezes: n(4)?, focos: n(8)?, minutos: n(12)? as f32 / 60_000.0, ultimo })
}
fn ler(guid: &str) -> Vec<(String, Uso)> {
    let mut v = vec![];
    unsafe {
        let mut k = HKEY::default();
        let caminho = HSTRING::from(format!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\UserAssist\{{{guid}}}\Count"));
        if RegOpenKeyExW(HKEY_CURRENT_USER, &caminho, None, KEY_READ, &mut k).is_err() { return v; }
        for i in 0.. {
            let (mut nome, mut dado) = ([0u16; 1024], [0u8; 128]);
            let (mut a, mut b) = (nome.len() as u32, dado.len() as u32);
            let r = RegEnumValueW(k, i, Some(PWSTR(nome.as_mut_ptr())), &mut a, None, None, Some(dado.as_mut_ptr()), Some(&mut b));
            if r == windows::Win32::Foundation::ERROR_MORE_DATA { continue; }
            if r.is_err() { break; }
            if let Some(u) = decifrar(&dado[..b as usize]) { v.push((rot13(&String::from_utf16_lossy(&nome[..a as usize])).to_lowercase(), u)); }
        }
        let _ = RegCloseKey(k);
    }
    v
}

/// "c:\jogos\Valorant-Win64-Shipping.exe" vira "valorant", para casar com o nome do aplicativo.
fn nome_do_arquivo(c: &str) -> String {
    let n = c.rsplit('\\').next().unwrap_or(c);
    let n = n.strip_suffix(".lnk").or(n.strip_suffix(".exe")).unwrap_or(n);
    simples(n.strip_suffix("-win64-shipping").unwrap_or(n))
}
/// Tempo em uso, aberturas e trocas para ele; o que ficou para trás perde peso.
fn nota(u: &Uso, agora: u64) -> f32 {
    let base = u.minutos + 8.0 * u.vezes as f32 + 0.3 * u.focos as f32 + if u.ultimo > 0 { 2.0 } else { 0.0 };
    base * match agora.saturating_sub(u.ultimo) / DIA { _ if u.ultimo == 0 => 0.3, 0..=7 => 1.0, 8..=30 => 0.6, 31..=90 => 0.25, _ => 0.05 }
}
fn escolher(lista: &[AppInst], registros: Vec<(String, Uso)>, agora: u64) -> Vec<String> {
    let (mut por_id, mut por_nome): (HashMap<String, Uso>, HashMap<String, Uso>) = Default::default();
    for (n, u) in registros {
        // O mesmo programa aparece como atalho e como executável: junta os dois.
        if n.contains('\\') { let e = por_nome.entry(nome_do_arquivo(&n)).or_default(); *e = somar(*e, u); }
        por_id.insert(n, u);
    }
    let mut v: Vec<_> = lista.iter().filter(|a| a.busca != "prisma").filter_map(|a| {
        let id = a.caminho.strip_prefix(r"shell:AppsFolder\").unwrap_or(&a.caminho).to_lowercase();
        let n = por_nome.get(&a.busca).copied().unwrap_or_default();
        let u = match por_id.get(&id) { Some(u) if !id.contains('\\') || nome_do_arquivo(&id) != a.busca => somar(*u, n), _ => n };
        let p = nota(&u, agora);
        (p >= 1.0).then(|| (p, a.caminho.clone()))
    }).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    v.into_iter().map(|x| x.1).collect()
}
fn somar(a: Uso, b: Uso) -> Uso { Uso { vezes: a.vezes + b.vezes, focos: a.focos + b.focos, minutos: a.minutos + b.minutos, ultimo: a.ultimo.max(b.ultimo) } }

/// Endereços dos aplicativos usados, do mais para o menos. Vazio se o Windows não estiver anotando.
pub fn usados(lista: &[AppInst]) -> Vec<String> {
    let mut r = ler("CEBFF5CD-ACE2-4F4F-9178-9926F41749EA"); // programas
    r.extend(ler("F4E57C4B-2036-45F0-A9AB-443BCFE33D9F")); // atalhos
    let t = unsafe { GetSystemTimeAsFileTime() };
    escolher(lista, r, (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64)
}

static RELIDOS: std::sync::Mutex<Option<Vec<AppInst>>> = std::sync::Mutex::new(None);
/// Os usados da lista, em ordem.
pub fn em_ordem(lista: &[AppInst]) -> Vec<AppInst> { usados(lista).iter().filter_map(|c| lista.iter().find(|a| a.caminho == *c)).cloned().collect() }
/// Lê de novo em outra linha de execução: são uns 20 ms, que atrasariam a abertura do launcher.
pub fn reler(lista: Vec<AppInst>) { std::thread::spawn(move || { let v = em_ordem(&lista); *RELIDOS.lock().unwrap() = Some(v); }); }
/// O que `reler` trouxe, uma vez só.
pub fn relidos() -> Option<Vec<AppInst>> { RELIDOS.lock().unwrap().take() }

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn mais_usados() {
        assert_eq!(rot13("Oenir"), "Brave");
        let agora = 1000 * DIA;
        let u = |vezes, minutos, dias: u64| Uso { vezes, focos: 0, minutos, ultimo: agora - dias * DIA };
        let app = |nome: &str, id: &str| AppInst { nome: nome.into(), caminho: format!(r"shell:AppsFolder\{id}"), busca: simples(nome) };
        let lista = [app("Prisma", "prisma"), app("Nunca aberto", "nada"), app("Antigo", "antigo"), app("VLC media player", r"{6D80}\VLC\vlc.exe"), app("Brave", "Brave"), app("VALORANT", "auto.{1}")];
        let r = vec![("prisma".into(), u(9, 90.0, 0)), ("antigo".into(), u(1, 0.0, 400)), (r"{6d80}\vlc\vlc.exe".into(), u(3, 2.0, 1)), ("brave".into(), u(1, 200.0, 0)), (r"c:\riot\valorant-win64-shipping.exe".into(), u(0, 20.0, 2))];
        let nomes = escolher(&lista, r, agora);
        assert_eq!(nomes, [r"shell:AppsFolder\Brave", r"shell:AppsFolder\{6D80}\VLC\vlc.exe", r"shell:AppsFolder\auto.{1}"]);
    }
}
