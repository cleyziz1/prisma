//! Jeitos de arrumar um texto copiado antes de colar. Cada um devolve `None` quando não se aplica.
use crate::fontes;

type Jeito = fn(&str) -> Option<String>;
pub const JEITOS: [(&str, Jeito); 12] = [("Tirar espaços sobrando", limpar), ("Tudo em uma linha", uma_linha), ("MAIÚSCULAS", |s| Some(s.to_uppercase())), ("minúsculas", |s| Some(s.to_lowercase())), ("Primeira maiúscula", frase),
    ("Linhas em ordem", ordenar), ("Sem linhas repetidas", sem_repetidas), ("Organizar o JSON", |s| json(s, true)), ("Compactar o JSON", |s| json(s, false)), ("Ler endereço codificado", de_url), ("Ler Base64", de_base64), ("Virar Base64", |s| Some(base64(s.as_bytes())))];

/// Os que mudam mesmo este texto, com o lugar deles na lista.
pub fn servem(s: &str) -> Vec<usize> { (0..JEITOS.len()).filter(|i| JEITOS[*i].1(s).is_some_and(|n| n != s && !n.is_empty())).collect() }

fn limpar(s: &str) -> Option<String> {
    let mut v: Vec<String> = s.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect();
    v.dedup_by(|a, b| a.is_empty() && b.is_empty());
    Some(v.join("\n").trim().into())
}
fn uma_linha(s: &str) -> Option<String> { s.trim().contains('\n').then(|| s.split_whitespace().collect::<Vec<_>>().join(" ")) }
fn frase(s: &str) -> Option<String> {
    let s = s.to_lowercase();
    let mut nova = true;
    Some(s.chars().flat_map(|c| { let sobe = nova && c.is_alphabetic(); if sobe { nova = false; } else if matches!(c, '.' | '!' | '?' | '\n') { nova = true; } else if !c.is_whitespace() { nova = false; } if sobe { c.to_uppercase().collect::<Vec<_>>() } else { vec![c] } }).collect())
}
fn ordenar(s: &str) -> Option<String> { let mut v: Vec<&str> = s.lines().collect(); if v.len() < 2 { return None; } v.sort_by_cached_key(|l| crate::apps::simples(l)); Some(v.join("\n")) }
fn sem_repetidas(s: &str) -> Option<String> { let mut v: Vec<&str> = vec![]; for l in s.lines() { if l.trim().is_empty() || !v.contains(&l) { v.push(l); } } (v.len() < s.lines().count()).then(|| v.join("\n")) }
/// Só mexe nos espaços fora das aspas: números e textos saem iguais ao que entraram.
fn json(s: &str, bonito: bool) -> Option<String> {
    let s = s.trim();
    if !s.starts_with(['{', '[']) || !fontes::e_json(s) { return None; }
    let (mut o, mut fundo, mut texto, mut escapa) = (String::new(), 0usize, false, false);
    let pula = |o: &mut String, n: usize| if bonito { o.push('\n'); o.push_str(&"  ".repeat(n)); };
    let c: Vec<char> = s.chars().collect();
    for (i, x) in c.iter().enumerate() {
        if texto { o.push(*x); if escapa { escapa = false; } else if *x == '\\' { escapa = true; } else if *x == '"' { texto = false; } continue; }
        match x {
            '"' => { texto = true; o.push('"'); }
            '{' | '[' => { o.push(*x); fundo += 1; if !c[i + 1..].iter().find(|x| !x.is_whitespace()).is_some_and(|x| matches!(x, '}' | ']')) { pula(&mut o, fundo); } }
            '}' | ']' => { fundo = fundo.saturating_sub(1); if !o.ends_with(['{', '[']) { pula(&mut o, fundo); } o.push(*x); }
            ',' => { o.push(','); pula(&mut o, fundo); }
            ':' => o.push_str(if bonito { ": " } else { ":" }),
            x if x.is_whitespace() => {}
            x => o.push(*x),
        }
    }
    Some(o)
}
fn de_url(s: &str) -> Option<String> {
    let b = s.trim().as_bytes();
    let (mut v, mut i, mut achou) = (vec![], 0, false);
    let hex = |c: u8| (c as char).to_digit(16);
    while i < b.len() {
        if b[i] == b'%' && let (Some(x), Some(y)) = (b.get(i + 1).and_then(|c| hex(*c)), b.get(i + 2).and_then(|c| hex(*c))) { v.push((x * 16 + y) as u8); i += 3; achou = true; } else { v.push(b[i]); i += 1; }
    }
    if achou { String::from_utf8(v).ok() } else { None }
}
const LETRAS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
fn base64(b: &[u8]) -> String {
    b.chunks(3).flat_map(|c| {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        (0..4).map(move |k| if k <= c.len() { LETRAS[(n >> (18 - 6 * k) & 63) as usize] as char } else { '=' })
    }).collect()
}
fn de_base64(s: &str) -> Option<String> {
    let s: Vec<u8> = s.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
    if s.len() < 8 || s.len() % 4 != 0 { return None; }
    let fim = s.iter().position(|c| *c == b'=').unwrap_or(s.len());
    if s.len() - fim > 2 || s[fim..].iter().any(|c| *c != b'=') { return None; }
    let (mut v, mut n, mut bits) = (vec![], 0u32, 0);
    for c in &s[..fim] {
        n = n << 6 | LETRAS.iter().position(|l| l == c)? as u32;
        bits += 6;
        if bits >= 8 { bits -= 8; v.push((n >> bits) as u8); n &= (1 << bits) - 1; }
    }
    String::from_utf8(v).ok().filter(|t| !t.chars().any(|c| c.is_control() && !c.is_whitespace()))
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn arruma() {
        assert_eq!(limpar("  a   b \n\n\n c ").unwrap(), "a b\n\nc");
        assert_eq!(frase("OLÁ MUNDO. é ISSO").unwrap(), "Olá mundo. É isso");
        assert_eq!(ordenar("b\nÁ\nc").unwrap(), "Á\nb\nc");
        assert_eq!(sem_repetidas("a\nb\na").unwrap(), "a\nb");
        let j = r#"{"a":[1.50, {"b": "x, {y}: \"z\""}], "c":{}}"#;
        assert_eq!(json(j, true).unwrap(), "{\n  \"a\": [\n    1.50,\n    {\n      \"b\": \"x, {y}: \\\"z\\\"\"\n    }\n  ],\n  \"c\": {}\n}");
        assert_eq!(json(&json(j, true).unwrap(), false).unwrap(), r#"{"a":[1.50,{"b":"x, {y}: \"z\""}],"c":{}}"#);
        assert!(json("{a:1}", true).is_none() && json("{\"a\":1", true).is_none());
        assert_eq!(de_url("p%C3%A3o%20%26"), Some("pão &".into()));
        for s in ["a", "ab", "abc", "pão quente"] { let b = base64(s.as_bytes()); assert!(b.len() < 8 || de_base64(&b).as_deref() == Some(s), "{b}"); }
        assert_eq!(base64(b"ab"), "YWI=");
        assert!(de_base64("palavras").is_none());
        assert!(servem("oi").iter().all(|i| !matches!(i, 1 | 5 | 6 | 7 | 8 | 9 | 10)));
        for s in ["", "%", "%2", "é%zz", "====", "\u{0}", "{", "[]"] { servem(s); }
    }
}
