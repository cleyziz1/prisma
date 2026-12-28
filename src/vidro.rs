//! Fundo de vidro: pega o que está atrás (papel de parede ou tela) e desfoca.
//! É calculado aqui, então funciona mesmo com os efeitos de transparência do Windows desligados.
use crate::desenho::{Imagem, Tela};
use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::StructuredStorage::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, Interface, Result, w};

const REDUCAO: usize = 4; // desfoca uma cópia 4x menor: mais rápido e mais suave
const SATURACAO: f32 = 1.35;

#[derive(Clone)]
pub struct Vidro {
    pub bmp: ID2D1Bitmap,
    /// Onde a imagem começa dentro da janela e quanto vale cada pixel dela.
    pub origem: (f32, f32),
    pub k: f32,
    /// Claridade média, de 0 a 1: fundo claro pede vidro mais escuro para o texto aparecer.
    pub luz: f32,
}

impl Vidro {
    pub fn novo(t: &Tela, i: &Imagem, escala: f32, raio: usize) -> Option<Vidro> {
        Self::pronto(t, &desfocar(i, raio), escala)
    }
    /// A partir de uma imagem já desfocada em outra linha de execução.
    pub fn pronto(t: &Tela, (menor, luz): &(Imagem, f32), escala: f32) -> Option<Vidro> {
        Some(Vidro { bmp: t.bitmap(menor)?, origem: (0.0, 0.0), k: REDUCAO as f32 / escala, luz: *luz })
    }
}

pub fn desfocar(i: &Imagem, raio: usize) -> (Imagem, f32) {
    let (w, h) = (i.w as usize, i.h as usize);
    let (lw, lh) = (w.div_ceil(REDUCAO), h.div_ceil(REDUCAO));
    let mut a = vec![[0f32; 3]; lw * lh];
    for y in 0..lh {
        for x in 0..lw {
            let (mut s, mut n) = ([0u32; 3], 0);
            for py in y * REDUCAO..((y + 1) * REDUCAO).min(h) {
                for px in x * REDUCAO..((x + 1) * REDUCAO).min(w) {
                    let p = (py * w + px) * 4;
                    for c in 0..3 { s[c] += i.px[p + c] as u32; }
                    n += 1;
                }
            }
            a[y * lw + x] = s.map(|v| v as f32 / n as f32);
        }
    }
    // Três médias seguidas ficam muito próximas de um desfoque gaussiano.
    let mut b = a.clone();
    for _ in 0..3 {
        media(&a, &mut b, lw, lh, 1, lw, raio);
        media(&b, &mut a, lh, lw, lw, 1, raio);
    }
    let mut px = Vec::with_capacity(lw * lh * 4);
    let mut soma = 0.0;
    for c in &a {
        let luz = 0.114 * c[0] + 0.587 * c[1] + 0.299 * c[2];
        soma += luz;
        px.extend(c.map(|v| (luz + (v - luz) * SATURACAO).clamp(0.0, 255.0) as u8));
        px.push(255);
    }
    (Imagem { w: lw as u32, h: lh as u32, px }, soma / (a.len().max(1) as f32 * 255.0))
}

/// Média móvel ao longo de `n` pontos, repetida em `linhas` linhas.
fn media(de: &[[f32; 3]], para: &mut [[f32; 3]], n: usize, linhas: usize, passo: usize, salto: usize, raio: usize) {
    let div = (2 * raio + 1) as f32;
    for l in 0..linhas {
        let em = |i: isize| de[l * salto + i.clamp(0, n as isize - 1) as usize * passo];
        let mut s = [0f32; 3];
        for i in -(raio as isize)..=raio as isize { for c in 0..3 { s[c] += em(i)[c]; } }
        for i in 0..n as isize {
            para[l * salto + i as usize * passo] = s.map(|v| v / div);
            let (entra, sai) = (em(i + raio as isize + 1), em(i - raio as isize));
            for c in 0..3 { s[c] += entra[c] - sai[c]; }
        }
    }
}

/// Copia um pedaço da tela, em pixels.
pub fn capturar(x: i32, y: i32, w: i32, h: i32) -> Option<Imagem> {
    unsafe {
        let tela = GetDC(None);
        let dc = CreateCompatibleDC(Some(tela));
        let bmp = CreateCompatibleBitmap(tela, w, h);
        let velho = SelectObject(dc, bmp.into());
        let copiou = BitBlt(dc, 0, 0, w, h, Some(tela), x, y, SRCCOPY).is_ok();
        SelectObject(dc, velho);
        let mut px = vec![0u8; (w * h * 4) as usize];
        let mut bi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default()
            },
            ..Default::default()
        };
        let n = GetDIBits(dc, bmp, 0, h as u32, Some(px.as_mut_ptr() as _), &mut bi, DIB_RGB_COLORS);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, tela);
        (copiou && n != 0).then_some(Imagem { w: w as u32, h: h as u32, px })
    }
}

/// Abre uma foto do disco cabendo em `mw` x `mh`, já virada como a câmera indicou.
/// `giro` soma quartos de volta. Devolve também o tamanho original.
pub fn decodificar(arq: &std::path::Path, mw: u32, mh: u32, giro: u8) -> Result<(Imagem, u32, u32)> {
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let q = f.CreateDecoderFromFilename(&HSTRING::from(arq.as_os_str()), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
        let exif = q.GetMetadataQueryReader().and_then(|m| {
            let mut v = PROPVARIANT::default();
            m.GetMetadataByName(w!("/app1/ifd/{ushort=274}"), &mut v)?;
            let p = PropVariantToStringAlloc(&v)?;
            let s = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as *const _));
            let _ = PropVariantClear(&mut v);
            Ok(s)
        });
        let voltas = (match exif.as_deref() { Ok("6") => 1, Ok("3") => 2, Ok("8") => 3, _ => 0 } + giro) % 4;
        let (mut ow, mut oh) = (0, 0);
        q.GetSize(&mut ow, &mut oh)?;
        let (mw, mh) = if voltas % 2 == 1 { (mh, mw) } else { (mw, mh) };
        let k = (mw as f32 / ow.max(1) as f32).min(mh as f32 / oh.max(1) as f32).min(1.0);
        let (w, h) = (((ow as f32 * k) as u32).max(1), ((oh as f32 * k) as u32).max(1));
        let menor = f.CreateBitmapScaler()?;
        menor.Initialize(&q, w, h, WICBitmapInterpolationModeFant)?;
        let c = f.CreateFormatConverter()?;
        c.Initialize(&menor, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let mut img = Imagem { w, h, px: vec![0u8; (w * h * 4) as usize] };
        c.cast::<IWICBitmapSource>()?.CopyPixels(std::ptr::null(), w * 4, &mut img.px)?;
        for _ in 0..voltas { img = girar(&img); }
        Ok(if voltas % 2 == 1 { (img, oh, ow) } else { (img, ow, oh) })
    }
}

/// Um quarto de volta no sentido horário.
fn girar(i: &Imagem) -> Imagem {
    let (w, h) = (i.w as usize, i.h as usize);
    let mut px = vec![0u8; i.px.len()];
    for y in 0..h {
        for x in 0..w {
            let (de, para) = ((y * w + x) * 4, (x * h + (h - 1 - y)) * 4);
            px[para..para + 4].copy_from_slice(&i.px[de..de + 4]);
        }
    }
    Imagem { w: i.h, h: i.w, px }
}

pub fn caminho_do_papel() -> String {
    let mut b = [0u16; 520];
    unsafe { let _ = SystemParametersInfoW(SPI_GETDESKWALLPAPER, b.len() as u32, Some(b.as_mut_ptr() as _), Default::default()); }
    let s = String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)]);
    // Se o arquivo original foi apagado ou movido, o Windows continua mostrando a cópia que ele guarda.
    if s.is_empty() || std::path::Path::new(&s).is_file() { return s; }
    format!(r"{}\Microsoft\Windows\Themes\TranscodedWallpaper", std::env::var("APPDATA").unwrap_or_default())
}

/// Faixa de baixo do papel de parede, como ele aparece no modo "Preencher".
pub fn faixa_do_papel(caminho: &str, sw: i32, sh: i32, altura: i32) -> Result<Imagem> {
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let q = f.CreateDecoderFromFilename(&HSTRING::from(caminho), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
        let (mut w, mut h) = (0, 0);
        q.GetSize(&mut w, &mut h)?;
        let k = (sw as f64 / w as f64).max(sh as f64 / h as f64);
        let (nw, nh) = (((w as f64 * k).round() as i32).max(sw), ((h as f64 * k).round() as i32).max(sh));
        let menor = f.CreateBitmapScaler()?;
        menor.Initialize(&q, nw as u32, nh as u32, WICBitmapInterpolationModeLinear)?;
        let c = f.CreateFormatConverter()?;
        c.Initialize(&menor, &GUID_WICPixelFormat32bppBGR, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let r = WICRect { X: (nw - sw) / 2, Y: (nh - sh) / 2 + sh - altura, Width: sw, Height: altura };
        let mut px = vec![0u8; (sw * altura * 4) as usize];
        c.cast::<IWICBitmapSource>()?.CopyPixels(&r, sw as u32 * 4, &mut px)?;
        Ok(Imagem { w: sw as u32, h: altura as u32, px })
    }
}

/// A imagem com metade do tamanho, para o fundo dos painéis ocupar pouca memória.
pub fn metade(i: &Imagem) -> Imagem {
    let (w, h, l) = ((i.w / 2).max(1), (i.h / 2).max(1), i.w as usize * 4);
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h as usize { for x in 0..w as usize { for c in 0..4 {
        let p = |dx: usize, dy: usize| i.px.get((2 * y + dy) * l + (2 * x + dx) * 4 + c).copied().unwrap_or(0) as u32;
        px.push(((p(0, 0) + p(1, 0) + p(0, 1) + p(1, 1)) / 4) as u8);
    } } }
    Imagem { w, h, px }
}
