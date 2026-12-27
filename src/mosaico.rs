//! Organiza as janelas abertas: a ativa fica à esquerda e as outras empilham à direita.
use crate::sistema::Janelas;
use std::sync::Mutex;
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

fn hwnd(h: isize) -> HWND { HWND(h as *mut _) }
fn retangulo(h: HWND) -> RECT { let mut r = RECT::default(); unsafe { let _ = GetWindowRect(h, &mut r); } r }

/// `filtro` limita a um programa; serve para testar sem mexer nas outras janelas.
pub fn organizar(ativa: HWND, sw: i32, sh: i32, rodape: i32, filtro: Option<&str>) {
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
    if hs.is_empty() { return; }

    let mut area = RECT::default();
    unsafe { let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut area as *mut _ as _), Default::default()); }
    area = RECT { left: area.left + VAO, top: area.top + VAO, right: area.right - VAO, bottom: area.bottom.min(sh - rodape) - VAO };
    let meio = (area.left + area.right) / 2;
    let pilha = hs.len() as i32 - 1;
    let (mut antes, mut passos) = (vec![], vec![]);
    for (i, h) in hs.iter().enumerate() {
        let mut alvo = area;
        if i == 0 && pilha > 0 { alvo.right = meio - VAO / 2; }
        if i > 0 {
            let alt = (area.bottom - area.top - VAO * (pilha - 1)) / pilha;
            alvo.left = meio + VAO / 2;
            alvo.top = area.top + (i as i32 - 1) * (alt + VAO);
            alvo.bottom = if i as i32 == pilha { area.bottom } else { alvo.top + alt };
        }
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
