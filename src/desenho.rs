//! Desenho com Direct2D em janelas com transparência por pixel.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, Result, w};
use crate::temas::{Paleta, TINTA, paleta};
use crate::vidro::Vidro;
use crate::idioma::tr;
use windows_numerics::{Matrix3x2, Vector2};

#[derive(Clone, Copy, Debug, Default)]
pub struct R { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

impl R {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> R { R { x, y, w, h } }
    pub fn contem(&self, (px, py): (f32, f32)) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
    /// Cresce (ou encolhe, se negativo) para todos os lados.
    pub fn folga(&self, d: f32) -> R { R::new(self.x - d, self.y - d, self.w + 2.0 * d, self.h + 2.0 * d) }
    fn d2d(&self) -> D2D_RECT_F {
        D2D_RECT_F { left: self.x, top: self.y, right: self.x + self.w, bottom: self.y + self.h }
    }
}

pub type Cor = [f32; 4];
pub const fn cor(hex: u32, a: f32) -> Cor {
    [((hex >> 16) & 255) as f32 / 255.0, ((hex >> 8) & 255) as f32 / 255.0, (hex & 255) as f32 / 255.0, a]
}
/// Cor de destaque padrão; no desenho ela vira a cor escolhida nas configurações.
pub const REALCE: Cor = cor(0x4CC2FF, 1.0);
/// Fundo padrão, trocado pelo fundo do tema na hora de desenhar, e um branco menos duro.
const GRAFITE: Cor = cor(0x222327, 1.0);
const GIZ: Cor = cor(0xE6E6EA, 1.0);
fn d2(c: Cor) -> D2D1_COLOR_F { D2D1_COLOR_F { r: c[0], g: c[1], b: c[2], a: c[3] } }

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fonte { Normal, Forte, Titulo, Icone, Emoji, Corrido, Verso }

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lado { Esq, Centro, Dir }

/// Pixels BGRA já multiplicados pelo alfa.
pub struct Imagem { pub w: u32, pub h: u32, pub px: Vec<u8> }

pub struct Tela {
    fab: ID2D1Factory,
    dw: IDWriteFactory,
    rt: ID2D1DCRenderTarget,
    pincel: ID2D1SolidColorBrush,
    ponta: ID2D1StrokeStyle, // linhas com pontas e curvas redondas
    tema: Cell<Paleta>,
    cru: Cell<bool>, espelho: Cell<Option<f32>>,
    escala: Cell<f32>, desvio: Cell<(f32, f32)>,
    cortes: RefCell<Vec<bool>>, // cada recorte aberto: camada (true) ou corte simples
    formatos: RefCell<HashMap<(Fonte, u32, Lado), IDWriteTextFormat>>,
    /// Textos já montados: os deste punhado de quadros e os do anterior. Montar é a parte cara de escrever.
    textos: RefCell<[HashMap<u64, (String, IDWriteTextLayout)>; 2]>,
}

impl Tela {
    pub fn nova() -> Result<Tela> {
        unsafe {
            let fab: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dw: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            // Por software: a área é pequena e assim não carrega o driver de vídeo na memória.
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0,
                dpiY: 96.0,
                ..Default::default()
            };
            let rt = fab.CreateDCRenderTarget(&props)?;
            rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let pincel = rt.CreateSolidColorBrush(&d2([1.0; 4]), None)?;
            let redonda = D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 1.0, ..Default::default() };
            let ponta = fab.CreateStrokeStyle(&redonda, None)?;
            Ok(Tela { fab, dw, rt, pincel, ponta, tema: Cell::new(paleta(0, None, false)), cru: Cell::new(false), espelho: Cell::new(None), escala: Cell::new(1.0), desvio: Default::default(), cortes: Default::default(), formatos: Default::default(), textos: Default::default() })
        }
    }

    pub fn comecar(&self, s: &Superficie, escala: f32) {
        self.continuar(s, escala);
        self.limpar();
    }
    /// Volta a desenhar por cima do que a janela já tem.
    pub fn continuar(&self, s: &Superficie, escala: f32) {
        self.escala.set(escala);
        unsafe {
            let _ = self.rt.BindDC(s.dc, &RECT { left: 0, top: 0, right: s.w, bottom: s.h });
            let _ = self.rt.BeginDraw();
        }
        self.deslocar((0.0, 0.0));
    }
    /// Apaga a janela, ou só o que `recortar` deixa à vista.
    pub fn limpar(&self) { unsafe { self.rt.Clear(Some(&d2([0.0; 4]))); } }
    fn base(&self) -> Matrix3x2 {
        let (e, (x, y)) = (self.escala.get(), self.desvio.get());
        // De cabeça para baixo, a linha do espelho fica onde está.
        let (m22, y) = match self.espelho.get() { Some(l) => (-e, y + 2.0 * l), None => (e, y) };
        Matrix3x2 { m11: e, m12: 0.0, m21: 0.0, m22, m31: x * e, m32: y * e }
    }
    /// O que for desenhado em seguida sai espelhado na linha `y`; `None` volta ao normal.
    pub fn espelhar(&self, y: Option<f32>) { self.espelho.set(y); unsafe { self.rt.SetTransform(&self.base()); } }
    /// Desloca tudo o que for desenhado em seguida, até a próxima chamada.
    pub fn deslocar(&self, d: (f32, f32)) { self.desvio.set(d); unsafe { self.rt.SetTransform(&self.base()); } }
    pub fn desvio(&self) -> (f32, f32) { self.desvio.get() }
    /// Daqui em diante tudo sai `k` vezes maior, com a origem em `p` (medida de antes). Devolve o que `voltar` precisa.
    pub fn escalar(&self, k: f32, p: (f32, f32)) -> (f32, (f32, f32)) {
        let (e, d) = (self.escala.get(), self.desvio.get());
        self.escala.set(e * k);
        self.deslocar(((d.0 + p.0) / k, (d.1 + p.1) / k));
        (e, d)
    }
    pub fn voltar(&self, (e, d): (f32, (f32, f32))) { self.escala.set(e); self.deslocar(d); }
    /// Copia o que já foi desenhado, para reaproveitar nos próximos quadros.
    pub fn guardar(&self, s: &Superficie) -> Option<ID2D1Bitmap> {
        let p = D2D1_BITMAP_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0,
        };
        let (width, height) = (s.w as u32, s.h as u32);
        unsafe {
            let b = self.rt.CreateBitmap(D2D_SIZE_U { width, height }, None, 0, &p).ok()?;
            b.CopyFromRenderTarget(None, &self.rt, Some(&D2D_RECT_U { left: 0, top: 0, right: width, bottom: height })).ok()?;
            Some(b)
        }
    }
    /// Põe uma foto da janela por cima, deslocada e meio transparente, só dentro de `area`.
    pub fn sobrepor(&self, b: &ID2D1Bitmap, area: R, (dx, dy): (f32, f32), alfa: f32) {
        let e = self.escala.get();
        self.recortar(area, 0.0);
        unsafe {
            let t = b.GetSize();
            self.rt.SetTransform(&Matrix3x2 { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, m31: (dx * e).round(), m32: (dy * e).round() });
            let _ = self.rt.DrawBitmap(b, Some(&D2D_RECT_F { left: 0.0, top: 0.0, right: t.width, bottom: t.height }), alfa, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, None);
            self.rt.SetTransform(&self.base());
        }
        self.soltar();
    }
    /// Devolve à janela o que `guardar` copiou, pixel por pixel.
    pub fn colar(&self, b: &ID2D1Bitmap) {
        let m = |e: f32| Matrix3x2 { m11: e, m12: 0.0, m21: 0.0, m22: e, m31: 0.0, m32: 0.0 };
        unsafe {
            let t = b.GetSize();
            self.rt.SetTransform(&m(1.0));
            let _ = self.rt.DrawBitmap(b, Some(&D2D_RECT_F { left: 0.0, top: 0.0, right: t.width, bottom: t.height }), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, None);
            self.rt.SetTransform(&self.base());
        }
    }
    /// Desenha em `r` o pedaço `de` (em pixels) de uma cópia feita com `guardar`.
    pub fn pedaco(&self, b: &ID2D1Bitmap, de: R, r: R) {
        unsafe { let _ = self.rt.DrawBitmap(b, Some(&r.d2d()), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, Some(&de.d2d())); }
    }
    pub fn tema_atual(&self) -> Paleta { self.tema.get() }
    pub fn terminar(&self) { unsafe { let _ = self.rt.EndDraw(None, None); } }

    /// Define o tema; devolve se algo mudou.
    pub fn tema(&self, p: Paleta) -> bool { self.tema.replace(p) != p }
    /// Enquanto ligado, as cores saem exatamente como pedidas, sem passar pelo tema.
    pub fn cru(&self, sim: bool) { self.cru.set(sim); }
    /// Todo o visual é escrito para o tema escuro; aqui os tons neutros se invertem no claro.
    pub fn tom(&self, c: Cor) -> Cor {
        if self.cru.get() { return c; }
        let Paleta { claro, realce, sobre, painel, .. } = self.tema.get();
        for (de, para) in [(REALCE, realce), (TINTA, sobre), (GRAFITE, painel)] { if c[..3] == de[..3] { return [para[0], para[1], para[2], c[3]]; } }
        if !claro && c == cor(0xFFFFFF, 1.0) { return GIZ; }
        let (max, min) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
        if !claro || max - min > 0.05 { return c; }
        let v = 0.07 + 0.92 * (1.0 - (max + min) / 2.0);
        [v, v, v, c[3]]
    }

    fn tinta(&self, c: Cor) -> &ID2D1SolidColorBrush {
        unsafe { self.pincel.SetColor(&d2(self.tom(c))) };
        &self.pincel
    }

    pub fn caixa(&self, r: R, raio: f32, c: Cor) {
        let rr = D2D1_ROUNDED_RECT { rect: r.d2d(), radiusX: raio, radiusY: raio };
        unsafe { let _ = self.rt.FillRoundedRectangle(&rr, self.tinta(c)); }
    }
    pub fn contorno(&self, r: R, raio: f32, esp: f32, c: Cor) {
        let rr = D2D1_ROUNDED_RECT { rect: r.folga(-esp / 2.0).d2d(), radiusX: (raio - esp / 2.0).max(0.0), radiusY: (raio - esp / 2.0).max(0.0) };
        unsafe { let _ = self.rt.DrawRoundedRectangle(&rr, self.tinta(c), esp, None); }
    }
    pub fn sombra(&self, r: R, raio: f32) {
        let antes = self.cru.replace(true); // sombra é sempre escura
        for i in 1..=14 {
            let d = i as f32;
            let mut s = r.folga(d);
            s.y += 3.0;
            self.caixa(s, raio + d, cor(0, 0.022));
        }
        self.cru.set(antes);
    }

    fn formato(&self, f: Fonte, tam: f32, lado: Lado) -> IDWriteTextFormat {
        // No meio de uma animação a conta pode dar zero ou menos, e o Windows recusa.
        let tam = tam.max(1.0);
        let chave = (f, (tam * 10.0) as u32, lado);
        if let Some(x) = self.formatos.borrow().get(&chave) { return x.clone(); }
        let (familia, peso) = match f {
            Fonte::Normal | Fonte::Corrido => (w!("Segoe UI Variable Text"), DWRITE_FONT_WEIGHT_NORMAL),
            Fonte::Forte | Fonte::Verso => (w!("Segoe UI Variable Text"), DWRITE_FONT_WEIGHT_SEMI_BOLD),
            Fonte::Titulo => (w!("Segoe UI Variable Display"), DWRITE_FONT_WEIGHT_BOLD),
            Fonte::Icone => (w!("Segoe Fluent Icons"), DWRITE_FONT_WEIGHT_NORMAL),
            Fonte::Emoji => (w!("Segoe UI Emoji"), DWRITE_FONT_WEIGHT_NORMAL),
        };
        unsafe {
            let x = self.dw
                .CreateTextFormat(familia, None, peso, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, tam, w!("pt-BR"))
                .expect("fonte do sistema");
            let _ = x.SetTextAlignment(match lado {
                Lado::Esq => DWRITE_TEXT_ALIGNMENT_LEADING,
                Lado::Centro => DWRITE_TEXT_ALIGNMENT_CENTER,
                Lado::Dir => DWRITE_TEXT_ALIGNMENT_TRAILING,
            });
            if matches!(f, Fonte::Titulo | Fonte::Corrido) {
                let _ = x.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR);
            } else {
                let _ = x.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                // O verso pode ocupar duas linhas, centradas na altura.
                if f != Fonte::Verso { let _ = x.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP); }
            }
            if let Ok(sinal) = self.dw.CreateEllipsisTrimmingSign(&x) {
                let t = DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, delimiter: 0, delimiterCount: 0 };
                let _ = x.SetTrimming(&t, &sinal);
            }
            self.formatos.borrow_mut().insert(chave, x.clone());
            x
        }
    }

    pub fn texto(&self, s: &str, r: R, f: Fonte, tam: f32, lado: Lado, c: Cor) {
        let modo = if f == Fonte::Emoji { D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT } else { D2D1_DRAW_TEXT_OPTIONS_CLIP };
        if let Some(l) = self.montado(tr(s), r.w, r.h, f, tam, lado) { unsafe { self.rt.DrawTextLayout(Vector2 { x: r.x, y: r.y }, &l, self.tinta(c), modo); } }
    }
    /// O texto pronto para pintar, reaproveitado enquanto continuar aparecendo.
    fn montado(&self, s: &str, w: f32, h: f32, f: Fonte, tam: f32, lado: Lado) -> Option<IDWriteTextLayout> {
        use std::hash::{Hash, Hasher};
        const CABEM: usize = 500;
        if s.is_empty() { return None; }
        let mut k = std::hash::DefaultHasher::new();
        (s, w.to_bits(), h.to_bits(), f, (tam.max(1.0) * 10.0) as u32, lado).hash(&mut k);
        let k = k.finish();
        let mut c = self.textos.borrow_mut();
        if let Some((t, l)) = c[0].get(&k) && t == s { return Some(l.clone()); }
        let novo = match c[1].remove(&k) {
            Some(x) if x.0 == s => x,
            _ => { let u: Vec<u16> = s.encode_utf16().collect(); (s.to_string(), unsafe { self.dw.CreateTextLayout(&u, &self.formato(f, tam, lado), w.max(0.0), h.max(0.0)) }.ok()?) }
        };
        if c[0].len() >= CABEM { c[1] = std::mem::take(&mut c[0]); }
        let l = novo.1.clone();
        c[0].insert(k, novo);
        Some(l)
    }
    pub fn icone(&self, g: &str, r: R, tam: f32, c: Cor) { self.texto(g, r, Fonte::Icone, tam, Lado::Centro, c); }

    fn caminho(&self, p: &[(f32, f32)], cheio: bool) -> Option<ID2D1PathGeometry> {
        let v: Vec<Vector2> = p.iter().map(|p| Vector2 { x: p.0, y: p.1 }).collect();
        if v.len() < 2 { return None; }
        unsafe {
            let g = self.fab.CreatePathGeometry().ok()?;
            let s = g.Open().ok()?;
            s.BeginFigure(v[0], if cheio { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW });
            s.AddLines(&v[1..]);
            s.EndFigure(if cheio { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
            s.Close().ok()?;
            Some(g)
        }
    }
    /// Linha que passa pelos pontos, com pontas redondas.
    pub fn traco(&self, p: &[(f32, f32)], esp: f32, c: Cor) {
        if let Some(g) = self.caminho(p, false) { unsafe { let _ = self.rt.DrawGeometry(&g, self.tinta(c), esp, &self.ponta); } }
    }
    pub fn forma(&self, p: &[(f32, f32)], c: Cor) {
        if let Some(g) = self.caminho(p, true) { unsafe { let _ = self.rt.FillGeometry(&g, self.tinta(c), None); } }
    }
    /// Parte de um círculo: 0 é o topo e 1 é a volta inteira, no sentido horário.
    pub fn arco(&self, (x, y): (f32, f32), raio: f32, esp: f32, de: f32, ate: f32, c: Cor) {
        let n = ((ate - de).abs() * 48.0).ceil().max(2.0) as usize;
        let p: Vec<_> = (0..=n).map(|i| { let a = (de + (ate - de) * i as f32 / n as f32) * std::f32::consts::TAU; (x + raio * a.sin(), y - raio * a.cos()) }).collect();
        self.traco(&p, esp, c);
    }

    // Uma linha só, sem limite de largura: a caixa de texto do launcher rola quando não cabe.
    fn corrida(&self, s: &str, tam: f32, h: f32) -> Option<IDWriteTextLayout> { self.montado(s, 8000.0, h, Fonte::Normal, tam, Lado::Esq) }
    pub fn linha(&self, s: &str, x: f32, y: f32, h: f32, tam: f32, c: Cor) {
        if let Some(l) = self.corrida(s, tam, h) { unsafe { self.rt.DrawTextLayout(Vector2 { x, y }, &l, self.tinta(c), D2D1_DRAW_TEXT_OPTIONS_CLIP); } }
    }
    /// Distância do começo do texto até antes da letra `n`.
    pub fn x_da_letra(&self, s: &str, tam: f32, n: usize) -> f32 {
        let u: usize = s.chars().take(n).map(char::len_utf16).sum();
        let (mut x, mut y, mut m) = (0.0, 0.0, DWRITE_HIT_TEST_METRICS::default());
        if let Some(l) = self.corrida(s, tam, 40.0) { unsafe { let _ = l.HitTestTextPosition(u as u32, false, &mut x, &mut y, &mut m); } }
        x
    }
    /// A letra mais perto da distância `x`.
    pub fn letra_em(&self, s: &str, tam: f32, x: f32) -> usize {
        let (mut fim, mut dentro, mut m) = (windows::core::BOOL(0), windows::core::BOOL(0), DWRITE_HIT_TEST_METRICS::default());
        if let Some(l) = self.corrida(s, tam, 40.0) { unsafe { let _ = l.HitTestPoint(x, 20.0, &mut fim, &mut dentro, &mut m); } }
        let u = m.textPosition as usize + if fim.as_bool() { m.length as usize } else { 0 };
        s.chars().scan(0, |a, c| { *a += c.len_utf16(); Some(*a) }).take_while(|a| *a <= u).count()
    }

    /// Largura e altura que o texto ocupa dentro de `max`.
    pub fn medir(&self, s: &str, f: Fonte, tam: f32, max: f32) -> (f32, f32) {
        let s = tr(s);
        let u: Vec<u16> = s.encode_utf16().collect();
        unsafe {
            let mut m = DWRITE_TEXT_METRICS::default();
            if let Ok(l) = self.dw.CreateTextLayout(&u, &self.formato(f, tam, Lado::Esq), max, 1000.0) {
                let _ = l.GetMetrics(&mut m);
            }
            (m.widthIncludingTrailingWhitespace.ceil().min(max), m.height)
        }
    }

    /// Altura de um texto de várias linhas.
    pub fn medir_bloco(&self, s: &str, tam: f32, w: f32) -> f32 {
        let s = tr(s);
        let u: Vec<u16> = s.encode_utf16().collect();
        unsafe {
            let mut m = DWRITE_TEXT_METRICS::default();
            if let Ok(l) = self.dw.CreateTextLayout(&u, &self.formato(Fonte::Corrido, tam, Lado::Esq), w, 100_000.0) { let _ = l.GetMetrics(&mut m); }
            m.height
        }
    }

    fn bloco(&self, s: &str, tam: f32, w: f32) -> Option<IDWriteTextLayout> {
        let u: Vec<u16> = s.encode_utf16().collect();
        unsafe { self.dw.CreateTextLayout(&u, &self.formato(Fonte::Corrido, tam, Lado::Esq), w, 100_000.0).ok() }
    }
    /// Onde fica o cursor antes do caractere `pos`: x, y e altura da linha.
    pub fn lugar_do_cursor(&self, s: &str, tam: f32, w: f32, pos: usize) -> (f32, f32, f32) {
        let (mut x, mut y, mut m) = (0.0, 0.0, DWRITE_HIT_TEST_METRICS::default());
        if let Some(l) = self.bloco(s, tam, w) { unsafe { let _ = l.HitTestTextPosition(pos as u32, false, &mut x, &mut y, &mut m); } }
        (x, y, if m.height > 0.0 { m.height } else { tam * 1.35 })
    }
    /// Pinta o fundo do trecho entre as posições `de` e `ate` de um texto de várias linhas.
    pub fn marcar(&self, s: &str, tam: f32, w: f32, (de, ate): (usize, usize), (x, y): (f32, f32), c: Cor) {
        let Some(l) = self.bloco(s, tam, w) else { return };
        let (mut v, mut n) = (vec![DWRITE_HIT_TEST_METRICS::default(); 64], 0);
        unsafe {
            // Pede mais espaço quando as linhas selecionadas não cabem.
            if l.HitTestTextRange(de as u32, (ate - de) as u32, x, y, Some(&mut v), &mut n).is_err() && n as usize > v.len() {
                v = vec![Default::default(); n as usize];
                if l.HitTestTextRange(de as u32, (ate - de) as u32, x, y, Some(&mut v), &mut n).is_err() { return; }
            }
        }
        for m in v.iter().take(n as usize) { self.caixa(R::new(m.left, m.top, m.width.max(4.0), m.height), 2.0, c); }
    }
    pub fn posicao_no_texto(&self, s: &str, tam: f32, w: f32, x: f32, y: f32) -> usize {
        let (mut fim, mut dentro, mut m) = (windows::core::BOOL(0), windows::core::BOOL(0), DWRITE_HIT_TEST_METRICS::default());
        if let Some(l) = self.bloco(s, tam, w) { unsafe { let _ = l.HitTestPoint(x, y, &mut fim, &mut dentro, &mut m); } }
        m.textPosition as usize + if fim.as_bool() { m.length as usize } else { 0 }
    }

    pub fn bitmap(&self, i: &Imagem) -> Option<ID2D1Bitmap> {
        let p = D2D1_BITMAP_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
            dpiX: 96.0,
            dpiY: 96.0,
        };
        unsafe { self.rt.CreateBitmap(D2D_SIZE_U { width: i.w, height: i.h }, Some(i.px.as_ptr() as _), i.w * 4, &p).ok() }
    }
    pub fn escala_atual(&self) -> f32 { self.escala.get() }
    /// Desenha na posição exata, em pixels da tela, sem redimensionar.
    pub fn pixels(&self, b: &ID2D1Bitmap, x: f32, y: f32) {
        let m = |e: f32| Matrix3x2 { m11: e, m12: 0.0, m21: 0.0, m22: e, m31: 0.0, m32: 0.0 };
        let (dx, dy) = self.desvio.get();
        let (x, y) = (x + (dx * self.escala.get()).round(), y + (dy * self.escala.get()).round());
        unsafe {
            self.rt.SetTransform(&m(1.0));
            let t = b.GetSize();
            let _ = self.rt.DrawBitmap(b, Some(&D2D_RECT_F { left: x, top: y, right: x + t.width, bottom: y + t.height }), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, None);
            self.rt.SetTransform(&self.base());
        }
    }
    /// Pixel art: cada ponto vira um quadrado, sem suavizar; `vira` espelha.
    pub fn pixelado(&self, b: &ID2D1Bitmap, r: R, vira: bool) {
        let mut m = self.base();
        if vira { m.m31 += m.m11 * (2.0 * r.x + r.w); m.m11 = -m.m11; }
        unsafe {
            self.rt.SetTransform(&m);
            let _ = self.rt.DrawBitmap(b, Some(&r.d2d()), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, None);
            self.rt.SetTransform(&self.base());
        }
    }
    pub fn imagem(&self, b: &ID2D1Bitmap, r: R) {
        unsafe { let _ = self.rt.DrawBitmap(b, Some(&r.d2d()), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None); }
    }
    pub fn imagem_fraca(&self, b: &ID2D1Bitmap, r: R, alfa: f32) {
        unsafe { let _ = self.rt.DrawBitmap(b, Some(&r.d2d()), alfa, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None); }
    }
    /// Imagem cobrindo toda a área, com cantos redondos; o que sobra é cortado.
    pub fn imagem_redonda(&self, b: &ID2D1Bitmap, r: R, raio: f32) {
        unsafe {
            let t = b.GetSize();
            let k = (r.w / t.width).max(r.h / t.height);
            let m = Matrix3x2 { m11: k, m12: 0.0, m21: 0.0, m22: k, m31: r.x + (r.w - t.width * k) / 2.0, m32: r.y + (r.h - t.height * k) / 2.0 };
            let Ok(p) = self.rt.CreateBitmapBrush(b, None, None) else { return };
            p.SetTransform(&m);
            let rr = D2D1_ROUNDED_RECT { rect: r.d2d(), radiusX: raio, radiusY: raio };
            let _ = self.rt.FillRoundedRectangle(&rr, &p);
        }
    }
    /// Pincel que muda de cor de cima para baixo.
    fn degrade(&self, r: R, paradas: &[(f32, Cor)]) -> Option<ID2D1LinearGradientBrush> {
        let p: Vec<_> = paradas.iter().map(|(x, c)| D2D1_GRADIENT_STOP { position: *x, color: d2(*c) }).collect();
        let eixo = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { x: r.x, y: r.y }, endPoint: Vector2 { x: r.x, y: r.y + r.h } };
        unsafe {
            let c = self.rt.CreateGradientStopCollection(&p, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP).ok()?;
            self.rt.CreateLinearGradientBrush(&eixo, None, &c).ok()
        }
    }

    /// Pincel que muda de cor de `a` até `b`, sem passar pelo tema.
    fn faixa(&self, a: (f32, f32), b: (f32, f32), paradas: &[(f32, Cor)]) -> Option<ID2D1LinearGradientBrush> {
        let p: Vec<_> = paradas.iter().map(|(x, c)| D2D1_GRADIENT_STOP { position: *x, color: d2(*c) }).collect();
        let eixo = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { x: a.0, y: a.1 }, endPoint: Vector2 { x: b.0, y: b.1 } };
        unsafe {
            let c = self.rt.CreateGradientStopCollection(&p, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP).ok()?;
            self.rt.CreateLinearGradientBrush(&eixo, None, &c).ok()
        }
    }
    pub fn caixa_faixa(&self, r: R, raio: f32, a: (f32, f32), b: (f32, f32), paradas: &[(f32, Cor)]) {
        let rr = D2D1_ROUNDED_RECT { rect: r.d2d(), radiusX: raio, radiusY: raio };
        if let Some(p) = self.faixa(a, b, paradas) { unsafe { let _ = self.rt.FillRoundedRectangle(&rr, &p); } }
    }
    pub fn contorno_faixa(&self, r: R, raio: f32, esp: f32, a: (f32, f32), b: (f32, f32), paradas: &[(f32, Cor)]) {
        let rr = D2D1_ROUNDED_RECT { rect: r.folga(-esp / 2.0).d2d(), radiusX: raio, radiusY: raio };
        if let Some(p) = self.faixa(a, b, paradas) { unsafe { let _ = self.rt.DrawRoundedRectangle(&rr, &p, esp, None); } }
    }
    pub fn traco_faixa(&self, p: &[(f32, f32)], esp: f32, a: (f32, f32), b: (f32, f32), paradas: &[(f32, Cor)]) {
        if let (Some(g), Some(c)) = (self.caminho(p, false), self.faixa(a, b, paradas)) { unsafe { let _ = self.rt.DrawGeometry(&g, &c, esp, &self.ponta); } }
    }
    pub fn forma_faixa(&self, p: &[(f32, f32)], a: (f32, f32), b: (f32, f32), paradas: &[(f32, Cor)]) {
        if let (Some(g), Some(c)) = (self.caminho(p, true), self.faixa(a, b, paradas)) { unsafe { let _ = self.rt.FillGeometry(&g, &c, None); } }
    }
    pub fn texto_faixa(&self, s: &str, r: R, f: Fonte, tam: f32, lado: Lado, paradas: &[(f32, Cor)]) {
        self.texto_em_faixa(s, r, f, tam, lado, (r.x, r.y), (r.x + r.w, r.y), paradas);
    }
    /// Texto com a cor mudando de `a` até `b`.
    #[allow(clippy::too_many_arguments)]
    pub fn texto_em_faixa(&self, s: &str, r: R, f: Fonte, tam: f32, lado: Lado, a: (f32, f32), b: (f32, f32), paradas: &[(f32, Cor)]) {
        let s = tr(s);
        let u: Vec<u16> = s.encode_utf16().collect();
        if let Some(p) = self.faixa(a, b, paradas) { unsafe { let _ = self.rt.DrawText(&u, &self.formato(f, tam, lado), &r.d2d(), &p, D2D1_DRAW_TEXT_OPTIONS_CLIP, DWRITE_MEASURING_MODE_NATURAL); } }
    }
    /// Mancha de luz: a cor no centro, sumindo até a borda.
    pub fn brilho(&self, (x, y): (f32, f32), rx: f32, ry: f32, c: Cor) {
        let p: Vec<_> = [(0.0, 1.0), (0.35, 0.55), (0.7, 0.14), (1.0, 0.0)].iter().map(|(k, a)| D2D1_GRADIENT_STOP { position: *k, color: d2([c[0], c[1], c[2], c[3] * a]) }).collect();
        let eixo = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: Vector2 { x, y }, gradientOriginOffset: Vector2 { x: 0.0, y: 0.0 }, radiusX: rx, radiusY: ry };
        unsafe {
            let Ok(s) = self.rt.CreateGradientStopCollection(&p, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) else { return };
            if let Ok(b) = self.rt.CreateRadialGradientBrush(&eixo, None, &s) { let _ = self.rt.FillRectangle(&R::new(x - rx, y - ry, 2.0 * rx, 2.0 * ry).d2d(), &b); }
        }
    }

    /// Retângulo que passa de uma cor a outra, de cima para baixo.
    pub fn fundir(&self, r: R, de: Cor, para: Cor) {
        if let Some(b) = self.degrade(r, &[(0.0, de), (1.0, para)]) { unsafe { let _ = self.rt.FillRectangle(&r.d2d(), &b); } }
    }

    /// Placa de vidro: fundo desfocado e película de cor, sem contorno.
    pub fn vidro(&self, r: R, raio: f32, v: Option<&Vidro>, pelicula: Cor) {
        let rr = |r: R, raio: f32| D2D1_ROUNDED_RECT { rect: r.d2d(), radiusX: raio, radiusY: raio };
        let mut cor_final = pelicula;
        if !self.cru.get() { cor_final[..3].copy_from_slice(&self.tema.get().painel[..3]); }
        match v {
            None => cor_final[3] = 0.96,
            Some(v) => unsafe {
                cor_final[3] = {
                    // Quanto mais o fundo briga com a cor do texto, mais fechada a película.
                    let luz = if self.tema.get().claro && !self.cru.get() { 1.0 - v.luz } else { v.luz };
                    (pelicula[3] + 0.38 * luz).min(pelicula[3].max(0.92))
                };
                if let Ok(b) = self.rt.CreateBitmapBrush(&v.bmp, None, None) {
                    b.SetTransform(&Matrix3x2 { m11: v.k, m12: 0.0, m21: 0.0, m22: v.k, m31: v.origem.0, m32: v.origem.1 });
                    let _ = self.rt.FillRoundedRectangle(&rr(r, raio), &b);
                }
            },
        }
        // A cor do painel já é a do tema: converter de novo a inverteria nos temas claros.
        let antes = self.cru.replace(true);
        self.caixa(r, raio, cor_final);
        self.cru.set(antes);
    }

    /// Limita o desenho ao retângulo arredondado até chamar `soltar`.
    pub fn recortar(&self, r: R, raio: f32) { self.recortar_suave(r, raio, 1.0); }
    /// Igual a `recortar`, com transparência no conjunto.
    pub fn recortar_suave(&self, r: R, raio: f32, opacidade: f32) {
        // Sem canto redondo nem transparência basta um corte reto, bem mais rápido que uma camada.
        let camada = raio > 0.0 || opacidade < 1.0;
        self.cortes.borrow_mut().push(camada);
        unsafe {
            if !camada { let _ = self.rt.PushAxisAlignedClip(&r.d2d(), D2D1_ANTIALIAS_MODE_ALIASED); return; }
            let rr = D2D1_ROUNDED_RECT { rect: r.d2d(), radiusX: raio, radiusY: raio };
            let geo: Option<ID2D1Geometry> = self.fab.CreateRoundedRectangleGeometry(&rr).ok().map(|g| g.into());
            let p = D2D1_LAYER_PARAMETERS {
                contentBounds: r.d2d(),
                geometricMask: std::mem::ManuallyDrop::new(geo),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: Matrix3x2::identity(),
                opacity: opacidade,
                ..Default::default()
            };
            let _ = self.rt.PushLayer(&p, None);
            drop(std::mem::ManuallyDrop::into_inner(p.geometricMask));
        }
    }
    pub fn soltar(&self) {
        let camada = self.cortes.borrow_mut().pop().unwrap_or(true);
        unsafe { if camada { let _ = self.rt.PopLayer(); } else { let _ = self.rt.PopAxisAlignedClip(); } }
    }
}

/// Janela sem moldura cujo conteúdo vem de um bitmap com transparência.
pub struct Superficie { pub hwnd: HWND, pub w: i32, pub h: i32, dc: HDC, bmp: HBITMAP, antigo: HGDIOBJ }

impl Superficie {
    pub fn nova(classe: &str, ativavel: bool, w: i32, h: i32) -> Result<Superficie> {
        let mut ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
        if !ativavel { ex |= WS_EX_NOACTIVATE; }
        Self::com(classe, "Prisma", ex, WS_POPUP, None, w, h)
    }
    pub fn com(classe: &str, titulo: &str, ex: WINDOW_EX_STYLE, estilo: WINDOW_STYLE, dona: Option<HWND>, w: i32, h: i32) -> Result<Superficie> {
        unsafe {
            let hwnd = CreateWindowExW(ex, &HSTRING::from(classe), &HSTRING::from(titulo), estilo, 0, 0, w, h, dona, None, None, None)?;
            let mut s = Superficie { hwnd, w: 0, h: 0, dc: CreateCompatibleDC(None), bmp: HBITMAP::default(), antigo: HGDIOBJ::default() };
            s.redimensionar(w, h)?;
            Ok(s)
        }
    }
    pub fn redimensionar(&mut self, w: i32, h: i32) -> Result<()> {
        if (w, h) == (self.w, self.h) { return Ok(()); }
        unsafe {
            let bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default()
                },
                ..Default::default()
            };
            let mut bits = std::ptr::null_mut();
            let novo = CreateDIBSection(None, &bi, DIB_RGB_COLORS, &mut bits, None, 0)?;
            let velho = SelectObject(self.dc, novo.into());
            if self.antigo.is_invalid() { self.antigo = velho } else { let _ = DeleteObject(self.bmp.into()); }
            self.bmp = novo;
            (self.w, self.h) = (w, h);
        }
        Ok(())
    }
    /// Põe uma imagem pronta, do tamanho da janela.
    pub fn pintar(&self, i: &Imagem) {
        if (i.w as i32, i.h as i32) != (self.w, self.h) { return; }
        let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: self.w, biHeight: -self.h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        unsafe { SetDIBits(Some(self.dc), self.bmp, 0, i.h, i.px.as_ptr() as _, &bi, DIB_RGB_COLORS); }
    }
    /// Destrói a janela e o que ela guardava.
    pub fn fechar(self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
            SelectObject(self.dc, self.antigo);
            let _ = DeleteObject(self.bmp.into());
            let _ = DeleteDC(self.dc);
        }
    }
    /// O que foi desenhado por último.
    pub fn imagem(&self) -> Imagem {
        let mut px = vec![0u8; (self.w * self.h * 4) as usize];
        let mut bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: self.w, biHeight: -self.h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        unsafe { GetDIBits(self.dc, self.bmp, 0, self.h as u32, Some(px.as_mut_ptr() as _), &mut bi, DIB_RGB_COLORS); }
        Imagem { w: self.w as u32, h: self.h as u32, px }
    }
    pub fn mostrar(&self, x: i32, y: i32, alfa: f32) { self.mostrar_corte(x, y, alfa, (0, 0), (self.w, self.h)); }
    /// Gaveta: só a parte `v` (0 a 1) da janela aparece, saindo do lado de `origem` (0 a 1 em cada direção).
    pub fn mostrar_parte(&self, x: i32, y: i32, alfa: f32, v: f32, (fx, fy): (f32, f32)) {
        let parte = |t: i32| ((t as f32 * v) as i32).clamp(1, t);
        // De cima ou de baixo; dos lados quando ela nasce de uma barra em pé; do meio, para os dois lados.
        if fy == 0.5 && fx != 0.5 {
            let w = parte(self.w);
            let (dx, sx) = if fx > 0.5 { (self.w - w, 0) } else { (0, self.w - w) };
            return self.mostrar_corte(x + dx, y, alfa, (sx, 0), (w, self.h));
        }
        let h = parte(self.h);
        let (dy, sy) = if fy > 0.5 { (self.h - h, 0) } else if fy < 0.5 { (0, self.h - h) } else { ((self.h - h) / 2, (self.h - h) / 2) };
        self.mostrar_corte(x, y + dy, alfa, (0, sy), (self.w, h));
    }
    fn mostrar_corte(&self, x: i32, y: i32, alfa: f32, (sx, sy): (i32, i32), (cx, cy): (i32, i32)) {
        unsafe {
            let b = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (alfa.clamp(0.0, 1.0) * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
            let _ = UpdateLayeredWindow(self.hwnd, None, Some(&POINT { x, y }), Some(&SIZE { cx, cy }), Some(self.dc), Some(&POINT { x: sx, y: sy }), COLORREF(0), Some(&b), ULW_ALPHA);
        }
    }
}
