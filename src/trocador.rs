//! Alt+Tab do Prisma: miniaturas, ícones, lista, palco (uma janela grande e as outras embaixo), painel
//! (lista com a janela ao lado), carrossel, faixa e mapa.
use super::*;
use windows::Win32::Graphics::Dwm::*;

const MARGEM: f32 = 14.0;
pub const ESTILOS: [&str; 9] = ["Windows", "Miniaturas", "Ícones", "Lista", "Palco", "Painel", "Carrossel", "Faixa", "Mapa"];
const ICONES: u8 = 2;
const LISTA: u8 = 3;
const PALCO: u8 = 4;
const PAINEL: u8 = 5;
const CARROSSEL: u8 = 6;
const FAIXA: u8 = 7;
const MAPA: u8 = 8;
const LINHA_LISTA: f32 = 46.0;

struct Cartao { h: HWND, chave: String, abrir: String, titulo: String, mini: isize, tam: (f32, f32), lugar: Option<RECT>, ordem: usize }
/// Onde fica cada janela: a área clicável, a da miniatura e a força dela.
struct Quadro { cartao: R, mini: Option<R>, alfa: f32 }

pub struct Trocador { pub sup: Superficie, pub vitrine: HWND, cartoes: Vec<Cartao>, sel: usize, pub aberto: bool, vidro: Option<Vidro>,
    /// O que foi escrito, as janelas que não combinam e onde a janela estava quando o fundo foi fotografado.
    busca: String, fora: Vec<Cartao>, canto: (i32, i32) }
/// Altura do que foi escrito, no pé da janela.
const ESCRITO: f32 = 38.0;

impl Trocador {
    pub fn novo(sup: Superficie, vitrine: HWND) -> Trocador { Trocador { sup, vitrine, cartoes: vec![], sel: 0, aberto: false, vidro: None, busca: String::new(), fora: vec![], canto: (0, 0) } }
}

/// Encaixa um retângulo dentro de outro, sem deformar.
pub fn caber((w, h): (f32, f32), a: R) -> R {
    let k = (a.w / w.max(1.0)).min(a.h / h.max(1.0));
    R::new(a.x + (a.w - w * k) / 2.0, a.y + (a.h - h * k) / 2.0, w * k, h * k)
}

impl App {
    /// Tamanho da janela e posição de cada item, já com a margem da sombra.
    fn troca_plano(&self) -> (f32, f32, Vec<Quadro>) {
        let (w, h, v) = self.troca_lugares();
        (w, h + self.pe_da_troca(), v)
    }
    fn pe_da_troca(&self) -> f32 { if self.troca.busca.is_empty() { 0.0 } else { ESCRITO } }
    fn troca_lugares(&self) -> (f32, f32, Vec<Quadro>) {
        let (n, sel) = (self.troca.cartoes.len(), self.troca.sel);
        let (lw, lh) = (self.sw as f32 / self.esc, self.sh as f32 / self.esc);
        let o = SOMBRA + MARGEM;
        let estilo = self.cfg.op(Op::AltTab);
        match estilo {
            CARROSSEL => {
                let (w, h) = ((lw - 100.0).min(1060.0), 372.0);
                let v = (0..n).map(|i| {
                    // Distância até a escolhida, dando a volta pelo lado mais curto.
                    let d = (i as i32 - sel as i32 + n as i32 + (n as i32 - 1) / 2).rem_euclid(n as i32) - (n as i32 - 1) / 2;
                    let (tw, th, dx, alfa) = match d.abs() { 0 => (430.0, 262.0, 0.0, 1.0), 1 => (250.0, 160.0, 352.0, 0.75), _ => (120.0, 90.0, 470.0, 0.0) };
                    let cx = SOMBRA + w / 2.0 + dx * d.signum() as f32;
                    let r = R::new(cx - tw / 2.0, o + 20.0 + (262.0 - th) / 2.0, tw, th);
                    let fora = r.x < SOMBRA || r.x + r.w > SOMBRA + w;
                    Quadro { cartao: r, mini: Some(r), alfa: if fora { 0.0 } else { alfa } }
                }).collect();
                (w, h, v)
            }
            FAIXA => {
                let l = 214.0;
                let w = (l * n as f32 + 2.0 * MARGEM).min(lw - 60.0);
                let util = w - 2.0 * MARGEM;
                // Com muitas janelas a faixa corre para manter a escolhida no meio.
                let sobra = (l * n as f32 - util).max(0.0);
                let dx = (l * (sel as f32 + 0.5) - util / 2.0).clamp(0.0, sobra);
                let v = (0..n).map(|i| {
                    let r = R::new(o + l * i as f32 - dx, o, l, 176.0);
                    let dentro = r.x >= SOMBRA && r.x + r.w <= SOMBRA + w;
                    Quadro { cartao: r, mini: Some(R::new(r.x + 10.0, r.y + 36.0, l - 20.0, 130.0)), alfa: if dentro { 1.0 } else { 0.0 } }
                }).collect();
                (w, 176.0 + 2.0 * MARGEM, v)
            }
            PALCO => {
                let (pw, ph, l) = (640.0f32, 360.0, 56.0);
                let w = (l * n as f32).clamp(pw, lw - 60.0 - 2.0 * MARGEM);
                // Com muitas janelas a fila corre para manter a escolhida à vista.
                let sobra = (l * n as f32 - w).max(0.0);
                let dx = if sobra > 0.0 { (l * (sel as f32 + 0.5) - w / 2.0).clamp(0.0, sobra) } else { (l * n as f32 - w) / 2.0 };
                let v = (0..n).map(|i| Quadro { cartao: R::new(o + l * i as f32 - dx, o + ph + 34.0, l, l), mini: Some(R::new(o, o, w, ph)), alfa: if i == sel { 1.0 } else { 0.0 } }).collect();
                (w + 2.0 * MARGEM, ph + 34.0 + l + 2.0 * MARGEM, v)
            }
            LISTA | PAINEL => {
                // Só cabem as linhas da altura da tela; o resto aparece ao avançar.
                let cabem = n.min(((lh - 80.0) / LINHA_LISTA).max(1.0) as usize);
                let pula = (sel + 1).saturating_sub(cabem);
                let painel = estilo == PAINEL;
                let l = if painel { 290.0 } else { 460.0 };
                let (w, h) = if painel { (l + 14.0 + 480.0, (LINHA_LISTA * cabem as f32).max(300.0)) } else { (l, LINHA_LISTA * cabem as f32) };
                let v = (0..n).map(|i| Quadro { cartao: R::new(o, o + LINHA_LISTA * (i as f32 - pula as f32), l, LINHA_LISTA), mini: painel.then(|| R::new(o + l + 14.0, o, 480.0, h)), alfa: if i == sel { 1.0 } else { 0.0 } }).collect();
                (w + 2.0 * MARGEM, h + 2.0 * MARGEM, v)
            }
            MAPA => {
                let k = 0.62;
                let (mw, mh) = (lw * k, lh * k);
                // As minimizadas não têm lugar na tela: ficam em uma fileira embaixo.
                let (mut soltas, e) = (0, self.esc);
                let v: Vec<_> = self.troca.cartoes.iter().enumerate().map(|(i, c)| match c.lugar {
                    Some(l) => {
                        let (x0, y0, x1, y1) = ((l.left as f32 / e).clamp(0.0, lw), (l.top as f32 / e).clamp(0.0, lh), (l.right as f32 / e).clamp(0.0, lw), (l.bottom as f32 / e).clamp(0.0, lh));
                        let r = R::new(o + x0 * k, o + y0 * k, (x1 - x0).max(40.0) * k, (y1 - y0).max(30.0) * k);
                        Quadro { cartao: r, mini: Some(r), alfa: if i == sel { 1.0 } else { 0.38 } }
                    }
                    None => { soltas += 1; Quadro { cartao: R::new(o + 48.0 * (soltas - 1) as f32, o + mh + 8.0, 44.0, 44.0), mini: None, alfa: 0.0 } }
                }).collect();
                (mw + 2.0 * MARGEM, mh + 34.0 + if soltas > 0 { 52.0 } else { 0.0 } + 2.0 * MARGEM, v)
            }
            _ => {
                let icones = estilo == ICONES;
                let (w, h) = if icones { (84.0, 84.0) } else { (214.0, 164.0) };
                let col = (((lw - 80.0) / w).max(1.0) as usize).min(n).max(1);
                let rodape = if icones { 30.0 } else { 0.0 };
                let tw = (w * col as f32).max(if icones { 260.0 } else { 0.0 });
                let sobra = (tw - w * col as f32) / 2.0;
                let v = (0..n).map(|i| {
                    let r = R::new(o + sobra + w * (i % col) as f32, o + h * (i / col) as f32, w, h);
                    Quadro { cartao: r, mini: (!icones).then(|| R::new(r.x + 10.0, r.y + 36.0, r.w - 20.0, r.h - 46.0)), alfa: 1.0 }
                }).collect();
                (tw + 2.0 * MARGEM, h * n.div_ceil(col) as f32 + rodape + 2.0 * MARGEM, v)
            }
        }
    }

    pub fn trocar(&mut self, passo: usize) {
        if passo == 0 || passo == 3 { return self.fechar_troca(passo == 0); }
        if !self.troca.aberto { self.abrir_troca(); if self.troca.cartoes.is_empty() { return; } }
        let n = self.troca.cartoes.len();
        self.troca.sel = (self.troca.sel + if passo == 1 { 1 } else { n - 1 }) % n;
        if self.cfg.op(Op::AltTab) == MAPA { let i = self.troca.sel; self.registrar_miniatura(i); }
        self.pedir(4);
    }
    /// A última registrada fica por cima das outras.
    fn registrar_miniatura(&mut self, i: usize) {
        unsafe {
            let c = &mut self.troca.cartoes[i];
            if c.mini != 0 { let _ = DwmUnregisterThumbnail(c.mini); c.mini = 0; }
            let Ok(id) = DwmRegisterThumbnail(self.troca.vitrine, c.h) else { return };
            c.mini = id;
            let s = DwmQueryThumbnailSourceSize(id).unwrap_or(SIZE { cx: 16, cy: 9 });
            c.tam = (s.cx.max(1) as f32, s.cy.max(1) as f32);
        }
    }

    fn abrir_troca(&mut self) {
        self.soltar_previas(); // usam a mesma vitrine
        self.fechar_painel();
        self.fechar_lancador();
        let estilo = self.cfg.op(Op::AltTab);
        let com_min = self.cfg.op(Op::TabMinimizadas) == 1;
        let max = if estilo == 1 { ((self.sh as f32 / self.esc - 80.0) / 164.0) as usize * 6 } else { 30 };
        // A lista já vem na ordem de uso, da mais recente para a mais antiga.
        let mut abertas = self.enumera.listar();
        if let Some(c) = self.janela_central() { let i = if unsafe { GetForegroundWindow() } == c.0 { 0 } else { abertas.len() }; abertas.insert(i, c); }
        self.troca.cartoes = abertas.into_iter().filter(|(h, _)| com_min || unsafe { !IsIconic(*h).as_bool() }).take(max).enumerate().map(|(ordem, (h, p))| {
            let mut b = [0u16; 200];
            let n = unsafe { GetWindowTextW(h, &mut b) } as usize;
            let abrir = if p.pacote { format!(r"shell:AppsFolder\{}", p.chave) } else { p.exe };
            let lugar = unsafe { !IsIconic(h).as_bool() }.then(|| animacao::moldura(h));
            Cartao { h, chave: p.chave, abrir, titulo: String::from_utf16_lossy(&b[..n]), mini: 0, tam: (16.0, 9.0), lugar, ordem }
        }).collect();
        if self.troca.cartoes.is_empty() { return; }
        // Se a primeira não é a que está em uso (tudo minimizado, por exemplo), começa nela mesma.
        let f = unsafe { GetForegroundWindow() };
        self.troca.sel = if self.troca.cartoes[0].h == f { 0 } else { self.troca.cartoes.len() - 1 };
        self.troca.aberto = true;
        let e = self.esc;
        let (w, h, _) = self.troca_plano();
        let (pw, ph) = (((w + 2.0 * SOMBRA) * e) as i32, ((h + 2.0 * SOMBRA) * e) as i32);
        let (x, y) = ((self.sw - pw) / 2, (self.sh - ph) / 2);
        (self.troca.busca, self.troca.fora, self.troca.canto) = (String::new(), vec![], (x, y));
        self.troca.vidro = vidro::capturar(x, y, pw, ph).and_then(|f| Vidro::novo(&self.tela, &f, e, self.cfg.raio()));
        let _ = self.troca.sup.redimensionar(pw, ph);
        self.anim.retain(|k, _| !k.starts_with("t_"));
        // De trás para a frente, para o mapa empilhar como na tela.
        let com_mini = !matches!(estilo, ICONES | LISTA);
        if com_mini { for i in (0..self.troca.cartoes.len()).rev() { self.registrar_miniatura(i); } }
        self.desenhar_troca();
        unsafe {
            let _ = SetWindowPos(self.troca.sup.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
            if com_mini { let _ = SetWindowPos(self.troca.vitrine, Some(HWND_TOPMOST), x, y, pw, ph, SWP_NOACTIVATE | SWP_SHOWWINDOW); }
        }
    }

    /// Uma tecla com o Alt+Tab aberto: letras filtram, números vão direto, Delete fecha a janela.
    pub fn troca_tecla(&mut self, k: VIRTUAL_KEY) {
        if !self.troca.aberto { return; }
        match k.0 {
            n @ (0x31..=0x39 | 0x61..=0x69) => { let i = (n & 0x0F) as usize - 1; if i < self.troca.cartoes.len() { self.trocar_para(i); } return; }
            0x2E => {
                let c = self.troca.cartoes.remove(self.troca.sel);
                unsafe {
                    if c.mini != 0 { let _ = DwmUnregisterThumbnail(c.mini); }
                    let _ = PostMessageW(Some(c.h), WM_CLOSE, WPARAM(0), LPARAM(0));
                }
                // A última do filtro fechou: volta a mostrar as outras.
                if self.troca.cartoes.is_empty() { self.troca.busca.clear(); return self.filtrar_troca(); }
                self.troca.sel = self.troca.sel.min(self.troca.cartoes.len() - 1);
                return self.arrumar_troca();
            }
            0x08 => if self.troca.busca.pop().is_none() { return; },
            0x20 if self.troca.busca.is_empty() => return,
            c => self.troca.busca.push((c as u8 as char).to_ascii_lowercase()),
        }
        self.filtrar_troca();
    }
    fn filtrar_troca(&mut self) {
        let mut todas = std::mem::take(&mut self.troca.cartoes);
        todas.append(&mut self.troca.fora);
        todas.sort_by_key(|c| c.ordem);
        if todas.is_empty() { return self.fechar_troca(false); }
        let combina = |c: &Cartao, q: &str| [&c.titulo, &c.chave].iter().any(|s| apps::simples(s).contains(q.trim()));
        // Uma letra que não deixaria nenhuma janela não entra.
        while !todas.iter().any(|c| combina(c, &self.troca.busca)) { self.troca.busca.pop(); }
        let q = self.troca.busca.clone();
        (self.troca.cartoes, self.troca.fora) = todas.into_iter().partition(|c| combina(c, &q));
        for c in &mut self.troca.fora { if c.mini != 0 { unsafe { let _ = DwmUnregisterThumbnail(c.mini); } c.mini = 0; } }
        self.troca.sel = if q.is_empty() { 1.min(self.troca.cartoes.len() - 1) } else { 0 };
        self.arrumar_troca();
    }
    /// A janela no tamanho das que ficaram, com o mesmo fundo de antes: agora ela mesma apareceria na foto.
    fn arrumar_troca(&mut self) {
        let e = self.esc;
        let (w, h, _) = self.troca_plano();
        let (pw, ph) = (((w + 2.0 * SOMBRA) * e) as i32, ((h + 2.0 * SOMBRA) * e) as i32);
        let (x, y) = ((self.sw - pw) / 2, (self.sh - ph) / 2);
        if let Some(v) = &mut self.troca.vidro { v.origem = ((self.troca.canto.0 - x) as f32 / e, (self.troca.canto.1 - y) as f32 / e); }
        let _ = self.troca.sup.redimensionar(pw, ph);
        self.fundos[4] = None;
        self.anim.retain(|k, _| !k.starts_with("t_"));
        let com_mini = !matches!(self.cfg.op(Op::AltTab), ICONES | LISTA);
        if com_mini { for i in (0..self.troca.cartoes.len()).rev() { self.registrar_miniatura(i); } }
        self.desenhar_troca();
        if com_mini { unsafe { let _ = SetWindowPos(self.troca.vitrine, Some(HWND_TOPMOST), x, y, pw, ph, SWP_NOACTIVATE | SWP_SHOWWINDOW); } }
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
        self.troca.fora.clear();
        if ir && let Some(c) = c.get(self.troca.sel) { sistema::ativar(c.h); }
    }
    pub fn trocar_para(&mut self, i: usize) { self.troca.sel = i; self.fechar_troca(true); }

    pub fn desenhar_troca(&mut self) {
        if !self.troca.aberto { return; }
        let t = self.tela.clone();
        let estilo = self.cfg.op(Op::AltTab);
        let (w, h, plano) = self.troca_plano();
        let sel = self.troca.sel;
        let c = R::new(SOMBRA, SOMBRA, w, h);
        let v = self.troca.vidro.clone();
        self.alvos[4].clear();
        t.comecar(&self.troca.sup, self.esc);
        self.fundo_vidro(4, &t, c, 24.0, v.as_ref());
        // O destaque desliza até a janela escolhida.
        if !matches!(estilo, CARROSSEL | MAPA) {
            let s = plano[sel].cartao;
            let (sx, sy) = (self.suave("t_x".into(), s.x), self.suave("t_y".into(), s.y));
            let d = R::new(sx + 3.0, sy + 3.0, s.w - 6.0, s.h - 6.0);
            t.caixa(d, 14.0, REALCE);
            t.caixa(d.folga(-2.0), 12.0, cor(0x222327, 0.93));
            t.caixa(d.folga(-2.0), 12.0, CARTAO);
        }
        if estilo == MAPA { t.caixa(R::new(c.x + MARGEM, c.y + MARGEM, w - 2.0 * MARGEM, self.sh as f32 / self.esc * 0.62), 10.0, cor(0, 0.22)); }
        t.recortar(c.folga(-4.0), 0.0);
        for (i, q) in plano.iter().enumerate() {
            let r = q.cartao;
            let (chave, abrir, titulo, id, tam) = { let x = &self.troca.cartoes[i]; (x.chave.clone(), x.abrir.clone(), x.titulo.clone(), x.mini, x.tam) };
            let visivel = (!matches!(estilo, CARROSSEL | FAIXA) || q.alfa > 0.0) && r.x + r.w > c.x + 1.0 && r.x < c.x + c.w - 1.0 && r.y + r.h > c.y + 1.0 && r.y < c.y + c.h - 1.0;
            if visivel { self.alvos[4].push((r, Acao::TrocarPara(i))); }
            // As miniaturas acompanham o movimento.
            if id != 0 && let Some(a) = q.mini {
                let m = caber(tam, a);
                let anda = matches!(estilo, CARROSSEL | FAIXA);
                let [x, y, w, h] = if anda { [("x", m.x), ("y", m.y), ("w", m.w), ("h", m.h)].map(|(k, v)| self.suave(format!("t_{k}{i}"), v)) } else { [m.x, m.y, m.w, m.h] };
                let alfa = if matches!(estilo, 1 | PALCO | PAINEL) { q.alfa } else { self.suave(format!("t_a{i}"), q.alfa) };
                let e = self.esc;
                // Escolhida no mapa ou no carrossel: moldura na cor de destaque.
                if i == sel && matches!(estilo, CARROSSEL | MAPA) { t.caixa(R::new(x, y, w, h).folga(3.0), 8.0, REALCE); }
                animacao::miniatura(id, RECT { left: (x * e) as i32, top: (y * e) as i32, right: ((x + w) * e) as i32, bottom: ((y + h) * e) as i32 }, alfa);
            }
            let q = match estilo {
                CARROSSEL => continue,
                MAPA => { if self.troca.cartoes[i].lugar.is_some() { continue; } if i == sel { t.caixa(r, 12.0, cor(0xFFFFFF, 0.18)); } r.folga(-8.0) }
                ICONES => R::new(r.x + 20.0, r.y + 20.0, 44.0, 44.0),
                PALCO => R::new(r.x + 12.0, r.y + 12.0, 32.0, 32.0),
                LISTA | PAINEL => R::new(r.x + 14.0, r.y + 11.0, 24.0, 24.0),
                _ => R::new(r.x + 12.0, r.y + 11.0, 18.0, 18.0),
            };
            if !visivel { continue; }
            match self.icone(&chave, &abrir) { Some(b) => t.icone_app(&b, q), None => t.icone("\u{ECAA}", q, q.w * 0.8, SUAVE) }
            match estilo {
                LISTA | PAINEL => t.texto(&titulo, R::new(r.x + 50.0, r.y, r.w - 66.0, r.h), Fonte::Forte, 13.0, Lado::Esq, BRANCO),
                ICONES | MAPA | PALCO => {}
                _ => t.texto(&titulo, R::new(r.x + 37.0, r.y + 8.0, r.w - 50.0, 24.0), Fonte::Forte, 12.0, Lado::Esq, BRANCO),
            }
        }
        t.soltar();
        // Nestes estilos o nome da escolhida fica embaixo.
        if matches!(estilo, ICONES | PALCO | CARROSSEL | MAPA) {
            let x = &self.troca.cartoes[sel];
            let (titulo, chave, abrir) = (x.titulo.clone(), x.chave.clone(), x.abrir.clone());
            let y = if estilo == PALCO { c.y + MARGEM + 364.0 } else { c.y + c.h - self.pe_da_troca() - 38.0 };
            if matches!(estilo, ICONES | PALCO) { t.texto(&titulo, R::new(c.x + 16.0, y, c.w - 32.0, 26.0), Fonte::Forte, 13.0, Lado::Centro, BRANCO); }
            else {
                let l = t.medir(&titulo, Fonte::Forte, 14.0, c.w - 120.0).0;
                let x = c.x + (c.w - l - 30.0) / 2.0;
                match self.icone(&chave, &abrir) { Some(b) => t.icone_app(&b, R::new(x, y + 2.0, 22.0, 22.0)), None => t.icone("\u{ECAA}", R::new(x, y + 2.0, 22.0, 22.0), 16.0, SUAVE) }
                t.texto(&titulo, R::new(x + 30.0, y, l + 4.0, 26.0), Fonte::Forte, 14.0, Lado::Esq, BRANCO);
            }
        }
        if !self.troca.busca.is_empty() {
            let q = self.troca.busca.clone();
            let w = t.medir(&q, Fonte::Forte, 13.5, c.w - 90.0).0 + 46.0;
            let b = R::new(c.x + (c.w - w) / 2.0, c.y + c.h - ESCRITO - 2.0, w, 30.0);
            t.caixa(b, 15.0, cor(0xFFFFFF, 0.13));
            t.icone("\u{E721}", R::new(b.x + 9.0, b.y, 20.0, b.h), 12.0, REALCE);
            t.texto(&q, R::new(b.x + 33.0, b.y, w - 36.0, b.h), Fonte::Forte, 13.5, Lado::Esq, BRANCO);
        }
        t.terminar();
        self.troca.sup.mostrar((self.sw - self.troca.sup.w) / 2, (self.sh - self.troca.sup.h) / 2, 1.0);
    }
}
