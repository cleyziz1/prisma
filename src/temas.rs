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

pub const NOMES: [&str; 47] = ["Prisma escuro", "Prisma claro", "Automático", "Papel de parede", "Papel claro", "Papel automático", "Vidro", "Vidro claro",
    "Grafite", "Preto puro", "Meia-noite", "Floresta", "Ameixa", "Café", "Cereja", "Pergaminho", "Nuvem", "Menta", "Lavanda", "Pêssego", "Rosa",
    "Oceano", "Ardósia", "Nórdico", "Vinho", "Cobre", "Terminal", "Néon", "Tinta",
    "Céu", "Areia", "Sálvia", "Gelo", "Limão", "Coral", "Jornal", "Lilás",
    "Elétrico", "Uva", "Carmim", "Terracota", "Esmeralda", "Petróleo", "Girassol", "Lima", "Chiclete", "Tangerina"];
/// Abas da galeria. Os números não mudam de tema: são eles que ficam salvos.
pub const GRUPOS: [(&str, &[u8]); 4] = [("Principais", &[0, 1, 2, 3, 4, 5, 6, 7]), ("Escuros", &[8, 9, 10, 11, 12, 13, 14, 21, 22, 23, 24, 25, 26, 27, 28]),
    ("Claros", &[15, 16, 17, 18, 19, 20, 29, 30, 31, 32, 33, 34, 35, 36]), ("Vivos", &[37, 38, 39, 40, 41, 42, 43, 44, 45, 46])];
/// Cores de destaque prontas, pelo número salvo. A 8 é a do tema, a 17 a do Windows e a 18 a livre.
pub const CORES: [(u8, u32); 16] = [(0, 0x4CC2FF), (1, 0x3B82F6), (9, 0x818CF8), (2, 0x8B7CF6), (10, 0xC084FC), (11, 0xE879F9), (3, 0xF472B6), (12, 0xFB7185), (4, 0xF87171), (5, 0xFB923C),
    (13, 0xFBBF24), (6, 0xFACC15), (14, 0xC6F24E), (7, 0x34D399), (15, 0x2DD4BF), (16, 0xD4D4D8)];

/// A cor que você escolheu nas configurações do Windows.
pub fn cor_do_windows() -> Option<Cor> {
    use windows::Win32::System::Registry::*;
    use windows::core::w;
    let (mut v, mut n) = (0u32, 4u32);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, w!(r"Software\Microsoft\Windows\DWM"), w!("AccentColor"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)).ok().ok()?; }
    Some([v & 255, v >> 8 & 255, v >> 16 & 255, 255].map(|x| x as f32 / 255.0))
}
/// A mesma cor, clareada ou escurecida só até aparecer bem sobre o painel.
pub fn legivel(c: Cor, painel: Cor) -> Cor {
    let para = if contraste(LUZ, painel) > contraste(TINTA, painel) { 1.0 } else { 0.0 };
    (0..=20).map(|i| { let k = i as f32 / 20.0; [0, 1, 2, 3].map(|j| if j == 3 { 1.0 } else { c[j] + (para - c[j]) * k }) }).find(|c| contraste(*c, painel) >= 3.6).unwrap_or(c)
}
/// Escuro sobre cores claras e branco sobre as fechadas.
pub fn tinta_sobre(c: Cor) -> Cor { if contraste(TINTA, c) >= contraste(LUZ, c) { TINTA } else { LUZ } }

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
        21 => escuro(0x061418, 0x0C2229, 0x4FD8E8),
        22 => escuro(0x14181F, 0x1F2630, 0x9DB7D9),
        23 => escuro(0x232935, 0x2E3645, 0x8FD0D8),
        24 => escuro(0x16070C, 0x280E17, 0xE8A0A8),
        25 => escuro(0x15100D, 0x261B15, 0xFF9E64),
        26 => escuro(0x040804, 0x0A120B, 0x5CFF87),
        27 => escuro(0x120822, 0x1D0F36, 0xFF6AD5),
        28 => escuro(0x0B0C09, 0x141510, 0xC8F04C),
        29 => claro(0xD6E9F8, 0xF0F8FF, 0x0B66A8),
        30 => claro(0xE9DFCB, 0xF8F2E4, 0x8A5A14),
        31 => claro(0xD9E2D2, 0xF1F5EC, 0x4C6B34),
        32 => claro(0xDDE8EA, 0xF6FBFC, 0x0E6F80),
        33 => claro(0xF3EDB8, 0xFFFBDD, 0x6F6200),
        34 => claro(0xFAD9D2, 0xFFF1EE, 0xC03A28),
        35 => claro(0xDCDCD8, 0xF6F6F2, 0x1C1C1A),
        36 => claro(0xE9DAF2, 0xFBF3FF, 0x9333A8),
        37 => escuro(0x122E9E, 0x1A3CC4, 0xCDF24E),
        38 => escuro(0x341C66, 0x46278A, 0xFFC857),
        39 => escuro(0x74102A, 0x961838, 0xFFD3C2),
        40 => escuro(0x5C2A18, 0x7A3A22, 0xFFC28A),
        41 => escuro(0x04452F, 0x065C40, 0xF4E58A),
        42 => escuro(0x083C46, 0x0B515E, 0xFF9E7A),
        43 => claro(0xF2BE0C, 0xFFD42A, 0x2B2300),
        44 => claro(0xAFDB3A, 0xC9F053, 0x1F3A00),
        45 => claro(0xF792BE, 0xFFB0D2, 0x7A0F45),
        46 => claro(0xF58A2E, 0xFFA24C, 0x4A1E00),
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

pub fn contraste(a: Cor, b: Cor) -> f32 {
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

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn da_para_ler() {
        for i in 8..NOMES.len() as u8 {
            let p = paleta(i, None, false);
            let letra = if p.claro { [0.07, 0.07, 0.07, 1.0] } else { cor(0xF2F3F7, 1.0) };
            let suave = if p.claro { [0.28, 0.28, 0.28, 1.0] } else { cor(0xC4C4CC, 1.0) };
            let n = NOMES[i as usize];
            assert!(contraste(letra, p.painel) >= 7.0, "{n}: letra {}", contraste(letra, p.painel));
            assert!(contraste(suave, p.painel) >= 4.0, "{n}: texto suave {}", contraste(suave, p.painel));
            assert!(contraste(p.realce, p.painel) >= 4.0, "{n}: destaque {}", contraste(p.realce, p.painel));
            assert!(contraste(p.sobre, p.realce) >= 4.5, "{n}: sobre o destaque {}", contraste(p.sobre, p.realce));
        }
        for i in 8..NOMES.len() as u8 { for c in [0x5B0A8A, 0xFFF1A0, 0x808080] { let p = paleta(i, None, false).painel; assert!(contraste(legivel(cor(c, 1.0), p), p) >= 3.6); } }
        for (i, c) in CORES { let c = cor(c, 1.0); assert!(contraste(tinta_sobre(c), c) >= 4.5, "cor {i}"); }
    }
    #[test]
    fn todos_na_galeria() {
        let mut v: Vec<u8> = GRUPOS.iter().flat_map(|g| g.1).copied().collect();
        v.sort();
        assert_eq!(v, (0..NOMES.len() as u8).collect::<Vec<_>>());
    }
}
