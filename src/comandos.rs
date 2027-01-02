//! O que a pesquisa entende como pedido, e não como nome: "10 min", "foco 25", ":3000", "!yt lofi",
//! "tarefa dentista sexta às 15h".
use super::*;
use apps::simples;

#[derive(Clone, PartialEq, Debug)]
pub enum Pedido { Timer(i64), Foco(i64), Tarefa(String), Endereco(String), Qr(String) }

const SITES: [(&str, &str, &str); 9] = [("!g", "Google", "https://www.google.com/search?q="), ("!yt", "YouTube", "https://www.youtube.com/results?search_query="), ("!w", "Wikipédia", "https://pt.wikipedia.org/w/index.php?search="),
    ("!gh", "GitHub", "https://github.com/search?q="), ("!ml", "Mercado Livre", "https://lista.mercadolivre.com.br/"), ("!maps", "Google Maps", "https://www.google.com/maps/search/"),
    ("!ddg", "DuckDuckGo", "https://duckduckgo.com/?q="), ("!b", "Bing", "https://www.bing.com/search?q="), ("!t", "Google Tradutor", "https://translate.google.com/?sl=auto&tl=pt&text=")];

/// "10", "10min", "1h", "1h30" em minutos. O número sozinho só vale depois de "timer" ou "foco".
fn minutos(s: &str, solto: bool) -> Option<i64> {
    let s: String = s.split_whitespace().collect();
    let n = |x: &str| x.parse::<i64>().ok().filter(|_| x.bytes().all(|b| b.is_ascii_digit()));
    let sem = |x: &str| ["minutos", "minutes", "minuto", "minute", "min", "m"].iter().find_map(|f| x.strip_suffix(f)).map(str::to_string);
    let v = if let Some((h, m)) = s.split_once('h') {
        let m = ["oras", "ours", "ora", "our"].iter().find_map(|f| m.strip_prefix(f)).unwrap_or(m);
        n(h)?.checked_mul(60)? + if m.is_empty() { 0 } else { n(&sem(m).unwrap_or(m.into()))?.min(59) }
    } else if let Some(m) = sem(&s) { n(&m)? } else if solto { n(&s)? } else { return None };
    (1..=600).contains(&v).then_some(v)
}

pub fn entender(s: &str) -> Option<(String, Pedido)> {
    let s = s.trim();
    let q = simples(s);
    if s.starts_with('!') {
        let (sigla, resto) = s.split_once(' ')?;
        let (_, nome, url) = SITES.iter().find(|x| x.0.eq_ignore_ascii_case(sigla))?;
        let resto = resto.trim();
        // A Wikipédia e o tradutor seguem o idioma do Prisma.
        let url = if ingles() { url.replace("//pt.wiki", "//en.wiki").replace("&tl=pt", "&tl=en") } else { url.to_string() };
        return (!resto.is_empty()).then(|| (f!("Pesquisar \"{resto}\" no {nome}", "Search {nome} for \"{resto}\""), Pedido::Endereco(format!("{url}{}", pesquisa::endereco(resto)))));
    }
    if let Some(p) = [":", "porta ", "port ", "localhost:"].iter().find_map(|p| q.strip_prefix(p)) {
        let p: u16 = p.trim().parse().ok().filter(|p| *p > 0)?;
        return Some((f!("Abrir localhost:{p} no navegador", "Open localhost:{p} in the browser"), Pedido::Endereco(format!("http://localhost:{p}"))));
    }
    if q == "qr" || q == "qr code" || q == "qrcode" { return Some((tr("QR code do que você copiou").into(), Pedido::Qr(String::new()))); }
    for p in ["qr code ", "qrcode ", "qr "] {
        if let (Some(a), Some(x)) = (s.get(..p.len()), s.get(p.len()..).map(str::trim)) && a.eq_ignore_ascii_case(p) && !x.is_empty() { return Some((f!("QR code de {x}", "QR code for {x}"), Pedido::Qr(x.into()))); }
    }
    if q == "foco" || (ingles() && q == "focus") { return Some((tr("Começar 25 min de foco").into(), Pedido::Foco(25))); }
    if let Some(m) = q.strip_prefix("foco ").or(q.strip_prefix("focus ")).and_then(|x| minutos(x, true)) && m <= 180 { return Some((f!("Começar {m} min de foco", "Start {m} min of focus"), Pedido::Foco(m))); }
    if let Some(m) = q.strip_prefix("timer ").map_or_else(|| minutos(&q, false), |x| minutos(x, true)) { return Some((f!("Timer de {}", "{} timer", widgets::duracao(m as u64)), Pedido::Timer(m))); }
    for p in ["tarefa ", "lembrar de ", "lembrar ", "remind me to ", "remember to ", "todo "] {
        if let (Some(a), Some(x)) = (s.get(..p.len()), s.get(p.len()..)) && a.eq_ignore_ascii_case(p) && !x.trim().is_empty() {
            let t = pessoal::nova_tarefa(x);
            return Some((f!("Anotar: {}{}", "Note: {}{}", t.texto, t.data.map(|d| format!(" ({})", d.quando())).unwrap_or_default()), Pedido::Tarefa(x.trim().into())));
        }
    }
    None
}

impl App {
    pub fn cumprir(&mut self, p: Pedido) {
        self.fechar_lancador();
        let min = |m: i64| Duration::from_secs(60 * m as u64);
        match p {
            Pedido::Endereco(u) => sistema::abrir(&u),
            Pedido::Qr(s) => {
                self.abrir_painel(Tipo::Cartao(cartoes::Cartao::Qr), self.meio_barra());
                if !s.is_empty() { self.wd.campo = s; }
                self.pedir(1);
            }
            Pedido::Timer(m) => { self.wd.p.por("timer", m); self.wd.t.timer.preparar(min(m)); self.wd.t.timer.alternar(); self.recado_curto("\u{E916}", &f!("Timer de {}", "{} timer", widgets::duracao(m as u64))); }
            Pedido::Foco(m) => { self.wd.p.por("foco", m); self.wd.t.pausa = false; self.wd.t.pomo.preparar(min(m)); self.wd.t.pomo.alternar(); self.recado_curto("\u{E7BE}", &f!("{m} min de foco", "{m} min of focus")); }
            Pedido::Tarefa(s) => { let mut v = self.wd.p.tarefas(); v.push(pessoal::nova_tarefa(&s)); self.wd.p.por_tarefas(&v); self.recado_curto("\u{E73A}", "Tarefa anotada"); }
        }
        self.conferir_widgets();
    }

    // ---------- Programas que esperam o foco acabar ----------

    pub fn distrai(&self, chave: &str) -> bool { self.wd.p.s("distrai").lines().any(|l| l == chave) }
    pub fn alternar_distrai(&mut self, chave: &str) {
        let mut v: Vec<String> = self.wd.p.s("distrai").lines().map(String::from).collect();
        match v.iter().position(|c| c == chave) { Some(i) => { v.remove(i); } None => v.push(chave.into()) }
        self.wd.p.por("distrai", v.join("\n"));
        self.recado_curto("\u{E7BE}", if v.iter().any(|c| c == chave) { "Vai esperar durante o foco" } else { "Não espera mais" });
    }
    /// Durante o foco, os programas marcados voltam para a barra assim que chegam à frente.
    pub fn guardar_foco(&mut self) {
        if !self.wd.t.pomo.anda() || self.wd.t.pausa || self.wd.x.livre_ate.is_some_and(|t| Instant::now() < t) { return; }
        let Some(g) = self.grupos.iter().find(|g| g.janelas.contains(&self.foco)) else { return };
        if !self.distrai(&g.chave) || unsafe { IsIconic(self.foco).as_bool() || GetForegroundWindow() != self.foco } { return; }
        let nome = g.nome.clone();
        unsafe { let _ = ShowWindowAsync(self.foco, SW_MINIMIZE); }
        self.perguntar(widgets::Pergunta::nova("\u{E7BE}", f!("{nome} espera o foco", "{nome} waits for focus to end"), 8, &[("Ok", Acao::Responder(0)), ("Liberar 5 min", Acao::Faz("foco_libera", 5))]));
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn pedidos() {
        let p = |s: &str| entender(s).map(|x| x.1);
        for (s, m) in [("10 min", 10), ("10min", 10), ("1h", 60), ("1h30", 90), ("2 horas", 120), ("timer 7", 7), ("Timer 1h 5min", 65)] { assert_eq!(p(s), Some(Pedido::Timer(m)), "{s}"); }
        assert_eq!((p("foco"), p("Foco 50")), (Some(Pedido::Foco(25)), Some(Pedido::Foco(50))));
        for s in ["10", "min", "word", "0 min", "9999h", "99999999999999999999h", "foco total", "!g", "!zz oi", ":0", ":abc", "tarefa", "h", "whatsapp", "é", "+5min", "100 km em m"] { assert_eq!(p(s), None, "{s}"); }
        assert_eq!(p(":3000"), Some(Pedido::Endereco("http://localhost:3000".into())));
        assert_eq!(p("!yt pão & café"), Some(Pedido::Endereco("https://www.youtube.com/results?search_query=p%C3%A3o%20%26%20caf%C3%A9".into())));
        assert_eq!(p("Tarefa Pagar luz 05/01"), Some(Pedido::Tarefa("Pagar luz 05/01".into())));
        let _en = idioma::EmIngles::novo();
        for (s, m) in [("20 minutes", 20), ("2 hours", 120), ("1 hour", 60), ("timer 7", 7)] { assert_eq!(p(s), Some(Pedido::Timer(m)), "{s}"); }
        assert_eq!((p("focus"), p("Focus 50"), p("port 3000")), (Some(Pedido::Foco(25)), Some(Pedido::Foco(50)), Some(Pedido::Endereco("http://localhost:3000".into()))));
        assert_eq!(p("Remind me to call Ana tomorrow"), Some(Pedido::Tarefa("call Ana tomorrow".into())));
        assert_eq!(p("!w rust"), Some(Pedido::Endereco("https://en.wikipedia.org/w/index.php?search=rust".into())));
    }
}
