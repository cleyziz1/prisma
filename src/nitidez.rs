//! Ícones nítidos: cada um é reduzido uma vez, com filtro de qualidade, para o tamanho exato em que
//! aparece, e desenhado sem cair entre dois pixels.
use crate::desenho::{Imagem, R, Tela};
use std::cell::RefCell;
use std::rc::Rc;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap;

#[derive(Clone)]
pub struct Icone(Rc<(Imagem, RefCell<Vec<(u32, ID2D1Bitmap)>>)>);

impl Icone {
    pub fn novo(i: Imagem) -> Icone { Icone(Rc::new((i, Default::default()))) }
    fn em(&self, t: &Tela, n: u32) -> Option<ID2D1Bitmap> {
        let mut v = self.0.1.borrow_mut();
        if let Some(x) = v.iter().find(|x| x.0 == n) { return Some(x.1.clone()); }
        let b = t.bitmap(&reduzir(&self.0.0, n as usize))?;
        // Os tamanhos fixos são poucos; a onda da barra passa por todos entre o menor e o maior.
        if v.len() >= 48 { v.remove(0); }
        v.push((n, b.clone()));
        Some(b)
    }
}

impl Tela {
    pub fn icone_app(&self, i: &Icone, r: R) {
        let e = self.escala_atual();
        let n = (r.w * e).round().max(1.0);
        let Some(b) = i.em(self, n as u32) else { return };
        self.pixels(&b, ((r.x + r.w / 2.0) * e - n / 2.0).round(), ((r.y + r.h / 2.0) * e - n / 2.0).round());
    }
    /// Em qualquer tamanho e posição, sem pular de pixel em pixel: para ícones que crescem e andam.
    pub fn icone_vivo(&self, i: &Icone, r: R) {
        if let Some(b) = i.em(self, (r.w * self.escala_atual()).ceil().max(1.0) as u32) { self.imagem(&b, r); }
    }
}

/// Tira a margem vazia, que muda de programa para programa, e devolve um quadrado. Ícone que enche o
/// quadrado inteiro fica um pouco menor, para não parecer maior que os redondos.
pub fn aparar(i: Imagem) -> Imagem {
    let (w, h) = (i.w as usize, i.h as usize);
    let (mut x0, mut y0, mut x1, mut y1, mut cheio) = (w, h, 0, 0, 0u64);
    for y in 0..h { for x in 0..w {
        let a = i.px[(y * w + x) * 4 + 3];
        cheio += a as u64;
        if a > 24 { (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1)); }
    } }
    if x1 <= x0 || y1 <= y0 { return i; }
    let (cw, ch) = (x1 - x0, y1 - y0);
    let lado = cw.max(ch);
    let quadrado = cheio as f64 / 255.0 / (lado * lado) as f64 > 0.88;
    let n = if quadrado { lado + 2 * (lado as f32 * 0.04).round() as usize } else { lado };
    let mut px = vec![0u8; n * n * 4];
    for y in 0..ch {
        let (de, para) = (((y0 + y) * w + x0) * 4, ((y + (n - ch) / 2) * n + (n - cw) / 2) * 4);
        px[para..para + cw * 4].copy_from_slice(&i.px[de..de + cw * 4]);
    }
    Imagem { w: n as u32, h: n as u32, px }
}

/// O maior quadrado do meio da imagem.
pub fn centro(i: &Imagem) -> Imagem {
    let (w, h) = (i.w as usize, i.h as usize);
    let n = w.min(h);
    let (x, y) = ((w - n) / 2, (h - n) / 2);
    Imagem { w: n as u32, h: n as u32, px: (y..y + n).flat_map(|l| i.px[(l * w + x) * 4..][..n * 4].iter().copied()).collect() }
}

/// Filtro cúbico (Catmull-Rom) alargado na redução: todo pixel do original conta.
pub fn reduzir(i: &Imagem, n: usize) -> Imagem {
    let l = i.w as usize;
    let k = l as f32 / n as f32;
    let alcance = k.max(1.0);
    let curva = |x: f32| { let x = x.abs(); if x < 1.0 { 1.5 * x * x * x - 2.5 * x * x + 1.0 } else if x < 2.0 { -0.5 * x * x * x + 2.5 * x * x - 4.0 * x + 2.0 } else { 0.0 } };
    let pesos: Vec<(usize, Vec<f32>)> = (0..n).map(|d| {
        let c = (d as f32 + 0.5) * k - 0.5;
        let de = (c - 2.0 * alcance).ceil().max(0.0) as usize;
        let ate = ((c + 2.0 * alcance).floor() as usize).min(l - 1);
        let p: Vec<f32> = (de..=ate).map(|s| curva((s as f32 - c) / alcance)).collect();
        let soma: f32 = p.iter().sum();
        (de, p.into_iter().map(|x| x / soma).collect())
    }).collect();
    // Deitado e depois em pé.
    let mut meio = vec![[0f32; 4]; n * l];
    for y in 0..l { for (x, (de, p)) in pesos.iter().enumerate() {
        let o = &mut meio[y * n + x];
        for (j, q) in p.iter().enumerate() { for c in 0..4 { o[c] += q * i.px[(y * l + de + j) * 4 + c] as f32; } }
    } }
    let mut px = Vec::with_capacity(n * n * 4);
    for (de, p) in &pesos { for x in 0..n {
        let mut o = [0f32; 4];
        for (j, q) in p.iter().enumerate() { for c in 0..4 { o[c] += q * meio[(de + j) * n + x][c]; } }
        let a = o[3].round().clamp(0.0, 255.0);
        // A cor já vem multiplicada pelo alfa e nunca pode passar dele.
        px.extend([o[0], o[1], o[2]].map(|v| v.round().clamp(0.0, a) as u8));
        px.push(a as u8);
    } }
    Imagem { w: n as u32, h: n as u32, px }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn desenho(l: usize, f: impl Fn(usize, usize) -> bool) -> Imagem { Imagem { w: l as u32, h: l as u32, px: (0..l * l).flat_map(|p| if f(p % l, p / l) { [90, 60, 200, 255] } else { [0; 4] }).collect() } }
    #[test]
    fn margens() {
        // Redondo com margem: o recorte encosta no desenho.
        let c = aparar(desenho(64, |x, y| (x as i32 - 32).pow(2) + (y as i32 - 32).pow(2) < 400));
        assert_eq!((c.w, c.h), (39, 39));
        // Largo: fica quadrado, com o desenho no meio.
        let p = aparar(desenho(64, |_, y| (12..52).contains(&y)));
        assert_eq!((p.w, p.px[3], p.px[(32 * 64) * 4 + 3]), (64, 0, 255));
        // Quadrado cheio ganha uma folga; vazio não quebra.
        assert_eq!(aparar(desenho(50, |_, _| true)).w, 54);
        assert_eq!(aparar(desenho(8, |_, _| false)).w, 8);
    }
    #[test]
    fn reducao() {
        for (l, n) in [(64, 26), (256, 25), (16, 26), (26, 26)] {
            let r = reduzir(&desenho(l, |_, _| true), n);
            assert!(r.px.chunks(4).all(|p| p == [90, 60, 200, 255]), "{l} para {n}");
        }
        // Listras finas viram um tom médio em vez de sumir ou serrilhar.
        let r = reduzir(&desenho(64, |x, _| x % 2 == 0), 16);
        assert!(r.px.chunks(4).skip(4).take(8).all(|p| (100..156).contains(&p[3]) && p[2] <= p[3]));
    }
}
