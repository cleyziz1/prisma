//! Cartões que abrem ao clicar nos widgets, e a central que junta os principais.
use super::*;
use fontes::*;
use pessoal::*;
use widgets::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cartao {
    Central, Relogio, Mundo, Calendario, Ano, Sol, Lua, Clima, Ar, Tarefas, Timer, Pomodoro, Cronometro, Alarme, Expediente, Habitos, Nota, Agua, Contador, Pausa,
    Sistema, Processos, Discos, Rede, Mercado, Conversor, Noticias(usize), Recentes, Baixados, Calculadora, Espacos, Agenda, Cadernos, Letra,
    Notas, Baixando, Atalhos, Dia, Copias, Frase, Prateleira, Pasta, Organiza, Olhada, Midia, Qr, Github,
}
use Cartao::*;
impl Cartao {
    pub fn bits(self) -> u32 {
        match self { Central | Clima | Ar | Sol => CLIMA, Sistema => CPU | GPU, Processos => PROCS, Discos => DISCOS, Rede => REDE | PING | LIGACAO, Recentes => ARQUIVOS, Baixados => ARQUIVOS | BAIXANDO, _ => NADA }
    }
    /// Muda a cada segundo enquanto está aberto.
    pub fn anda(self) -> bool { matches!(self, Midia | Dia | Baixando | Central | Relogio | Mundo | Timer | Pomodoro | Cronometro | Alarme | Expediente | Pausa | Sistema | Letra) }
    pub fn tamanho(self) -> (f32, f32) {
        match self {
            Central => (880.0, 456.0), Relogio => (280.0, 300.0), Mundo => (300.0, 406.0), Calendario => (300.0, 306.0), Ano => (300.0, 232.0), Sol => (320.0, 236.0), Lua => (300.0, 250.0),
            Clima => (340.0, 444.0), Ar => (300.0, 200.0), Tarefas => (320.0, 392.0), Timer => (290.0, 310.0), Pomodoro => (290.0, 352.0), Cronometro => (290.0, 176.0),
            Alarme => (290.0, 216.0), Expediente => (290.0, 206.0), Habitos => (300.0, 356.0), Nota => (340.0, 330.0), Agua => (290.0, 280.0), Contador => (290.0, 182.0), Pausa => (310.0, 420.0), Copias => (380.0, 500.0), Frase => (320.0, 130.0),
            Sistema => (320.0, 296.0), Processos => (320.0, 326.0), Discos => (320.0, 240.0), Rede => (320.0, 290.0), Mercado => (360.0, 575.0), Conversor => (300.0, 316.0),
            Noticias(_) => (440.0, 452.0), Recentes | Baixados => (380.0, 330.0), Calculadora => (300.0, 506.0), Espacos => (380.0, 496.0), Agenda => (320.0, 500.0), Cadernos => (700.0, 440.0), Letra => (380.0, 360.0),
            Notas => (820.0, 460.0), Baixando => (360.0, 300.0), Atalhos => (640.0, 472.0), Prateleira => (360.0, 420.0), Pasta => (340.0, 356.0), Organiza => (330.0, 412.0), Olhada => (680.0, 520.0), Dia => (350.0, 640.0), Midia => (376.0, 668.0), Qr => (320.0, 420.0), Github => (320.0, 196.0),
        }
    }
    fn tem_campo(self) -> bool { matches!(self, Midia | Central | Tarefas | Habitos | Nota | Mercado | Conversor | Clima | Calculadora | Agenda | Cadernos | Notas | Copias | Frase | Pasta | Qr | Github) }
}

/// Separa as páginas de um caderno no arquivo.
const FOLHA: char = '\u{1f}';
const AMBAR: Cor = cor(0xFFC94D, 1.0);
const LEVE: Cor = cor(0xFFFFFF, 0.10);
const NENHUMA: Cor = cor(0, 0.0);
const VERMELHO: Cor = cor(0xFF6B62, 1.0);

// ---------- Desenhos ----------

pub fn ponteiros(t: &Tela, (x, y): (f32, f32), r: f32, h: u16, m: u16, s: Option<u16>, c: Cor) {
    let ponta = |f: f32, k: f32| { let a = f * std::f32::consts::TAU; (x + r * k * a.sin(), y - r * k * a.cos()) };
    t.caixa(R::new(x - r, y - r, 2.0 * r, 2.0 * r), r, cor(0xFFFFFF, 0.12));
    if r > 30.0 {
        for i in 0..60 {
            let (px, py) = ponta(i as f32 / 60.0, 0.89);
            let d = if i % 15 == 0 { 3.0 } else if i % 5 == 0 { 2.0 } else { 0.8 };
            t.caixa(R::new(px - d, py - d, 2.0 * d, 2.0 * d), d, if i % 15 == 0 { c } else { SUAVE });
        }
    }
    let e = (r / 20.0).max(0.75);
    let min = (m as f32 + s.unwrap_or(0) as f32 / 60.0) / 60.0;
    t.traco(&[(x, y), ponta(((h % 12) as f32 + min) / 12.0, 0.50)], 2.0 * e, BRANCO);
    t.traco(&[(x, y), ponta(min, 0.74)], 1.4 * e, if s.is_none() { c } else { BRANCO });
    if let Some(s) = s {
        t.traco(&[ponta(s as f32 / 60.0 + 0.5, 0.15), ponta(s as f32 / 60.0, 0.80)], 0.6 * e, c);
        t.caixa(R::new(x - 1.5 * e, y - 1.5 * e, 3.0 * e, 3.0 * e), 1.5 * e, c);
    }
}
pub fn desenhar_lua(t: &Tela, (x, y): (f32, f32), r: f32, f: f32) {
    t.caixa(R::new(x - r, y - r, 2.0 * r, 2.0 * r), r, cor(0x7B8194, 0.45));
    let k = (f * std::f32::consts::TAU).cos();
    let lado = if f <= 0.5 { 1.0 } else { -1.0 };
    let n = 24;
    let pt = |i: usize, m: f32| { let a = std::f32::consts::PI * i as f32 / n as f32; (x + r * a.sin() * m, y - r * a.cos()) };
    let mut p: Vec<_> = (0..=n).map(|i| pt(i, lado)).collect();
    p.extend((0..=n).rev().map(|i| pt(i, lado * k)));
    t.forma(&p, cor(0xF4E9C8, 1.0));
}
/// Linha com a área embaixo preenchida. Com `max` 0, a escala vem dos próprios valores.
pub fn grafico(t: &Tela, r: R, v: &[f32], max: f32, c: Cor) {
    if v.len() < 2 { return; }
    let (lo, hi) = if max > 0.0 { (0.0, max) } else { (v.iter().copied().fold(f32::MAX, f32::min), v.iter().copied().fold(f32::MIN, f32::max)) };
    let faixa = (hi - lo).max(1e-6);
    let p: Vec<_> = v.iter().enumerate().map(|(i, x)| (r.x + r.w * i as f32 / (v.len() - 1) as f32, r.y + r.h - 1.0 - (r.h - 2.0) * ((x - lo) / faixa).clamp(0.0, 1.0))).collect();
    let mut a = p.clone();
    a.extend([(r.x + r.w, r.y + r.h), (r.x, r.y + r.h)]);
    t.forma(&a, com_alfa(c, 0.18));
    t.traco(&p, 1.6, c);
}

impl App {
    pub fn faz(&mut self, t: &Tela, r: R, rotulo: &str, forte: bool, cmd: &'static str, n: i32) {
        self.botao(1, r, r.h / 2.0, if forte { REALCE } else { cor(0xFFFFFF, 0.12) }, LEVE, Acao::Faz(cmd, n));
        t.texto(rotulo, r, Fonte::Forte, 12.5, Lado::Centro, if forte { ESCURO } else { BRANCO });
    }
    pub fn glifo(&mut self, t: &Tela, r: R, g: &str, c: Cor, cmd: &'static str, n: i32) {
        let e = self.botao(1, r, r.h / 2.0, NENHUMA, cor(0xFFFFFF, 0.12), Acao::Faz(cmd, n));
        t.icone(g, r, 12.0 * e, c);
    }
    pub fn titulo(&self, t: &Tela, r: R, nome: &str) { t.texto(nome, R::new(r.x, r.y, r.w, 24.0), Fonte::Forte, 15.0, Lado::Esq, BRANCO); }
    /// Linha com menos e mais.
    fn passo(&mut self, t: &Tela, r: R, nome: &str, valor: &str, cmd: &'static str, inc: i32) {
        t.texto(nome, R::new(r.x, r.y, r.w - 130.0, 32.0), Fonte::Normal, 13.0, Lado::Esq, SUAVE);
        self.glifo(t, R::new(r.x + r.w - 128.0, r.y + 1.0, 30.0, 30.0), "\u{E738}", BRANCO, cmd, -inc);
        t.texto(valor, R::new(r.x + r.w - 98.0, r.y, 68.0, 32.0), Fonte::Forte, 13.0, Lado::Centro, BRANCO);
        self.glifo(t, R::new(r.x + r.w - 30.0, r.y + 1.0, 30.0, 30.0), "\u{E710}", BRANCO, cmd, inc);
    }
    pub fn campo(&mut self, t: &Tela, r: R, dica: &str) {
        t.caixa(r, 11.0, cor(0xFFFFFF, 0.11));
        self.wd.caixa.pintar(t, &self.wd.campo, R::new(r.x + 12.0, r.y, r.w - 24.0, r.h), 13.0, dica);
    }
    pub fn aviso(&self, t: &Tela, r: R, texto: &str) { t.texto(texto, r, Fonte::Normal, 13.0, Lado::Centro, SUAVE); }

    pub fn desenhar_cartao(&mut self, t: &Tela, c: R, k: Cartao) {
        let r = c.folga(-18.0);
        match k {
            Midia => self.c_midia(t, c), Central => self.c_central(t, c), Relogio => self.c_relogio(t, r), Mundo => self.c_mundo(t, r), Calendario => self.c_calendario(t, r), Ano => self.c_ano(t, r), Sol => self.c_sol(t, r),
            Lua => self.c_lua(t, r), Clima => self.c_clima(t, r, true), Ar => self.c_ar(t, r), Tarefas => self.c_tarefas(t, r), Timer => self.c_timer(t, r), Pomodoro => self.c_pomodoro(t, r),
            Cronometro => {
                self.titulo(t, r, "Cronômetro");
                t.texto(&tempo(self.cronometro().as_secs_f64()), R::new(r.x, r.y + 34.0, r.w, 56.0), Fonte::Forte, 40.0, Lado::Centro, BRANCO);
                let anda = self.wd.t.crono_desde.is_some();
                self.par(t, R::new(r.x, r.y + r.h - 36.0, r.w, 36.0), if anda { "Parar" } else { "Iniciar" }, "crono", "Zerar", "crono_zera");
            }
            Alarme => {
                let on = self.wd.p.n("alarme_ligado", 0) == 1;
                let a = self.wd.p.n("alarme", 420);
                self.titulo(t, r, "Alarme");
                t.texto(&hm(a), R::new(r.x, r.y + 26.0, r.w, 50.0), Fonte::Forte, 36.0, Lado::Centro, if on { BRANCO } else { SUAVE });
                self.passo(t, R::new(r.x, r.y + 78.0, r.w, 32.0), "Hora", &format!("{:02}", a / 60), "alarme", 60);
                self.passo(t, R::new(r.x, r.y + 110.0, r.w, 32.0), "Minuto", &format!("{:02}", a % 60), "alarme", 1);
                self.faz(t, R::new(r.x, r.y + r.h - 34.0, r.w, 34.0), if on { "Desligar" } else { "Ligar" }, !on, "alarme_liga", 0);
            }
            Expediente => {
                let (f, h) = (self.wd.p.n("expediente", 1080), agora());
                let falta = f - h.wHour as i64 * 60 - h.wMinute as i64;
                self.titulo(t, r, "Fim do expediente");
                t.texto(&if falta > 0 { duracao(falta as u64) } else { tr("Encerrado").into() }, R::new(r.x, r.y + 28.0, r.w, 48.0), Fonte::Forte, 30.0, Lado::Centro, BRANCO);
                self.passo(t, R::new(r.x, r.y + 88.0, r.w, 32.0), "Hora", &format!("{:02}", f / 60), "expediente", 60);
                self.passo(t, R::new(r.x, r.y + 122.0, r.w, 32.0), "Minuto", &format!("{:02}", f % 60), "expediente", 5);
            }
            Habitos => self.c_habitos(t, r),
            Notas => self.c_notas(t, r), Baixando => self.c_baixando(t, r), Atalhos => self.c_atalhos(t, r), Dia => self.c_dia(t, r),
            Copias => self.c_copias(t, r), Prateleira => self.c_prateleira(t, r), Pasta => self.c_pasta(t, r), Organiza => self.c_organiza(t, r), Olhada => self.c_olhada(t, r),
            Qr => {
                self.titulo(t, r, "QR code");
                self.campo(t, R::new(r.x, r.y + 34.0, r.w, 36.0), "Escreva ou cole um endereço ou texto");
                let q = R::new(r.x, r.y + 82.0, r.w, r.w);
                match qr::gerar(self.wd.campo.trim()) {
                    Some(c) => arte::desenhar_qr(t, &c, q),
                    None => { t.caixa(q, 16.0, CARTAO); self.aviso(t, q, if self.wd.campo.trim().is_empty() { "O desenho aparece aqui" } else { "Texto longo demais para um QR code" }); }
                }
                t.texto("Feito aqui no PC, sem internet", R::new(r.x, r.y + r.h - 16.0, r.w, 18.0), Fonte::Normal, 11.5, Lado::Centro, SUAVE);
            }
            Github => {
                self.titulo(t, r, "GitHub");
                let nome = self.wd.p.s("github");
                t.texto(&nome, R::new(r.x, r.y, r.w, 24.0), Fonte::Normal, 12.5, Lado::Dir, SUAVE);
                let q = R::new(r.x, r.y + 34.0, r.w, 72.0);
                match self.wd.l.github.clone().filter(|g| g.nome.eq_ignore_ascii_case(&nome)) {
                    _ if nome.is_empty() => self.aviso(t, q, "Escreva um nome de usuário"),
                    None => self.aviso(t, q, "Buscando…"),
                    Some(g) if !g.achou => self.aviso(t, q, "Não achei esse perfil agora"),
                    Some(g) => for (i, (n, s)) in [(g.estrelas, "estrelas"), (g.seguidores, "seguidores"), (g.repos, "repositórios")].into_iter().enumerate() {
                        let l = (q.w - 16.0) / 3.0;
                        let c = R::new(q.x + (l + 8.0) * i as f32, q.y, l, q.h);
                        t.caixa(c, 14.0, CARTAO);
                        t.texto(&br(n as f64, 0), R::new(c.x, c.y + 12.0, c.w, 28.0), Fonte::Forte, 20.0, Lado::Centro, BRANCO);
                        t.texto(s, R::new(c.x, c.y + 42.0, c.w, 18.0), Fonte::Normal, 11.5, Lado::Centro, SUAVE);
                    },
                }
                self.campo(t, R::new(r.x, r.y + r.h - 36.0, r.w, 36.0), "Trocar o perfil e Enter");
            }
            Frase => {
                self.titulo(t, r, "Seu texto");
                self.campo(t, R::new(r.x, r.y + 34.0, r.w, 36.0), "Escreva a frase da barra");
                t.texto("Enter salva", R::new(r.x, r.y + 74.0, r.w, 20.0), Fonte::Normal, 11.5, Lado::Esq, SUAVE);
            }
            Nota => {
                self.titulo(t, r, "Nota");
                self.escrita(t, R::new(r.x, r.y + 34.0, r.w, r.h - 34.0), "Escreva aqui. Salva sozinho.");
            }
            Agua => {
                let (n, m) = (self.wd.p.hoje("agua"), self.wd.p.n("meta_agua", 8));
                self.titulo(t, r, "Água");
                let (p, c) = ((r.x + r.w / 2.0, r.y + 88.0), self.cor_h(205.0));
                let v = self.suave("agua".into(), (n as f32 / m.max(1) as f32).min(1.0));
                t.arco(p, 46.0, 9.0, 0.0, 1.0, LINHA);
                if v > 0.01 { t.arco(p, 46.0, 9.0, 0.0, v, c); }
                t.texto(&n.to_string(), R::new(p.0 - 40.0, p.1 - 24.0, 80.0, 32.0), Fonte::Forte, 26.0, Lado::Centro, BRANCO);
                t.texto(&f!("de {m} copos", "of {m} glasses"), R::new(p.0 - 40.0, p.1 + 6.0, 80.0, 16.0), Fonte::Normal, 11.0, Lado::Centro, SUAVE);
                self.passo(t, R::new(r.x, r.y + 156.0, r.w, 32.0), "Meta por dia", &m.to_string(), "meta_agua", 1);
                self.par(t, R::new(r.x, r.y + r.h - 36.0, r.w, 36.0), "Bebi um copo", "agua", "Tirar um", "agua_menos");
            }
            Contador => {
                self.titulo(t, r, "Contador");
                self.glifo(t, R::new(r.x, r.y + 44.0, 44.0, 44.0), "\u{E738}", BRANCO, "contador", -1);
                t.texto(&self.wd.p.n("contador", 0).to_string(), R::new(r.x + 44.0, r.y + 38.0, r.w - 88.0, 56.0), Fonte::Forte, 38.0, Lado::Centro, BRANCO);
                self.glifo(t, R::new(r.x + r.w - 44.0, r.y + 44.0, 44.0, 44.0), "\u{E710}", BRANCO, "contador", 1);
                self.faz(t, R::new(r.x, r.y + r.h - 34.0, r.w, 34.0), "Zerar", false, "contador_zera", 0);
            }
            Pausa => {
                let lim = self.wd.p.n("limite_pausa", 50);
                self.titulo(t, r, "Tempo de tela");
                for (i, (a, b)) in [(duracao(self.wd.p.hoje("tela") as u64), "hoje"), (duracao(self.wd.t.seguido as u64 / 60), "sem parar")].into_iter().enumerate() {
                    let q = R::new(r.x + (r.w / 2.0 + 4.0) * i as f32, r.y + 34.0, r.w / 2.0 - 4.0, 64.0);
                    t.caixa(q, 14.0, CARTAO);
                    t.texto(&a, R::new(q.x, q.y + 10.0, q.w, 26.0), Fonte::Forte, 17.0, Lado::Centro, BRANCO);
                    t.texto(b, R::new(q.x, q.y + 36.0, q.w, 18.0), Fonte::Normal, 11.5, Lado::Centro, SUAVE);
                }
                self.passo(t, R::new(r.x, r.y + 108.0, r.w, 32.0), "Avisar após", &format!("{lim} min"), "limite_pausa", 5);
                let v = self.wd.p.apps_hoje();
                t.texto("Programas de hoje", R::new(r.x, r.y + 150.0, r.w, 22.0), Fonte::Forte, 12.5, Lado::Esq, SUAVE);
                let max = v.first().map_or(1, |x| x.2).max(1) as f32;
                let c = self.matiz("tempo_tela");
                for (i, (abrir, nome, n)) in v.iter().take(5).enumerate() {
                    let y = r.y + 178.0 + 36.0 * i as f32;
                    let q = R::new(r.x, y + 3.0, 24.0, 24.0);
                    match self.icone(&format!("uso {abrir}"), abrir) { Some(b) => t.icone_app(&b, q), None => t.icone("\u{ECAA}", q, 16.0, SUAVE) }
                    t.texto(nome, R::new(r.x + 34.0, y, r.w - 110.0, 20.0), Fonte::Forte, 12.5, Lado::Esq, BRANCO);
                    t.texto(&duracao(*n as u64), R::new(r.x, y, r.w, 20.0), Fonte::Normal, 12.0, Lado::Dir, SUAVE);
                    t.caixa(R::new(r.x + 34.0, y + 23.0, r.w - 34.0, 3.0), 1.5, LEVE);
                    t.caixa(R::new(r.x + 34.0, y + 23.0, ((r.w - 34.0) * *n as f32 / max).max(3.0), 3.0), 1.5, c);
                }
                if v.is_empty() { self.aviso(t, R::new(r.x, r.y + 200.0, r.w, 24.0), "Aparecem depois de um minuto de uso"); }
                t.texto("Conta só com um destes widgets na barra", R::new(r.x, r.y + r.h - 20.0, r.w, 22.0), Fonte::Normal, 11.5, Lado::Esq, SUAVE);
            }
            Sistema => self.c_sistema(t, r),
            Processos => {
                let l = self.wd.l.procs.clone();
                self.titulo(t, r, "Mais memória");
                let max = l.first().map_or(1, |x| x.1).max(1) as f32;
                let c = self.matiz("campeao");
                for (i, (nome, b)) in l.iter().enumerate() {
                    let y = r.y + 34.0 + 32.0 * i as f32;
                    t.texto(nome, R::new(r.x, y, r.w - 80.0, 20.0), Fonte::Forte, 12.5, Lado::Esq, BRANCO);
                    t.texto(&tamanho(*b as f64), R::new(r.x, y, r.w, 20.0), Fonte::Normal, 12.0, Lado::Dir, SUAVE);
                    t.caixa(R::new(r.x, y + 22.0, r.w, 3.0), 1.5, LEVE);
                    t.caixa(R::new(r.x, y + 22.0, (r.w * *b as f32 / max).max(3.0), 3.0), 1.5, c);
                }
                if l.is_empty() { self.aviso(t, r, "Lendo..."); }
            }
            Discos => {
                let l = self.wd.l.discos.clone();
                self.titulo(t, r, "Discos");
                let c = self.matiz("disco");
                for (i, (letra, livre, total)) in l.iter().take(4).enumerate() {
                    let y = r.y + 36.0 + 42.0 * i as f32;
                    let v = 1.0 - *livre as f32 / (*total).max(1) as f32;
                    t.texto(&f!("Disco {letra}", "Disk {letra}"), R::new(r.x, y, 120.0, 20.0), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
                    t.texto(&f!("{} livres de {}", "{} free of {}", tamanho(*livre as f64), tamanho(*total as f64)), R::new(r.x, y, r.w, 20.0), Fonte::Normal, 12.0, Lado::Dir, SUAVE);
                    t.caixa(R::new(r.x, y + 24.0, r.w, 6.0), 3.0, LEVE);
                    t.caixa(R::new(r.x, y + 24.0, (r.w * v).max(6.0), 6.0), 3.0, if v >= 0.9 { VERMELHO } else { c });
                }
                if l.is_empty() { self.aviso(t, r, "Lendo..."); }
            }
            Rede => {
                let l = self.wd.l.clone();
                self.titulo(t, r, "Rede");
                let max = l.hist_rede.iter().copied().fold(50_000.0, f32::max);
                grafico(t, R::new(r.x, r.y + 34.0, r.w, 70.0), &l.hist_rede, max, self.matiz("velocidade"));
                let ligada = !l.ip.is_empty(); let tem_rede = self.rede.load(Ordering::Relaxed);
                let linhas = [("Download", format!("{}/s", tamanho(l.rede.0))), ("Upload", format!("{}/s", tamanho(l.rede.1))), ("Conexão", if ligada { l.nome_rede } else { if tem_rede { "…" } else { "Sem rede" }.into() }), ("IP local", l.ip), ("Latência", l.ping.map_or("—".into(), |p| format!("{p} ms")))];
                self.tabela(t, R::new(r.x, r.y + 116.0, r.w, 0.0), &linhas);
            }
            Mercado => self.c_mercado(t, r),
            Conversor => {
                self.titulo(t, r, "Conversor");
                self.campo(t, R::new(r.x, r.y + 34.0, r.w, 40.0), "Valor em reais");
                let v = idioma::numero_puro(&self.wd.campo.replace(if ingles() { ' ' } else { '.' }, "")).parse::<f64>().unwrap_or(1.0);
                t.texto(&f!("R$ {} equivalem a", "R$ {} equals", br(v, 2)), R::new(r.x, r.y + 80.0, r.w, 26.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
                let btc = self.preco("bitcoin").zip(self.preco("dolar")).map(|(b, d)| b.preco * d.preco);
                let linhas: Vec<_> = [("Dólar", "US$", "dolar", 2), ("Euro", "€", "euro", 2), ("Libra", "£", "libra", 2), ("Ouro", "g", "ouro", 3)].into_iter()
                    .map(|(n, s, id, k)| (n, self.preco(id).map_or("…".into(), |c| if s == "g" { format!("{} g", br(v / c.preco, k)) } else { format!("{s} {}", br(v / c.preco, k)) })))
                    .chain([("Bitcoin", btc.map_or("…".into(), |b| br(v / b, 8)))]).collect();
                self.tabela(t, R::new(r.x, r.y + 108.0, r.w, 0.0), &linhas);
            }
            Noticias(k) => {
                self.titulo(t, r, EDITORIAS[k].0);
                t.texto(if k == 4 { "ge.globo" } else { "g1.globo.com" }, R::new(r.x, r.y, r.w, 24.0), Fonte::Normal, 12.0, Lado::Dir, SUAVE);
                let v = self.wd.l.noticias.get(&k).cloned().unwrap_or_default();
                if v.is_empty() { self.aviso(t, r, if self.wd.l.falhou { "Sem conexão com o site. Tentando de novo..." } else { "Buscando..." }); }
                for (i, (tit, link)) in v.into_iter().take(8).enumerate() {
                    let q = R::new(r.x - 8.0, r.y + 32.0 + 48.0 * i as f32, r.w + 16.0, 46.0);
                    self.botao(1, q, 10.0, NENHUMA, LEVE, Acao::Abrir(link));
                    let d = R::new(q.x + 8.0, q.y + 5.0, q.w - 16.0, 36.0);
                    t.texto(&tit, d, Fonte::Corrido, 13.0, Lado::Esq, BRANCO);
                }
            }
            Calculadora => {
                self.titulo(t, r, "Calculadora");
                self.glifo(t, R::new(r.x + r.w - 30.0, r.y - 3.0, 30.0, 30.0), "\u{E8A7}", SUAVE, "calc_windows", 0);
                self.campo(t, R::new(r.x, r.y + 34.0, r.w, 42.0), "Digite uma conta");
                let v = calc::conta(&self.wd.campo).map(calc::escrever);
                t.texto(&v.map_or(String::new(), |v| format!("= {v}")), R::new(r.x, r.y + 80.0, r.w - 4.0, 30.0), Fonte::Forte, 19.0, Lado::Dir, REALCE);
                // A fita: a mais nova embaixo, perto das teclas.
                let fita = self.wd.p.s("fita");
                let l: Vec<&str> = fita.lines().collect();
                let n = l.len().min(4);
                for (i, x) in l[l.len() - n..].iter().enumerate() {
                    let q = R::new(r.x, r.y + 114.0 + 28.0 * (4 - n + i) as f32, r.w, 27.0);
                    self.botao(1, q, 9.0, NENHUMA, LEVE, Acao::Faz("calc_usa", (l.len() - n + i) as i32));
                    t.texto(x, q.folga(-4.0), Fonte::Normal, 12.5, Lado::Dir, SUAVE);
                }
                if n == 0 { t.texto("As últimas contas ficam aqui", R::new(r.x, r.y + 160.0, r.w, 24.0), Fonte::Normal, 12.0, Lado::Centro, SUAVE); }
                let (w, y) = ((r.w - 18.0) / 4.0, r.y + 234.0);
                for (i, c) in "C()÷789×456−123+0,%=".chars().enumerate() {
                    let c = if c == ',' { idioma::decimal() } else { c };
                    let q = R::new(r.x + (w + 6.0) * (i % 4) as f32, y + 47.0 * (i / 4) as f32, w, 41.0);
                    self.faz(t, q, &c.to_string(), c == '=', "calc", c as i32);
                }
            }
            Agenda => self.c_agenda(t, r),
            Cadernos => self.c_cadernos(t, r),
            Letra => self.c_letra(t, r),
            Espacos => {
                self.titulo(t, r, "Espaços");
                t.texto("Win + Ctrl + Alt + número", R::new(r.x, r.y, r.w - 32.0, 24.0), Fonte::Normal, 12.0, Lado::Dir, SUAVE);
                self.glifo(t, R::new(r.x + r.w - 26.0, r.y - 3.0, 30.0, 30.0), "\u{E70F}", SUAVE, "esp_criar", 0);
                for n in 0..10usize {
                    let q = R::new(r.x - 8.0, r.y + 32.0 + 40.0 * n as f32, r.w + 16.0, 38.0);
                    let itens = self.esp.itens(n).to_vec();
                    let nome = if n == 0 { Some(tr("Última sessão").to_string()) } else { self.esp.v.get(n - 1).map(|e| e.nome.clone()).filter(|x| *x != espacos::nome_padrao(n)) };
                    let cheio = !itens.is_empty();
                    if cheio || n > 0 { self.botao(1, q, 12.0, NENHUMA, LEVE, Acao::Faz(if cheio { "espaco_abre" } else { "espaco_guarda" }, n as i32)); }
                    let b = R::new(q.x + 8.0, q.y + 7.0, 24.0, 24.0);
                    t.caixa(b, 8.0, if cheio { REALCE } else { LEVE });
                    t.texto(&n.to_string(), b, Fonte::Forte, 12.5, Lado::Centro, if cheio { ESCURO } else { SUAVE });
                    let d = R::new(q.x + 42.0, q.y, 110.0, q.h);
                    if let Some(x) = nome.as_ref().filter(|_| n == 0 || cheio) { t.texto(x, d, Fonte::Forte, 13.0, Lado::Esq, if cheio { BRANCO } else { SUAVE }); }
                    if !cheio {
                        t.texto(if n == 0 { "aparece no próximo uso" } else { "Guardar o que está aberto" }, R::new(if n == 0 { q.x + 150.0 } else { d.x }, q.y, 220.0, q.h), Fonte::Normal, 12.5, Lado::Esq, SUAVE);
                        continue;
                    }
                    let mut vistos: Vec<&str> = vec![];
                    let x0 = if nome.is_some() { q.x + 156.0 } else { d.x };
                    let cabem = ((q.x + q.w - 40.0 - x0) / 28.0) as usize;
                    for i in &itens {
                        let chave = if i.chave.is_empty() { &i.abrir } else { &i.chave };
                        if vistos.contains(&chave.as_str()) || vistos.len() >= cabem { continue; }
                        let c = R::new(x0 + 28.0 * vistos.len() as f32, q.y + 8.0, 22.0, 22.0);
                        if i.pagina() { t.icone("\u{E774}", c, 17.0, SUAVE); } else { match self.icone(chave, &i.abrir) { Some(b) => t.icone_app(&b, c), None => t.icone("\u{ECAA}", c, 17.0, SUAVE) } }
                        vistos.push(chave);
                    }
                    if n > 0 && self.sobre(1, q) { self.glifo(t, R::new(q.x + q.w - 34.0, q.y + 6.0, 26.0, 26.0), "\u{E711}", SUAVE, "espaco_x", n as i32); }
                }
                t.texto("Clique abre. Um espaço cheio só é trocado depois de apagado.", R::new(r.x, r.y + r.h - 22.0, r.w, 20.0), Fonte::Normal, 11.5, Lado::Esq, SUAVE);
            }
            Recentes | Baixados => {
                let l = if k == Recentes { self.wd.l.recentes.clone() } else { self.wd.l.baixados.clone() };
                self.titulo(t, r, if k == Recentes { "Arquivos recentes" } else { "Últimos downloads" });
                if k == Baixados && self.wd.l.baixando.is_empty() { self.faz(t, R::new(r.x + r.w - 92.0, r.y - 1.0, 92.0, 26.0), "Organizar", false, "org_ver", 0); }
                if k == Baixados && !self.wd.l.baixando.is_empty() {
                    let v = &self.wd.l.baixando;
                    t.texto(&f!("baixando {} · {}/s", "downloading {} · {}/s", tamanho(v.iter().map(|x| x.tem as f64).sum()), tamanho(v.iter().map(|x| x.vel).sum())), R::new(r.x, r.y, r.w, 24.0), Fonte::Normal, 12.0, Lado::Dir, REALCE);
                }
                if l.is_empty() { self.aviso(t, r, "Nada por aqui"); }
                for (i, (nome, _)) in l.iter().enumerate() {
                    let q = R::new(r.x - 8.0, r.y + 32.0 + 32.0 * i as f32, r.w + 16.0, 32.0);
                    self.botao(1, q, 10.0, NENHUMA, LEVE, Acao::Faz(if k == Recentes { "recente" } else { "baixado" }, i as i32));
                    t.icone("\u{E8A5}", R::new(q.x + 4.0, q.y, 26.0, q.h), 14.0, REALCE);
                    t.texto(nome, R::new(q.x + 36.0, q.y, q.w - 44.0, q.h), Fonte::Normal, 13.0, Lado::Esq, BRANCO);
                }
            }
        }
    }
    fn tabela(&self, t: &Tela, r: R, linhas: &[(&str, String)]) {
        for (i, (a, b)) in linhas.iter().enumerate() {
            let q = R::new(r.x, r.y + 28.0 * i as f32, r.w, 28.0);
            t.texto(a, q, Fonte::Normal, 13.0, Lado::Esq, SUAVE);
            t.texto(b, R::new(q.x + 80.0, q.y, q.w - 80.0, q.h), Fonte::Forte, 13.0, Lado::Dir, BRANCO);
        }
    }
    fn par(&mut self, t: &Tela, r: R, a: &str, ca: &'static str, b: &str, cb: &'static str) {
        let w = (r.w - 8.0) / 2.0;
        self.faz(t, R::new(r.x, r.y, w, r.h), a, true, ca, 1);
        self.faz(t, R::new(r.x + w + 8.0, r.y, w, r.h), b, false, cb, 0);
    }

    fn c_relogio(&mut self, t: &Tela, r: R) {
        let h = agora();
        let raio = ((r.h - 56.0) / 2.0).min(r.w / 2.0);
        let c = self.cor_h(215.0);
        ponteiros(t, (r.x + r.w / 2.0, r.y + raio), raio, h.wHour, h.wMinute, Some(h.wSecond), c);
        t.texto(&format!("{:02}:{:02}", h.wHour, h.wMinute), R::new(r.x, r.y + r.h - 50.0, r.w, 28.0), Fonte::Forte, 21.0, Lado::Centro, BRANCO);
        t.texto(&data_longa(), R::new(r.x, r.y + r.h - 20.0, r.w, 18.0), Fonte::Normal, 12.0, Lado::Centro, SUAVE);
    }
    /// O painel do relógio: notificações em cima, calendário e tempo de foco embaixo.
    fn c_dia(&mut self, t: &Tela, r: R) {
        const LINHA_AVISO: f32 = 60.0;
        self.titulo(t, r, "Notificações");
        let v = avisos::LISTA.lock().unwrap().clone();
        let silencio = self.cfg.op(Op::Avisos) == 1;
        self.glifo(t, R::new(r.x + r.w - 30.0, r.y - 3.0, 30.0, 30.0), if silencio { "\u{E7ED}" } else { "\u{EA8F}" }, if silencio { REALCE } else { SUAVE }, "avisos_silencio", 0);
        if !v.is_empty() { self.faz(t, R::new(r.x + r.w - 104.0, r.y - 1.0, 68.0, 26.0), "Limpar", false, "avisos_limpa", 0); }
        let baixo = 322.0;
        let area = R::new(r.x - 6.0, r.y + 36.0, r.w + 12.0, r.h - baixo - 46.0);
        if v.is_empty() {
            let m = area.y + area.h / 2.0;
            match avisos::FALTA.load(Ordering::Relaxed) {
                0 => { t.icone("\u{EA8F}", R::new(area.x, m - 34.0, area.w, 30.0), 22.0, SUAVE); self.aviso(t, R::new(r.x, m + 2.0, r.w, 24.0), if silencio { "Nada novo. Os avisos estão em silêncio." } else { "Nenhuma notificação nova" }); }
                f => {
                    self.aviso(t, R::new(r.x, m - 40.0, r.w, 24.0), if f == 1 { "As notificações estão desligadas no Windows" } else { "O Windows não deixou ler as notificações" });
                    self.faz(t, R::new(r.x + r.w / 2.0 - 80.0, m - 4.0, 160.0, 34.0), "Abrir no Windows", true, "avisos_liga", f as i32);
                }
            }
        }
        let total = v.len() as f32 * LINHA_AVISO;
        self.wd.x.rola_avisos = self.wd.x.rola_avisos.clamp(0.0, (total - area.h).max(0.0));
        let rola = self.wd.x.rola_avisos;
        t.recortar(area, 14.0);
        for (i, n) in v.iter().enumerate() {
            let q = R::new(area.x, area.y + LINHA_AVISO * i as f32 - rola, area.w, LINHA_AVISO - 4.0);
            if q.y + q.h < area.y || q.y > area.y + area.h { continue; }
            // Só a parte visível responde ao clique.
            let (y0, y1) = (q.y.max(area.y), (q.y + q.h).min(area.y + area.h));
            self.botao(1, R::new(q.x, y0, q.w, (y1 - y0).max(0.0)), 14.0, CARTAO, LEVE, Acao::AbrirAviso(n.id));
            let i = R::new(q.x + 12.0, q.y + 13.0, 30.0, 30.0);
            match self.icone_do_aviso(n) { Some(b) => t.icone_app(&b, i), None => t.icone("\u{EA8F}", i, 18.0, REALCE) }
            let x = R::new(q.x + 54.0, q.y + 8.0, q.w - 54.0 - 40.0, 20.0);
            let quando = avisos::ha_quanto(n.quando);
            t.texto(&n.titulo, x, Fonte::Forte, 13.0, Lado::Esq, BRANCO);
            let baixo = if n.texto.is_empty() { &n.app } else { &n.texto };
            t.texto(baixo, R::new(x.x, q.y + 28.0, q.w - 54.0 - 56.0, 18.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
            t.texto(&quando, R::new(q.x, q.y + 28.0, q.w - 12.0, 18.0), Fonte::Normal, 11.0, Lado::Dir, SUAVE);
            let b = R::new(q.x + q.w - 32.0, q.y + 5.0, 24.0, 24.0);
            if b.y >= area.y && b.y + b.h <= area.y + area.h {
                let e = self.botao(1, b, 12.0, NENHUMA, cor(0xFFFFFF, 0.16), Acao::ApagarAviso(n.id));
                t.icone("\u{E711}", b, 9.5 * e, SUAVE);
            }
        }
        t.soltar();
        let y = r.y + r.h - baixo;
        t.caixa(R::new(r.x, y - 2.0, r.w, 1.0), 0.0, LINHA);
        t.texto(&data_longa(), R::new(r.x, y + 6.0, r.w, 22.0), Fonte::Normal, 12.5, Lado::Esq, SUAVE);
        self.c_calendario(t, R::new(r.x, y + 32.0, r.w, 240.0));
        // Tempo de foco, o mesmo do Pomodoro.
        let p = R::new(r.x, r.y + r.h - 34.0, r.w, 34.0);
        let x = &self.wd.t.pomo;
        let (anda, resta) = (x.anda(), relogio_de(x.resta()));
        if anda { t.texto(&f!("{resta} de {}", "{resta} of {}", tr(if self.wd.t.pausa { "pausa" } else { "foco" })), R::new(p.x, p.y, 180.0, p.h), Fonte::Forte, 14.0, Lado::Esq, BRANCO); } else {
            let f = self.wd.p.n("foco", 25);
            self.glifo(t, R::new(p.x, p.y + 2.0, 30.0, 30.0), "\u{E738}", BRANCO, "foco", -5);
            t.texto(&format!("{f} min"), R::new(p.x + 30.0, p.y, 64.0, p.h), Fonte::Forte, 13.0, Lado::Centro, BRANCO);
            self.glifo(t, R::new(p.x + 94.0, p.y + 2.0, 30.0, 30.0), "\u{E710}", BRANCO, "foco", 5);
        }
        self.faz(t, R::new(p.x + p.w - 96.0, p.y, 96.0, p.h), if anda { "Pausar" } else { "Foco" }, !anda, "pomo", 0);
    }
    pub fn icone_do_aviso(&mut self, n: &avisos::Notif) -> Option<Icone> { if n.aumid.is_empty() { None } else { self.icone(&format!("aviso {}", n.aumid), &avisos::caminho(n)) } }
    fn c_agenda(&mut self, t: &Tela, r: R) {
        self.c_calendario(t, R::new(r.x, r.y, r.w, 250.0));
        let dia = Data::de_dias(self.wd.x.dia);
        let mes = tr(MESES[dia.m as usize - 1]);
        t.texto(&f!("{}, {} de {mes}", "{0}, {mes} {1}", tr(SEMANA[dia.semana()]), dia.d), R::new(r.x, r.y + 258.0, r.w, 24.0), Fonte::Forte, 13.5, Lado::Esq, BRANCO);
        self.campo(t, R::new(r.x, r.y + 286.0, r.w, 36.0), "Compromisso, com hora se quiser");
        let mut l: Vec<_> = self.wd.p.tarefas().into_iter().enumerate().filter(|(_, x)| x.data == Some(dia)).map(|(i, x)| match x.texto.rsplit_once(" · ") {
            Some((n, h)) => (i, n.to_string(), h.to_string(), x.feita), None => (i, x.texto, String::new(), x.feita) }).collect();
        l.sort_by(|a, b| a.2.cmp(&b.2));
        let lembretes = self.wd.p.do_dia(dia);
        let mut y = r.y + 332.0;
        let campo = self.wd.campo.trim().to_string();
        if !campo.is_empty() {
            // Mostra o que foi entendido antes do Enter.
            let h = agora();
            let l = agenda::entender(&campo, dia, Data::hoje(), h.wHour as i32 * 60 + h.wMinute as i32);
            let s = format!("{} · {}{}{}", l.texto, l.data.quando(), l.min.map_or(String::new(), |_| f!(" às {}", " at {}", l.hora())), if l.rep > 0 { format!(" · {}", tr(agenda::REPETE[l.rep as usize % 5])) } else { String::new() });
            t.texto(&s, R::new(r.x + 2.0, y - 6.0, r.w - 4.0, 18.0), Fonte::Normal, 11.5, Lado::Esq, REALCE);
            y += 18.0;
        } else if l.is_empty() && lembretes.is_empty() { t.texto("Nada marcado. Ex.: “Dentista 15:00” ou “Aluguel todo dia 5”", R::new(r.x, y, r.w, 40.0), Fonte::Corrido, 12.0, Lado::Esq, SUAVE); }
        let c = self.cor_h(330.0);
        let fim = r.y + r.h;
        // Primeiro o que se repete, que não tem como marcar como feito.
        for (i, x) in lembretes.iter().take(((fim - y) / 34.0) as usize) {
            let q = R::new(r.x, y, r.w, 32.0);
            t.icone("\u{E8EE}", R::new(q.x, q.y, 20.0, q.h), 12.0, c);
            t.texto(&x.texto, R::new(q.x + 26.0, q.y, q.w - 150.0, q.h), Fonte::Normal, 13.0, Lado::Esq, BRANCO);
            t.texto(&format!("{} {}", tr(agenda::REPETE[x.rep as usize % 5]), if x.min.is_some() { x.hora() } else { String::new() }), R::new(q.x, q.y, q.w - 30.0, q.h), Fonte::Normal, 11.0, Lado::Dir, SUAVE);
            self.glifo(t, R::new(q.x + q.w - 26.0, q.y + 3.0, 26.0, 26.0), "\u{E711}", SUAVE, "lembrete_x", *i as i32);
            y += 34.0;
        }
        if fim - y > 34.0 { self.lista(t, R::new(r.x, y, r.w, fim - y - 14.0), &l, "tarefa", "tarefa_x", c); }
    }

    // ---------- Cadernos: cada um tem páginas, e a primeira linha é o título ----------

    fn cads(&self) -> Vec<(i64, String)> { self.wd.p.s("cadernos").lines().filter_map(|l| l.split_once('|')).filter_map(|(i, n)| Some((i.parse().ok()?, n.into()))).collect() }
    fn por_cads(&mut self, v: &[(i64, String)]) { let s: Vec<_> = v.iter().map(|(i, n)| format!("{i}|{n}")).collect(); self.wd.p.por("cadernos", s.join("\n")); }
    fn cad_atual(&self) -> Option<i64> { self.cads().get(self.wd.x.cad).map(|c| c.0) }
    fn pags(&self) -> Vec<String> { self.cad_atual().map_or(vec![], |i| self.wd.p.s(&format!("caderno{i}")).split(FOLHA).map(|x| x.to_string()).collect()) }
    fn por_pags(&mut self, v: &[String]) { if let Some(i) = self.cad_atual() { self.wd.p.por(&format!("caderno{i}"), v.join(&FOLHA.to_string())); } }
    /// Põe no campo a página escolhida; sem nenhum caderno, pede o nome do primeiro.
    fn abrir_pagina(&mut self) {
        let n = self.cads().len();
        self.wd.x.cad = self.wd.x.cad.min(n.saturating_sub(1));
        let v = self.pags();
        self.wd.x.pag = self.wd.x.pag.min(v.len().saturating_sub(1));
        self.wd.x.nomeando = n == 0;
        self.wd.x.apagar = None;
        self.wd.campo = v.get(self.wd.x.pag).cloned().unwrap_or_default();
        self.wd.caixa = Default::default(); // desfazer é de cada página
    }
    fn c_cadernos(&mut self, t: &Tela, r: R) {
        let (cads, pags) = (self.cads(), self.pags());
        self.titulo(t, r, "Cadernos");
        let (a, b) = (R::new(r.x, r.y + 34.0, 160.0, r.h - 34.0), R::new(r.x + 172.0, r.y + 34.0, 160.0, r.h - 34.0));
        let titulos: Vec<String> = pags.iter().map(|p| p.lines().find(|l| !l.trim().is_empty()).unwrap_or(tr("Página vazia")).to_string()).collect();
        let nomes: Vec<String> = cads.into_iter().map(|c| c.1).collect();
        let (cad, pag, nomeando) = (self.wd.x.cad, self.wd.x.pag, self.wd.x.nomeando);
        let cabem = ((a.h - 42.0) / 36.0) as usize;
        for (q, lista, sel, abre, tira, folha) in [(a, nomes, cad, "cad", "cad_x", false), (b, titulos, pag, "pag", "pag_x", true)] {
            // Lista comprida: a escolhida fica sempre à vista.
            let de = (sel + 1).saturating_sub(cabem);
            for (i, nome) in lista.iter().enumerate().skip(de).take(cabem) {
                let l = R::new(q.x, q.y + 36.0 * (i - de) as f32, q.w, 34.0);
                self.botao(1, l, 10.0, if i == sel && !nomeando { cor(0xFFFFFF, 0.13) } else { NENHUMA }, LEVE, Acao::Faz(abre, i as i32));
                if !folha { let c = self.cor_h(i as f32 * 47.0 + 210.0); t.caixa(R::new(l.x + 9.0, l.y + 9.0, 5.0, 16.0), 2.5, c); }
                let dx = if folha { 10.0 } else { 22.0 };
                t.texto(nome, R::new(l.x + dx, l.y, l.w - dx - 30.0, l.h), Fonte::Forte, 12.5, Lado::Esq, BRANCO);
                // Apagar só vale no segundo clique.
                let certeza = self.wd.x.apagar == Some((folha, i as i32));
                if self.sobre(1, l) || certeza { self.glifo(t, R::new(l.x + l.w - 29.0, l.y + 4.0, 26.0, 26.0), if certeza { "\u{E74D}" } else { "\u{E711}" }, if certeza { VERMELHO } else { SUAVE }, tira, i as i32); }
            }
        }
        self.faz(t, R::new(a.x, a.y + a.h - 32.0, a.w, 32.0), "Novo caderno", false, "cad_novo", 0);
        if !pags.is_empty() { self.faz(t, R::new(b.x, b.y + b.h - 32.0, b.w, 32.0), "Nova página", false, "pag_nova", 0); }
        let e = R::new(r.x + 344.0, r.y + 34.0, r.w - 344.0, r.h - 34.0);
        if nomeando {
            self.campo(t, R::new(e.x, e.y, e.w, 40.0), "Nome do caderno e Enter");
            t.texto("Por exemplo: Trabalho, Receitas, Ideias.", R::new(e.x, e.y + 46.0, e.w, 24.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
        } else if self.wd.x.apagar.is_some() {
            t.caixa(e, 12.0, cor(0xFFFFFF, 0.08));
            self.aviso(t, e, "Clique na lixeira para apagar de vez.");
        } else { self.escrita(t, e, "A primeira linha é o título. Salva sozinho."); }
    }
    /// Área de texto livre, de várias linhas.
    fn escrita(&mut self, t: &Tela, a: R, dica: &str) {
        t.caixa(a, 12.0, cor(0xFFFFFF, 0.08));
        let d = a.folga(-12.0);
        self.wd.caixa.pintar_bloco(t, &self.wd.campo, d, 13.5, dica);
    }
    fn c_letra(&mut self, t: &Tela, r: R) {
        let nome = if self.m.ativa { self.m.titulo.clone() } else { tr("Letra").into() };
        self.titulo(t, r, &nome);
        let a = R::new(r.x, r.y + 34.0, r.w, r.h - 34.0);
        if self.wd.x.letra.is_empty() {
            let dica = if self.cfg.op(Op::Letras) == 1 { "" } else { tr(" Ou ligue \"Letra das músicas\" em Configurações, Recursos, para buscar na internet.") };
            t.texto(&f!("Sem letra para esta faixa.\n\nGuarde um arquivo .lrc na pasta Músicas com o nome \"Artista - Título.lrc\".{dica}", "No lyrics for this track.\n\nPut an .lrc file in the Music folder named \"Artist - Title.lrc\".{dica}"), R::new(a.x, a.y + 70.0, a.w, 170.0), Fonte::Corrido, 13.0, Lado::Centro, SUAVE);
            return;
        }
        let atual = self.linha_da_letra();
        let meio = self.suave("letra".into(), atual.map_or(0.0, |i| i as f32));
        t.recortar(a, 0.0);
        for i in 0..self.wd.x.letra.len() {
            let d = i as f32 - meio;
            if d.abs() > 5.0 { continue; }
            let e = atual == Some(i);
            let s = self.wd.x.letra[i].1.clone();
            t.texto(&s, R::new(a.x, a.y + a.h / 2.0 - 17.0 + 38.0 * d, a.w, 34.0), Fonte::Forte, if e { 16.0 } else { 13.5 }, Lado::Centro, if e { BRANCO } else { com_alfa(SUAVE, (0.75 - d.abs() * 0.12).max(0.1)) });
        }
        t.soltar();
    }
    fn c_mundo(&mut self, t: &Tela, r: R) {
        self.titulo(t, r, "Hora mundial");
        let d = agora().wDay;
        for (i, (nome, _)) in CIDADES.iter().enumerate() {
            let (h, m, dia) = hora_em(i);
            let y = r.y + 34.0 + 33.0 * i as f32;
            t.icone(if (6..18).contains(&h) { "\u{E706}" } else { "\u{E708}" }, R::new(r.x - 4.0, y, 24.0, 30.0), 13.0, if (6..18).contains(&h) { AMBAR } else { self.cor_h(235.0) });
            t.texto(nome, R::new(r.x + 28.0, y, 150.0, 30.0), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
            // Virada de mês: 1 depois de 31 ainda é amanhã.
            let quando = if dia == d { "" } else if dia == d + 1 || (dia == 1 && d > 27) { "amanhã" } else { "ontem" };
            t.texto(quando, R::new(r.x, y, r.w - 50.0, 30.0), Fonte::Normal, 11.5, Lado::Dir, SUAVE);
            t.texto(&format!("{h:02}:{m:02}"), R::new(r.x, y, r.w, 30.0), Fonte::Forte, 14.0, Lado::Dir, BRANCO);
        }
    }
    pub fn c_calendario(&mut self, t: &Tela, r: R) {
        let hoje = Data::hoje();
        let n = hoje.a * 12 + hoje.m - 1 + self.wd.mes;
        let p = Data { a: n.div_euclid(12), m: n.rem_euclid(12) + 1, d: 1 };
        let mes = tr(MESES[p.m as usize - 1]);
        self.titulo(t, R::new(r.x, r.y, r.w - 60.0, 24.0), &format!("{}{} {}", mes[..1].to_uppercase(), &mes[1..], p.a));
        self.glifo(t, R::new(r.x + r.w - 58.0, r.y - 3.0, 30.0, 30.0), "\u{E76B}", SUAVE, "mes", -1);
        self.glifo(t, R::new(r.x + r.w - 28.0, r.y - 3.0, 30.0, 30.0), "\u{E76C}", SUAVE, "mes", 1);
        let (lx, ly) = (r.w / 7.0, (r.h - 56.0) / 6.0);
        for (i, s) in ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"].into_iter().enumerate() { t.texto(s, R::new(r.x + lx * i as f32, r.y + 32.0, lx, 20.0), Fonte::Normal, 10.5, Lado::Centro, SUAVE); }
        // Os meses ficam lado a lado, e a troca desliza de um para o outro.
        let v = self.suave("p1_mes".into(), self.wd.mes as f32);
        let passo = r.w + 14.0;
        t.recortar(R::new(r.x - 2.0, r.y + 52.0, r.w + 4.0, ly * 6.0 + 4.0), 0.0);
        for m in v.floor() as i32..=v.ceil() as i32 {
            let dx = ((m as f32 - v) * passo * self.esc).round() / self.esc;
            self.dias_do_mes(t, R::new(r.x + dx, r.y, r.w, r.h), m);
        }
        t.soltar();
    }
    /// Os dias de um mês, contado a partir do atual. Só os do mês escolhido recebem cliques.
    fn dias_do_mes(&mut self, t: &Tela, r: R, mes: i32) {
        let hoje = Data::hoje();
        let n = hoje.a * 12 + hoje.m - 1 + mes;
        let p = Data { a: n.div_euclid(12), m: n.rem_euclid(12) + 1, d: 1 };
        let (lx, ly) = (r.w / 7.0, (r.h - 56.0) / 6.0);
        let mut com_prazo: Vec<i32> = self.wd.p.tarefas().iter().filter(|t| !t.feita).filter_map(|t| t.data.map(|d| d.dias())).collect();
        let ini = p.dias() - p.semana() as i32;
        let lembretes = self.wd.p.lembretes();
        com_prazo.extend((0..42).map(|i| Data::de_dias(ini + i)).filter(|d| lembretes.iter().any(|l| l.cai_em(*d))).map(|d| d.dias()));
        let c = self.cor_h(330.0);
        let marca = (self.cartao_aberto() == Some(Agenda)).then_some(self.wd.x.dia);
        for i in 0..42 {
            let d = Data::de_dias(ini + i);
            let q = R::new(r.x + lx * (i % 7) as f32, r.y + 54.0 + ly * (i / 7) as f32, lx, ly);
            let e = d == hoje;
            let m = (q.x + lx / 2.0, q.y + ly / 2.0);
            let raio = (lx.min(ly) / 2.0 - 1.0).min(15.0);
            let volta = R::new(m.0 - raio, m.1 - raio, 2.0 * raio, 2.0 * raio);
            if mes == self.wd.mes { self.botao(1, volta, raio, NENHUMA, LEVE, Acao::Faz("dia", d.dias())); }
            if e { t.caixa(volta, raio, c); }
            if marca == Some(d.dias()) { t.contorno(volta.folga(1.5), raio + 1.5, 1.5, REALCE); }
            let claro = self.tela.tema_atual().claro;
            t.cru(e);
            t.texto(&d.d.to_string(), q, if e { Fonte::Forte } else { Fonte::Normal }, 12.0, Lado::Centro, if e { if claro { BRANCO } else { ESCURO } } else if d.m == p.m { BRANCO } else { cor(0xFFFFFF, 0.30) });
            t.cru(false);
            if com_prazo.contains(&d.dias()) { t.caixa(R::new(m.0 - 1.5, m.1 + raio - 4.0, 3.0, 3.0), 1.5, if e { BRANCO } else { c }); }
        }
    }
    fn c_ano(&mut self, t: &Tela, r: R) {
        let d = Data::hoje();
        self.titulo(t, r, &d.a.to_string());
        let (n, tot) = (d.do_ano(), d.total_do_ano());
        let c = self.matiz("ano");
        // Um ponto por semana.
        for i in 0..53 {
            let q = R::new(r.x + 15.4 * (i % 17) as f32, r.y + 38.0 + 15.4 * (i / 17) as f32, 10.0, 10.0);
            let s = (n - 1) / 7;
            t.caixa(q, 3.0, if i < s { c } else if i == s { AMBAR } else { LINHA });
        }
        self.tabela(t, R::new(r.x, r.y + 108.0, r.w, 0.0), &[("Dia do ano", f!("{n} de {tot}", "{n} of {tot}")), ("Semana", if ingles() { d.numero_semana().to_string() } else { format!("{}ª", d.numero_semana()) }), ("Para o ano novo", { let f = tot - n + 1; if f == 1 { tr("1 dia").into() } else { f!("{f} dias", "{f} days") } })]);
    }
    /// O caminho do sol entre o nascer e o pôr, com ele no lugar de agora.
    fn arco_do_sol(&self, t: &Tela, r: R) {
        let (n, p) = self.wd.l.clima.as_ref().and_then(|c| c.dias.first()).filter(|d| d.poe > d.nasce).map_or((360.0, 1080.0), |d| (d.nasce as f32, d.poe as f32));
        let h = agora();
        let m = h.wHour as f32 * 60.0 + h.wMinute as f32;
        let dia = (n..=p).contains(&m);
        let v = if dia { (m - n) / (p - n) } else { (m - p).rem_euclid(1440.0) / (1440.0 - (p - n)) };
        let pt = |v: f32| (r.x + r.w * v, r.y + r.h - (r.h - 14.0) * (std::f32::consts::PI * v).sin());
        let trecho = |a: f32, b: f32| -> Vec<(f32, f32)> { (0..=40).map(|i| pt(a + (b - a) * i as f32 / 40.0)).collect() };
        let c = if dia { AMBAR } else { self.cor_h(230.0) };
        t.traco(&trecho(0.0, 1.0), 2.0, LINHA);
        if v > 0.01 { t.traco(&trecho(0.0, v), 2.4, c); }
        t.caixa(R::new(r.x - 30.0, r.y + r.h, r.w + 60.0, 1.0), 0.0, LINHA);
        let (x, y) = pt(v);
        t.caixa(R::new(x - 14.0, y - 14.0, 28.0, 28.0), 14.0, com_alfa(c, 0.22));
        if dia { t.caixa(R::new(x - 9.0, y - 9.0, 18.0, 18.0), 9.0, c); } else { desenhar_lua(t, (x, y), 9.0, lua(Data::hoje().dias() as f64) as f32); }
    }
    fn c_sol(&mut self, t: &Tela, r: R) {
        self.titulo(t, r, "Sol");
        self.arco_do_sol(t, R::new(r.x + 34.0, r.y + 36.0, r.w - 68.0, 78.0));
        match self.wd.l.clima.as_ref().and_then(|c| c.dias.first()).cloned() {
            Some(d) => self.tabela(t, R::new(r.x, r.y + 122.0, r.w, 0.0), &[("Nascer", hm(d.nasce as i64)), ("Pôr do sol", hm(d.poe as i64)), ("Luz do dia", format!("{} · UV {} ({})", duracao(d.poe.saturating_sub(d.nasce) as u64), d.uv.round(), tr(nome_uv(d.uv))))]),
            None => self.sem_clima(t, R::new(r.x, r.y + 134.0, r.w, 60.0)),
        }
    }
    fn sem_clima(&mut self, t: &Tela, r: R) {
        if self.wd.p.lugar().is_none() { self.faz(t, R::new(r.x + r.w / 2.0 - 80.0, r.y + r.h / 2.0 - 17.0, 160.0, 34.0), "Escolher cidade", true, "cidade", 0); }
        else { self.aviso(t, r, if self.wd.l.falhou { "Sem conexão. Tentando de novo..." } else { "Buscando o clima..." }); }
    }
    fn c_lua(&mut self, t: &Tela, r: R) {
        let h = agora();
        let d = Data::hoje().dias() as f64 + h.wHour as f64 / 24.0;
        let f = lua(d);
        self.titulo(t, r, nome_lua(f));
        desenhar_lua(t, (r.x + r.w / 2.0, r.y + 86.0), 44.0, f as f32);
        let faltam = |alvo: f64| { let n = ((alvo - f).rem_euclid(1.0) * 29.53).round() as i32; match n { 0 | 30 => tr("hoje").into(), 1 => tr("amanhã").into(), n => f!("em {n} dias", "in {n} days") } };
        let luz = (1.0 - (f * std::f64::consts::TAU).cos()) / 2.0;
        self.tabela(t, R::new(r.x, r.y + 138.0, r.w, 0.0), &[("Iluminada", format!("{}%", (luz * 100.0).round())), ("Próxima cheia", faltam(0.5)), ("Próxima nova", faltam(1.0))]);
    }
    fn c_clima(&mut self, t: &Tela, r: R, inteiro: bool) {
        let cidade = self.wd.p.s("cidade");
        if inteiro && (self.wd.editando || self.wd.p.lugar().is_none()) {
            self.titulo(t, r, "Sua cidade");
            self.campo(t, R::new(r.x, r.y + 36.0, r.w, 40.0), "Digite e aperte Enter");
            t.texto(if self.wd.erro { "Não encontrei. Confira o nome e a conexão." } else { "O nome vai para o Open-Meteo, que devolve a previsão." }, R::new(r.x, r.y + 82.0, r.w, 24.0), Fonte::Normal, 12.0, Lado::Esq, if self.wd.erro { VERMELHO } else { SUAVE });
            return;
        }
        self.titulo(t, R::new(r.x, r.y, r.w - 34.0, 24.0), if cidade.is_empty() { "Clima" } else { &cidade });
        self.glifo(t, R::new(r.x + r.w - 28.0, r.y - 3.0, 30.0, 30.0), "\u{E70F}", SUAVE, "cidade", 0);
        let Some(c) = self.wd.l.clima.clone() else { return self.sem_clima(t, R::new(r.x, r.y + 30.0, r.w, r.h - 30.0)) };
        let (e, nome) = ceu(c.codigo, c.dia);
        t.texto(e, R::new(r.x - 2.0, r.y + 30.0, 60.0, 60.0), Fonte::Emoji, 38.0, Lado::Centro, BRANCO);
        t.texto(&format!("{}°", c.temp.round()), R::new(r.x + 66.0, r.y + 32.0, 90.0, 54.0), Fonte::Forte, 38.0, Lado::Esq, BRANCO);
        let (tx, ty, tw) = if inteiro { (r.x + 152.0, r.y + 38.0, r.w - 152.0) } else { (r.x, r.y + 92.0, r.w) };
        t.texto(nome, R::new(tx, ty, tw, 20.0), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
        t.texto(&f!("Sensação de {}°", "Feels like {}°", c.sensacao.round()), R::new(tx, ty + 20.0, tw, 18.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
        let mut y = r.y + 138.0;
        if inteiro {
            y = r.y + 100.0;
            let q = R::new(r.x, y, r.w, 84.0);
            t.caixa(q, 14.0, CARTAO);
            for (i, h) in c.horas.iter().skip(1).step_by(2).take(6).enumerate() {
                let x = R::new(q.x + q.w / 6.0 * i as f32, 0.0, q.w / 6.0, 0.0);
                t.texto(&format!("{}h", h.hora), R::new(x.x, y + 6.0, x.w, 16.0), Fonte::Normal, 11.0, Lado::Centro, SUAVE);
                t.texto(ceu(h.codigo, h.dia).0, R::new(x.x, y + 21.0, x.w, 26.0), Fonte::Emoji, 16.0, Lado::Centro, BRANCO);
                t.texto(&format!("{}°", h.temp.round()), R::new(x.x, y + 47.0, x.w, 16.0), Fonte::Forte, 12.0, Lado::Centro, BRANCO);
                t.texto(&format!("{}%", h.chuva), R::new(x.x, y + 63.0, x.w, 14.0), Fonte::Normal, 10.5, Lado::Centro, if h.chuva >= 30.0 { self.cor_h(205.0) } else { SUAVE });
            }
            y += 96.0;
        }
        let passo = if inteiro { 30.0 } else { 27.0 };
        let n = if inteiro { 5 } else { 4 };
        for (i, d) in c.dias.iter().skip(1).take(n).enumerate() {
            let q = R::new(r.x, y + passo * i as f32, r.w, passo);
            let nome = if i == 0 { tr("amanhã").to_string() } else { Data::de_iso(&d.data).map_or(String::new(), |x| tr(SEMANA[x.semana()]).into()) };
            t.texto(&nome, R::new(q.x, q.y, 70.0, q.h), Fonte::Normal, 12.5, Lado::Esq, SUAVE);
            t.texto(ceu(d.codigo, true).0, R::new(q.x + q.w * 0.40, q.y, 28.0, q.h), Fonte::Emoji, 15.0, Lado::Centro, BRANCO);
            t.texto(&format!("{}°", d.max.round()), R::new(q.x, q.y, q.w - 34.0, q.h), Fonte::Forte, 12.5, Lado::Dir, BRANCO);
            t.texto(&format!("{}°", d.min.round()), q, Fonte::Normal, 12.5, Lado::Dir, SUAVE);
        }
        if inteiro {
            t.texto(&f!("Umidade {}%   Vento {} km/h {}", "Humidity {}%   Wind {} km/h {}", c.umidade.round(), c.vento.round(), tr(rumo(c.direcao))), R::new(r.x, y + 154.0, r.w, 22.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
            t.texto("Dados do Open-Meteo", R::new(r.x, y + 176.0, r.w, 20.0), Fonte::Normal, 11.0, Lado::Esq, SUAVE);
        }
    }
    fn c_ar(&mut self, t: &Tela, r: R) {
        self.titulo(t, r, "Qualidade do ar");
        let Some((v, pm2, pm10)) = self.wd.l.clima.as_ref().and_then(|c| c.ar) else {
            return if self.wd.l.clima.is_some() { self.aviso(t, r, "Sem dados para esta cidade") } else { self.sem_clima(t, r) };
        };
        t.texto(&format!("{}", v.round()), R::new(r.x, r.y + 30.0, 80.0, 44.0), Fonte::Forte, 34.0, Lado::Esq, BRANCO);
        t.texto(nome_ar(v), R::new(r.x, r.y + 38.0, r.w, 30.0), Fonte::Forte, 14.0, Lado::Dir, self.cor_h((140.0 - v * 1.4).max(0.0)));
        t.caixa(R::new(r.x, r.y + 82.0, r.w, 6.0), 3.0, LEVE);
        t.caixa(R::new(r.x, r.y + 82.0, r.w * (v / 100.0).clamp(0.03, 1.0), 6.0), 3.0, self.cor_h((140.0 - v * 1.4).max(0.0)));
        self.tabela(t, R::new(r.x, r.y + 100.0, r.w, 0.0), &[("PM2,5", format!("{} µg/m³", br(pm2 as f64, 1))), ("PM10", format!("{} µg/m³", br(pm10 as f64, 1)))]);
    }
    fn lista(&mut self, t: &Tela, r: R, itens: &[(usize, String, String, bool)], marca: &'static str, tira: &'static str, c: Cor) {
        let cabem = ((r.h + 4.0) / 38.0) as usize;
        for (k, (i, nome, sub, feita)) in itens.iter().take(cabem).enumerate() {
            let q = R::new(r.x - 6.0, r.y + 38.0 * k as f32, r.w + 12.0, 36.0);
            self.botao(1, q, 10.0, NENHUMA, LEVE, Acao::Faz(marca, *i as i32));
            let b = R::new(q.x + 6.0, q.y + 9.0, 18.0, 18.0);
            t.caixa(b, 9.0, if *feita { c } else { cor(0xFFFFFF, 0.45) });
            if *feita { t.icone("\u{E73E}", b, 11.0, ESCURO); } else { t.caixa(b.folga(-1.6), 7.4, cor(0x222327, 0.92)); }
            let x = R::new(q.x + 32.0, q.y, q.w - 60.0, q.h);
            let cn = if *feita { SUAVE } else { BRANCO };
            if sub.is_empty() { t.texto(nome, x, Fonte::Normal, 13.0, Lado::Esq, cn); } else {
                t.texto(nome, R::new(x.x, x.y + 2.0, x.w, 18.0), Fonte::Normal, 13.0, Lado::Esq, cn);
                t.texto(sub, R::new(x.x, x.y + 19.0, x.w, 14.0), Fonte::Normal, 11.0, Lado::Esq, SUAVE);
            }
            if self.sobre(1, q) { self.glifo(t, R::new(q.x + q.w - 30.0, q.y + 5.0, 26.0, 26.0), "\u{E711}", SUAVE, tira, *i as i32); }
        }
        if itens.len() > cabem { t.texto(&f!("e mais {}", "and {} more", itens.len() - cabem), R::new(r.x, r.y + 38.0 * cabem as f32 - 4.0, r.w, 16.0), Fonte::Normal, 11.0, Lado::Esq, SUAVE); }
    }
    fn c_tarefas(&mut self, t: &Tela, r: R) {
        let v = self.wd.p.tarefas();
        self.titulo(t, r, "Tarefas");
        let feitas = v.iter().filter(|t| t.feita).count();
        if feitas > 0 { self.faz(t, R::new(r.x + r.w - 104.0, r.y - 2.0, 104.0, 26.0), "Limpar feitas", false, "limpar_feitas", 0); }
        self.campo(t, R::new(r.x, r.y + 34.0, r.w, 36.0), "Nova tarefa e Enter");
        let mut l: Vec<_> = v.iter().enumerate().map(|(i, t)| (i, t.texto.clone(), t.data.map(|d| d.quando()).unwrap_or_default(), t.feita)).collect();
        l.sort_by_key(|x| x.3);
        let c = self.cor_h(45.0);
        self.lista(t, R::new(r.x, r.y + 80.0, r.w, r.h - 96.0), &l, "tarefa", "tarefa_x", c);
        if l.is_empty() { t.texto("Ex.: Dentista amanhã 15:00, Pagar conta 05/01. Com hora, o Prisma lembra você.", R::new(r.x, r.y + 80.0, r.w, 40.0), Fonte::Corrido, 12.0, Lado::Esq, SUAVE); }
    }
    fn c_habitos(&mut self, t: &Tela, r: R) {
        self.titulo(t, r, "Hábitos de hoje");
        self.campo(t, R::new(r.x, r.y + 34.0, r.w, 36.0), "Novo hábito e Enter");
        let l: Vec<_> = self.wd.p.habitos().into_iter().enumerate().map(|(i, (n, f))| (i, n, String::new(), f)).collect();
        if l.is_empty() { t.texto("Eles voltam a ficar por fazer a cada dia.", R::new(r.x, r.y + 80.0, r.w, 40.0), Fonte::Corrido, 12.0, Lado::Esq, SUAVE); }
        let c = self.cor_h(145.0);
        self.lista(t, R::new(r.x, r.y + 80.0, r.w, r.h - 96.0), &l, "habito", "habito_x", c);
    }
    fn mostrador(&mut self, t: &Tela, r: R, v: f32, texto: &str, sub: &str, c: Cor) {
        let v = self.suave("p1_anel".into(), v);
        let p = (r.x + r.w / 2.0, r.y + 60.0);
        t.arco(p, 56.0, 8.0, 0.0, 1.0, LINHA);
        if v > 0.003 { t.arco(p, 56.0, 8.0, 0.0, v, c); }
        t.texto(texto, R::new(p.0 - 54.0, p.1 - 22.0, 108.0, 34.0), Fonte::Forte, 25.0, Lado::Centro, BRANCO);
        t.texto(sub, R::new(p.0 - 50.0, p.1 + 12.0, 100.0, 16.0), Fonte::Normal, 11.5, Lado::Centro, SUAVE);
    }
    fn c_timer(&mut self, t: &Tela, r: R) {
        self.titulo(t, r, "Timer");
        let x = &self.wd.t.timer;
        let (v, s, anda, min) = (x.parte(), relogio_de(x.resta()), x.anda(), self.wd.p.n("timer", 10));
        let c = self.matiz("timer");
        self.mostrador(t, R::new(r.x, r.y + 34.0, r.w, 0.0), v, &s, if anda { "restantes" } else { "parado" }, c);
        for (i, m) in [1, 5, 15, 30, 60].into_iter().enumerate() {
            let w = (r.w - 24.0) / 5.0;
            self.faz(t, R::new(r.x + (w + 6.0) * i as f32, r.y + 166.0, w, 28.0), &m.to_string(), min == m, "timer_em", m as i32);
        }
        self.passo(t, R::new(r.x, r.y + 200.0, r.w, 32.0), "Minutos", &min.to_string(), "timer_min", 1);
        self.par(t, R::new(r.x, r.y + r.h - 34.0, r.w, 34.0), if anda { "Pausar" } else { "Iniciar" }, "timer", "Recomeçar", "timer_zera");
    }
    fn c_pomodoro(&mut self, t: &Tela, r: R) {
        self.titulo(t, r, "Pomodoro");
        let x = &self.wd.t.pomo;
        let (v, s, anda) = (x.parte(), relogio_de(x.resta()), x.anda());
        let pausa = self.wd.t.pausa;
        let c = self.cor_h(if pausa { 160.0 } else { 12.0 });
        self.mostrador(t, R::new(r.x, r.y + 34.0, r.w, 0.0), v, &s, if pausa { "de pausa" } else { "de foco" }, c);
        let (f, d) = (self.wd.p.n("foco", 25), self.wd.p.n("descanso", 5));
        self.passo(t, R::new(r.x, r.y + 172.0, r.w, 32.0), "Foco", &format!("{f} min"), "foco", 5);
        self.passo(t, R::new(r.x, r.y + 208.0, r.w, 32.0), "Pausa", &format!("{d} min"), "descanso", 1);
        self.par(t, R::new(r.x, r.y + r.h - 34.0, r.w, 34.0), if anda { "Pausar" } else { "Iniciar" }, "pomo", "Recomeçar", "pomo_zera");
    }
    fn c_sistema(&mut self, t: &Tela, r: R) {
        let l = self.wd.l.clone();
        self.titulo(t, r, "Sistema");
        t.texto(&f!("ligado há {}", "on for {}", duracao(unsafe { windows::Win32::System::SystemInformation::GetTickCount64() } / 60_000)), R::new(r.x, r.y, r.w, 24.0), Fonte::Normal, 12.0, Lado::Dir, SUAVE);
        let q = R::new(r.x, r.y + 34.0, r.w, 84.0);
        t.caixa(q, 14.0, CARTAO);
        t.recortar(q.folga(-6.0), 0.0);
        grafico(t, q.folga(-8.0), &l.hist, 1.0, self.matiz("cpu"));
        t.soltar();
        let ram = l.ram.0 as f32 / l.ram.1.max(1) as f32;
        let linhas = [("Processador", l.cpu, format!("{}%", (l.cpu * 100.0).round()), "cpu"), ("Memória", ram, f!("{} de {}", "{} of {}", tamanho(l.ram.0 as f64), tamanho(l.ram.1 as f64)), "ram"),
            ("Placa de vídeo", l.gpu.unwrap_or(0.0), l.gpu.map_or("—".into(), |g| format!("{}%", (g * 100.0).round())), "gpu")];
        for (i, (nome, v, s, id)) in linhas.into_iter().enumerate() {
            let y = r.y + 130.0 + 42.0 * i as f32;
            t.texto(nome, R::new(r.x, y, 150.0, 20.0), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
            t.texto(&s, R::new(r.x, y, r.w, 20.0), Fonte::Normal, 12.0, Lado::Dir, SUAVE);
            t.caixa(R::new(r.x, y + 24.0, r.w, 6.0), 3.0, LEVE);
            let v = self.suave(format!("uso{id}"), v);
            t.caixa(R::new(r.x, y + 24.0, (r.w * v).max(6.0), 6.0), 3.0, if v >= 0.9 { VERMELHO } else { self.matiz(id) });
        }
    }
    fn c_mercado(&mut self, t: &Tela, r: R) {
        self.titulo(t, r, "Mercado");
        t.texto("Yahoo Finanças", R::new(r.x, r.y, r.w, 24.0), Fonte::Normal, 12.0, Lado::Dir, SUAVE);
        let acao = self.simbolo_acao().trim_end_matches(".SA").to_string();
        let claro = self.tela.tema_atual().claro;
        for (i, (id, nome)) in ATIVOS.iter().map(|a| (a.0, tr(a.2).to_string())).chain([("acao", acao)]).enumerate() {
            let y = r.y + 32.0 + 41.0 * i as f32;
            t.texto(&nome, R::new(r.x, y, 90.0, 38.0), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
            let Some(c) = self.preco(id) else { t.texto("…", R::new(r.x, y, r.w, 38.0), Fonte::Normal, 13.0, Lado::Dir, SUAVE); continue };
            let v = c.variacao();
            let k = if v >= 0.0 { cor(if claro { 0x1C8A46 } else { 0x4ADE80 }, 1.0) } else { cor(if claro { 0xC0302C } else { 0xFF7B73 }, 1.0) };
            grafico(t, R::new(r.x + 96.0, y + 8.0, 90.0, 22.0), &c.serie, 0.0, k);
            t.texto(&Self::preco_txt(id, c.preco), R::new(r.x, y + 2.0, r.w, 19.0), Fonte::Forte, 13.0, Lado::Dir, BRANCO);
            t.texto(&format!("{}{}%", if v >= 0.0 { "+" } else { "" }, br(v, 2)), R::new(r.x, y + 20.0, r.w, 16.0), Fonte::Normal, 11.5, Lado::Dir, k);
        }
        self.campo(t, R::new(r.x, r.y + r.h - 40.0, r.w, 36.0), "Trocar a ação: PETR4, AAPL...");
    }

    fn c_central(&mut self, t: &Tela, c: R) {
        let r = c.folga(-16.0);
        let topo = R::new(r.x, r.y, r.w, 124.0);
        let h = agora();
        let noite = !(6..18).contains(&h.wHour);
        t.caixa(topo, 20.0, com_alfa(self.cor_h(if noite { 245.0 } else { 210.0 }), 0.20));
        t.texto(saudacao(h.wHour), R::new(topo.x + 22.0, topo.y + 20.0, 260.0, 36.0), Fonte::Forte, 25.0, Lado::Esq, BRANCO);
        t.texto(&data_longa(), R::new(topo.x + 22.0, topo.y + 56.0, 260.0, 22.0), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
        let n = self.wd.p.tarefas().iter().filter(|t| !t.feita).count();
        t.texto(&match n { 0 => tr("Nenhuma tarefa pendente").to_string(), 1 => tr("1 tarefa pendente").into(), n => f!("{n} tarefas pendentes", "{n} pending tasks") }, R::new(topo.x + 22.0, topo.y + 78.0, 260.0, 22.0), Fonte::Normal, 12.5, Lado::Esq, SUAVE);
        self.arco_do_sol(t, R::new(topo.x + 360.0, topo.y + 24.0, 330.0, 66.0));
        t.texto(&format!("{:02}:{:02}", h.wHour, h.wMinute), R::new(topo.x + 360.0, topo.y + 94.0, 330.0, 24.0), Fonte::Forte, 15.0, Lado::Centro, BRANCO);
        let e = self.botao(1, R::new(topo.x + topo.w - 46.0, topo.y + 12.0, 34.0, 34.0), 17.0, NENHUMA, cor(0xFFFFFF, 0.12), Acao::Launcher(2));
        t.icone("\u{E70F}", R::new(topo.x + topo.w - 46.0, topo.y + 12.0, 34.0, 34.0), 14.0 * e, SUAVE);
        let w = (r.w - 36.0) / 4.0;
        for (i, m) in [228.0, 330.0, 190.0, 45.0].into_iter().enumerate() {
            let q = R::new(r.x + (w + 12.0) * i as f32, r.y + 136.0, w, r.h - 136.0);
            t.caixa(q, 20.0, com_alfa(self.cor_h(m), 0.14));
            let d = q.folga(-14.0);
            match i { 0 => self.c_relogio(t, d), 1 => self.c_calendario(t, d), 2 => self.c_clima(t, d, false), _ => self.c_tarefas(t, d) }
        }
    }

    // ---------- Teclado e comandos ----------

    pub fn cartao_aberto(&self) -> Option<Cartao> { self.painel.as_ref().and_then(|p| if let Tipo::Cartao(c) = p.tipo { Some(c) } else { None }) }
    /// Prepara o cartão que vai abrir.
    pub fn preparar_cartao(&mut self, c: Cartao) {
        self.wd.caixa = Default::default();
        self.wd.campo = if c == Nota { self.wd.p.s("nota") } else if c == Frase { self.wd.p.s("frase") } else { String::new() };
        if c == Qr { self.wd.campo = colado().map(|s| s.trim().to_string()).filter(|s| s.len() <= 213 && !s.contains('\n')).unwrap_or_default(); }
        if c == Notas { self.nt.guardar(true); self.nt.aberta = None; self.nt.foco = notas::Foco::Texto; self.nt.busca.clear(); let n = self.wd.p.s("nota"); self.nt.ler(&n); }
        (self.wd.mes, self.wd.erro) = (0, false);
        if c == Midia { self.wd.x.rola_midia = 0.0; self.ver_prateleira(); self.wd.x.nao_vistos = 0; avisos::ler(); self.pedir(0); }
        if matches!(c, Agenda | Midia) { self.wd.x.dia = Data::hoje().dias(); }
        if c == Dia { (self.wd.x.nao_vistos, self.wd.x.rola_avisos) = (0, 0.0); avisos::ler(); self.pedir(0); }
        if c == Cadernos { self.abrir_pagina(); }
        if c == Copias { self.wd.x.rola_copias = 0.0; }
        if c == Prateleira { self.wd.x.rola_prat = 0.0; self.ver_prateleira(); }
        self.wd.x.pasta_edita = false;
        if c == Organiza { self.ver_downloads(); }
        if c == Letra && self.wd.x.letra.is_empty() { self.buscar_letra(); }
        self.wd.editando = c == Clima && self.wd.p.lugar().is_none();
    }
    pub fn cartao_letra(&mut self, ch: char) {
        if self.cartao_aberto() == Some(Olhada) { match ch { ' ' => self.fechar_painel(), '\r' => self.abrir_olhada(), _ => {} } return; }
        let Some(c) = self.cartao_aberto().filter(|c| c.tem_campo()) else { return };
        if c == Pasta && !self.wd.x.pasta_edita { return; }
        if c == Clima && !self.wd.editando { return; }
        if c == Notas { self.nt.letra(ch); return self.pedir(1); }
        // Texto livre: Enter pula linha e tudo é salvo enquanto você escreve.
        let livre = c == Nota || (c == Cadernos && !self.wd.x.nomeando);
        if c == Cadernos { self.wd.x.apagar = None; }
        let max = if livre { 4000 } else if matches!(c, Cadernos | Pasta) { 30 } else if c == Qr { 213 } else { 120 };
        if c == Calculadora && ch == '=' { return self.cartao_enter(c); }
        let vale = |x: char| if c == Conversor { x.is_ascii_digit() || x == idioma::decimal() } else if c == Calculadora { x.is_ascii_digit() || "+-*/xX×÷−()^%,. raizdepRAIZDEPsqtofSQTOF".contains(x) } else { !x.is_control() || (livre && x == '\n') };
        match ch {
            '\r' if !livre => return self.cartao_enter(c),
            // Sem nada escolhido, Ctrl + C leva a conta inteira.
            '\u{3}' if c == Calculadora && !self.wd.caixa.tem_selecao() => { let s = self.wd.campo.clone(); return self.copiar(&s); }
            _ => match self.wd.caixa.letra(&mut self.wd.campo, ch, (max, max), &vale) {
                campo::Fez::Nada => return,
                campo::Fez::Moveu => return self.pedir(1),
                campo::Fez::Mudou => {}
            },
        }
        self.cartao_mudou(c, livre);
    }
    /// Setas, Home, End e Delete na caixa de texto do cartão.
    pub fn cartao_tecla(&mut self, k: VIRTUAL_KEY) {
        let Some(c) = self.cartao_aberto().filter(|c| c.tem_campo()) else { return };
        let t = self.tela.clone();
        match self.wd.caixa.tecla(&t, &mut self.wd.campo, k, false) {
            campo::Fez::Nada => {}
            campo::Fez::Moveu => self.pedir(1),
            campo::Fez::Mudou => self.cartao_mudou(c, c == Nota || (c == Cadernos && !self.wd.x.nomeando)),
        }
    }
    /// O texto do cartão mudou: o que é livre fica salvo na hora.
    fn cartao_mudou(&mut self, c: Cartao, livre: bool) {
        if c == Nota { let s = self.wd.campo.clone(); self.wd.p.por("nota", s); }
        if c == Cadernos && livre { let mut v = self.pags(); if let Some(x) = v.get_mut(self.wd.x.pag) { *x = self.wd.campo.clone(); self.por_pags(&v); } }
        self.pedir(1);
    }
    fn cartao_enter(&mut self, c: Cartao) {
        let s = self.wd.campo.trim().to_string();
        if c == Copias { return self.copia_enter(); }
        if c == Pasta { return self.nomear_pasta(); }
        if c == Frase { self.wd.p.por("frase", s); return self.fechar_painel(); }
        if s.is_empty() || c == Qr { return; }
        match c {
            Github => {
                // Aceita o nome, com ou sem @, e o endereço do perfil.
                let n = s.trim_end_matches('/').rsplit(['/', '@']).next().unwrap_or_default().to_string();
                if n.is_empty() || n.len() > 39 || !n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') { return; }
                self.wd.p.por("github", n);
                self.pedir_fontes();
            }
            Calculadora => {
                // Conta incompleta fica no campo, para você terminar.
                let Some(v) = calc::conta(&s).map(calc::escrever) else { return };
                self.anotar_conta(&s, &v);
                self.wd.campo = v;
                return self.pedir_quadro();
            }
            Central | Tarefas => { let mut v = self.wd.p.tarefas(); v.push(nova_tarefa(&s)); self.wd.p.por_tarefas(&v); }
            Agenda | Midia => {
                // O dia escolhido no calendário vale quando a frase não diz outro.
                let (hoje, h) = (Data::hoje(), agora());
                let l = agenda::entender(&s, Data::de_dias(self.wd.x.dia), hoje, h.wHour as i32 * 60 + h.wMinute as i32);
                self.wd.x.dia = l.data.dias();
                self.wd.mes = (l.data.a * 12 + l.data.m) - (hoje.a * 12 + hoje.m);
                // O que se repete vira lembrete; o resto é uma tarefa com prazo, que dá para marcar como feita.
                if l.rep > 0 { let mut v = self.wd.p.lembretes(); v.push(l); self.wd.p.por_lembretes(&v); } else {
                    let texto = match l.min { Some(_) => format!("{} · {}", l.texto, l.hora()), None => l.texto };
                    let mut v = self.wd.p.tarefas();
                    v.push(Tarefa { feita: false, data: Some(l.data), texto });
                    self.wd.p.por_tarefas(&v);
                }
            }
            Cadernos => {
                let mut v = self.cads();
                // O número nunca se repete, para um caderno novo não herdar páginas antigas.
                let id = self.wd.p.n("caderno_n", 0) + 1;
                self.wd.p.por("caderno_n", id);
                v.push((id, s));
                self.por_cads(&v);
                (self.wd.x.cad, self.wd.x.pag) = (v.len() - 1, 0);
                self.abrir_pagina();
                return self.pedir_quadro();
            }
            Habitos => { let mut v = self.wd.p.habitos(); v.push((s.replace('|', "/"), false)); self.wd.p.por_habitos(&v); }
            Clima => { self.wd.erro = false; self.wd.f.procurar_cidade(&s); return; }
            Mercado => {
                // "PETR4" é da B3; no Yahoo as ações brasileiras terminam em .SA.
                let x: String = s.to_uppercase().chars().filter(|c| c.is_ascii_alphanumeric() || ".-^=".contains(*c)).collect();
                let b3 = !x.contains('.') && x.len() >= 5 && x.chars().take(4).all(|c| c.is_ascii_alphabetic()) && x.chars().skip(4).all(|c| c.is_ascii_digit());
                self.wd.p.por("acao", if b3 { format!("{x}.SA") } else { x });
            }
            _ => return,
        }
        self.wd.campo.clear();
        self.pedir_fontes();
        self.pedir_quadro();
    }
    pub fn anotar_conta(&mut self, conta: &str, v: &str) {
        let fita = self.wd.p.s("fita");
        let mut l: Vec<String> = fita.lines().map(|x| x.to_string()).collect();
        l.push(format!("{conta} = {v}"));
        self.wd.p.por("fita", l[l.len().saturating_sub(20)..].join("\n"));
    }
    fn c_baixando(&mut self, t: &Tela, r: R) {
        self.titulo(t, r, "Baixando agora");
        let v = self.wd.l.baixando.clone();
        for (i, b) in v.iter().take(4).enumerate() {
            let q = R::new(r.x, r.y + 34.0 + 54.0 * i as f32, r.w, 48.0);
            let p = (q.x + 20.0, q.y + 24.0);
            t.arco(p, 15.0, 4.0, 0.0, 1.0, LINHA);
            // Sem o tamanho total, um pedaço do anel gira só para mostrar que anda.
            match b.parte() { Some(f) => if f > 0.01 { t.arco(p, 15.0, 4.0, 0.0, f, REALCE) }, None => { let g = self.inicio.elapsed().as_secs_f32() % 2.0 / 2.0; t.arco(p, 15.0, 4.0, g, g + 0.25, REALCE); } }
            t.texto(&b.nome, R::new(q.x + 50.0, q.y + 5.0, q.w - 50.0, 20.0), Fonte::Forte, 12.5, Lado::Esq, BRANCO);
            let falta = b.falta().map(|s| f!(" · faltam {}", " · {} left", if s < 60 { tr("menos de 1 min").into() } else { duracao(s / 60) })).unwrap_or_default();
            let tam = match b.total { Some(x) => f!("{} de {}", "{} of {}", tamanho(b.tem as f64), tamanho(x as f64)), None => tamanho(b.tem as f64) };
            t.texto(&format!("{tam} · {}/s{falta}", tamanho(b.vel)), R::new(q.x + 50.0, q.y + 25.0, q.w - 50.0, 18.0), Fonte::Normal, 11.5, Lado::Esq, SUAVE);
        }
        if v.is_empty() { self.aviso(t, R::new(r.x, r.y + 80.0, r.w, 24.0), "Nada baixando agora"); self.aviso(t, R::new(r.x, r.y + 104.0, r.w, 24.0), "Navegadores e Steam aparecem aqui"); }
        self.faz(t, R::new(r.x, r.y + r.h - 34.0, r.w, 34.0), "Abrir a pasta Downloads", false, "pasta_downloads", 0);
    }
    fn c_atalhos(&mut self, t: &Tela, r: R) {
        self.titulo(t, r, "Atalhos do Prisma");
        t.texto("F1 abre esta lista", R::new(r.x, r.y, r.w, 24.0), Fonte::Normal, 12.0, Lado::Dir, SUAVE);
        const L: [(&str, &str); 22] = [("Win + Alt + N", "Notas"), ("Win + Alt + A", "Agenda"), ("Win + Alt + X", "Tarefas"), ("Win + Alt + C", "Calculadora"), ("Win + Alt + S", "Relógio"), ("Win + Alt + E", "Espaços"), ("Win + Ctrl + Alt + 1 a 9", "Abrir um espaço"), ("Win + Ctrl + Alt + 0", "Retomar a última sessão"), ("Ctrl + Alt + Espaço", "Launcher e busca"),
            ("Ctrl + Alt + T", "Organizar as janelas"), ("Ctrl + Alt + Z", "Desfazer"), ("Ctrl + Alt + G", "Janelas automáticas"), ("Win + Ctrl + Alt + ← →", "Trocar de lugar"), ("Win + Alt + L", "Mudar a disposição"), ("Alt + Tab", "Trocar de janela"), ("Roda na barra", "Volume geral"), ("Roda em um app", "Volume só dele"), ("Arrastar na barra", "Mudar a ordem"), ("Win + Alt + J", "Roda de janelas"), ("Win + Alt + V", "O que você copiou"), ("Win + Alt + O", "Texto da tela"), ("Win + Alt + P", "Conta-gotas")];
        for (i, (k, d)) in L.into_iter().enumerate() {
            let q = R::new(r.x + (r.w / 2.0 + 8.0) * (i / 11) as f32, r.y + 38.0 + 36.0 * (i % 11) as f32, r.w / 2.0 - 8.0, 30.0);
            let w = t.medir(k, Fonte::Forte, 11.5, 200.0).0 + 18.0;
            t.caixa(R::new(q.x, q.y + 2.0, w, 26.0), 8.0, cor(0xFFFFFF, 0.12));
            t.texto(k, R::new(q.x, q.y + 2.0, w, 26.0), Fonte::Forte, 11.5, Lado::Centro, BRANCO);
            t.texto(d, R::new(q.x, q.y, q.w, q.h), Fonte::Normal, 12.5, Lado::Dir, SUAVE);
        }
    }
    pub fn fazer(&mut self, cmd: &'static str, n: i32) {
        if cmd == "esp_criar" { self.fechar_painel(); return self.executar(Acao::Launcher(3)); }
        if cmd == "tema_grupo" { self.lanc.grupo_tema = Some(n as usize % temas::GRUPOS.len()); return self.pedir_quadro(); }
        if cmd.starts_with("mid_") { return self.fazer_midia(cmd, n); }
        if cmd.starts_with("prat_") { return self.fazer_prateleira(cmd, n); }
        if cmd.starts_with("pasta_") { return self.fazer_pasta(cmd, n); }
        if cmd.starts_with("org_") { return self.fazer_organiza(cmd); }
        match cmd {
            "olhada_abre" => return self.abrir_olhada(),
            "foco_libera" => { self.wd.x.livre_ate = Some(Instant::now() + Duration::from_secs(60 * n as u64)); return self.executar(Acao::Responder(0)); }
            "foco_marca" => { if let Some(k) = self.grupos.get(n as usize).map(|g| g.chave.clone()) { self.alternar_distrai(&k); } return self.fechar_painel(); }
            "visual_copia" => { let c = self.cfg.codigo(); let ok = copiar(&c); return self.recado_curto("\u{E8C8}", if ok { "Código copiado" } else { "Não deu para copiar" }); }
            "visual_usa" => {
                if colado().is_some_and(|s| self.cfg.usar_codigo(&s)) { self.aplicar_opcoes(); self.recado_curto("\u{E790}", "Visual trocado"); } else { self.recado_curto("\u{E783}", "Copie antes um código do Prisma"); }
                return self.pedir_quadro();
            }
            _ => {}
        }
        if cmd.starts_with("copia_") { return self.fazer_copia(cmd, n); }
        if cmd.starts_with("esp_") { return self.fazer_espaco(cmd, n); }
        if cmd.starts_with("nota_") || cmd.starts_with("caderno") { return self.fazer_nota(cmd, n); }
        match cmd {
            "dia" => {
                let d = Data::de_dias(n);
                if self.cartao_aberto() != Some(Agenda) { let x = self.painel.as_ref().map_or(self.meio_barra(), |p| p.centro); self.abrir_painel(Tipo::Cartao(Agenda), x); }
                let h = Data::hoje();
                self.wd.mes = (d.a * 12 + d.m) - (h.a * 12 + h.m);
                self.wd.x.dia = n;
                return;
            }
            "lembrete_x" => { let mut v = self.wd.p.lembretes(); if (n as usize) < v.len() { v.remove(n as usize); } self.wd.p.por_lembretes(&v); return; }
            "adiar" => {
                let (h, hoje) = (agora(), Data::hoje());
                let m = h.wHour as i32 * 60 + h.wMinute as i32 + n;
                let mut v = self.wd.p.lembretes();
                v.push(agenda::Lembrete { data: Data::de_dias(hoje.dias() + m / 1440), min: Some(m % 1440), rep: 0, avisado: String::new(), texto: self.wd.adiar.clone() });
                self.wd.p.por_lembretes(&v);
                self.wd.pergunta = None;
                widgets::parar_alarme();
                self.atualizar_ilha();
                return;
            }
            "avisos_limpa" => return avisos::limpar(),
            "avisos_silencio" => { let v = 1 - self.cfg.op(Op::Avisos).min(1); return self.executar(Acao::Opcao(Op::Avisos, v)); }
            "avisos_liga" => { self.fechar_painel(); return self.executar(Acao::Abrir(if n == 1 { "ms-settings:notifications" } else { "ms-settings:privacy-notifications" }.into())); }
            "calc_windows" => return self.executar(Acao::Abrir("calc.exe".into())),
            "pasta_downloads" => return self.executar(Acao::Abrir("shell:Downloads".into())),
            _ => {}
        }
        let k = n as i64;
        let min = |m: i64| Duration::from_secs(60 * m as u64);
        let (p, t) = (&mut self.wd.p, &mut self.wd.t);
        match cmd {
            "calc" => match char::from_u32(n as u32) {
                Some('C') => self.wd.campo.clear(),
                Some(c) => self.cartao_letra(c),
                None => {}
            },
            "calc_usa" => if let Some((_, v)) = p.s("fita").lines().nth(n as usize).and_then(|x| x.rsplit_once(" = ")) { self.wd.campo.push_str(v); },
            "espaco_abre" => if n == 0 { self.fechar_painel(); self.retomar_ontem() } else { self.abrir_espaco(n as usize - 1) },
            "espaco_guarda" => self.guardar_espaco(n as usize),
            "espaco_x" => self.esquecer_espaco(n as usize),
            "cad" => { (self.wd.x.cad, self.wd.x.pag) = (n as usize, 0); self.abrir_pagina(); }
            "pag" => { self.wd.x.pag = n as usize; self.abrir_pagina(); }
            "cad_novo" => { self.wd.x.nomeando = true; self.wd.x.apagar = None; self.wd.campo.clear(); }
            "pag_nova" => {
                let mut v = self.pags();
                // Uma página vazia no fim já serve de nova.
                if v.last().is_none_or(|x| !x.trim().is_empty()) { v.push(String::new()); self.por_pags(&v); }
                self.wd.x.pag = v.len() - 1;
                self.abrir_pagina();
            }
            "cad_x" | "pag_x" => {
                let qual = Some((cmd == "pag_x", n));
                if self.wd.x.apagar != qual { self.wd.x.apagar = qual; } else if cmd == "pag_x" {
                    let mut v = self.pags();
                    if (n as usize) < v.len() { v.remove(n as usize); }
                    if v.is_empty() { v.push(String::new()); }
                    self.por_pags(&v);
                    if n < self.wd.x.pag as i32 { self.wd.x.pag -= 1; }
                    self.abrir_pagina();
                } else {
                    let mut v = self.cads();
                    if (n as usize) < v.len() { let (id, _) = v.remove(n as usize); self.wd.p.tirar(&format!("caderno{id}")); }
                    self.por_cads(&v);
                    if n < self.wd.x.cad as i32 { self.wd.x.cad -= 1; } else if n == self.wd.x.cad as i32 { self.wd.x.pag = 0; }
                    self.abrir_pagina();
                }
            }
            "mes" => self.wd.mes += n,
            "timer" => t.timer.alternar(),
            "timer_zera" => { let m = p.n("timer", 10); t.timer.preparar(min(m)); }
            "timer_em" | "timer_min" => { let m = (if cmd == "timer_em" { k } else { p.n("timer", 10) + k }).clamp(1, 600); p.por("timer", m); t.timer.preparar(min(m)); }
            "pomo" => t.pomo.alternar(),
            "pomo_zera" => { t.pausa = false; let m = p.n("foco", 25); t.pomo.preparar(min(m)); }
            "foco" | "descanso" => {
                let m = (p.n(cmd, if cmd == "foco" { 25 } else { 5 }) + k).clamp(1, 180);
                p.por(cmd, m);
                if !t.pomo.anda() && t.pausa == (cmd == "descanso") { t.pomo.preparar(min(m)); }
            }
            "crono" => match t.crono_desde.take() { Some(i) => t.crono += i.elapsed(), None => t.crono_desde = Some(Instant::now()) },
            "crono_zera" => { t.crono = Duration::ZERO; if t.crono_desde.is_some() { t.crono_desde = Some(Instant::now()); } }
            "alarme" | "expediente" => { let v = (p.n(cmd, if cmd == "alarme" { 420 } else { 1080 }) + k).rem_euclid(1440); p.por(cmd, v); }
            "alarme_liga" => { let v = 1 - p.n("alarme_ligado", 0); p.por("alarme_ligado", v); }
            "agua" => { let v = p.hoje("agua") + 1; p.por_hoje("agua", v); }
            "agua_menos" => { let v = (p.hoje("agua") - 1).max(0); p.por_hoje("agua", v); }
            "meta_agua" => { let v = (p.n("meta_agua", 8) + k).clamp(1, 30); p.por("meta_agua", v); }
            "contador" => { let v = p.n("contador", 0) + k; p.por("contador", v); }
            "contador_zera" => p.por("contador", 0),
            "limite_pausa" => { let v = (p.n("limite_pausa", 50) + k).clamp(10, 240); p.por("limite_pausa", v); }
            "tarefa" | "tarefa_x" => {
                let mut v = p.tarefas();
                if (n as usize) < v.len() { if cmd == "tarefa" { v[n as usize].feita ^= true; } else { v.remove(n as usize); } }
                p.por_tarefas(&v);
            }
            "limpar_feitas" => { let v: Vec<_> = p.tarefas().into_iter().filter(|t| !t.feita).collect(); p.por_tarefas(&v); }
            "habito" | "habito_x" => {
                let mut v = p.habitos();
                if (n as usize) < v.len() { if cmd == "habito" { v[n as usize].1 ^= true; } else { v.remove(n as usize); } }
                p.por_habitos(&v);
            }
            "cidade" => {
                let x = self.painel.as_ref().map_or(self.meio_barra(), |p| p.centro);
                if self.cartao_aberto() != Some(Clima) { self.abrir_painel(Tipo::Cartao(Clima), x); }
                self.wd.editando = true;
                self.wd.campo.clear();
            }
            "recente" => if let Some((_, a)) = self.wd.l.recentes.get(n as usize) { let a = a.to_string_lossy().into_owned(); self.executar(Acao::Abrir(a)); },
            // Mostra o download na pasta em vez de abrir: pode ser um instalador.
            "baixado" => if let Some((_, a)) = self.wd.l.baixados.get(n as usize).cloned() {
                self.fechar_painel();
                sistema::mostrar(&a.to_string_lossy());
            },
            _ => {}
        }
        self.conferir_widgets();
    }
}

pub fn data_longa() -> String { let d = Data::hoje(); if ingles() { return format!("{}, {} {}", tr(SEMANA[d.semana()]), tr(MESES[d.m as usize - 1]), d.d); } format!("{}, {} de {}", { let s = SEMANA[d.semana()]; if matches!(d.semana(), 1..=5) { format!("{s}-feira") } else { s.into() } }, d.d, MESES[d.m as usize - 1]) }
