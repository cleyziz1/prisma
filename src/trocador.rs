//! Alt+Tab do Prisma: miniaturas vivas das janelas, só os ícones, uma lista, o palco (uma
//! janela grande e as outras embaixo) ou o painel (lista com a janela ao lado).
use super::*;
use windows::Win32::Graphics::Dwm::*;

const MARGEM: f32 = 14.0;
const PALCO: (f32, f32) = (640.0, 360.0);
const PAINEL: (f32, f32) = (290.0, 480.0); // lista e janela

struct Cartao { h: HWND, chave: String, abrir: String, titulo: String, mini: isize }

pub struct Trocador { pub sup: Superficie, vitrine: HWND, cartoes: Vec<Cartao>, sel: usize, pub aberto: bool, vidro: Option<Vidro> }

impl Trocador {
    pub fn novo(sup: Superficie, vitrine: HWND) -> Trocador { Trocador { sup, vitrine, cartoes: vec![], sel: 0, aberto: false, vidro: None } }
}

impl App {
    /// Tamanho de cada cartão e quantas colunas cabem.
    fn troca_medidas(&self) -> (f32, f32, usize) {
        let (w, h) = match self.cfg.op(Op::AltTab) { 2 => (84.0, 84.0), 3 => return (460.0, 46.0, 1), 4 => (56.0, 56.0), 5 => return (PAINEL.0, 46.0, 1), _ => (214.0, 164.0) };
        let cabem = ((self.sw as f32 / self.esc - 80.0) / w).max(1.0) as usize;
        (w, h, cabem.min(self.troca.cartoes.len()).max(1))
    }
    fn troca_tamanho(&self) -> (f32, f32) {
        let (w, h, col) = self.troca_medidas();
        let linhas = self.troca.cartoes.len().div_ceil(col);
        match self.cfg.op(Op::AltTab) {
            4 => return ((w * col as f32).max(PALCO.0) + 2.0 * MARGEM, PALCO.1 + 34.0 + h * linhas as f32 + 2.0 * MARGEM),
            5 => return (PAINEL.0 + 14.0 + PAINEL.1 + 2.0 * MARGEM, (h * linhas as f32).max(300.0) + 2.0 * MARGEM),
            _ => {}
        }
        let rodape = if self.cfg.op(Op::AltTab) == 2 { 30.0 } else { 0.0 };
        ((w * col as f32).max(if rodape > 0.0 { 260.0 } else { 0.0 }) + 2.0 * MARGEM, h * linhas as f32 + rodape + 2.0 * MARGEM)
    }
    fn troca_lugar(&self, i: usize) -> R {
        let (w, h, col) = self.troca_medidas();
        let estilo = self.cfg.op(Op::AltTab);
        let sobra = if estilo == 5 { 0.0 } else { (self.troca_tamanho().0 - 2.0 * MARGEM - w * col as f32) / 2.0 };
        let topo = if estilo == 4 { PALCO.1 + 34.0 } else { 0.0 };
        R::new(SOMBRA + MARGEM + sobra + w * (i % col) as f32, SOMBRA + MARGEM + topo + h * (i / col) as f32, w, h)
    }

    /// Onde a janela escolhida aparece grande, nos estilos que têm isso.
    fn troca_palco(&self) -> Option<R> {
        let (w, h) = self.troca_tamanho();
        let (x, y) = (SOMBRA + MARGEM, SOMBRA + MARGEM);
        match self.cfg.op(Op::AltTab) { 4 => Some(R::new(x, y, w - 2.0 * MARGEM, PALCO.1)), 5 => Some(R::new(x + PAINEL.0 + 14.0, y, PAINEL.1, h - 2.0 * MARGEM)), _ => None }
    }
    /// Mostra a janela `i` viva dentro de `area`, sem distorcer.
    fn troca_mini(&self, i: usize, area: R, opacidade: f32) {
        let id = self.troca.cartoes[i].mini;
        if id == 0 { return; }
        let (e, s) = (self.esc, unsafe { DwmQueryThumbnailSourceSize(id) }.unwrap_or(SIZE { cx: 16, cy: 9 }));
        let k = (area.w / s.cx.max(1) as f32).min(area.h / s.cy.max(1) as f32);
        let (mw, mh) = (s.cx as f32 * k, s.cy as f32 * k);
        let (mx, my) = (area.x + (area.w - mw) / 2.0, area.y + (area.h - mh) / 2.0);
        animacao::miniatura(id, RECT { left: (mx * e) as i32, top: (my * e) as i32, right: ((mx + mw) * e) as i32, bottom: ((my + mh) * e) as i32 }, opacidade);
    }
    fn troca_minis(&self) {
        for i in 0..self.troca.cartoes.len() {
            match self.troca_palco() {
                Some(p) => self.troca_mini(i, p, if i == self.troca.sel { 1.0 } else { 0.0 }),
                None => { let r = self.troca_lugar(i); self.troca_mini(i, R::new(r.x + 10.0, r.y + 36.0, r.w - 20.0, r.h - 46.0), 1.0) }
            }
        }
    }

    pub fn trocar(&mut self, passo: usize) {
        if passo == 0 || passo == 3 { return self.fechar_troca(passo == 0); }
        if !self.troca.aberto { self.abrir_troca(); if self.troca.cartoes.is_empty() { return; } }
        let n = self.troca.cartoes.len();
        self.troca.sel = (self.troca.sel + if passo == 1 { 1 } else { n - 1 }) % n;
        if self.troca_palco().is_some() { self.troca_minis(); }
        self.pedir(4);
    }

    fn abrir_troca(&mut self) {
        self.fechar_painel();
        self.fechar_lancador();
        let com_min = self.cfg.op(Op::TabMinimizadas) == 1;
        let alto = self.sh as f32 / self.esc - 80.0;
        let max = match self.cfg.op(Op::AltTab) { 2 => 30, 3 => (alto / 46.0) as usize, 4 => ((self.sw as f32 / self.esc - 80.0) / 56.0) as usize, 5 => (alto / 46.0) as usize, _ => (alto / 164.0) as usize * 6 };
        // A lista já vem na ordem de uso, da mais recente para a mais antiga.
        self.troca.cartoes = self.enumera.listar().into_iter().filter(|(h, _)| com_min || unsafe { !IsIconic(*h).as_bool() }).take(max).map(|(h, p)| {
            let mut b = [0u16; 200];
            let n = unsafe { GetWindowTextW(h, &mut b) } as usize;
            let abrir = if p.pacote { format!(r"shell:AppsFolder\{}", p.chave) } else { p.exe };
            Cartao { h, chave: p.chave, abrir, titulo: String::from_utf16_lossy(&b[..n]), mini: 0 }
        }).collect();
        if self.troca.cartoes.is_empty() { return; }
        // Se a primeira não é a que está em uso (tudo minimizado, por exemplo), começa nela mesma.
        let f = unsafe { GetForegroundWindow() };
        self.troca.sel = if self.troca.cartoes[0].h == f { 0 } else { self.troca.cartoes.len() - 1 };
        self.troca.aberto = true;
        let e = self.esc;
        let (w, h) = self.troca_tamanho();
        let (pw, ph) = (((w + 2.0 * SOMBRA) * e) as i32, ((h + 2.0 * SOMBRA) * e) as i32);
        let (x, y) = ((self.sw - pw) / 2, (self.sh - ph) / 2);
        self.troca.vidro = vidro::capturar(x, y, pw, ph).and_then(|f| Vidro::novo(&self.tela, &f, e, self.cfg.raio()));
        let _ = self.troca.sup.redimensionar(pw, ph);
        self.anim.retain(|k, _| !k.starts_with("t_"));
        self.desenhar_troca();
        unsafe {
            let _ = SetWindowPos(self.troca.sup.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
            if matches!(self.cfg.op(Op::AltTab), 2 | 3) { return; }
            for i in 0..self.troca.cartoes.len() {
                let Ok(id) = DwmRegisterThumbnail(self.troca.vitrine, self.troca.cartoes[i].h) else { continue };
                self.troca.cartoes[i].mini = id;
            }
            self.troca_minis();
            let _ = SetWindowPos(self.troca.vitrine, Some(HWND_TOPMOST), x, y, pw, ph, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }
    }

    pub fn fechar_troca(&mut self, ir: bool) {
        if !self.troca.aberto { return; }
        self.troca.aberto = false;
        unsafe {
            let _ = ShowWindow(self.troca.vitrine, SW_HIDE);
            let _ = ShowWindow(self.troca.sup.hwnd, SW_HIDE);
            for c in &self.troca.cartoes { if c.mini != 0 { let _ = DwmUnregisterThumbnail(c.mini); } }
        }
        self.alvos[4].clear();
        let c = std::mem::take(&mut self.troca.cartoes);
        self.troca.vidro = None;
        self.fundos[4] = None;
        if ir && let Some(c) = c.get(self.troca.sel) { sistema::ativar(c.h); }
    }
    pub fn trocar_para(&mut self, i: usize) { self.troca.sel = i; self.fechar_troca(true); }

    pub fn desenhar_troca(&mut self) {
        if !self.troca.aberto { return; }
        let t = self.tela.clone();
        let estilo = self.cfg.op(Op::AltTab);
        let (icones, lista) = (matches!(estilo, 2 | 4), matches!(estilo, 3 | 5));
        let (w, h) = self.troca_tamanho();
        let c = R::new(SOMBRA, SOMBRA, w, h);
        let v = self.troca.vidro.clone();
        self.alvos[4].clear();
        t.comecar(&self.troca.sup, self.esc);
        self.fundo_vidro(4, &t, c, 24.0, v.as_ref());
        // O destaque desliza até a janela escolhida.
        let s = self.troca_lugar(self.troca.sel);
        let (sx, sy) = (self.suave("t_x".into(), s.x), self.suave("t_y".into(), s.y));
        let d = R::new(sx + 3.0, sy + 3.0, s.w - 6.0, s.h - 6.0);
        t.caixa(d, 14.0, REALCE);
        t.caixa(d.folga(-2.0), 12.0, cor(0x222327, 0.93));
        t.caixa(d.folga(-2.0), 12.0, CARTAO);
        for i in 0..self.troca.cartoes.len() {
            let r = self.troca_lugar(i);
            let (chave, abrir, titulo) = { let x = &self.troca.cartoes[i]; (x.chave.clone(), x.abrir.clone(), x.titulo.clone()) };
            self.alvos[4].push((r, Acao::TrocarPara(i)));
            let b = self.icone(&chave, &abrir);
            let q = if estilo == 4 { R::new(r.x + 12.0, r.y + 12.0, 32.0, 32.0) } else if icones { R::new(r.x + 20.0, r.y + 20.0, 44.0, 44.0) } else if lista { R::new(r.x + 14.0, r.y + 11.0, 24.0, 24.0) } else { R::new(r.x + 12.0, r.y + 11.0, 18.0, 18.0) };
            match b { Some(b) => t.icone_app(&b, q), None => t.icone("\u{ECAA}", q, q.w * 0.8, SUAVE) }
            if lista { t.texto(&titulo, R::new(r.x + 50.0, r.y, r.w - 66.0, r.h), Fonte::Forte, 13.0, Lado::Esq, BRANCO); }
            else if !icones { t.texto(&titulo, R::new(r.x + 37.0, r.y + 8.0, r.w - 50.0, 24.0), Fonte::Forte, 12.0, Lado::Esq, BRANCO); }
        }
        if icones {
            let titulo = self.troca.cartoes[self.troca.sel].titulo.clone();
            t.texto(&titulo, R::new(c.x + 16.0, if estilo == 4 { c.y + MARGEM + PALCO.1 + 4.0 } else { c.y + c.h - 38.0 }, c.w - 32.0, 26.0), Fonte::Forte, 13.0, Lado::Centro, BRANCO);
        }
        t.terminar();
        self.troca.sup.mostrar((self.sw - self.troca.sup.w) / 2, (self.sh - self.troca.sup.h) / 2, 1.0);
    }
}
