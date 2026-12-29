//! Animações de minimizar, restaurar, maximizar e fechar, para janelas de qualquer programa.
//! As janelas de verdade não são tocadas: o que se move é uma miniatura do Windows (DWM) ou uma
//! foto da tela, por cima delas. Roda em linha de execução própria.
use crate::config::{Config, Op};
use crate::desenho::*;
use crate::{sistema, vidro};
use std::cell::RefCell;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering::Relaxed};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, Result, w};

const WM_CONFIG: u32 = WM_APP;
const WM_RESTAURAR: u32 = WM_APP + 1;
const PRISMA: u8 = 1;

static OPS: [AtomicU8; 5] = [const { AtomicU8::new(0) }; 5]; // estilo, minimizar, maximizar, fechar, velocidade
static FIO: AtomicU32 = AtomicU32::new(0);
/// Onde está o ícone de cada janela na barra; a barra atualiza a cada desenho.
pub static ICONES: Mutex<Vec<(isize, i32, i32)>> = Mutex::new(Vec::new());

thread_local!(static MOTOR: RefCell<Option<Motor>> = const { RefCell::new(None) });

fn op(i: usize) -> u8 { OPS[i].load(Relaxed) }

/// Liga ou desliga as animações do próprio Windows, só nesta sessão (nada é gravado).
pub fn do_windows(novo: Option<bool>) -> bool {
    let mut a = ANIMATIONINFO { cbSize: size_of::<ANIMATIONINFO>() as u32, iMinAnimate: 0 };
    unsafe {
        let _ = SystemParametersInfoW(SPI_GETANIMATION, a.cbSize, Some(&mut a as *mut _ as _), Default::default());
        let atual = a.iMinAnimate != 0;
        if let Some(n) = novo && n != atual {
            a.iMinAnimate = n as i32;
            let _ = SystemParametersInfoW(SPI_SETANIMATION, a.cbSize, Some(&mut a as *mut _ as _), Default::default());
        }
        atual
    }
}

/// Janela invisível e "atravessável" pelo mouse que só exibe miniaturas do DWM.
pub fn vitrine() -> Result<HWND> {
    unsafe {
        let h = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            w!("PrismaVitrine"), w!("Prisma"), WS_POPUP, 0, 0, 10, 10, None, None, None, None)?;
        SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA)?;
        let sim = BOOL(1);
        let _ = DwmSetWindowAttribute(h, DWMWA_TRANSITIONS_FORCEDISABLED, &sim as *const _ as _, 4);
        Ok(h)
    }
}
pub fn miniatura(id: isize, r: RECT, opacidade: f32) {
    let p = DWM_THUMBNAIL_PROPERTIES {
        dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_OPACITY | DWM_TNP_VISIBLE, rcDestination: r,
        opacity: (opacidade.clamp(0.0, 1.0) * 255.0) as u8, fVisible: true.into(), ..Default::default()
    };
    unsafe { let _ = DwmUpdateThumbnailProperties(id, &p); }
}

/// Área visível da janela, sem a borda transparente.
pub fn moldura(h: HWND) -> RECT {
    let mut r = RECT::default();
    unsafe { if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as _, 16).is_err() { let _ = GetWindowRect(h, &mut r); } }
    r
}
fn posicao_salva(h: HWND) -> RECT {
    unsafe {
        let mut p = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        let _ = GetWindowPlacement(h, &mut p);
        if p.flags.contains(WPF_RESTORETOMAXIMIZED) { sistema::area_util() } else { p.rcNormalPosition }
    }
}
fn entre(a: RECT, b: RECT, k: f32) -> RECT {
    let f = |a: i32, b: i32| (a as f32 + (b - a) as f32 * k).round() as i32;
    RECT { left: f(a.left, b.left), top: f(a.top, b.top), right: f(a.right, b.right), bottom: f(a.bottom, b.bottom) }
}
fn encolhido(r: RECT, e: f32) -> RECT {
    let (dx, dy) = (((r.right - r.left) as f32 * (1.0 - e) / 2.0) as i32, ((r.bottom - r.top) as f32 * (1.0 - e) / 2.0) as i32);
    RECT { left: r.left + dx, top: r.top + dy, right: r.right - dx, bottom: r.bottom - dy }
}
fn icone_de(h: HWND) -> RECT {
    let (sw, sh) = sistema::tela();
    let (x, y) = ICONES.lock().unwrap().iter().find(|i| i.0 == h.0 as isize).map_or((sw / 2, sh - 20), |i| (i.1, i.2));
    RECT { left: x - 12, top: y - 9, right: x + 12, bottom: y + 9 }
}
fn rodar(ms: u64, mut quadro: impl FnMut(f32)) {
    let dur = Duration::from_millis(ms * [60, 100, 170][(op(4) as usize).min(2)] / 100).as_secs_f32();
    let i = Instant::now();
    loop {
        let k = (i.elapsed().as_secs_f32() / dur).min(1.0);
        quadro(k);
        unsafe { let _ = DwmFlush(); }
        if k >= 1.0 { break; }
    }
}
fn sai(k: f32) -> f32 { 1.0 - (1.0 - k).powi(3) }
fn entra_sai(k: f32) -> f32 { if k < 0.5 { 4.0 * k * k * k } else { 1.0 - (2.0 - 2.0 * k).powi(3) / 2.0 } }

/// Onde fica, no instante `k`, o pedaço da janela entre as alturas `v0` e `v1`: esquerda, direita, topo e
/// base. Primeiro a ponta de perto do ícone se estreita e chega nele; depois o resto desce pelo funil.
fn faixa(j: RECT, i: RECT, k: f32, v0: f32, v1: f32) -> (i32, i32, i32, i32) {
    let suave = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    let (fecha, desce) = (suave(k / 0.5), suave((k - 0.22) / 0.78));
    let desce = desce * desce.sqrt();
    let f = |a: i32, b: i32, k: f32| a as f32 + (b - a) as f32 * k;
    // Com a barra em cima da tela, tudo se inverte: a ponta de cima é que vai na frente.
    let em_cima = i.top + i.bottom < j.top + j.bottom;
    let (perto, longe, alvo) = if em_cima { (j.top, j.bottom, i.top) } else { (j.bottom, j.top, i.bottom) };
    let (p, l) = (f(perto, alvo, fecha), f(longe, alvo, desce));
    let (topo, base) = if em_cima { (p, l) } else { (l, p) };
    let y = |v: f32| topo + (base - topo) * v;
    let (y0, y1) = (y(v0), y(v1));
    let caminho = (alvo - longe) as f32;
    let s = if caminho.abs() < 1.0 { 1.0 } else { suave(((y0 + y1) / 2.0 - longe as f32) / caminho) } * fecha;
    (f(j.left, i.left, s).round() as i32, f(j.right, i.right, s).round() as i32, y0.round() as i32, y1.round() as i32)
}

struct Frente { h: HWND, r: RECT, max: bool }

struct Motor {
    tela: Tela, foto_sup: Superficie, vitrine: HWND,
    minimiza: HWINEVENTHOOK, objetos: Option<(u32, HWINEVENTHOOK)>,
    frente: Option<Frente>, foto: Option<(Imagem, Instant)>, cursor: (POINT, Instant),
}

impl Motor {
    fn novo() -> Result<Motor> {
        unsafe {
            let minimiza = SetWinEventHook(EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZESTART, None, Some(evento), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
            let foto_sup = Superficie::com("PrismaVitrine", "Prisma", WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, WS_POPUP, None, 10, 10)?;
            Ok(Motor { tela: Tela::nova()?, foto_sup, vitrine: vitrine()?, minimiza, objetos: None, frente: None, foto: None, cursor: (POINT::default(), Instant::now()) })
        }
    }
    fn parar(&mut self) {
        unsafe {
            let _ = UnhookWinEvent(self.minimiza);
            if let Some((_, g)) = self.objetos.take() { let _ = UnhookWinEvent(g); }
            let _ = DestroyWindow(self.vitrine);
            let _ = DestroyWindow(self.foto_sup.hwnd);
        }
    }

    /// Guarda só os pontos da imagem. O Direct2D segura bitmaps soltos até o próximo desenho, então
    /// criar um a cada foto encheria a memória.
    fn fotografar(&mut self) {
        let (sw, sh) = sistema::tela();
        self.foto = None;
        self.foto = vidro::capturar(0, 0, sw, sh).map(|i| (i, Instant::now()));
    }
    fn foto_recente(&self) -> Option<ID2D1Bitmap> { self.foto.as_ref().filter(|f| f.1.elapsed() < Duration::from_millis(2500)).and_then(|f| self.tela.bitmap(&f.0)) }

    /// Desenha o trecho `r` da foto da tela, na escala `e`, na janela de foto.
    fn mostrar_foto(&mut self, b: &ID2D1Bitmap, r: RECT, e: f32, dy: i32, alfa: f32, redonda: bool) {
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        if w <= 0 || h <= 0 || self.foto_sup.redimensionar(w, h).is_err() { return; }
        let (sw, sh) = sistema::tela();
        let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
        let area = R::new(cx * (1.0 - e), cy * (1.0 - e), w as f32 * e, h as f32 * e);
        let t = &self.tela;
        t.comecar(&self.foto_sup, 1.0);
        t.recortar(area, if redonda { 8.0 } else { 0.0 });
        t.imagem(b, R::new(cx + (-r.left as f32 - cx) * e, cy + (-r.top as f32 - cy) * e, sw as f32 * e, sh as f32 * e));
        t.soltar();
        t.terminar();
        self.foto_sup.mostrar(r.left, r.top + dy, alfa);
    }
    fn exibir(&self, h: HWND) { unsafe { let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW); } }
    fn esconder(&self) { unsafe { let _ = ShowWindow(self.vitrine, SW_HIDE); let _ = ShowWindow(self.foto_sup.hwnd, SW_HIDE); } }

    /// Move uma miniatura viva da janela; `quadro` diz onde ela está e a opacidade em cada instante.
    fn mover(&self, h: HWND, ms: u64, quadro: impl Fn(f32) -> (RECT, f32)) {
        unsafe {
            let (sw, sh) = sistema::tela();
            let Ok(id) = DwmRegisterThumbnail(self.vitrine, h) else { return };
            let _ = SetWindowPos(self.vitrine, Some(HWND_TOPMOST), 0, 0, sw, sh, SWP_NOACTIVATE);
            let (r, a) = quadro(0.0);
            miniatura(id, r, a);
            self.exibir(self.vitrine);
            rodar(ms, |k| { let (r, a) = quadro(k); miniatura(id, r, a); });
            let _ = ShowWindow(self.vitrine, SW_HIDE);
            let _ = DwmUnregisterThumbnail(id);
        }
    }

    /// O "gênio": a janela se afunila e escorre para dentro do ícone. São faixas da mesma miniatura viva,
    /// cada uma com a sua largura. `volta` faz o caminho contrário.
    fn genio(&self, h: HWND, janela: RECT, icone: RECT, volta: bool) {
        // Cada faixa custa uma chamada ao Windows por quadro: mais que isso e o movimento perde fluidez.
        const FAIXAS: i32 = 36;
        unsafe {
            let (sw, sh) = sistema::tela();
            let ids: Vec<isize> = (0..FAIXAS).map_while(|_| DwmRegisterThumbnail(self.vitrine, h).ok()).collect();
            let soltar = || for id in &ids { let _ = DwmUnregisterThumbnail(*id); };
            let tam = ids.first().and_then(|id| DwmQueryThumbnailSourceSize(*id).ok()).unwrap_or_default();
            if ids.len() < FAIXAS as usize || tam.cx <= 0 || tam.cy < FAIXAS { return soltar(); }
            let _ = SetWindowPos(self.vitrine, Some(HWND_TOPMOST), 0, 0, sw, sh, SWP_NOACTIVATE);
            let antes = std::cell::RefCell::new(vec![((0, 0, 0, 0), 0u8); FAIXAS as usize]);
            let quadro = |k: f32| {
                let k = if volta { 1.0 - k } else { k };
                for (i, id) in ids.iter().enumerate() {
                    let i = i as i32;
                    let (v0, v1) = (i as f32 / FAIXAS as f32, (i + 1) as f32 / FAIXAS as f32);
                    let lugar @ (e, d, y0, y1) = faixa(janela, icone, k, v0, v1);
                    let opacity = (255.0 * (1.0 - ((k - 0.9) / 0.1).max(0.0))) as u8;
                    if std::mem::replace(&mut antes.borrow_mut()[i as usize], (lugar, opacity)) == (lugar, opacity) { continue; }
                    let p = DWM_THUMBNAIL_PROPERTIES {
                        dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_RECTSOURCE | DWM_TNP_OPACITY | DWM_TNP_VISIBLE,
                        rcSource: RECT { left: 0, top: tam.cy * i / FAIXAS, right: tam.cx, bottom: tam.cy * (i + 1) / FAIXAS },
                        rcDestination: RECT { left: e, top: y0, right: d.max(e + 1), bottom: y1.max(y0 + 1) },
                        opacity, fVisible: (y1 > y0).into(), ..Default::default()
                    };
                    let _ = DwmUpdateThumbnailProperties(*id, &p);
                }
            };
            quadro(0.0);
            self.exibir(self.vitrine);
            rodar(if volta { 380 } else { 420 }, quadro);
            let _ = ShowWindow(self.vitrine, SW_HIDE);
            soltar();
        }
    }

    fn minimizar(&mut self, h: HWND) {
        let de = match &self.frente { Some(f) if f.h == h => f.r, _ => posicao_salva(h) };
        let para = icone_de(h);
        match op(1) {
            0 => self.mover(h, 300, |k| (entre(de, para, entra_sai(k)), 1.0 - ((k - 0.6) / 0.4).max(0.0))),
            1 => self.mover(h, 200, |k| (encolhido(de, 1.0 - 0.25 * sai(k)), 1.0 - sai(k))),
            3 => self.genio(h, de, para, false),
            _ => self.mover(h, 180, |k| (de, 1.0 - k)),
        }
    }

    /// Traz a janela de volta: cobre a tela com uma foto dela antes, para a animação sair limpa.
    fn restaurar(&mut self, h: HWND) {
        self.fotografar();
        let (sw, sh) = sistema::tela();
        let foto = self.foto_recente();
        if let Some(b) = &foto {
            self.mostrar_foto(b, RECT { left: 0, top: 0, right: sw, bottom: sh }, 1.0, 0, 1.0, false);
            self.exibir(self.foto_sup.hwnd);
            unsafe { let _ = DwmFlush(); }
        }
        unsafe {
            let _ = ShowWindowAsync(h, SW_RESTORE);
            for _ in 0..12 { if !IsIconic(h).as_bool() { break; } let _ = DwmFlush(); }
        }
        sistema::frente(h);
        if foto.is_some() && unsafe { !IsIconic(h).as_bool() } {
            let (de, para) = (icone_de(h), moldura(h));
            match op(1) {
                0 => self.mover(h, 280, |k| (entre(de, para, sai(k)), (k * 3.0).min(1.0))),
                1 => self.mover(h, 200, |k| (encolhido(para, 0.75 + 0.25 * sai(k)), sai(k))),
                3 => self.genio(h, para, de, true),
                _ => self.mover(h, 180, |k| (para, k)),
            }
        }
        self.esconder();
        self.acompanhar();
    }

    fn maximizar(&mut self, h: HWND, de: RECT, para: RECT, cresce: bool) {
        if op(2) != 0 { return; }
        if cresce {
            // Sem uma foto de antes não há como mostrar o que estava atrás: melhor não animar.
            let Some(b) = self.foto_recente() else { return };
            let (sw, sh) = sistema::tela();
            self.mostrar_foto(&b, RECT { left: 0, top: 0, right: sw, bottom: sh }, 1.0, 0, 1.0, false);
            self.exibir(self.foto_sup.hwnd);
        }
        self.mover(h, 230, |k| (entre(de, para, sai(k)), 1.0));
        self.esconder();
    }

    fn fechar(&mut self, r: RECT) {
        let Some(b) = self.foto_recente() else { return };
        if op(3) > 2 { return; }
        self.mostrar_foto(&b, r, 1.0, 0, 1.0, true);
        self.exibir(self.foto_sup.hwnd);
        let modo = op(3);
        rodar(if modo == 1 { 260 } else { 180 }, |k| match modo {
            0 => self.mostrar_foto(&b, r, 1.0 - 0.14 * sai(k), 0, 1.0 - k, true),
            1 => self.foto_sup.mostrar(r.left, r.top + (140.0 * k * k) as i32, 1.0 - k),
            _ => self.foto_sup.mostrar(r.left, r.top, 1.0 - k),
        });
        self.esconder();
        self.foto = None;
    }

    /// Passa a acompanhar a janela que está na frente.
    fn acompanhar(&mut self) {
        unsafe {
            let h = GetForegroundWindow();
            let mut pid = 0;
            let fio = GetWindowThreadProcessId(h, Some(&mut pid));
            if h.is_invalid() || !sistema::do_usuario(h) || pid == std::process::id() { return; }
            if self.objetos.is_none_or(|o| o.0 != fio) {
                if let Some((_, g)) = self.objetos.take() { let _ = UnhookWinEvent(g); }
                self.objetos = Some((fio, SetWinEventHook(EVENT_OBJECT_DESTROY, EVENT_OBJECT_LOCATIONCHANGE, None, Some(evento), pid, fio, WINEVENT_OUTOFCONTEXT)));
            }
            if !IsIconic(h).as_bool() {
                if self.frente.as_ref().is_some_and(|f| f.h != h) { self.foto = None; }
                self.frente = Some(Frente { h, r: moldura(h), max: IsZoomed(h).as_bool() });
            }
        }
    }

    /// Algo mudou na janela da frente: fechou, maximizou ou voltou ao tamanho normal?
    fn mudou(&mut self) {
        let Some(f) = &self.frente else { return };
        let (h, r, max) = (f.h, f.r, f.max);
        unsafe {
            if !IsWindow(Some(h)).as_bool() || !IsWindowVisible(h).as_bool() {
                self.frente = None;
                return self.fechar(r);
            }
            if IsIconic(h).as_bool() { return; }
            let agora = IsZoomed(h).as_bool();
            let novo = moldura(h);
            self.frente = Some(Frente { h, r: novo, max: agora });
            if agora != max { self.maximizar(h, r, novo, agora); }
        }
    }

    /// A cada 50 ms: se o mouse está na barra de título (ou Alt/Win apertados), guarda uma foto da
    /// tela na memória, para ter o que animar se a janela for fechada ou maximizada.
    fn vigiar(&mut self) {
        self.mudou();
        self.acompanhar();
        let Some(f) = &self.frente else { return };
        let mut p = POINT::default();
        unsafe { let _ = GetCursorPos(&mut p); }
        if p != self.cursor.0 { self.cursor = (p, Instant::now()); }
        let titulo = p.x >= f.r.left && p.x < f.r.right && p.y >= f.r.top && p.y < f.r.top + 48;
        let mexendo = titulo && self.cursor.1.elapsed() < Duration::from_millis(700);
        let teclas = [VK_MENU, VK_LWIN].iter().any(|k| unsafe { GetAsyncKeyState(k.0 as i32) < 0 });
        let velha = self.foto.as_ref().is_none_or(|x| x.1.elapsed() > Duration::from_millis(if mexendo || teclas { 350 } else { 1500 }));
        // Mouse esquecido na barra de título: não adianta seguir fotografando.
        let presente = self.cursor.1.elapsed() < Duration::from_secs(15);
        if (titulo && presente || teclas) && velha && unsafe { GetForegroundWindow() } == f.h { self.fotografar(); }
        else if !(titulo && presente) && self.foto.as_ref().is_some_and(|x| x.1.elapsed() > Duration::from_secs(4)) { self.foto = None; }
    }
}

unsafe extern "system" fn evento(_: HWINEVENTHOOK, ev: u32, h: HWND, objeto: i32, filho: i32, _: u32, _: u32) {
    if objeto != 0 || filho != 0 { return; }
    MOTOR.with(|m| {
        let Ok(mut m) = m.try_borrow_mut() else { return };
        let Some(m) = m.as_mut() else { return };
        if ev == EVENT_SYSTEM_MINIMIZESTART { if sistema::do_usuario(h) { m.minimizar(h); } }
        else if m.frente.as_ref().is_some_and(|f| f.h == h) { m.mudou(); }
    });
}

pub fn iniciar() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || unsafe {
        let mut m = MSG::default();
        let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE);
        FIO.store(GetCurrentThreadId(), Relaxed);
        let _ = tx.send(());
        let mut relogio = 0;
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            match m.message {
                WM_CONFIG => MOTOR.with(|x| {
                    let mut x = x.borrow_mut();
                    let quer = op(0) == PRISMA;
                    if quer && x.is_none() { *x = Motor::novo().ok(); relogio = SetTimer(None, 0, 50, None); }
                    if !quer && let Some(mut v) = x.take() { v.parar(); let _ = KillTimer(None, relogio); }
                }),
                WM_RESTAURAR => MOTOR.with(|x| if let Some(x) = x.borrow_mut().as_mut() { x.restaurar(HWND(m.lParam.0 as *mut _)) }),
                WM_TIMER if m.hwnd.is_invalid() => MOTOR.with(|x| if let Some(x) = x.borrow_mut().as_mut() { x.vigiar() }),
                _ => { DispatchMessageW(&m); }
            }
        }
    });
    let _ = rx.recv();
}

/// `original` é como as animações do Windows estavam quando o Prisma abriu.
pub fn configurar(c: &Config, original: bool) {
    for (i, o) in [Op::Animacao, Op::Minimizar, Op::Maximizar, Op::Fechar, Op::Velocidade].into_iter().enumerate() { OPS[i].store(c.op(o), Relaxed); }
    do_windows(Some(if c.op(Op::Animacao) == 0 { original } else { false }));
    unsafe { let _ = PostThreadMessageW(FIO.load(Relaxed), WM_CONFIG, WPARAM(0), LPARAM(0)); }
}

/// Restaura uma janela minimizada com animação; `false` se as animações do Prisma estão desligadas.
pub fn restaurar(h: HWND) -> bool {
    op(0) == PRISMA && unsafe { PostThreadMessageW(FIO.load(Relaxed), WM_RESTAURAR, WPARAM(0), LPARAM(h.0 as isize)).is_ok() }
}

#[cfg(test)]
mod testes {
    use super::*;
    /// Só para olhar: PRISMA_GENIO diz a pasta onde gravar os quadros, com uma janela de teste.
    #[test]
    fn genio_na_tela() {
        let Some(pasta) = std::env::var_os("PRISMA_GENIO") else { return };
        unsafe extern "system" fn nada(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT { unsafe { DefWindowProcW(h, m, w, l) } }
        unsafe {
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(nada), lpszClassName: w!("PrismaVitrine"), ..Default::default() });
            let m = Motor::novo().unwrap();
            OPS[4].store(1, Relaxed);
            let (sw, sh) = sistema::tela();
            let nova = |x, y, l, a, c: Cor| { let mut s = Superficie::com("PrismaVitrine", "t", WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, WS_POPUP, None, l, a).unwrap(); let _ = s.redimensionar(l, a); m.tela.comecar(&s, 1.0); m.tela.cru(true); m.tela.caixa(R::new(0.0, 0.0, l as f32, a as f32), 0.0, c); if x > 0 { for i in 0..8 { m.tela.caixa(R::new(30.0, 30.0 + 60.0 * i as f32, l as f32 - 60.0, 30.0), 8.0, cor(0x4CC2FF, 1.0)); } } m.tela.terminar(); s.mostrar(x, y, 1.0); m.exibir(s.hwnd); s };
            let _fundo = nova(0, 0, sw, sh, cor(0x202228, 1.0));
            let j = RECT { left: 240, top: 80, right: 1000, bottom: 600 };
            let alvo = nova(j.left, j.top, j.right - j.left, j.bottom - j.top, cor(0xF2F2F2, 1.0));
            let _ = DwmFlush();
            let icone = RECT { left: 760, top: sh - 28, right: 784, bottom: sh - 10 };
            for volta in [false, true] {
                let f = std::thread::spawn(move || (0..6).map(|_| { std::thread::sleep(Duration::from_millis(if volta { 45 } else { 50 })); vidro::capturar(0, 0, sw, sh) }).collect::<Vec<_>>());
                let _ = ShowWindow(alvo.hwnd, SW_SHOWNOACTIVATE);
                let i = Instant::now();
                m.genio(alvo.hwnd, j, icone, volta);
                println!("volta {volta}: {} ms", i.elapsed().as_millis());
                for (n, q) in f.join().unwrap().into_iter().flatten().enumerate() {
                    let mut b = b"BM".to_vec();
                    for x in [54 + q.px.len() as u32, 0, 54, 40, q.w, (q.h as i32).wrapping_neg() as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { b.extend(x.to_le_bytes()); }
                    b.extend(&q.px);
                    std::fs::write(std::path::Path::new(&pasta).join(format!("g{}{n}.bmp", volta as u8)), b).unwrap();
                }
            }
        }
    }
    #[test]
    fn genio_sai_da_janela_e_entra_no_icone() {
        let j = RECT { left: 100, top: 80, right: 900, bottom: 600 };
        for i in [RECT { left: 500, top: 740, right: 524, bottom: 758 }, RECT { left: 500, top: 10, right: 524, bottom: 28 }] {
            assert_eq!(faixa(j, i, 0.0, 0.0, 1.0), (100, 900, 80, 600));
            let (e, d, y0, y1) = faixa(j, i, 1.0, 0.0, 1.0);
            assert!((e, d) == (500, 524) && (y1 - y0).abs() <= 1);
            // As faixas se encostam, sem buracos, do começo ao fim.
            for k in 0..=20 { for n in 0..55 { let (a, b) = (n as f32 / 56.0, (n + 1) as f32 / 56.0); assert_eq!(faixa(j, i, k as f32 / 20.0, a, b).3, faixa(j, i, k as f32 / 20.0, b, b + 1.0 / 56.0).2); } }
        }
    }
}
