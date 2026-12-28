//! Letra que acompanha a música, lida dos arquivos .lrc que você já tem nas suas pastas. Sem um
//! arquivo, `letras` procura na internet, e só se você tiver ligado essa opção.
use super::*;

/// Lê as marcas de tempo; uma linha pode ter várias.
pub fn ler(texto: &str) -> Vec<(f64, String)> {
    let mut v = vec![];
    for l in texto.lines() {
        let (mut resto, mut tempos) = (l.trim_start_matches('\u{feff}').trim(), vec![]);
        while let Some((marca, depois)) = resto.strip_prefix('[').and_then(|x| x.split_once(']')) {
            let Some(s) = marca.split_once(':').and_then(|(m, s)| Some(m.parse::<u32>().ok()? as f64 * 60.0 + s.parse::<f64>().ok().filter(|s| (0.0..60.0).contains(s))?)) else { break };
            tempos.push(s);
            resto = depois.trim();
        }
        v.extend(tempos.into_iter().map(|t| (t, resto.to_string())));
    }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v
}

impl App {
    /// Procura o arquivo da faixa: o nome precisa ter o título e o artista.
    pub fn buscar_letra(&mut self) {
        self.wd.x.letra.clear();
        self.letra.clear();
        let (titulo, artista) = (apps::simples(&self.m.titulo), apps::simples(&self.m.artista));
        if titulo.is_empty() { return; }
        let achado = {
            let a = self.apps.arquivos.lock().unwrap();
            let serve = |com: bool| a.iter().find(|x| x.busca.ends_with(".lrc") && x.busca.contains(&titulo) && (!com || x.busca.contains(&artista))).map(|x| x.caminho.clone());
            // Sem o artista no nome, só vale se o arquivo tiver exatamente o título.
            serve(true).or_else(|| a.iter().find(|x| x.busca.strip_suffix(".lrc") == Some(titulo.as_str())).map(|x| x.caminho.clone()))
        };
        if let Some(c) = achado && std::fs::metadata(&c).is_ok_and(|m| m.len() < 512 << 10) && let Ok(b) = std::fs::read(&c) { self.wd.x.letra = ler(&String::from_utf8_lossy(&b)); }
        self.pedir_letra();
    }
    pub fn linha_da_letra(&self) -> Option<usize> { let t = self.m.agora() + 0.15; self.wd.x.letra.iter().rposition(|l| l.0 <= t) }
}

#[cfg(test)]
mod testes {
    #[test]
    fn marcas() {
        let v = super::ler("[ar:Alguém]\n[00:12.50]primeira\n[01:02.00][00:05]refrão\nsem marca\n[xx:yy]nada");
        assert_eq!(v, [(5.0, "refrão".to_string()), (12.5, "primeira".into()), (62.0, "refrão".into())]);
    }
}
