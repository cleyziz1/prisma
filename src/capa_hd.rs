//! Capa em alta definição. Os navegadores entregam ao Windows uma imagem de só 150 pixels; com o ajuste ligado,
//! o título do vídeo é procurado no YouTube e a imagem grande dele entra no lugar. Só vale um vídeo cuja
//! imagem seja igual à pequena: um título parecido nunca troca a capa.
use crate::correio::{Carta, enviar};
use crate::desenho::Imagem;
use crate::{fontes, midia, nitidez};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows::Win32::System::Com::*;

/// Abaixo disto a capa fica borrada nos painéis.
const PEQUENA: u32 = 200;
/// O pedido mais recente e as últimas respostas; sem imagem, não vale procurar de novo.
static PEDIDA: Mutex<u64> = Mutex::new(0);
static ACHADAS: Mutex<Vec<(u64, Option<Arc<Imagem>>)>> = Mutex::new(vec![]);

pub fn chave(titulo: &str, marca: u64) -> u64 { let mut h = std::hash::DefaultHasher::new(); std::hash::Hash::hash(&(titulo, marca), &mut h); std::hash::Hasher::finish(&h) }
pub fn pequena(i: &Imagem) -> bool { i.w.min(i.h) < PEQUENA }
fn navegador(app: &str) -> bool { app.starts_with("308046b0") || ["brave", "chrome", "edge", "firefox", "opera", "vivaldi", "chromium", "zen", "arc"].iter().any(|n| app.contains(n)) }

/// A imagem grande, se já chegou; se ainda não foi procurada, começa agora.
pub fn grande(titulo: &str, app: &str, marca: u64, i: &Arc<Imagem>) -> Option<Arc<Imagem>> {
    if !pequena(i) || !navegador(app) { return None; }
    let k = chave(titulo, marca);
    if let Some(a) = ACHADAS.lock().unwrap().iter().find(|a| a.0 == k) { return a.1.clone(); }
    if std::mem::replace(&mut *PEDIDA.lock().unwrap(), k) != k {
        let (t, i) = (titulo.to_string(), i.clone());
        std::thread::spawn(move || {
            // Ao pular de vídeo em vídeo, só o que ficou é procurado.
            std::thread::sleep(Duration::from_millis(900));
            let vale = || *PEDIDA.lock().unwrap() == k;
            if !vale() { return; }
            let r = procurar(&t, &i, vale).map(Arc::new);
            // Trocou de vídeo no meio: fica sem resposta, para procurar de novo se ele voltar.
            if r.is_none() && !vale() { return; }
            let achou = r.is_some();
            let mut v = ACHADAS.lock().unwrap();
            if v.len() >= 6 { v.remove(0); }
            v.push((k, r));
            drop(v);
            if achou { enviar(Carta::Capa); }
        });
    }
    None
}
/// A mesma busca às vezes volta sem o vídeo exato (cerca de uma em cinco), e a rede também falha:
/// tenta até três vezes, enquanto `vale` disser que ainda é o mesmo vídeo.
fn procurar(titulo: &str, i: &Imagem, vale: impl Fn() -> bool) -> Option<Imagem> {
    // Quem abre as imagens é o Windows, e cada linha de execução precisa se apresentar a ele.
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    [0, 1200, 4000].into_iter().find_map(|espera| { std::thread::sleep(Duration::from_millis(espera)); if vale() { tentar(titulo, i) } else { None } })
}
fn tentar(titulo: &str, i: &Imagem) -> Option<Imagem> {
    let s = fontes::pagina(&format!("https://www.youtube.com/results?search_query={}", fontes::codificar(titulo)))?;
    let id = codigos(&s).into_iter().take(6).find(|id| baixar(id, "mqdefault").is_some_and(|m| parecidas(&m, i)))?;
    // Nem todo vídeo tem a maior.
    ["maxresdefault", "hq720"].iter().find_map(|t| baixar(&id, t))
}
fn baixar(id: &str, qual: &str) -> Option<Imagem> { midia::abrir_capa(&fontes::baixar(&format!("https://i.ytimg.com/vi/{id}/{qual}.jpg"))?).ok() }
/// Os vídeos da página de resultados, na ordem.
fn codigos(s: &str) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for p in s.split("\"videoRenderer\":{\"videoId\":\"").skip(1) {
        let id: String = p.chars().take_while(|c| *c != '"').take(20).collect();
        if id.len() == 11 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') && !v.contains(&id) { v.push(id); }
    }
    v
}
/// Compara o quadrado do meio das duas, bem reduzido: o corte e a compressão mudam pouco, outra imagem muda muito.
fn parecidas(a: &Imagem, b: &Imagem) -> bool { diferenca(a, b) < 14.0 }
fn diferenca(a: &Imagem, b: &Imagem) -> f32 {
    let [a, b] = [a, b].map(|i| nitidez::reduzir(&nitidez::centro(i), 16).px);
    a.iter().zip(&b).map(|(x, y)| x.abs_diff(*y) as f32).sum::<f32>() / (a.len() as f32 * 0.75)
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn le_a_pagina() {
        let s = r#"x"videoRenderer":{"videoId":"aqz-KE-bpKQ","t":1},"videoRenderer":{"videoId":"aqz-KE-bpKQ"},"videoRenderer":{"videoId":"../../mau"},"videoRenderer":{"videoId":"abc_DEF-123""#;
        assert_eq!(codigos(s), ["aqz-KE-bpKQ", "abc_DEF-123"]);
        assert!(navegador("brave") && navegador("msedge") && !navegador("spotify.exe"));
    }
    /// Um vídeo público, com a capa encolhida como o navegador faz.
    #[test]
    fn acha_a_grande() {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        let cheia = baixar("aqz-KE-bpKQ", "hq720").unwrap();
        // 150 pixels de largura: o quadrado do meio fica com 84.
        let pouca = nitidez::reduzir(&nitidez::centro(&cheia), 84);
        assert!(pequena(&pouca));
        let g = procurar("Big Buck Bunny 60fps 4K - Official Blender Foundation Short Film", &pouca, || true).unwrap();
        assert!(!pequena(&g) && g.w.min(g.h) >= 360, "{}x{}", g.w, g.h);
        let outra = baixar("jNQXAC9IVRw", "mqdefault").unwrap();
        println!("igual {} outra {}", diferenca(&g, &pouca), diferenca(&outra, &pouca));
        assert!(!parecidas(&outra, &pouca));
    }
}
