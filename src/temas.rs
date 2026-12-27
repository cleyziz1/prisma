//! Temas prontos: os do Prisma e a coleção inspirada no Solis (github.com/canraenn9/solis).
use crate::desenho::{Cor, Imagem, cor};

/// Quanto do fundo aparece: o jeito do Prisma, quase fechado ou vidro de verdade.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Corpo { Prisma, Cheio, Vidro }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Paleta {
    pub claro: bool,
    /// Fundo da barra e dos painéis.
    pub painel: Cor,
    /// Fundo mais afastado, usado nas amostras e na central de widgets.
    pub base: Cor,
    pub realce: Cor,
    /// Texto escrito em cima da cor de destaque.
    pub sobre: Cor,
    pub corpo: Corpo,
}

/// Tinta escura usada sobre destaques claros.
pub const TINTA: Cor = cor(0x08101C, 1.0);
const LUZ: Cor = cor(0xFFFFFF, 1.0);
const AZUL: Cor = cor(0x4CC2FF, 1.0);

pub const NOMES: [&str; 21] = ["Prisma escuro", "Prisma claro", "Automático", "Papel de parede", "Papel claro", "Papel automático", "Vidro", "Vidro claro",
    "Grafite", "Preto puro", "Meia-noite", "Floresta", "Ameixa", "Café", "Cereja", "Pergaminho", "Nuvem", "Menta", "Lavanda", "Pêssego", "Rosa"];

/// Cor dominante do papel de parede: matiz (0 a 1) e força. `None` em papel sem cor.
pub type Tom = Option<(f32, f32)>;

pub fn corpo(i: u8) -> Corpo { match i { 0..=2 => Corpo::Prisma, 6 | 7 => Corpo::Vidro, _ => Corpo::Cheio } }

pub fn paleta(i: u8, tom: Tom, windows_claro: bool) -> Paleta {
    let corpo = corpo(i);
    let escuro = |base, painel, realce| Paleta { claro: false, painel: cor(painel, 1.0), base: cor(base, 1.0), realce: cor(realce, 1.0), sobre: TINTA, corpo };
    let claro = |base, painel, realce| Paleta { claro: true, painel: cor(painel, 1.0), base: cor(base, 1.0), realce: cor(realce, 1.0), sobre: LUZ, corpo };
    match i {
        2 => paleta(windows_claro as u8, tom, windows_claro),
        1 => Paleta { sobre: TINTA, realce: AZUL, ..claro(0xE4E4E6, 0xF2F2F2, 0) },
        3 | 6 => do_papel(tom, false, corpo),
        4 | 7 => do_papel(tom, true, corpo),
        5 => do_papel(tom, windows_claro, corpo),
        8 => escuro(0x111215, 0x1B1C20, 0xE4E6EC),
        9 => escuro(0x000000, 0x000000, 0xFFFFFF),
        10 => escuro(0x0A1020, 0x131B30, 0x8AB4FF),
        11 => escuro(0x0B1410, 0x14211B, 0x7FDCAB),
        12 => escuro(0x150D1B, 0x20162A, 0xD6A8FF),
        13 => escuro(0x16100C, 0x231A14, 0xF2B98C),
        14 => escuro(0x190C10, 0x27141A, 0xFF9FB2),
        15 => claro(0xEFEAE0, 0xFBF8F2, 0xA8502C),
        16 => claro(0xE6EAF2, 0xF8FAFF, 0x2A62E0),
        17 => claro(0xDCEBE3, 0xF3FAF6, 0x0F7550),
        18 => claro(0xE6DEF3, 0xF8F4FE, 0x7246C8),
        19 => claro(0xF5E0D2, 0xFFF6F0, 0xB84A20),
        20 => claro(0xF5DDE3, 0xFFF4F6, 0xB8325A),
        _ => Paleta { realce: AZUL, ..escuro(0x18191C, 0x222327, 0) },
    }
}

fn do_papel(tom: Tom, claro: bool, corpo: Corpo) -> Paleta {
    let (h, s) = tom.unwrap_or((0.62, 0.0));
    let leve = if tom.is_some() { 1.0 } else { 0.25 };
    if !claro {
        let realce = if s == 0.0 { cor(0xE6E8EE, 1.0) } else { hsl(h, s, 0.74) };
        return Paleta { claro, painel: hsl(h, 0.18 * leve, 0.10), base: hsl(h, 0.18 * leve, 0.065), realce, sobre: TINTA, corpo };
    }
    let painel = hsl(h, 0.48 * leve, 0.97);
    // Amarelos e verdes precisam escurecer mais para continuar legíveis no fundo claro.
    let mut l = 0.46;
    while l > 0.14 && contraste(hsl(h, s, l), painel) < 5.0 { l -= 0.01; }
    Paleta { claro, painel, base: hsl(h, 0.32 * leve, 0.92), realce: hsl(h, s, l), sobre: LUZ, corpo }
}

/// Matiz, saturação e claridade, todos de 0 a 1.
pub fn hsl(h: f32, s: f32, l: f32) -> Cor {
    let a = s * l.min(1.0 - l);
    let canal = |n: f32| { let k = (n + h.rem_euclid(1.0) * 12.0) % 12.0; l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0) };
    [canal(0.0), canal(8.0), canal(4.0), 1.0]
}

fn contraste(a: Cor, b: Cor) -> f32 {
    let luz = |c: Cor| {
        let g = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
        0.2126 * g(c[0]) + 0.7152 * g(c[1]) + 0.0722 * g(c[2]) + 0.05
    };
    let (a, b) = (luz(a), luz(b));
    a.max(b) / a.min(b)
}

/// Procura a cor que mais chama atenção na imagem (pixels BGR). Cada ponto vota no seu matiz
/// com o quadrado da vivacidade; vence a faixa de 60 graus com mais votos.
pub fn tom_da_imagem(i: &Imagem) -> Tom {
    const N: usize = 36;
    let mut votos = [[0f32; 4]; N]; // peso, soma x, soma y, saturação
    let mut total = 0f32;
    for p in i.px.chunks_exact(4).step_by(61) {
        let [b, g, r] = [p[0], p[1], p[2]].map(|v| v as f32 / 255.0);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let viva = max - min;
        total += 1.0;
        if viva < 0.05 { continue; }
        let h = if max == r { (g - b) / viva } else if max == g { (b - r) / viva + 2.0 } else { (r - g) / viva + 4.0 }.rem_euclid(6.0) / 6.0;
        let sat = viva / (1.0 - (max + min - 1.0).abs()).max(0.05);
        let peso = viva * viva;
        let ang = h * std::f32::consts::TAU;
        let v = &mut votos[(h * N as f32) as usize % N];
        for (a, b) in v.iter_mut().zip([peso, peso * ang.cos(), peso * ang.sin(), peso * sat.min(1.0)]) { *a += b; }
    }
    let faixa = |k: usize| (0..6).fold([0f32; 4], |mut s, d| { for (a, b) in s.iter_mut().zip(votos[(k + d) % N]) { *a += b; } s });
    let v = (0..N).map(faixa).max_by(|a, b| a[0].total_cmp(&b[0]))?;
    if v[0] < total * 0.0004 { return None; }
    Some(((v[2].atan2(v[1]) / std::f32::consts::TAU).rem_euclid(1.0), (v[3] / v[0]).clamp(0.45, 0.85)))
}
