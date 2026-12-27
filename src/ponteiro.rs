//! Ponteiro do mouse do Prisma: uma ponta curta de cantos macios, desenhada aqui mesmo.
//! Nada é gravado no Windows: ao sair, os ponteiros que você escolheu lá voltam.
use crate::desenho::Cor;
use std::sync::Mutex;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Result, w};

static ATUAL: Mutex<(u8, [u8; 3])> = Mutex::new((0, [0; 3]));

pub fn restaurar() { unsafe { let _ = SystemParametersInfoW(SPI_SETCURSORS, 0, None, Default::default()); } }

/// 0 é o do Windows; 1 claro, 2 escuro e 3 na cor de destaque.
pub fn aplicar(estilo: u8, realce: Cor) {
    let c = [0, 1, 2].map(|i| (realce[i] * 255.0) as u8);
    let novo = (estilo, if estilo == 3 { c } else { [0; 3] });
    let antes = std::mem::replace(&mut *ATUAL.lock().unwrap(), novo);
    if antes == novo { return; }
    if estilo == 0 { return restaurar(); }
    let (dentro, borda) = match estilo { 1 => ([250; 3], [22, 23, 27]), 2 => ([22, 23, 27], [250; 3]), _ => (c, [250; 3]) };
    let n = tamanho();
    for (qual, mao) in [(OCR_NORMAL, false), (OCR_HAND, true)] {
        // O Windows fica dono do ponteiro entregue a ele.
        if let Ok(h) = criar(n, &pintar(n, dentro, borda, mao)) { unsafe { let _ = SetSystemCursor(h, qual); } }
    }
}

/// O tamanho escolhido na acessibilidade do Windows.
fn tamanho() -> usize {
    let (mut v, mut n) = (0u32, 4u32);
    unsafe { let _ = RegGetValueW(HKEY_CURRENT_USER, w!(r"Control Panel\Cursors"), w!("CursorBaseSize"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)); }
    (v as usize).clamp(32, 256)
}

/// Distância até o contorno; negativa dentro.
fn distancia(p: &[(f32, f32)], x: f32, y: f32) -> f32 {
    let (mut d, mut s, mut j) = (f32::MAX, 1.0, p.len() - 1);
    for i in 0..p.len() {
        let (e, w) = ((p[j].0 - p[i].0, p[j].1 - p[i].1), (x - p[i].0, y - p[i].1));
        let k = ((w.0 * e.0 + w.1 * e.1) / (e.0 * e.0 + e.1 * e.1)).clamp(0.0, 1.0);
        let b = (w.0 - e.0 * k, w.1 - e.1 * k);
        d = d.min(b.0 * b.0 + b.1 * b.1);
        let c = [y >= p[i].1, y < p[j].1, e.0 * w.1 > e.1 * w.0];
        if c == [true; 3] || c == [false; 3] { s = -s; }
        j = i;
    }
    s * d.sqrt()
}

fn pintar(n: usize, dentro: [u8; 3], borda: [u8; 3], mao: bool) -> Vec<u8> {
    let k = n as f32 / 32.0;
    let ponta = [(2.6, 2.6), (4.6, 17.2), (9.0, 12.2), (16.0, 10.6)].map(|(x, y)| (x * k, y * k));
    let mut px = Vec::with_capacity(n * n * 4);
    for y in 0..n { for x in 0..n {
        let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
        let mut d = distancia(&ponta, x, y) - 1.0 * k;
        // Sobre links, um ponto ao lado da ponta.
        if mao { d = d.min(((x - 16.5 * k).powi(2) + (y - 17.0 * k).powi(2)).sqrt() - 2.6 * k); }
        let (cheio, total) = ((0.5 - d).clamp(0.0, 1.0), (0.5 - (d - 1.3 * k)).clamp(0.0, 1.0));
        for c in [2, 1, 0] { px.push((borda[c] as f32 + (dentro[c] as f32 - borda[c] as f32) * cheio) as u8); }
        px.push((total * 255.0) as u8);
    } }
    px
}

fn criar(n: usize, px: &[u8]) -> Result<HCURSOR> {
    unsafe {
        let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: n as i32, biHeight: -(n as i32), biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let corpo = CreateDIBSection(None, &bi, DIB_RGB_COLORS, &mut bits, None, 0)?;
        (bits as *mut u8).copy_from(px.as_ptr(), px.len());
        let mascara = CreateBitmap(n as i32, n as i32, 1, 1, None);
        let ponto = (n as f32 / 32.0 * 1.9) as u32;
        let r = CreateIconIndirect(&ICONINFO { fIcon: false.into(), xHotspot: ponto, yHotspot: ponto, hbmMask: mascara, hbmColor: corpo });
        let _ = DeleteObject(corpo.into());
        let _ = DeleteObject(mascara.into());
        r.map(|i| HCURSOR(i.0))
    }
}

#[cfg(test)]
mod testes {
    #[test]
    fn desenho() {
        for n in [32, 64] {
            let p = super::pintar(n, [250; 3], [20; 3], false);
            let em = |x: usize, y: usize| &p[(y * n + x) * 4..][..4];
            let k = n / 32;
            assert_eq!(em(6 * k, 9 * k), [250, 250, 250, 255]); // dentro
            assert_eq!(em(28 * k, 28 * k)[3], 0); // fora
            assert!(em(2 * k, 2 * k)[3] > 100); // a ponta existe onde o clique vale
            assert!(super::criar(n, &p).is_ok());
        }
    }
}
