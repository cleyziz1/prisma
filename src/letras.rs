//! Letras sincronizadas do lrclib.net. Só funciona se você ligar: o nome da música e do artista vão
//! para esse site, e nada mais.
use crate::correio::{Carta, enviar};
use crate::fontes;

pub fn chave(titulo: &str, artista: &str) -> String { format!("{titulo}\u{1}{artista}") }
/// Tira o que os vídeos põem em volta do nome: "(Clipe Oficial)", "[HD]".
fn limpo(s: &str) -> String {
    let mut r = String::new();
    let mut fundo = 0;
    for c in s.chars() { match c { '(' | '[' => fundo += 1, ')' | ']' => fundo = (fundo - 1).max(0), _ if fundo == 0 => r.push(c), _ => {} } }
    r.split_whitespace().collect::<Vec<_>>().join(" ")
}
pub fn pedir(titulo: &str, artista: &str, dur: f64) {
    let (k, t, a) = (chave(titulo, artista), limpo(titulo), limpo(artista));
    // "Artista - Música" é comum nos vídeos.
    let (a, t) = match t.split_once(" - ") { Some((x, y)) => (x.to_string(), y.to_string()), None => (a, t) };
    if t.is_empty() || a.is_empty() { return; }
    std::thread::spawn(move || enviar(Carta::Letra(k, fontes::letra(&t, &a, dur).map(|s| crate::letra::ler(&s)).unwrap_or_default())));
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn nome_limpo() {
        assert_eq!(limpo("Música Boa (Clipe Oficial) [HD]"), "Música Boa");
    }
}
