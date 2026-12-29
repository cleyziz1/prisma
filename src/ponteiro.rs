//! Ponteiros do mouse do Prisma: a família inteira, da seta à mira, desenhada aqui mesmo por contas.
//! Nada é gravado no Windows: ao sair, os ponteiros que você escolheu lá voltam.
use crate::desenho::{Cor, Imagem};
use std::f32::consts::{PI, TAU};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Result, w};

/// Cores além de Windows, claro, escuro e destaque.
pub const CORES: [u32; 8] = [0xFF5C7A, 0xFF9A3D, 0xFFD43B, 0x4ADE80, 0x2DD4BF, 0x60A5FA, 0xA78BFA, 0xF472B6];
pub const FORMAS: [&str; 4] = ["Macia", "Clássica", "Fina", "Ponto"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Qual { Seta, Mao, Texto, Espera, Fundo, Ajuda, Mover, Diagonal, Deitada, Mira, Caneta, Proibido, OutraDiagonal, EmPe, Cima }
use Qual::*;
/// Os doze da amostra vêm primeiro.
pub const TODOS: [(Qual, u32); 15] = [(Seta, 32512), (Mao, 32649), (Texto, 32513), (Espera, 32514), (Fundo, 32650), (Ajuda, 32651), (Mover, 32646), (Diagonal, 32642), (Deitada, 32644),
    (Mira, 32515), (Caneta, 32631), (Proibido, 32648), (OutraDiagonal, 32643), (EmPe, 32645), (Cima, 32516)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Estilo { cor: u8, forma: u8, tam: u8, realce: [u8; 3] }
impl Estilo {
    pub fn novo(cor: u8, forma: u8, tam: u8, realce: Cor) -> Estilo { Estilo { cor, forma, tam, realce: [0, 1, 2].map(|i| (realce[i] * 255.0) as u8) } }
    /// Dentro e borda.
    fn tintas(&self) -> ([u8; 3], [u8; 3]) {
        match self.cor {
            0 | 1 => (LUZ, TINTA), 2 => (TINTA, LUZ), 3 => (self.realce, LUZ),
            n => { let h = CORES[(n as usize - 4) % CORES.len()]; ([(h >> 16) as u8, (h >> 8) as u8, h as u8], LUZ) }
        }
    }
}
const LUZ: [u8; 3] = [250; 3];
const TINTA: [u8; 3] = [22, 23, 27];
const VERMELHO: [u8; 3] = [255, 77, 94];

static ATUAL: Mutex<Option<Estilo>> = Mutex::new(None);

pub fn restaurar() { unsafe { let _ = SystemParametersInfoW(SPI_SETCURSORS, 0, None, Default::default()); } }

/// A cor 0 é a dos ponteiros do Windows, que ficam como estão.
pub fn aplicar(e: Estilo) {
    let novo = (e.cor > 0).then_some(e);
    let antes = std::mem::replace(&mut *ATUAL.lock().unwrap(), novo);
    if antes == novo { return; }
    if novo.is_none() { return restaurar(); }
    let n = (base() as f32 * [1.0, 1.15, 1.4, 1.8][e.tam as usize % 4]).round().min(256.0) as usize;
    for (q, id) in TODOS {
        // O Windows fica dono do ponteiro entregue a ele.
        if let Ok(h) = criar(q, &e, n) { unsafe { let _ = SetSystemCursor(h, SYSTEM_CURSOR_ID(id)); } }
    }
    MARCA.store(marca(), Relaxed);
}

static MARCA: AtomicU64 = AtomicU64::new(0);
static REPOSTOS: Mutex<Vec<Instant>> = Mutex::new(vec![]);
/// Um número que muda com o desenho da seta em uso.
fn marca() -> u64 {
    unsafe {
        let (Ok(c), mut i) = (LoadCursorW(None, IDC_ARROW), ICONINFO::default()) else { return 0 };
        if GetIconInfo(c.into(), &mut i).is_err() { return 0; }
        let mut b = vec![0u8; 1 << 16];
        let q = if i.hbmColor.is_invalid() { i.hbmMask } else { i.hbmColor };
        let n = GetBitmapBits(q, b.len() as i32, b.as_mut_ptr() as _).max(0) as usize;
        for x in [i.hbmColor, i.hbmMask] { if !x.is_invalid() { let _ = DeleteObject(x.into()); } }
        b[..n].iter().chain(&[i.xHotspot as u8, i.yHotspot as u8, n as u8]).fold(0xcbf2_9ce4_8422_2325, |h, x| (h ^ *x as u64).wrapping_mul(0x100_0000_01b3))
    }
}
/// O Windows recarrega os ponteiros dele ao trocar de tema, voltar da suspensão e em outras horas: os escolhidos aqui voltam.
pub fn conferir() {
    let Some(e) = *ATUAL.lock().unwrap() else { return };
    let m = marca();
    if m == 0 || m == MARCA.load(Relaxed) { return; }
    // Outro programa insistindo em trocar os ponteiros: não fica brigando com ele.
    let mut r = REPOSTOS.lock().unwrap();
    r.retain(|t| t.elapsed().as_secs() < 60);
    if r.len() >= 5 { return; }
    r.push(Instant::now());
    *ATUAL.lock().unwrap() = None;
    aplicar(e);
}

/// O tamanho escolhido na acessibilidade do Windows.
fn base() -> usize {
    let (mut v, mut n) = (0u32, 4u32);
    unsafe { let _ = RegGetValueW(HKEY_CURRENT_USER, w!(r"Control Panel\Cursors"), w!("CursorBaseSize"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)); }
    (v as usize).clamp(32, 256)
}

// ---------- Desenho: distâncias até cada forma, em uma folha de 32 por 32 ----------

type P = (f32, f32);
enum F {
    /// Cantos e quanto eles são arredondados.
    Poli(Vec<P>, f32),
    /// Traço de ponta redonda e metade da espessura.
    Linha(P, P, f32),
    /// Centro, raio, metade da espessura, começo e quanto anda.
    Arco(P, f32, f32, f32, f32),
}
impl F {
    fn dist(&self, x: f32, y: f32) -> f32 {
        match self {
            F::Poli(p, r) => distancia(p, x, y) - r,
            F::Linha(a, b, r) => trecho(*a, *b, x, y) - r,
            F::Arco(c, r, e, de, anda) => {
                let (dx, dy) = (x - c.0, y - c.1);
                if (dy.atan2(dx) - de).rem_euclid(TAU) <= *anda { return (dx.hypot(dy) - r).abs() - e; }
                let ponta = |a: f32| (dx - r * a.cos()).hypot(dy - r * a.sin());
                ponta(*de).min(ponta(de + anda)) - e
            }
        }
    }
}
fn trecho(a: P, b: P, x: f32, y: f32) -> f32 {
    let (e, w) = ((b.0 - a.0, b.1 - a.1), (x - a.0, y - a.1));
    let k = ((w.0 * e.0 + w.1 * e.1) / (e.0 * e.0 + e.1 * e.1).max(1e-6)).clamp(0.0, 1.0);
    (w.0 - e.0 * k).hypot(w.1 - e.1 * k)
}
/// Distância até o contorno; negativa dentro.
fn distancia(p: &[P], x: f32, y: f32) -> f32 {
    let (mut d, mut s, mut j) = (f32::MAX, 1.0, p.len() - 1);
    for i in 0..p.len() {
        let (e, w) = ((p[j].0 - p[i].0, p[j].1 - p[i].1), (x - p[i].0, y - p[i].1));
        d = d.min(trecho(p[i], p[j], x, y));
        let c = [y >= p[i].1, y < p[j].1, e.0 * w.1 > e.1 * w.0];
        if c == [true; 3] || c == [false; 3] { s = -s; }
        j = i;
    }
    s * d
}

/// Formas da mesma cor, com uma borda em volta de todas juntas.
struct Camada { f: Vec<F>, cor: [u8; 3], borda: Option<[u8; 3]> }

/// Uma seta saindo do meio para o lado `a`: haste e as duas abas.
fn flecha(c: P, a: f32, de: f32, ate: f32, v: &mut Vec<F>) {
    let em = |r: f32, l: f32| (c.0 + a.cos() * r - a.sin() * l, c.1 + a.sin() * r + a.cos() * l);
    v.push(F::Linha(em(de, 0.0), em(ate, 0.0), 1.15));
    for l in [-3.1, 3.1] { v.push(F::Linha(em(ate - 3.1, l), em(ate, 0.0), 1.15)); }
}
fn seta(forma: u8) -> (F, P) {
    match forma {
        1 => (F::Poli(vec![(3.0, 2.8), (3.0, 20.4), (7.3, 16.6), (10.2, 23.2), (13.3, 21.9), (10.4, 15.4), (15.9, 14.9)], 0.5), (2.6, 2.2)),
        2 => (F::Poli(vec![(3.2, 3.2), (8.2, 19.6), (10.9, 11.6), (19.0, 8.6)], 0.8), (2.6, 2.6)),
        3 => (F::Arco((11.0, 11.0), 0.0, 5.0, 0.0, TAU), (11.0, 11.0)),
        _ => (F::Poli(vec![(3.6, 3.6), (5.4, 18.6), (9.8, 14.4), (17.6, 11.8)], 1.7), (2.6, 2.4)),
    }
}
/// O desenho no tamanho dos ponteiros do Windows: a seta já sai certa, os outros encolhem em volta do ponto do clique.
fn cena(q: Qual, e: &Estilo, giro: f32) -> (Vec<Camada>, P) {
    let (mut v, p) = inteira(q, e, giro);
    let k = match q { Seta | Fundo | Ajuda => 1.0, Mao => 0.78, Texto => 0.72, Espera | Caneta => 0.8, Proibido => 0.85, Mira => 0.78, _ => 0.75 };
    let m = |a: &mut P| *a = (p.0 + (a.0 - p.0) * k, p.1 + (a.1 - p.1) * k);
    if k < 1.0 { for f in v.iter_mut().flat_map(|c| &mut c.f) { match f {
        F::Poli(c, r) => { c.iter_mut().for_each(m); *r *= k; }
        F::Linha(a, b, r) => { m(a); m(b); *r *= k; }
        F::Arco(c, r, e, ..) => { m(c); *r *= k; *e *= k; }
    } } }
    (v, p)
}
/// O que desenhar e onde o clique vale. `giro` anda de 0 a 1 nos que têm movimento.
fn inteira(q: Qual, e: &Estilo, giro: f32) -> (Vec<Camada>, P) {
    let (dentro, borda) = e.tintas();
    let uma = |f: Vec<F>| Camada { f, cor: dentro, borda: Some(borda) };
    let arco = |c: P, r: f32, esp: f32| Camada { f: vec![F::Arco(c, r, esp, giro * TAU + PI, 3.5)], cor: e.realce, borda: Some(LUZ) };
    let meio = (16.0, 16.0);
    let setas = |a: &[f32]| { let mut v = vec![]; for a in a { flecha(meio, a * PI, 5.6, 11.6, &mut v); } (vec![uma(v)], meio) };
    match q {
        Seta => { let (f, p) = seta(e.forma); (vec![uma(vec![f])], p) }
        Mao => {
            let dedos = [(11.6, 4.6, 16.0, 2.1), (15.6, 11.6, 17.0, 1.95), (19.3, 12.4, 18.0, 1.85), (22.8, 13.9, 19.0, 1.7)];
            let mut v: Vec<F> = dedos.iter().map(|d| F::Linha((d.0, d.1), (d.0, d.2), d.3)).collect();
            v.push(F::Linha((6.6, 16.2), (11.0, 21.4), 1.9));
            v.push(F::Poli(vec![(10.6, 16.0), (23.4, 17.6), (23.2, 22.0), (20.6, 26.4), (14.2, 26.4), (10.4, 22.0)], 1.1));
            let riscos = [13.65, 17.5, 21.1].map(|x| F::Linha((x, 14.6), (x, 18.6), 0.32));
            (vec![uma(v), Camada { f: riscos.into(), cor: borda, borda: None }], (11.6, 2.8))
        }
        Texto => (vec![uma(vec![F::Linha((16.0, 7.6), (16.0, 24.4), 0.95), F::Linha((12.9, 5.6), (16.0, 7.6), 0.95), F::Linha((19.1, 5.6), (16.0, 7.6), 0.95), F::Linha((12.9, 26.4), (16.0, 24.4), 0.95), F::Linha((19.1, 26.4), (16.0, 24.4), 0.95)])], meio),
        Espera => (vec![arco(meio, 8.2, 2.5)], meio),
        Fundo => { let (f, p) = seta(e.forma); (vec![uma(vec![f]), arco((24.0, 22.0), 4.3, 1.5)], p) }
        Ajuda => {
            let (f, p) = seta(e.forma);
            let c = (25.0, 12.6);
            (vec![uma(vec![f]), uma(vec![F::Arco(c, 3.1, 1.05, PI, 1.42 * PI), F::Linha((c.0, 15.9), (c.0, 17.4), 1.05), F::Linha((c.0, 21.2), (c.0, 21.25), 1.25)])], p)
        }
        Mover => setas(&[0.0, 0.5, 1.0, 1.5]),
        Diagonal => setas(&[0.25, 1.25]),
        OutraDiagonal => setas(&[0.75, 1.75]),
        Deitada => setas(&[0.0, 1.0]),
        EmPe => setas(&[0.5, 1.5]),
        Cima => { let mut v = vec![]; flecha((16.0, 27.0), -PI / 2.0, 0.0, 21.5, &mut v); (vec![uma(v)], (16.0, 4.6)) }
        Mira => {
            let mut v = vec![F::Arco(meio, 7.6, 0.8, 0.0, TAU), F::Arco(meio, 0.0, 1.2, 0.0, TAU)];
            for a in [0.0, 0.5, 1.0, 1.5] { let (s, c) = (a * PI).sin_cos(); v.push(F::Linha((16.0 + c * 5.4, 16.0 + s * 5.4), (16.0 + c * 11.6, 16.0 + s * 11.6), 0.8)); }
            (vec![uma(v)], meio)
        }
        Caneta => {
            let corpo = vec![F::Poli(vec![(12.0, 8.6), (25.8, 22.4), (22.4, 25.8), (8.6, 12.0)], 1.2), F::Poli(vec![(4.4, 4.4), (10.6, 7.8), (7.8, 10.6)], 0.7)];
            (vec![uma(corpo), Camada { f: vec![F::Linha((12.6, 7.4), (7.4, 12.6), 0.4)], cor: borda, borda: None }], (3.8, 3.8))
        }
        Proibido => (vec![Camada { f: vec![F::Arco(meio, 0.0, 9.4, 0.0, TAU)], cor: LUZ, borda: Some(if borda == LUZ { dentro } else { borda }) },
            Camada { f: vec![F::Arco(meio, 7.2, 1.5, 0.0, TAU), F::Linha((11.0, 11.0), (21.0, 21.0), 1.4)], cor: VERMELHO, borda: None }], meio),
    }
}
/// Pontos BGRA com a opacidade à parte, como os ponteiros do Windows esperam.
fn pintar(v: &[Camada], n: usize) -> Vec<u8> {
    let k = 32.0 / n as f32;
    let mut px = Vec::with_capacity(n * n * 4);
    for y in 0..n { for x in 0..n {
        let (x, y) = ((x as f32 + 0.5) * k, (y as f32 + 0.5) * k);
        let mut p = [0f32; 4];
        let mut por = |c: [u8; 3], a: f32| {
            let t = a + p[3] * (1.0 - a);
            if t > 0.0 { for i in 0..3 { p[i] = (c[2 - i] as f32 * a + p[i] * p[3] * (1.0 - a)) / t; } }
            p[3] = t;
        };
        for c in v {
            let d = c.f.iter().map(|f| f.dist(x, y)).fold(f32::MAX, f32::min);
            if let Some(b) = c.borda { por(b, (0.5 - (d - 1.3) / k).clamp(0.0, 1.0)); }
            por(c.cor, (0.5 - d / k).clamp(0.0, 1.0));
        }
        px.extend([p[0].round() as u8, p[1].round() as u8, p[2].round() as u8, (p[3] * 255.0).round() as u8]);
    } }
    px
}
/// Imagem de um ponteiro para mostrar nas configurações.
pub fn amostra(q: Qual, e: &Estilo, n: usize) -> Imagem {
    let mut px = pintar(&cena(q, e, 0.0).0, n);
    for p in px.chunks_exact_mut(4) { let a = p[3] as u32; for c in &mut p[..3] { *c = (*c as u32 * a / 255) as u8; } }
    Imagem { w: n as u32, h: n as u32, px }
}

// ---------- Entrega ao Windows ----------

/// Um quadro no formato .cur.
fn arquivo_cur(px: &[u8], n: usize, ponto: (u16, u16)) -> Vec<u8> {
    let mascara = n.div_ceil(32) * 4 * n;
    let mut v = vec![];
    for x in [0u16, 2, 1] { v.extend(x.to_le_bytes()); }
    v.extend([n as u8, n as u8, 0, 0]); // 256 vira 0, como manda o formato
    for x in [ponto.0, ponto.1] { v.extend(x.to_le_bytes()); }
    for x in [(40 + px.len() + mascara) as u32, 22, 40, n as u32, 2 * n as u32, 1 | 32 << 16, 0, (px.len() + mascara) as u32, 0, 0, 0, 0] { v.extend(x.to_le_bytes()); }
    for l in px.chunks_exact(n * 4).rev() { v.extend(l); }
    v.resize(v.len() + mascara, 0);
    v
}
/// Vários quadros no formato .ani; `passo` em 1/60 de segundo.
fn arquivo_ani(quadros: &[Vec<u8>], passo: u32) -> Vec<u8> {
    let bloco = |nome: &[u8; 4], d: &[u8]| { let mut v = nome.to_vec(); v.extend((d.len() as u32).to_le_bytes()); v.extend(d); if d.len() % 2 == 1 { v.push(0); } v };
    let n = quadros.len() as u32;
    let cab: Vec<u8> = [36u32, n, n, 0, 0, 0, 0, passo, 1].iter().flat_map(|x| x.to_le_bytes()).collect();
    let mut lista = b"fram".to_vec();
    for q in quadros { lista.extend(bloco(b"icon", q)); }
    let mut dentro = b"ACON".to_vec();
    dentro.extend(bloco(b"anih", &cab));
    dentro.extend(bloco(b"LIST", &lista));
    bloco(b"RIFF", &dentro)
}
fn criar(q: Qual, e: &Estilo, n: usize) -> Result<HCURSOR> {
    let ponto = |p: P| ((p.0 * n as f32 / 32.0) as u16, (p.1 * n as f32 / 32.0) as u16);
    if matches!(q, Espera | Fundo) {
        // Os maiores giram com menos quadros: cada um ocuparia centenas de KB.
        let m = if n > 96 { 12 } else { 24 };
        let quadros: Vec<Vec<u8>> = (0..m).map(|i| { let (c, p) = cena(q, e, i as f32 / m as f32); arquivo_cur(&pintar(&c, n), n, ponto(p)) }).collect();
        let b = arquivo_ani(&quadros, 48 / m);
        if let Ok(h) = unsafe { CreateIconFromResourceEx(&b, false, 0x30000, n as i32, n as i32, LR_DEFAULTCOLOR) } { return Ok(HCURSOR(h.0)); }
    }
    let (c, p) = cena(q, e, 0.0);
    let (px, p) = (pintar(&c, n), ponto(p));
    unsafe {
        let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: n as i32, biHeight: -(n as i32), biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        let corpo = CreateDIBSection(None, &bi, DIB_RGB_COLORS, &mut bits, None, 0)?;
        (bits as *mut u8).copy_from(px.as_ptr(), px.len());
        let mascara = CreateBitmap(n as i32, n as i32, 1, 1, None);
        let r = CreateIconIndirect(&ICONINFO { fIcon: false.into(), xHotspot: p.0 as u32, yHotspot: p.1 as u32, hbmMask: mascara, hbmColor: corpo });
        let _ = DeleteObject(corpo.into());
        let _ = DeleteObject(mascara.into());
        r.map(|i| HCURSOR(i.0))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn estilo(forma: u8) -> Estilo { Estilo::novo(1, forma, 0, [0.5, 0.4, 1.0, 1.0]) }
    #[test]
    fn desenho() {
        for n in [32usize, 64] {
            for forma in 0..4 { for (q, _) in TODOS {
                let (c, p) = cena(q, &estilo(forma), 0.0);
                let px = pintar(&c, n);
                let alfa = |x: usize, y: usize| px[(y * n + x) * 4 + 3];
                assert!((0..n).all(|i| alfa(i, 0) < 200 && alfa(i, n - 1) < 200 && alfa(0, i) < 200 && alfa(n - 1, i) < 200), "{q:?} {forma} encosta na borda");
                // Existe desenho perto de onde o clique vale; no meio das setas duplas é vazio de propósito.
                let (hx, hy) = ((p.0 * n as f32 / 32.0) as usize, (p.1 * n as f32 / 32.0) as usize);
                if !matches!(q, Mover | Diagonal | OutraDiagonal | Deitada | EmPe | Espera) { assert!((0..3 * n / 32 + 1).any(|d| alfa((hx + d).min(n - 1), (hy + d).min(n - 1)) > 100), "{q:?} {forma}"); }
            } }
        }
    }
    #[test]
    fn com_movimento() {
        let (c, _) = cena(Espera, &estilo(0), 0.0);
        let cur = arquivo_cur(&pintar(&c, 48), 48, (24, 24));
        let ani = arquivo_ani(&[cur.clone(), cur], 2);
        assert_eq!(u32::from_le_bytes(ani[4..8].try_into().unwrap()) as usize, ani.len() - 8);
        let h = unsafe { CreateIconFromResourceEx(&ani, false, 0x30000, 48, 48, LR_DEFAULTCOLOR) }.expect("o Windows aceita o .ani da memória");
        // Um segundo quadro só pode ser desenhado se o ponteiro for mesmo animado.
        unsafe {
            let dc = CreateCompatibleDC(None);
            assert!(DrawIconEx(dc, 0, 0, h, 48, 48, 1, None, DI_NORMAL).is_ok());
            assert!(DrawIconEx(dc, 0, 0, h, 48, 48, 2, None, DI_NORMAL).is_err());
            let _ = DeleteDC(dc);
        }
        for (q, _) in TODOS { assert!(criar(q, &estilo(0), 64).is_ok()); }
    }
    /// Só para olhar: PRISMA_AMOSTRA diz onde gravar a folha com todos.
    #[test]
    fn folha() {
        let Some(a) = std::env::var_os("PRISMA_AMOSTRA") else { return };
        let (n, col) = (96usize, 15usize);
        let mut px = vec![0u8; n * col * n * 4 * 4];
        for forma in 0..4 { for (i, (q, _)) in TODOS.into_iter().enumerate() {
            let e = Estilo { cor: [1, 2, 3, 4][forma as usize], ..estilo(forma) };
            let m = amostra(q, &e, n);
            for y in 0..n { for x in 0..n { let (o, s) = (((forma as usize * n + y) * n * col + i * n + x) * 4, (y * n + x) * 4); for c in 0..3 { px[o + c] = (m.px[s + c] as u32 + [38u32, 14, 24][c] * (255 - m.px[s + 3] as u32) / 255) as u8; } } }
        } }
        let (w, h) = ((n * col) as i32, (n * 4) as i32);
        let mut b = b"BM".to_vec();
        for x in [54 + px.len() as u32, 0, 54, 40, w as u32, -h as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { b.extend(x.to_le_bytes()); }
        b.extend(px);
        std::fs::write(a, b).unwrap();
    }
}
