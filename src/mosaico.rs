//! Organiza as janelas abertas, com a ativa no maior lugar. Repetir o atalho troca o desenho.
use crate::sistema::Janelas;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const VAO: i32 = 8;
const DURACAO: f32 = 0.28;
const MAXIMO: usize = 4;

struct Passo { h: isize, de: RECT, para: RECT }
struct Antes { h: isize, r: RECT, maximizada: bool }
static ANTES: Mutex<Vec<Antes>> = Mutex::new(vec![]);
static DESENHO: AtomicUsize = AtomicUsize::new(0);
const DESENHOS: [&str; 4] = ["Principal e pilha", "Colunas", "Grade", "Principal em cima"];

/// Divide um trecho em `n` partes iguais, com vão entre elas.
fn partes(de: i32, ate: i32, n: i32) -> Vec<(i32, i32)> {
    let l = (ate - de - VAO * (n - 1)) / n;
    (0..n).map(|i| { let a = de + i * (l + VAO); (a, if i == n - 1 { ate } else { a + l }) }).collect()
}
fn vagas(a: RECT, n: usize, desenho: usize) -> Vec<RECT> {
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

fn hwnd(h: isize) -> HWND { HWND(h as *mut _) }
fn retangulo(h: HWND) -> RECT { let mut r = RECT::default(); unsafe { let _ = GetWindowRect(h, &mut r); } r }

/// `filtro` limita a um programa; serve para testar sem mexer nas outras janelas.
pub fn organizar(ativa: HWND, sw: i32, sh: i32, rodape: i32, filtro: Option<&str>) -> Option<&'static str> {
    let mut hs: Vec<HWND> = vec![];
    for (h, p) in Janelas::default().listar() {
        if filtro.is_some_and(|f| !p.exe.to_lowercase().contains(&f.to_lowercase())) { continue; }
        unsafe {
            if IsIconic(h).as_bool() || !WINDOW_STYLE(GetWindowLongPtrW(h, GWL_STYLE) as u32).contains(WS_THICKFRAME) { continue; }
        }
        let r = retangulo(h);
        let (cx, cy) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
        if cx < 0 || cy < 0 || cx > sw || cy > sh { continue; } // está em outro monitor
        if h == ativa { hs.insert(0, h) } else { hs.push(h) }
    }
    hs.truncate(MAXIMO);
    if hs.is_empty() { return None; }

    let mut area = RECT::default();
    unsafe { let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut area as *mut _ as _), Default::default()); }
    area = RECT { left: area.left + VAO, top: area.top + VAO, right: area.right - VAO, bottom: area.bottom.min(sh - rodape) - VAO };
    // Já organizadas: passa para o próximo desenho.
    let desenho = if ANTES.lock().unwrap().is_empty() { 0 } else { (DESENHO.load(Relaxed) + 1) % DESENHOS.len() };
    DESENHO.store(desenho, Relaxed);
    let vagas = vagas(area, hs.len(), desenho);
    let (mut antes, mut passos) = (vec![], vec![]);
    for (i, h) in hs.iter().enumerate() {
        let mut alvo = vagas[i];
        unsafe {
            let maximizada = IsZoomed(*h).as_bool();
            if maximizada { let _ = ShowWindow(*h, SW_RESTORE); }
            let de = retangulo(*h);
            antes.push(Antes { h: h.0 as isize, r: de, maximizada });
            // Compensa a borda invisível que o Windows põe em volta das janelas.
            let mut v = RECT::default();
            if DwmGetWindowAttribute(*h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut v as *mut _ as _, size_of::<RECT>() as u32).is_ok() {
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
    Some(DESENHOS[desenho])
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
            std::thread::sleep(Duration::from_millis(12));
        }
        for h in maximizar { unsafe { let _ = ShowWindowAsync(hwnd(h), SW_MAXIMIZE); } }
    });
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn vagas_cabem() {
        let a = RECT { left: 8, top: 8, right: 1912, bottom: 1020 };
        for d in 0..DESENHOS.len() { for n in 1..=MAXIMO {
            let v = vagas(a, n, d);
            assert_eq!(v.len(), n);
            for (i, x) in v.iter().enumerate() {
                assert!(x.left >= a.left && x.top >= a.top && x.right <= a.right && x.bottom <= a.bottom && x.right > x.left && x.bottom > x.top);
                for y in &v[i + 1..] { assert!(x.right <= y.left || y.right <= x.left || x.bottom <= y.top || y.bottom <= x.top, "{d} {n}"); }
            }
        } }
    }
}
