//! O símbolo do Prisma, o mesmo do site: um feixe branco entra no prisma e sai em cores.
//! É desenhado aqui para poder se mover; os ícones do programa e da loja saem deste mesmo desenho.
use crate::desenho::{Cor, R, Tela, cor};

pub const CIANO: Cor = cor(0x38D6FF, 1.0);
pub const LILAS: Cor = cor(0xA78BFA, 1.0);
pub const ROSA: Cor = cor(0xF472B6, 1.0);
pub const ESPECTRO: [(f32, Cor); 3] = [(0.0, CIANO), (0.52, LILAS), (1.0, ROSA)];
fn a(c: Cor, x: f32) -> Cor { [c[0], c[1], c[2], c[3] * x.clamp(0.0, 1.0)] }
fn no(p: (f32, f32), q: (f32, f32), k: f32) -> (f32, f32) { (p.0 + (q.0 - p.0) * k, p.1 + (q.1 - p.1) * k) }

/// Quanto da luz já entrou e saiu, de 0 a 1, e até onde os feixes vão, em medidas do desenho (128 de lado).
#[derive(Clone, Copy)]
pub struct Luz { pub entra: f32, pub sai: f32, pub de: f32, pub ate: f32 }
#[cfg(test)]
pub const CHEIA: Luz = Luz { entra: 1.0, sai: 1.0, de: 8.0, ate: 118.0 };

/// Só o prisma e a luz, no quadrado `r`.
pub fn prisma(t: &Tela, r: R, l: Luz) {
    let antes = t.escalar(r.w / 128.0, (r.x, r.y));
    t.cru(true);
    if l.entra > 0.0 {
        // O feixe segue a mesma inclinação, por mais longe que comece.
        let fim = (48.0, 61.0);
        let ini = (l.de, 61.0 + (48.0 - l.de) * 0.225);
        let p = no(ini, fim, l.entra.min(1.0));
        let c = cor(0xFFFFFF, 1.0);
        if l.de < 0.0 { t.traco_faixa(&[ini, p], 9.0, ini, p, &[(0.0, a(c, 0.0)), (0.85, a(c, 0.10)), (1.0, a(c, 0.0))]); }
        t.traco_faixa(&[ini, p], 3.5, ini, fim, &[(0.0, a(c, if l.de < 0.0 { 0.0 } else { 0.72 })), (0.7, a(c, 0.72)), (1.0, a(c, 0.9))]);
    }
    if l.sai > 0.0 {
        let k = (l.ate - 77.0) / 41.0;
        for (ini, d, e, c) in [((77.0, 62.0), (41.0, -15.0), 4.0, CIANO), ((79.0, 68.0), (41.0, 1.0), 4.5, LILAS), ((77.0, 74.0), (39.0, 17.0), 4.0, ROSA)] {
            let fim = (ini.0 + d.0 * k, ini.1 + d.1 * k);
            let p = no(ini, fim, l.sai.min(1.0));
            if k > 1.5 { t.traco_faixa(&[ini, p], e * 3.2, ini, p, &[(0.0, a(c, 0.0)), (0.14, a(c, 0.18)), (1.0, a(c, 0.0))]); }
            t.traco_faixa(&[ini, p], e, ini, fim, &[(0.0, c), (1.0, a(c, 0.0))]);
        }
    }
    let (topo, esq, dir, meio) = ((64.0, 22.0), (24.0, 98.0), (104.0, 98.0), (64.0, 84.0));
    t.forma_faixa(&[topo, esq, meio], topo, (26.0, 98.0), &[(0.0, a(CIANO, 0.38)), (1.0, a(CIANO, 0.06))]);
    t.forma_faixa(&[topo, dir, meio], topo, (102.0, 98.0), &[(0.0, a(LILAS, 0.42)), (1.0, a(ROSA, 0.16))]);
    t.forma(&[esq, meio, dir], cor(0xFFFFFF, 0.08));
    t.traco_faixa(&[topo, dir, esq, topo], 5.0, (20.0, 16.0), (108.0, 112.0), &ESPECTRO);
    let fio = cor(0xFFFFFF, 0.55);
    t.traco(&[topo, meio, esq], 2.2, fio);
    t.traco(&[meio, dir], 2.2, fio);
    t.cru(false);
    t.voltar(antes);
}

/// O ícone inteiro. Nos tamanhos pequenos ficam só as linhas fortes, para continuar nítido.
#[cfg(test)]
pub fn icone(t: &Tela, r: R, lado: u32) {
    let antes = t.escalar(r.w / 128.0, (r.x, r.y));
    t.cru(true);
    let q = R::new(0.0, 0.0, 128.0, 128.0);
    t.caixa_faixa(q, 32.0, (0.0, 0.0), (128.0, 128.0), &[(0.0, cor(0x13192B, 1.0)), (1.0, cor(0x070910, 1.0))]);
    if lado > 32 {
        t.contorno_faixa(q.folga(-1.0), 30.0, 2.5, (20.0, 16.0), (108.0, 112.0), &ESPECTRO.map(|(p, c)| (p, a(c, 0.38))));
        t.cru(false);
        prisma(t, q, CHEIA);
    } else {
        let (topo, esq, dir) = ((64.0, 22.0), (20.0, 100.0), (108.0, 100.0));
        t.forma_faixa(&[topo, esq, dir], esq, dir, &ESPECTRO.map(|(p, c)| (p, a(c, 0.45))));
        t.traco_faixa(&[topo, dir, esq, topo], 11.0, (20.0, 16.0), (108.0, 112.0), &ESPECTRO);
    }
    t.cru(false);
    t.voltar(antes);
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::desenho::{Imagem, Superficie};
    use windows::Win32::Foundation::GENERIC_WRITE;
    use windows::Win32::Graphics::Imaging::*;
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::HSTRING;

    fn desenhar(w: i32, h: i32, f: impl Fn(&Tela)) -> Imagem {
        let t = Tela::nova().unwrap();
        let s = Superficie::com("Static", "teste", WS_EX_LAYERED | WS_EX_TOOLWINDOW, WS_POPUP, None, w, h).unwrap();
        t.comecar(&s, 1.0);
        f(&t);
        t.terminar();
        s.imagem()
    }
    fn png(i: &Imagem, arq: &std::path::Path) {
        unsafe {
            let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).unwrap();
            let s = f.CreateStream().unwrap();
            s.InitializeFromFilename(&HSTRING::from(arq.as_os_str()), GENERIC_WRITE.0).unwrap();
            let e = f.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null()).unwrap();
            e.Initialize(&s, WICBitmapEncoderNoCache).unwrap();
            let mut q = None;
            e.CreateNewFrame(&mut q, std::ptr::null_mut()).unwrap();
            let q = q.unwrap();
            q.Initialize(None).unwrap();
            q.SetSize(i.w, i.h).unwrap();
            let mut fmt = GUID_WICPixelFormat32bppBGRA;
            q.SetPixelFormat(&mut fmt).unwrap();
            // O desenho vem multiplicado pelo alfa; o PNG guarda a cor pura.
            let mut px = i.px.clone();
            for p in px.chunks_exact_mut(4) { let a = p[3] as u32; if a > 0 { for c in &mut p[..3] { *c = (*c as u32 * 255 / a).min(255) as u8; } } }
            q.WritePixels(i.h, i.w * 4, &px).unwrap();
            q.Commit().unwrap();
            e.Commit().unwrap();
        }
    }
    #[test]
    fn icone_desenha() {
        for l in [16u32, 32, 256] {
            let i = desenhar(l as i32, l as i32, |t| icone(t, R::new(0.0, 0.0, l as f32, l as f32), l));
            let em = |x: u32, y: u32| i.px[((y * l + x) * 4 + 3) as usize];
            assert_eq!((em(0, 0), em(l / 2, l / 2)), (0, 255), "{l}");
        }
    }
    /// Refaz os ícones: `cargo test --release gerar_icones -- --ignored`.
    #[test]
    #[ignore]
    fn gerar_icones() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let loja = raiz.join("loja").join("imagens");
        std::fs::create_dir_all(&loja).unwrap();
        // O .ico leva um PNG de cada tamanho.
        let mut partes = vec![];
        for l in [16u32, 20, 24, 32, 40, 48, 64, 128, 256] {
            let a = loja.join(format!("Icone.targetsize-{l}_altform-unplated.png"));
            png(&desenhar(l as i32, l as i32, |t| icone(t, R::new(0.0, 0.0, l as f32, l as f32), l)), &a);
            partes.push((l, std::fs::read(&a).unwrap()));
            if [20, 40, 64, 128].contains(&l) { std::fs::remove_file(&a).unwrap(); } else { std::fs::copy(&a, loja.join(format!("Icone.targetsize-{l}.png"))).unwrap(); }
        }
        let mut ico = vec![0, 0, 1, 0, partes.len() as u8, 0];
        let mut onde = 6 + 16 * partes.len() as u32;
        for (l, b) in &partes {
            let l = if *l == 256 { 0 } else { *l as u8 };
            ico.extend([l, l, 0, 0, 1, 0, 32, 0]);
            ico.extend((b.len() as u32).to_le_bytes());
            ico.extend(onde.to_le_bytes());
            onde += b.len() as u32;
        }
        for (_, b) in partes { ico.extend(b); }
        std::fs::write(raiz.join("loja").join("prisma.ico"), ico).unwrap();
        // O nome, a largura, a altura e quanto o símbolo ocupa da altura.
        for (nome, w, h, k) in [("Icone", 44, 44, 1.0), ("Bloco150", 150, 150, 0.56), ("Logo", 50, 50, 1.0), ("Largo", 310, 150, 0.56)] {
            for e in [100, 200] {
                let (w, h) = ((w * e / 100) as f32, (h * e / 100) as f32);
                let l = h * k;
                png(&desenhar(w as i32, h as i32, |t| icone(t, R::new((w - l) / 2.0, (h - l) / 2.0, l, l), l as u32)), &loja.join(format!("{nome}.scale-{e}.png")));
            }
        }
        png(&desenhar(300, 300, |t| icone(t, R::new(0.0, 0.0, 300.0, 300.0), 300)), &raiz.join("loja").join("logo-da-pagina-300.png"));
    }
}
