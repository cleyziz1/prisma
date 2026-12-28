//! Ferramentas que tomam a tela por um instante, cada uma no seu processo, para nunca prender a barra:
//! copiar o texto de um pedaço da tela, o conta-gotas de cores e a roda que encaixa a janela em uso.
//! A foto da tela só existe na memória, enquanto a ferramenta está aberta.
use super::*;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;
use windows::Win32::Graphics::Dwm::*;

pub const TIPOS: [&str; 3] = ["texto", "cor", "roda"];
const FUNDO: Cor = cor(0x141416, 0.94);
const DENTRO: f32 = 46.0; // raio do botão do meio da roda
const MEIO: f32 = 104.0;
const FORA: f32 = 164.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Zona { Nada, Cheia, Dentro(usize), Fora(usize) }

/// Em que parte da roda está o ponto, medido a partir do centro. A parte 0 fica em cima.
fn zona(dx: f32, dy: f32) -> Zona {
    let r = dx.hypot(dy);
    let k = ((dx.atan2(-dy) / std::f32::consts::TAU * 8.0).round() as i32).rem_euclid(8) as usize;
    if r <= DENTRO { Zona::Cheia } else if r <= MEIO { Zona::Dentro(k) } else if r <= FORA { Zona::Fora(k) } else { Zona::Nada }
}
/// O pedaço da tela de cada parte, de 0 a 1: esquerda, topo, largura e altura. Sem pedaço, é outra ação.
fn pedaco(z: Zona) -> Option<(f32, f32, f32, f32)> {
    const T: f32 = 1.0 / 3.0;
    Some(match z {
        Zona::Cheia => (0.0, 0.0, 1.0, 1.0),
        Zona::Dentro(k) => [(0.0, 0.0, 1.0, 0.5), (0.5, 0.0, 0.5, 0.5), (0.5, 0.0, 0.5, 1.0), (0.5, 0.5, 0.5, 0.5), (0.0, 0.5, 1.0, 0.5), (0.0, 0.5, 0.5, 0.5), (0.0, 0.0, 0.5, 1.0), (0.0, 0.0, 0.5, 0.5)][k],
        Zona::Fora(k) => [Some((T, 0.0, T, 1.0)), Some((T, 0.0, 2.0 * T, 1.0)), Some((2.0 * T, 0.0, T, 1.0)), Some((0.15, 0.1, 0.7, 0.8)), None, Some((0.25, 0.15, 0.5, 0.7)), Some((0.0, 0.0, T, 1.0)), Some((0.0, 0.0, 2.0 * T, 1.0))][k]?,
        Zona::Nada => return None,
    })
}
fn nome(z: Zona) -> &'static str {
    match z {
        Zona::Nada => "Escolha um lugar para a janela", Zona::Cheia => "Maximizar",
        Zona::Dentro(k) => ["Metade de cima", "Canto de cima, à direita", "Metade direita", "Canto de baixo, à direita", "Metade de baixo", "Canto de baixo, à esquerda", "Metade esquerda", "Canto de cima, à esquerda"][k],
        Zona::Fora(k) => ["Terço do meio", "Dois terços à direita", "Terço direito", "Centro, grande", "Minimizar", "Centro", "Terço esquerdo", "Dois terços à esquerda"][k],
    }
}
fn area(z: Zona) -> Option<RECT> {
    let (x, y, w, h) = pedaco(z)?;
    let a = sistema::area_util();
    let (lw, lh) = ((a.right - a.left) as f32, (a.bottom - a.top) as f32);
    let (l, t) = (a.left + (x * lw).round() as i32, a.top + (y * lh).round() as i32);
    Some(RECT { left: l, top: t, right: a.left + ((x + w) * lw).round() as i32, bottom: a.top + ((y + h) * lh).round() as i32 })
}
fn encaixar(h: HWND, z: Zona) {
    unsafe {
        if !IsWindow(Some(h)).as_bool() { return; }
        if z == Zona::Cheia { let _ = ShowWindowAsync(h, SW_MAXIMIZE); return; }
        let Some(mut r) = area(z) else { let _ = ShowWindowAsync(h, SW_MINIMIZE); return };
        if IsZoomed(h).as_bool() || IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); }
        // Compensa a borda invisível que o Windows põe em volta das janelas.
        let (mut de, mut v) = (RECT::default(), RECT::default());
        let _ = GetWindowRect(h, &mut de);
        if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut v as *mut _ as _, size_of::<RECT>() as u32).is_ok() {
            r = RECT { left: r.left - (v.left - de.left), top: r.top - (v.top - de.top), right: r.right + (de.right - v.right), bottom: r.bottom + (de.bottom - v.bottom) };
        }
        let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
    }
}

fn cortar(i: &Imagem, x: usize, y: usize, w: usize, h: usize) -> Imagem {
    let l = i.w as usize;
    Imagem { w: w as u32, h: h as u32, px: (y..y + h).flat_map(|k| i.px[(k * l + x) * 4..][..w * 4].iter().copied()).collect() }
}
/// Letra pequena é lida melhor com o dobro do tamanho.
fn dobrar(i: &Imagem) -> Imagem {
    let (w, h) = (i.w as usize, i.h as usize);
    let mut px = vec![0u8; w * h * 16];
    for y in 0..2 * h { for x in 0..2 * w {
        let (x0, y0) = (x / 2, y / 2);
        let (x1, y1) = ((x0 + x % 2).min(w - 1), (y0 + y % 2).min(h - 1));
        for c in 0..4 {
            let p = |x: usize, y: usize| i.px[(y * w + x) * 4 + c] as u32;
            px[(y * 2 * w + x) * 4 + c] = ((p(x0, y0) + p(x1, y0) + p(x0, y1) + p(x1, y1) + 2) / 4) as u8;
        }
    } }
    Imagem { w: 2 * i.w, h: 2 * i.h, px }
}
/// Lê o texto com o leitor que já vem no Windows; nada sai do PC.
fn ler_texto(i: &Imagem) -> Result<String> {
    let motor = OcrEngine::TryCreateFromUserProfileLanguages()?;
    let max = OcrEngine::MaxImageDimension()?.min(4000);
    let maior;
    let i = if i.w.max(i.h) * 2 <= max { maior = dobrar(i); &maior } else { i };
    let d = DataWriter::new()?;
    d.WriteBytes(&i.px)?;
    let b = SoftwareBitmap::CreateCopyFromBuffer(&d.DetachBuffer()?, BitmapPixelFormat::Bgra8, i.w as i32, i.h as i32)?;
    let r = motor.RecognizeAsync(&b)?.join()?;
    Ok(r.Lines()?.into_iter().filter_map(|l| l.Text().ok()).map(|s| s.to_string_lossy()).collect::<Vec<_>>().join("\r\n"))
}

struct Ferramenta {
    tela: Tela, sup: Superficie, esc: f32, tipo: usize, alvo: HWND, foto: Option<(Imagem, ID2D1Bitmap)>,
    mouse: (i32, i32), de: Option<(i32, i32)>, centro: (f32, f32), suja: bool, fim: bool,
}
thread_local!(static F: RefCell<Option<Ferramenta>> = const { RefCell::new(None) });

impl Ferramenta {
    fn cor_em(&self, x: i32, y: i32) -> [u8; 3] {
        let Some((i, _)) = &self.foto else { return [0; 3] };
        let k = ((y.clamp(0, i.h as i32 - 1) as u32 * i.w + x.clamp(0, i.w as i32 - 1) as u32) * 4) as usize;
        [i.px[k + 2], i.px[k + 1], i.px[k]]
    }
    fn dica(&self, s: &str) {
        let (t, lw) = (&self.tela, self.sup.w as f32 / self.esc);
        let w = t.medir(s, Fonte::Forte, 13.5, 700.0).0 + 44.0;
        let r = R::new((lw - w) / 2.0, 28.0, w, 40.0);
        t.caixa(r, 20.0, FUNDO);
        t.texto(s, r, Fonte::Forte, 13.5, Lado::Centro, BRANCO);
    }
    fn selecao(&self) -> Option<R> {
        let (a, b) = (self.de?, self.mouse);
        let e = self.esc;
        Some(R::new(a.0.min(b.0) as f32 / e, a.1.min(b.1) as f32 / e, (a.0 - b.0).abs() as f32 / e, (a.1 - b.1).abs() as f32 / e))
    }
    fn desenhar(&mut self) {
        self.suja = false;
        let (t, e) = (&self.tela, self.esc);
        let (lw, lh) = (self.sup.w as f32 / e, self.sup.h as f32 / e);
        t.comecar(&self.sup, e);
        t.cru(true);
        if let Some((_, b)) = &self.foto { t.pixels(b, 0.0, 0.0); }
        let (mx, my) = (self.mouse.0 as f32 / e, self.mouse.1 as f32 / e);
        match self.tipo {
            0 => {
                let s = self.selecao().unwrap_or(R::new(0.0, 0.0, 0.0, 0.0));
                let c = cor(0, 0.42);
                // Escurece tudo menos o pedaço escolhido.
                for r in [R::new(0.0, 0.0, lw, s.y), R::new(0.0, s.y, s.x, s.h), R::new(s.x + s.w, s.y, lw - s.x - s.w, s.h), R::new(0.0, s.y + s.h, lw, lh - s.y - s.h)] { if r.w > 0.0 && r.h > 0.0 { t.caixa(r, 0.0, c); } }
                if s.w > 0.0 { t.contorno(s, 2.0, 2.0, REALCE); }
                self.dica("Arraste sobre o texto que quer copiar   ·   Esc cancela");
            }
            1 => {
                const N: i32 = 13;
                const P: f32 = 11.0;
                let l = N as f32 * P;
                let (w, h) = (l + 16.0, l + 66.0);
                // A lupa fica ao lado do ponteiro e troca de lado perto da borda.
                let x = if mx + 24.0 + w > lw { mx - 24.0 - w } else { mx + 24.0 };
                let y = if my + 24.0 + h > lh { my - 24.0 - h } else { my + 24.0 };
                t.caixa(R::new(x, y, w, h), 18.0, FUNDO);
                t.recortar(R::new(x + 8.0, y + 8.0, l, l), 12.0);
                let hex = |[r, g, b]: [u8; 3]| (r as u32) << 16 | (g as u32) << 8 | b as u32;
                for i in 0..N { for j in 0..N {
                    let c = self.cor_em(self.mouse.0 + i - N / 2, self.mouse.1 + j - N / 2);
                    t.caixa(R::new(x + 8.0 + P * i as f32, y + 8.0 + P * j as f32, P + 0.3, P + 0.3), 0.0, cor(hex(c), 1.0));
                } }
                t.soltar();
                let m = R::new(x + 8.0 + P * (N / 2) as f32, y + 8.0 + P * (N / 2) as f32, P, P);
                t.contorno(m.folga(1.0), 2.0, 2.0, PRETO);
                t.contorno(m, 2.0, 1.2, BRANCO);
                let c = self.cor_em(self.mouse.0, self.mouse.1);
                t.caixa(R::new(x + 12.0, y + l + 18.0, 34.0, 34.0), 10.0, cor(hex(c), 1.0));
                t.contorno(R::new(x + 12.0, y + l + 18.0, 34.0, 34.0), 10.0, 1.0, cor(0xFFFFFF, 0.3));
                t.texto(&format!("#{:06X}", hex(c)), R::new(x + 56.0, y + l + 16.0, w - 60.0, 20.0), Fonte::Forte, 14.0, Lado::Esq, BRANCO);
                t.texto(&format!("{}, {}, {}", c[0], c[1], c[2]), R::new(x + 56.0, y + l + 35.0, w - 60.0, 18.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
            }
            _ => {
                // Quase transparente, só para o clique não passar para o que está atrás.
                t.caixa(R::new(0.0, 0.0, lw, lh), 0.0, cor(0, 0.12));
                let (cx, cy) = self.centro;
                let z = zona(mx - cx, my - cy);
                if let Some(r) = area(z) {
                    let r = R::new(r.left as f32 / e + 4.0, r.top as f32 / e + 4.0, (r.right - r.left) as f32 / e - 8.0, (r.bottom - r.top) as f32 / e - 8.0);
                    t.caixa(r, 14.0, com_alfa(REALCE, 0.26));
                    t.contorno(r, 14.0, 2.0, REALCE);
                }
                let disco = |r: f32| R::new(cx - r, cy - r, 2.0 * r, 2.0 * r);
                t.caixa(disco(FORA + 6.0), FORA + 6.0, FUNDO);
                for (de, ate, dentro) in [(DENTRO, MEIO, true), (MEIO, FORA, false)] {
                    for k in 0..8 {
                        let q = if dentro { Zona::Dentro(k) } else { Zona::Fora(k) };
                        let pt = |r: f32, i: usize| { let a = std::f32::consts::TAU * ((k as f32 - 0.5) + i as f32 / 10.0) / 8.0; (cx + r * a.sin(), cy - r * a.cos()) };
                        let mut p: Vec<_> = (0..=10).map(|i| pt(ate - 2.0, i)).collect();
                        p.extend((0..=10).rev().map(|i| pt(de + 2.0, i)));
                        t.forma(&p, if q == z { com_alfa(REALCE, 0.9) } else { cor(0xFFFFFF, if dentro { 0.11 } else { 0.06 }) });
                        // Uma telinha com o pedaço pintado diz mais que um nome.
                        let a = std::f32::consts::TAU * k as f32 / 8.0;
                        let (ix, iy) = (cx + (de + ate) / 2.0 * a.sin(), cy - (de + ate) / 2.0 * a.cos());
                        let c = if q == z { PRETO } else { BRANCO };
                        match pedaco(q) {
                            Some((x, y, w, h)) => {
                                let b = R::new(ix - 13.0, iy - 9.0, 26.0, 18.0);
                                t.contorno(b, 3.5, 1.2, com_alfa(c, 0.55));
                                t.caixa(R::new(b.x + 2.0 + 22.0 * x, b.y + 2.0 + 14.0 * y, 22.0 * w, 14.0 * h), 1.5, c);
                            }
                            None => t.icone("\u{E921}", R::new(ix - 14.0, iy - 14.0, 28.0, 28.0), 14.0, c),
                        }
                    }
                }
                let c = z == Zona::Cheia;
                t.caixa(disco(DENTRO - 3.0), DENTRO - 3.0, if c { REALCE } else { cor(0xFFFFFF, 0.16) });
                t.icone("\u{E922}", disco(DENTRO), 17.0, if c { PRETO } else { BRANCO });
                let (n, y) = (nome(z), if cy + FORA + 60.0 > lh { cy - FORA - 50.0 } else { cy + FORA + 14.0 });
                let w = t.medir(n, Fonte::Forte, 13.0, 400.0).0 + 32.0;
                t.caixa(R::new(cx - w / 2.0, y, w, 34.0), 17.0, FUNDO);
                t.texto(n, R::new(cx - w / 2.0, y, w, 34.0), Fonte::Forte, 13.0, Lado::Centro, BRANCO);
            }
        }
        t.cru(false);
        t.terminar();
        self.sup.mostrar(0, 0, 1.0);
    }
    /// O que sai da tela; o trabalho em si fica para depois, com a janela já fechada.
    fn soltar(&mut self) -> Option<Tarefa> {
        self.fim = true;
        match self.tipo {
            0 => {
                let (a, b) = (self.de?, self.mouse);
                let i = &self.foto.as_ref()?.0;
                let (x0, y0) = (a.0.min(b.0).clamp(0, i.w as i32) as usize, a.1.min(b.1).clamp(0, i.h as i32) as usize);
                let (x1, y1) = (a.0.max(b.0).clamp(0, i.w as i32) as usize, a.1.max(b.1).clamp(0, i.h as i32) as usize);
                // Um clique sem arrastar não escolhe nada: continua à espera.
                if x1 - x0 < 8 || y1 - y0 < 8 { (self.fim, self.de, self.suja) = (false, None, true); return None; }
                Some(Tarefa::Texto(cortar(i, x0, y0, x1 - x0, y1 - y0)))
            }
            1 => { let [r, g, b] = self.cor_em(self.mouse.0, self.mouse.1); Some(Tarefa::Cor(format!("#{r:02X}{g:02X}{b:02X}"))) }
            _ => {
                let (e, c) = (self.esc, self.centro);
                match zona(self.mouse.0 as f32 / e - c.0, self.mouse.1 as f32 / e - c.1) { Zona::Nada => None, z => Some(Tarefa::Encaixe(self.alvo, z)) }
            }
        }
    }
}
enum Tarefa { Texto(Imagem), Cor(String), Encaixe(HWND, Zona) }
thread_local!(static TAREFA: RefCell<Option<Tarefa>> = const { RefCell::new(None) });

unsafe extern "system" fn janela_f(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let p = ((lp.0 & 0xFFFF) as i16 as i32, ((lp.0 >> 16) & 0xFFFF) as i16 as i32);
    let tratou = F.with(|f| {
        let Ok(mut f) = f.try_borrow_mut() else { return false };
        let Some(f) = f.as_mut() else { return false };
        match msg {
            WM_MOUSEMOVE => { if p != f.mouse { f.mouse = p; f.suja = true; } }
            WM_LBUTTONDOWN => { f.mouse = p; if f.tipo == 0 { f.de = Some(p); f.suja = true; } }
            WM_LBUTTONUP => { f.mouse = p; if let Some(t) = f.soltar() { TAREFA.with(|x| *x.borrow_mut() = Some(t)); } }
            // Se outra janela tomar a frente, a ferramenta sai: nada fica preso por cima da tela.
            WM_RBUTTONUP | WM_CLOSE | WM_KILLFOCUS => f.fim = true,
            WM_KEYDOWN if wp.0 as u16 == VK_ESCAPE.0 => f.fim = true,
            _ => return false,
        }
        true
    });
    if tratou { LRESULT(0) } else { unsafe { DefWindowProcW(h, msg, wp, lp) } }
}

fn avisar_barra(o_que: &str) {
    if let (Some(i), Ok(h)) = (COMANDOS.iter().position(|c| *c == o_que), unsafe { FindWindowW(w!("PrismaBarra"), None) }) { unsafe { let _ = PostMessageW(Some(h), WM_COMANDO, WPARAM(i), LPARAM(0)); } }
}

pub fn abrir(tipo: &str, alvo: isize) -> Result<()> {
    let Some(tipo) = TIPOS.iter().position(|t| *t == tipo) else { return Ok(()) };
    unsafe {
        if FindWindowW(w!("PrismaFerramenta"), None).is_ok_and(|h| !h.is_invalid()) { return Ok(()); }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let cursor = LoadCursorW(None, if tipo == 2 { IDC_ARROW } else { IDC_CROSS })?;
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(janela_f), lpszClassName: w!("PrismaFerramenta"), hCursor: cursor, ..Default::default() });
        let (sw, sh) = sistema::tela();
        let esc = GetDpiForSystem() as f32 / 96.0;
        let tela = Tela::nova()?;
        let cfg = Config::ler();
        let mut p = temas::paleta(cfg.op(Op::Tema), None, sistema::windows_claro());
        if let Some(h) = lancador::CORES.get(cfg.op(Op::Realce) as usize) { p.realce = cor(*h, 1.0); }
        tela.tema(p);
        let foto = if tipo == 2 { None } else {
            // Só para testes: uma imagem no lugar da tela.
            let i = match std::env::var_os("PRISMA_TESTE_TELA") { Some(a) => vidro::decodificar(std::path::Path::new(&a), sw as u32, sh as u32, 0).ok().map(|x| x.0), None => vidro::capturar(0, 0, sw, sh) };
            let Some(mut i) = i else { avisar_barra("sem-texto"); return Ok(()) };
            i.px.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
            let b = tela.bitmap(&i);
            b.map(|b| (i, b))
        };
        let mut c = POINT::default();
        let _ = GetCursorPos(&mut c);
        let m = FORA + 12.0;
        let dentro = |v: f32, max: f32| v.clamp(m, (max - m).max(m));
        let centro = (dentro(c.x as f32 / esc, sw as f32 / esc), dentro(c.y as f32 / esc, sh as f32 / esc));
        let sup = Superficie::nova("PrismaFerramenta", true, sw, sh)?;
        let hwnd = sup.hwnd;
        F.with(|f| *f.borrow_mut() = Some(Ferramenta { tela, sup, esc, tipo, alvo: HWND(alvo as *mut _), foto, mouse: (c.x, c.y), de: None, centro, suja: false, fim: false }));
        F.with(|f| f.borrow_mut().as_mut().unwrap().desenhar());
        let _ = ShowWindow(hwnd, SW_SHOW);
        sistema::frente(hwnd);
        let mut m = MSG::default();
        loop {
            // Junta os movimentos do mouse que chegaram enquanto o quadro anterior era feito.
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
            let (fim, suja) = F.with(|f| f.borrow().as_ref().map_or((true, false), |f| (f.fim, f.suja)));
            if fim { break; }
            if suja { F.with(|f| f.borrow_mut().as_mut().unwrap().desenhar()); } else { let _ = WaitMessage(); }
        }
        let _ = ShowWindow(hwnd, SW_HIDE);
        // Libera os objetos gráficos antes do fim da thread.
        let f = F.with(|f| f.borrow_mut().take());
        drop(f);
        let _ = DestroyWindow(hwnd);
        match TAREFA.with(|t| t.borrow_mut().take()) {
            Some(Tarefa::Texto(i)) => match ler_texto(&i) { Ok(s) if !s.trim().is_empty() => avisar_barra(if widgets::copiar(&s) { "copiou" } else { "sem-texto" }), _ => avisar_barra("sem-texto") },
            Some(Tarefa::Cor(s)) => if widgets::copiar(&s) { avisar_barra("copiou"); },
            Some(Tarefa::Encaixe(h, z)) => { encaixar(h, z); if z != Zona::Fora(4) { sistema::frente(h); } }
            None => {}
        }
    }
    Ok(())
}

impl App {
    /// Tira da tela o que é do Prisma, para não sair na foto, e abre a ferramenta.
    pub fn abrir_ferramenta(&mut self, tipo: &str) {
        self.esconder_lancador();
        if self.painel.take().is_some() { self.soltar_previas(); self.medidores = Default::default(); self.alvos[1].clear(); unsafe { let _ = ShowWindow(self.sup.hwnd, SW_HIDE); let _ = DwmFlush(); } }
        let Ok(exe) = std::env::current_exe() else { return };
        if let Ok(p) = std::process::Command::new(exe).args(["--ferramenta", tipo, &(self.foco.0 as isize).to_string()]).spawn() { unsafe { let _ = AllowSetForegroundWindow(p.id()); } }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn roda_das_janelas() {
        assert_eq!([zona(0.0, 0.0), zona(0.0, -80.0), zona(80.0, 0.0), zona(-60.0, 60.0), zona(-140.0, 0.0), zona(0.0, 140.0), zona(300.0, 0.0)],
            [Zona::Cheia, Zona::Dentro(0), Zona::Dentro(2), Zona::Dentro(5), Zona::Fora(6), Zona::Fora(4), Zona::Nada]);
        for k in 0..8 { for z in [Zona::Dentro(k), Zona::Fora(k)] { match pedaco(z) { Some((x, y, w, h)) => assert!(x >= 0.0 && y >= 0.0 && x + w <= 1.001 && y + h <= 1.001 && w > 0.2 && h > 0.2, "{z:?}"), None => assert_eq!(z, Zona::Fora(4)) } } }
        assert_eq!(pedaco(Zona::Dentro(6)), Some((0.0, 0.0, 0.5, 1.0)));
    }
    #[test]
    fn corta_e_dobra() {
        let i = Imagem { w: 3, h: 2, px: (0..24).collect() };
        assert_eq!(cortar(&i, 1, 1, 2, 1).px, (16..24).collect::<Vec<u8>>());
        let d = dobrar(&i);
        assert_eq!((d.w, d.h, d.px.len(), d.px[0]), (6, 4, 96, 0));
    }
    /// Desenha uma frase e lê de volta. Em um PC sem o leitor do Windows, não há o que testar.
    #[test]
    fn le_texto_de_imagem() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
        if OcrEngine::TryCreateFromUserProfileLanguages().is_err() { return; }
        let t = Tela::nova().unwrap();
        let s = Superficie::com("Static", "teste", WS_EX_LAYERED | WS_EX_TOOLWINDOW, WS_POPUP, None, 420, 90).unwrap();
        t.comecar(&s, 1.0);
        t.cru(true);
        t.caixa(R::new(0.0, 0.0, 420.0, 90.0), 0.0, cor(0xFFFFFF, 1.0));
        t.texto("Prisma 2026", R::new(12.0, 6.0, 400.0, 36.0), Fonte::Forte, 20.0, Lado::Esq, cor(0, 1.0));
        t.texto("copia o texto da tela", R::new(12.0, 46.0, 400.0, 36.0), Fonte::Normal, 16.0, Lado::Esq, cor(0, 1.0));
        t.terminar();
        let lido = ler_texto(&s.imagem()).unwrap();
        assert!(lido.contains("Prisma 2026") && lido.contains("texto da tela"), "{lido}");
    }
}
