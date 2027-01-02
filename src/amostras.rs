//! Prévias das opções: uma tela em miniatura em cada escolha. As animações tocam sem parar enquanto a
//! página está à vista; os painéis aparecem como são, com o que está tocando e o volume de agora.
use super::*;

/// Altura de uma linha de prévias.
pub const LINHA: f32 = 74.0;
/// A das prévias dos painéis, que precisam de mais espaço.
pub const LINHA_ALTA: f32 = 118.0;
const DURA: f32 = 1.9;
/// Tamanho de um painel em miniatura.
const MINI: (f32, f32) = (148.0, 86.0);

/// Uma prévia em movimento, guardada para ser desenhada por cima da página pronta.
#[derive(Clone, Copy)]
pub struct Cena { op: Op, i: u8, s: R, sel: bool }
/// Os seis painéis em miniatura, renovados um por vez.
pub struct Folha { quando: Instant, vez: u8, chave: (temas::Paleta, u8, f32), img: ID2D1Bitmap }

fn ritmo(op: Op, i: u8) -> f32 { if op == Op::Velocidade { [0.45, 0.8, 1.27][i as usize % 3] } else { 1.0 } }

/// Quanto está à vista, de 1 a 0 e de volta. `ritmo` maior que 1 demora mais.
fn vaivem(u: f32, ritmo: f32) -> f32 {
    let (sai, entra) = (0.27 * ritmo, 0.30 * ritmo);
    if u < 0.15 { 1.0 } else if u < 0.15 + sai { 1.0 - (u - 0.15) / sai } else if u < 0.27 + sai { 0.0 } else { ((u - 0.27 - sai) / entra).min(1.0) }
}
fn suaviza(k: f32) -> f32 { let k = k.clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }
fn entre(a: R, b: R, k: f32) -> R { let m = |a: f32, b: f32| a + (b - a) * k; R::new(m(a.x, b.x), m(a.y, b.y), m(a.w, b.w), m(a.h, b.h)) }
fn escala(r: R, e: f32) -> R { R::new(r.x + r.w * (1.0 - e) / 2.0, r.y + r.h * (1.0 - e) / 2.0, r.w * e, r.h * e) }

/// Desenha a escolha `i` de `op` na tela em miniatura `s`, no ponto `u` (0 a 1) do gesto.
fn cena(t: &Tela, op: Op, i: u8, s: R, u: f32, f: Cor) {
    let apagado = cor(0xFFFFFF, 0.30);
    let (mx, chao) = (s.x + s.w / 2.0, s.y + s.h);
    let v = vaivem(u, ritmo(op, i));
    let (j, icone) = (R::new(mx - 21.0, s.y + 5.0, 42.0, 23.0), R::new(mx - 3.0, chao - 6.0, 6.0, 4.0));
    let janela = |r: R, a: f32| if a > 0.01 && r.h > 1.0 {
        t.caixa(r, 3.0_f32.min(r.h / 2.0), com_alfa(f, 0.92 * a));
        if r.h > 12.0 { t.caixa(R::new(r.x + r.w - 7.0, r.y + 3.0, 3.5, 3.5), 1.7, cor(0, 0.35 * a)); }
    };
    let voar = |v: f32| { let k = suaviza(1.0 - v); janela(entre(j, icone, k), (v / 0.25).min(1.0)); };
    // Os ícones da barra, onde a janela se guarda.
    if matches!(op, Op::Animacao | Op::Minimizar | Op::Velocidade) { for d in [-10.0, 0.0, 10.0] { t.caixa(R::new(mx + d - 3.0, chao - 6.0, 6.0, 4.0), 1.5, apagado); } }
    match (op, i) {
        (Op::Animacao, 0) => janela(entre(j, icone, suaviza(1.0 - v) * 0.55), v),
        (Op::Animacao, 1) | (Op::Velocidade, _) | (Op::Minimizar, 0) => voar(v),
        (Op::Minimizar, 1) => janela(escala(j, 0.6 + 0.4 * suaviza(v)), v),
        (Op::Minimizar, 3) => {
            // Gênio: primeiro o pé da janela afina até o ícone, depois ela escorre por ele.
            let (afina, desce) = (suaviza((1.0 - v) / 0.45), suaviza((0.75 - v) / 0.75));
            let n = 14;
            for k in 0..n {
                let y = j.y + j.h * k as f32 / n as f32 + (chao - 4.0 - j.y) * desce;
                if y > chao - 4.0 { break; }
                let c = suaviza((y - j.y) / (chao - 4.0 - j.y)) * afina;
                let w = j.w + (icone.w - j.w) * c;
                t.caixa(R::new(mx - w / 2.0, y, w, j.h / n as f32 + 0.4), 0.0, com_alfa(f, 0.92));
            }
        }
        (Op::Minimizar | Op::Fechar, 2) => janela(j, v),
        (Op::Maximizar, 0) => janela(entre(s, escala(j, 0.8), suaviza(v)), 1.0),
        (Op::Maximizar, _) => janela(if v > 0.5 { escala(j, 0.8) } else { s }, 1.0),
        (Op::Fechar, 0) => janela(escala(j, 0.78 + 0.22 * suaviza(v)), v),
        (Op::Fechar, 1) => { let k = 1.0 - v; janela(R::new(j.x, j.y + 30.0 * k * k, j.w, j.h), v); }
        (Op::Animacao | Op::Fechar, _) => janela(j, if v > 0.5 { 1.0 } else { 0.0 }),
        (Op::BarraAnima, _) => {
            let (w, h, y) = (68.0, 11.0, chao - 15.0);
            let sai = |k: f32| 1.0 - (1.0 - k.clamp(0.0, 1.0)).powi(3);
            // As três partes da barra, com um pontinho em cada uma.
            let parte = |x: f32, w: f32, dy: f32, a: f32| { t.caixa(R::new(x, y + dy, w, h), h / 2.0, com_alfa(f, 0.92 * a)); t.caixa(R::new(x + 4.0, y + dy + 4.0, 3.0, 3.0), 1.0, cor(0, 0.4 * a)); };
            let partes = |dy: &dyn Fn(usize) -> f32, a: f32| for (k, (x, l)) in [(0.0, 30.0), (33.0, 20.0), (56.0, 12.0)].into_iter().enumerate() { parte(mx - w / 2.0 + x, l, dy(k), a) };
            match i {
                0 => { let (nasce, estica) = (sai(v / 0.34), sai((v - 0.16) / 0.84)); t.recortar(R::new(mx - (h + (w - h) * estica) * nasce / 2.0, y, (h + (w - h) * estica) * nasce, h), 0.0); if estica < 0.6 { t.caixa(R::new(mx - w / 2.0, y, w, h), h / 2.0, com_alfa(f, 0.92 * (1.0 - estica / 0.6))); } partes(&|_| 0.0, (estica / 0.6).min(1.0)); t.soltar(); }
                1 => partes(&|_| 18.0 * (1.0 - sai(v)), 1.0),
                2 => partes(&|k| 18.0 * (1.0 - sai(v * 1.56 - 0.28 * k as f32)), 1.0),
                _ => partes(&|_| 4.0 * (1.0 - v), v),
            }
        }
        (Op::Movimento, _) => {
            // Um painel que sobe da barra.
            let k = if u > 0.5 { match i { 0 => mola(v), 1 => 1.0 - (1.0 - v).powi(3), _ => if v > 0.0 { 1.0 } else { 0.0 } } } else if i == 2 { if v > 0.5 { 1.0 } else { 0.0 } } else { v };
            t.caixa(R::new(mx - 30.0, chao - 6.0, 60.0, 4.0), 2.0, apagado);
            janela(R::new(mx - 17.0, s.y + 5.0 + 20.0 * (1.0 - k), 34.0, 24.0), if i == 2 { k } else { (v * 2.5).min(1.0) });
        }
        (Op::LancLugar | Op::LancAnima, _) => {
            // A tela, a barra embaixo e o launcher onde ele vai abrir.
            let (tw, th) = (62.0, 38.0);
            let q = R::new(mx - tw / 2.0, s.y + 2.0, tw, th);
            t.caixa(q, 5.0, cor(0xFFFFFF, 0.10));
            t.caixa(R::new(mx - 13.0, q.y + th - 5.0, 26.0, 3.0), 1.5, apagado);
            let (w, h, baixo) = (26.0, 19.0, q.y + th - 7.0 - 19.0);
            let k = suaviza((v * 2.0).min(1.0));
            let (x, y) = if op == Op::LancAnima { (mx - w / 2.0, baixo) } else {
                match i { 0 => (mx - w / 2.0, baixo), 1 => (mx - w / 2.0, q.y + (th - h) / 2.0), 2 => (q.x + 3.0, baixo), 3 => (q.x + tw - w - 3.0, baixo), 4 => (mx - w / 2.0, q.y + 3.0), _ => (q.x + 26.0, q.y + 5.0) }
            };
            let r = R::new(x, y, w, h);
            if op == Op::LancLugar {
                janela(R::new(x, y + 4.0 * (1.0 - k), w, h), k);
                if i == 5 { let m = (x + w / 2.0, y + h + 1.0); t.forma(&[m, (m.0 + 6.0, m.1 + 5.0), (m.0 + 2.4, m.1 + 5.4), (m.0, m.1 + 8.0)], BRANCO); }
                return;
            }
            let calma = 1.0 - (1.0 - v).powi(3);
            match i {
                0 => janela(R::new(x, y + 12.0 * (1.0 - calma), w, h), (v * 2.0).min(1.0)),
                1 => { let e = 0.45 + 0.55 * calma; janela(R::new(mx - w * e / 2.0, y + h * (1.0 - e), w * e, h * e), (v * 2.0).min(1.0)); }
                2 => { t.recortar(R::new(x, y, w, h), 0.0); janela(R::new(x, y + h * (1.0 - calma), w, h), 1.0); t.soltar(); }
                3 => janela(R::new(x - 18.0 * (1.0 - calma), y, w, h), (v * 1.6).min(1.0)),
                4 => janela(r, v),
                _ => janela(r, if v > 0.5 { 1.0 } else { 0.0 }),
            }
        }
        (Op::Onda, _) => {
            let casas: Vec<f32> = (0..8).map(|k| mx - 40.0 + 10.0 * k as f32).collect();
            let m = mx - 34.0 * (u * std::f32::consts::TAU).cos();
            let o = onda::onda(&casas, 10.0, 7.0, [0.0, 0.4, 0.75, 1.1][i as usize & 3], m, (8.0, 8.0));
            let mut x = casas[0] + o.desvio;
            for (e, sobra) in o.escala.iter().zip(&o.sobra) { let l = 7.0 * e; t.caixa(R::new(x + (10.0 + sobra - l) / 2.0, chao - 11.0 - l, l, l), 2.0 * e, com_alfa(f, 0.92)); x += 10.0 + sobra; }
            // O mouse passando por baixo.
            t.caixa(R::new(m - 2.0, chao - 7.0, 4.0, 4.0), 2.0, apagado);
        }
        _ => {
            // A ilha aberta se recolhe até o jeito de repousar.
            let (aberta, k) = (R::new(mx - 31.0, s.y + 5.0, 62.0, 20.0), suaviza(v));
            let fim = match i { 0 => R::new(mx - 13.0, s.y + 4.0, 26.0, 2.5), 1 => R::new(mx - 17.0, s.y + 5.0, 34.0, 10.0), _ => R::new(mx - 13.0, s.y - 9.0, 26.0, 6.0) };
            let r = entre(fim, aberta, k);
            t.caixa(r, (r.h / 2.0).min(8.0), com_alfa(f, 0.92));
            if r.h > 8.0 { t.caixa(R::new(r.x + 3.0, r.y + 3.0, r.h - 6.0, r.h - 6.0), 2.0, cor(0, 0.35)); }
        }
    }
}

impl App {
    /// Fundo de `n` linhas de prévias.
    pub fn cfg_fundo(&mut self, t: &Tela, x: f32, y: f32, n: usize) { self.fundo_previas(t, x, y, n, LINHA); }
    pub fn fundo_previas(&mut self, t: &Tela, x: f32, y: f32, n: usize, alto: f32) {
        let w = self.lanc.fim - x;
        t.caixa(R::new(x, y, w, alto * n as f32), 18.0, cor(0xFFFFFF, 0.06));
        for i in 1..n { t.caixa(R::new(x + 16.0, y + alto * i as f32, w - 32.0, 1.0), 0.0, cor(0xFFFFFF, 0.06)); }
    }
    fn momento(&self) -> f32 { self.lanc.passa[0].inicio.elapsed().as_secs_f32() / DURA % 1.0 }
    /// Com a janela em uso as prévias são tão fluidas quanto a animação real; atrás de outra, vão no ritmo do T_CENA.
    fn em_uso(&self) -> bool { self.livre && unsafe { GetForegroundWindow() } == self.lanc.sup.hwnd }
    fn desenhar_cenas(&mut self, t: &Tela, pronta: Option<&ID2D1Bitmap>) {
        let u = self.momento();
        for c in &self.lanc.cenas {
            t.recortar(c.s, 0.0);
            if let Some(b) = pronta { t.limpar(); t.colar(b); }
            cena(t, c.op, c.i, c.s, u, if c.sel { REALCE } else { BRANCO });
            t.soltar();
        }
        self.animando |= self.em_uso();
    }
    /// Um quadro em que só as prévias andaram: a página já está pronta.
    pub fn so_cenas(&mut self, t: &Tela, pronta: &ID2D1Bitmap) {
        let _m = medir("desenho previas");
        t.continuar(&self.lanc.sup, self.esc);
        self.desenhar_cenas(t, Some(pronta));
        t.terminar();
    }
    /// No fim da página: guarda uma cópia, se nada mais se move, e põe as prévias por cima.
    pub fn fechar_pagina(&mut self, t: &Tela) {
        if self.lanc.cenas.is_empty() { return; }
        self.lanc.fixo = if self.animando { None } else { t.guardar(&self.lanc.sup) };
        self.desenhar_cenas(t, None);
    }
    pub fn folha_velha(&self) -> bool { self.lanc.folha.as_ref().is_none_or(|f| f.quando.elapsed() > Duration::from_millis(500)) }
    /// Desenha os painéis em miniatura antes da página, na mesma janela, e guarda a imagem.
    pub fn fazer_folha(&mut self, t: &Tela) {
        if self.pagina() != 5 { return; }
        let chave = (t.tema_atual(), self.cfg.op(Op::Cantos), self.esc);
        // Com a folha pronta, só uma miniatura por vez, e nunca com a página ainda chegando: seis juntas dariam um tranco.
        let antes = self.lanc.folha.take_if(|f| f.chave == chave);
        if antes.is_some() && (!self.folha_nova_ja(&antes)) { self.lanc.folha = antes; return; }
        let _m = medir("desenho miniaturas");
        // Os valores saem prontos: aqui não há quadros para eles chegarem aos poucos.
        let (passo, animando) = (std::mem::replace(&mut self.passo, 1.0), self.animando);
        t.comecar(&self.lanc.sup, self.esc);
        let vez = antes.as_ref().map_or(0, |f| f.vez);
        if let Some(f) = &antes { t.colar(&f.img); t.recortar(self.casa(vez), 0.0); t.limpar(); }
        for i in if antes.is_some() { vez..vez + 1 } else { 0..6u8 } { self.mini_painel(t, if i < 3 { Op::Rapido } else { Op::PainelMusica }, i % 3, self.casa(i)); }
        if antes.is_some() { t.soltar(); }
        self.lanc.folha = t.guardar(&self.lanc.sup).map(|img| Folha { quando: Instant::now(), vez: (vez + 1) % 6, chave, img });
        t.terminar();
        (self.passo, self.animando) = (passo, animando);
    }
    fn folha_nova_ja(&self, f: &Option<Folha>) -> bool { self.lanc.passa[0].inicio.elapsed().as_secs_f32() > 0.9 && f.as_ref().is_some_and(|f| f.quando.elapsed() > Duration::from_millis(500)) }
    /// O lugar da miniatura `i` na folha.
    fn casa(&self, i: u8) -> R { R::new((i % 3) as f32 * (MINI.0 + 4.0), (i / 3) as f32 * (MINI.1 + 4.0), MINI.0, MINI.1) }
    /// O painel de verdade, encolhido até caber em `s`, no desenho `i`.
    fn mini_painel(&mut self, t: &Tela, op: Op, i: u8, s: R) {
        let (cfg, letra, n, mouse) = (self.cfg.op(op), self.ver_letra, self.alvos[1].len(), self.mouse.take());
        self.cfg.mudar(op, i);
        self.ver_letra = false;
        // Sem nada tocando, uma música de exemplo.
        let real = (!self.m.ativa).then(|| {
            let mut e = midia::Estado::default();
            (e.ativa, e.titulo, e.artista, e.dur, e.pos) = (true, tr("Sua música").into(), tr("Artista").into(), 200.0, 80.0);
            std::mem::replace(&mut self.m, e)
        });
        let (w, h) = if op == Op::Rapido { self.tamanho_rapido() } else { self.tamanho_musica() };
        let k = (s.w / w).min(s.h / h);
        let volta = t.escalar(k, (s.x + (s.w - w * k) / 2.0, s.y + (s.h - h * k) / 2.0));
        let c = R::new(0.0, 0.0, w, h);
        if (op, i) != (Op::PainelMusica, 0) { let r = self.canto(26.0); t.caixa(c, r, com_alfa(t.tema_atual().painel, 0.92)); t.contorno(c, r, 3.0, cor(0xFFFFFF, 0.14)); }
        match (op, i) {
            (Op::Rapido, 1) => self.rapido_blocos(t, c),
            (Op::Rapido, 2) => self.rapido_medidores(t, c),
            (Op::Rapido, _) => self.painel_rapido(t, c),
            (_, 1) => self.musica_disco(t, c),
            (_, 2) => self.musica_faixa(t, c),
            _ => { t.cru(true); self.painel_musica(t, c, None); t.cru(false); }
        }
        t.voltar(volta);
        if let Some(m) = real { self.m = m; }
        self.cfg.mudar(op, cfg);
        (self.ver_letra, self.mouse) = (letra, mouse);
        self.alvos[1].truncate(n);
    }
    /// Uma linha de ajuste em que cada escolha mostra a animação dela.
    pub fn cfg_previas(&mut self, t: &Tela, y: &mut f32, x: f32, nome: &'static str, op: Op, ops: &[&str]) {
        let painel = matches!(op, Op::Rapido | Op::PainelMusica);
        let alto = if painel { LINHA_ALTA } else { LINHA };
        let r = R::new(x, *y, self.lanc.fim - x, alto);
        *y += alto;
        self.lanc.n_linha += 1;
        self.cascata(t, self.lanc.n_linha);
        self.acender(t, r.folga(-4.0), 14.0, nome);
        t.texto(nome, R::new(r.x + 16.0, r.y, 156.0, r.h), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
        let atual = self.cfg.op(op);
        // Enquanto a página ainda chega, as prévias andam com ela.
        let chegou = self.lanc.passa[0].inicio.elapsed().as_secs_f32() > 0.9;
        if !painel && !chegou { self.animando = true; }
        let u = self.momento();
        let l = ((r.w - 170.0) / ops.len() as f32 - 6.0).min(if painel { 164.0 } else { 126.0 });
        for (i, o) in ops.iter().enumerate() {
            let q = R::new(r.x + r.w - 10.0 - (l + 6.0) * (ops.len() - i) as f32 + 6.0, r.y + 4.0, l, alto - 8.0);
            let (i, sel) = (i as u8, i as u8 == atual);
            self.botao(3, q, 12.0, if sel { com_alfa(REALCE, 0.20) } else { cor(0xFFFFFF, 0.05) }, cor(0xFFFFFF, 0.08), Acao::Opcao(op, i));
            let s = R::new(q.x + 8.0, q.y + 4.0, q.w - 16.0, q.h - 24.0);
            if painel {
                let Some(f) = &self.lanc.folha else { continue };
                let (o, e) = (self.casa(i + if op == Op::Rapido { 0 } else { 3 }), self.esc);
                let k = (s.w / o.w).min(s.h / o.h).min(1.0);
                let ponto = |v: f32| (v * e).round() / e;
                t.pedaco(&f.img, R::new(o.x * e, o.y * e, o.w * e, o.h * e), R::new(ponto(s.x + (s.w - o.w * k) / 2.0), ponto(s.y + (s.h - o.h * k) / 2.0), o.w * k, o.h * k));
            } else if chegou { self.lanc.cenas.push(Cena { op, i, s, sel }); } else {
                t.recortar(s, 0.0);
                cena(t, op, i, s, u, if sel { REALCE } else { BRANCO });
                t.soltar();
            }
            t.texto(o, R::new(q.x, q.y + q.h - 19.0, q.w, 17.0), Fonte::Forte, 11.5, Lado::Centro, BRANCO);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn vai_e_volta() {
        for ritmo in [0.45, 0.8, 1.27] {
            assert_eq!((vaivem(0.0, ritmo), vaivem(1.0, ritmo)), (1.0, 1.0));
            assert_eq!(vaivem(0.2 + 0.27 * ritmo, ritmo), 0.0);

        }
    }
}
