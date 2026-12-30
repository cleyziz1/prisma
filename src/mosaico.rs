//! Organiza as janelas abertas em quatro disposições, à mão ou sozinho a cada janela que abre ou fecha.
use super::*;
use crate::sistema::Janelas;
use windows::Win32::Graphics::Dwm::*;

const FOLGA: i32 = 8;
const DURACAO: f32 = 0.28;
const MAXIMO: usize = 4;
const MAXIMO_AUTO: usize = 6;
pub const DISPOSICOES: [&str; 4] = ["Principal e pilha", "Colunas", "Grade", "Principal em cima"];

struct Passo { h: isize, de: RECT, para: RECT }
struct Antes { h: isize, r: RECT, maximizada: bool }
static ANTES: Mutex<Vec<Antes>> = Mutex::new(vec![]);

fn hwnd(h: isize) -> HWND { HWND(h as *mut _) }
fn retangulo(h: HWND) -> RECT { let mut r = RECT::default(); unsafe { let _ = GetWindowRect(h, &mut r); } r }

/// Janelas que podem ser arrumadas, da mais recente para a mais antiga.
/// `filtro` limita a um programa; serve para testar sem mexer nas outras janelas.
pub fn janelas(sw: i32, sh: i32, filtro: Option<&str>, com_maximizadas: bool) -> Vec<isize> {
    Janelas::default().listar().into_iter().filter(|(h, p)| {
        if filtro.is_some_and(|f| !p.exe.to_lowercase().contains(&f.to_lowercase())) { return false; }
        unsafe {
            if IsIconic(*h).as_bool() || (!com_maximizadas && IsZoomed(*h).as_bool()) || !WINDOW_STYLE(GetWindowLongPtrW(*h, GWL_STYLE) as u32).contains(WS_THICKFRAME) { return false; }
        }
        let r = retangulo(*h);
        let (cx, cy) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
        cx >= 0 && cy >= 0 && cx <= sw && cy <= sh // o resto está em outro monitor
    }).map(|x| x.0.0 as isize).collect()
}

/// Divide um trecho em `n` partes iguais, com vão entre elas.
fn partes(de: i32, ate: i32, n: i32) -> Vec<(i32, i32)> {
    let l = (ate - de - FOLGA * (n - 1)) / n;
    (0..n).map(|i| { let a = de + i * (l + FOLGA); (a, if i == n - 1 { ate } else { a + l }) }).collect()
}

fn vagas(a: RECT, n: usize, desenho: u8) -> Vec<RECT> {
    if n <= 1 { return vec![a]; }
    let r = |x: (i32, i32), y: (i32, i32)| RECT { left: x.0, top: y.0, right: x.1, bottom: y.1 };
    let (xs, ys) = (partes(a.left, a.right, 2), partes(a.top, a.bottom, 2));
    let resto = n as i32 - 1;
    match desenho {
        1 => partes(a.left, a.right, n as i32).into_iter().map(|x| r(x, (a.top, a.bottom))).collect(),
        2 => {
            let linhas = partes(a.top, a.bottom, n.div_ceil(2) as i32);
            // Em número ímpar, a última ocupa a linha inteira.
            (0..n).map(|i| r(if i == n - 1 && n % 2 == 1 { (a.left, a.right) } else { xs[i % 2] }, linhas[i / 2])).collect()
        }
        3 => std::iter::once(r((a.left, a.right), ys[0])).chain(partes(a.left, a.right, resto).into_iter().map(|x| r(x, ys[1]))).collect(),
        _ => std::iter::once(r(xs[0], (a.top, a.bottom))).chain(partes(a.top, a.bottom, resto).into_iter().map(|y| r(xs[1], y))).collect(),
    }
}

fn organizar(hs: &[isize], disp: u8, area: RECT) {
    if hs.is_empty() { return; }
    let area = RECT { left: area.left + FOLGA, top: area.top + FOLGA, right: area.right - FOLGA, bottom: area.bottom - FOLGA };
    let (mut antes, mut passos) = (vec![], vec![]);
    for (h, mut alvo) in hs.iter().map(|h| hwnd(*h)).zip(vagas(area, hs.len(), disp)) {
        unsafe {
            let maximizada = IsZoomed(h).as_bool();
            if maximizada { let _ = ShowWindow(h, SW_RESTORE); }
            let de = retangulo(h);
            antes.push(Antes { h: h.0 as isize, r: de, maximizada });
            // Compensa a borda invisível que o Windows põe em volta das janelas.
            let mut v = RECT::default();
            if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut v as *mut _ as _, size_of::<RECT>() as u32).is_ok() {
                alvo.left -= v.left - de.left;
                alvo.top -= v.top - de.top;
                alvo.right += de.right - v.right;
                alvo.bottom += de.bottom - v.bottom;
            }
            passos.push(Passo { h: h.0 as isize, de, para: alvo });
        }
    }
    // Organizar duas vezes seguidas não pode apagar a posição original.
    let mut guardado = ANTES.lock().unwrap();
    for a in antes { if !guardado.iter().any(|g| g.h == a.h) { guardado.push(a); } }
    drop(guardado);
    animar(passos, vec![]);
}

pub fn desfazer() {
    let (mut passos, mut maximizar) = (vec![], vec![]);
    for a in std::mem::take(&mut *ANTES.lock().unwrap()) {
        let h = hwnd(a.h);
        if unsafe { !IsWindow(Some(h)).as_bool() || IsIconic(h).as_bool() } { continue; }
        passos.push(Passo { h: a.h, de: retangulo(h), para: a.r });
        if a.maximizada { maximizar.push(a.h); }
    }
    animar(passos, maximizar);
}

fn animar(passos: Vec<Passo>, maximizar: Vec<isize>) {
    std::thread::spawn(move || {
        let t = Instant::now();
        loop {
            let p = (t.elapsed().as_secs_f32() / DURACAO).min(1.0);
            let e = 1.0 - (1.0 - p).powi(4);
            let m = |a: i32, b: i32| a + ((b - a) as f32 * e).round() as i32;
            for s in &passos {
                let (l, tp) = (m(s.de.left, s.para.left), m(s.de.top, s.para.top));
                let (r, b) = (m(s.de.right, s.para.right), m(s.de.bottom, s.para.bottom));
                unsafe { let _ = SetWindowPos(hwnd(s.h), None, l, tp, r - l, b - tp, SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS); }
            }
            if p >= 1.0 { break; }
            // Junto com a tela, mas sem pedir às janelas dos outros mais de uns 90 tamanhos por segundo.
            let q = Instant::now();
            while q.elapsed() < Duration::from_millis(9) { if unsafe { DwmFlush() }.is_err() || q.elapsed() < Duration::from_millis(1) { std::thread::sleep(Duration::from_millis(9)); } }
        }
        for h in maximizar { unsafe { let _ = ShowWindowAsync(hwnd(h), SW_MAXIMIZE); } }
    });
}

/// Modo automático: a ordem em que as janelas estão arrumadas.
#[derive(Default)]
pub struct Auto { pub ligado: bool, pub ordem: Vec<isize> }

impl App {
    pub fn area_livre(&self) -> RECT {
        let mut a = sistema::area_util();
        // A barra só tira espaço quando está sempre à vista.
        let b = if self.cfg.op(Op::Barra) == 1 { 0 } else { (self.altura_barra() * self.esc) as i32 };
        let (l, r) = if self.cfg.op(Op::Barra) == 1 { (0.0, 0.0) } else { self.lados() };
        a.left = a.left.max((l * self.esc) as i32);
        a.right = a.right.min(self.sw - (r * self.esc) as i32);
        a.top = a.top.max((self.alto_menus() * self.esc) as i32);
        if self.no_topo() { a.top = a.top.max(b); } else { a.bottom = a.bottom.min(self.sh - b); }
        a
    }
    fn arrumar(&mut self) { organizar(&self.auto.ordem, self.cfg.op(Op::Disposicao), self.area_livre()); }
    fn juntar(&mut self, max: usize, com_maximizadas: bool) {
        let mut v = janelas(self.sw, self.sh, self.filtro.as_deref(), com_maximizadas);
        let f = self.foco.0 as isize;
        if let Some(i) = v.iter().position(|h| *h == f) { v.remove(i); v.insert(0, f); }
        v.truncate(max);
        self.auto.ordem = v;
    }
    /// Repetir o atalho troca o desenho.
    pub fn organizar_agora(&mut self) {
        if !ANTES.lock().unwrap().is_empty() { let d = (self.cfg.op(Op::Disposicao) + 1) % 4; self.cfg.mudar(Op::Disposicao, d); self.cfg.salvar(); }
        self.juntar(MAXIMO, true);
        if self.auto.ordem.is_empty() { return; }
        self.arrumar();
        self.recado_curto("\u{F5EF}", DISPOSICOES[self.cfg.op(Op::Disposicao) as usize]);
    }
    pub fn alternar_auto(&mut self) {
        self.auto.ligado = !self.auto.ligado;
        if self.auto.ligado { self.juntar(MAXIMO_AUTO, true); self.arrumar(); } else { self.auto.ordem.clear(); desfazer(); }
        self.recado("\u{F5EF}", if self.auto.ligado { "Janelas automáticas ligadas" } else { "Janelas automáticas desligadas" }, false);
    }
    /// Chamado a cada leitura: só age quando o conjunto de janelas muda.
    pub fn conferir_auto(&mut self) {
        if !self.auto.ligado || !self.livre || unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } < 0 { return; }
        let v = janelas(self.sw, self.sh, self.filtro.as_deref(), false);
        let antes = self.auto.ordem.clone();
        // Quem ficou mantém o lugar; as novas entram no fim.
        self.auto.ordem.retain(|h| v.contains(h));
        for h in v { if self.auto.ordem.len() < MAXIMO_AUTO && !self.auto.ordem.contains(&h) { self.auto.ordem.push(h); } }
        if self.auto.ordem != antes { self.arrumar(); }
    }
    /// Troca a janela em uso com a vizinha.
    pub fn trocar_lugar(&mut self, d: i32) {
        if self.auto.ordem.len() < 2 || !self.auto.ordem.contains(&(self.foco.0 as isize)) { self.juntar(MAXIMO, true); }
        let n = self.auto.ordem.len() as i32;
        let Some(i) = self.auto.ordem.iter().position(|h| *h == self.foco.0 as isize).filter(|_| n > 1) else { return };
        self.auto.ordem.swap(i, (i as i32 + d).rem_euclid(n) as usize);
        self.arrumar();
    }
    pub fn proxima_disposicao(&mut self) {
        let d = (self.cfg.op(Op::Disposicao) + 1) % 4;
        self.cfg.mudar(Op::Disposicao, d);
        self.cfg.salvar();
        if self.auto.ordem.len() < 2 { self.juntar(MAXIMO, true); }
        self.arrumar();
        self.recado_curto("\u{F5EF}", DISPOSICOES[d as usize]);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn divide_a_tela() {
        let a = RECT { left: 8, top: 8, right: 1358, bottom: 720 };
        for d in 0..4 { for n in 1..=6 {
            let v = vagas(a, n, d);
            assert_eq!(v.len(), n);
            for (i, x) in v.iter().enumerate() {
                assert!(x.left >= a.left && x.top >= a.top && x.right <= a.right && x.bottom <= a.bottom && x.right - x.left > 100 && x.bottom - x.top > 80, "{d} {n} {x:?}");
                for y in &v[i + 1..] { assert!(x.right <= y.left || y.right <= x.left || x.bottom <= y.top || y.bottom <= x.top, "{d} {n} sobrepostas"); }
            }
        } }
    }
}
