//! O que passa de uma versão para a outra na atualização: timer, foco, copiados, ordem dos ícones...
//! Vai direto de um programa para o outro, pela entrada dele; nada disso é gravado em arquivo.
use super::*;
use std::time::SystemTime;

/// O que a versão anterior entregou.
pub static CHEGOU: Mutex<String> = Mutex::new(String::new());
const SEP: char = '\u{1f}';
/// Os copiados podem ser longos: o que passar disto fica para trás, dos mais antigos primeiro.
const MAXIMO: usize = 4 << 20;

fn guardar(s: &str) -> String { s.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r") }
fn soltar(s: &str) -> String {
    let (mut o, mut c) = (String::with_capacity(s.len()), s.chars());
    while let Some(x) = c.next() { o.push(if x == '\\' { match c.next() { Some('n') => '\n', Some('r') => '\r', Some(y) => y, None => break } } else { x }); }
    o
}
fn agora_ms() -> u128 { SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis()) }
fn sim(v: &str) -> bool { v == "1" }

impl App {
    pub fn levar(&self) -> String {
        let (t, x) = (&self.wd.t, &self.wd.x);
        let mut o = format!("hora={}\ntempos={}\ncopia_n={}\ncopiado={}\nnao_vistos={}\naba_midia={}\n", agora_ms(), t.levar(), self.wd.copia_n, guardar(&self.wd.copiado), x.nao_vistos, x.aba_midia);
        if let Some(q) = x.livre_ate { o += &format!("livre={}\n", q.saturating_duration_since(Instant::now()).as_millis()); }
        if self.auto.ligado { o += &format!("auto={}\n", self.auto.ordem.iter().map(|h| h.to_string()).collect::<Vec<_>>().join(" ")); }
        for g in &self.grupos { o += &format!("icone={}\n", guardar(&format!("{}{SEP}{}{SEP}{}", g.chave, g.nome, g.abrir))); }
        for c in &x.copias {
            let l = format!("copia={}{}\n", c.fixa as u8, guardar(&c.texto));
            if o.len() + l.len() < MAXIMO { o += &l; }
        }
        o
    }
    /// Continua de onde a versão anterior parou. O que não der para entender é ignorado.
    pub fn trazer(&mut self, s: &str) {
        let mut passou = Duration::ZERO;
        for (k, v) in s.lines().filter_map(|l| l.split_once('=')) {
            match k {
                "hora" => passou = Duration::from_millis(agora_ms().saturating_sub(v.parse().unwrap_or(u128::MAX)).min(600_000) as u64),
                "tempos" => { self.wd.t.trazer(v, passou); if self.wd.t.acordado { sistema::acordado(true); } }
                "copia_n" => self.wd.copia_n = v.parse().unwrap_or(0),
                "copiado" => self.wd.copiado = soltar(v),
                "nao_vistos" => self.wd.x.nao_vistos = v.parse().unwrap_or(0),
                "aba_midia" => self.wd.x.aba_midia = v.parse::<usize>().unwrap_or(0).min(2),
                "livre" => self.wd.x.livre_ate = v.parse().ok().map(|m| Instant::now() + Duration::from_millis(m).min(Duration::from_secs(3600)).saturating_sub(passou)),
                "auto" => { self.auto.ligado = true; self.auto.ordem = v.split(' ').filter_map(|h| h.parse().ok()).collect(); }
                "icone" => {
                    let v = soltar(v);
                    let p: Vec<&str> = v.split(SEP).collect();
                    if let [chave, nome, abrir] = p[..] { self.grupos.push(Grupo { chave: chave.into(), nome: nome.into(), abrir: abrir.into(), ..Default::default() }); }
                }
                "copia" if v.is_char_boundary(1) && !v.is_empty() => self.wd.x.copias.push(copias::Copia { fixa: sim(&v[..1]), texto: soltar(&v[1..]) }),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn texto_vai_e_volta() {
        for s in ["", "a", "linha\r\noutra\\n fim\\", "é 🎵 = \\\\r"] { assert_eq!(soltar(&guardar(s)), s); assert!(!guardar(s).contains('\n')); }
    }
    #[test]
    fn tempos_vao_e_voltam() {
        let mut a = widgets::Tempos::default();
        a.timer.preparar(Duration::from_secs(300)); a.timer.alternar();
        a.pomo.preparar(Duration::from_secs(1500));
        a.pausa = true; a.acordado = true; a.seguido = 12; a.crono = Duration::from_secs(40);
        let mut b = widgets::Tempos::default();
        b.trazer(&a.levar(), Duration::from_secs(10));
        assert!(b.timer.anda() && (285..=290).contains(&b.timer.resta().as_secs()) && b.timer.total.as_secs() == 300);
        assert!(!b.pomo.anda() && b.pomo.resta().as_secs() == 1500, "parado não perde tempo");
        assert!(b.pausa && b.acordado && b.seguido == 12 && b.crono.as_secs() == 40 && b.crono_desde.is_none());
        let mut c = widgets::Tempos::default();
        c.trazer("lixo 1 x", Duration::ZERO);
        assert!(!c.timer.anda());
    }
}
