//! Player de vídeo e visualizador de fotos, sem moldura. Roda em um processo separado da barra.
use crate::desenho::*;
use crate::vidro::decodificar;
use crate::idioma::{ingles, tr};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::{BLACK_BRUSH, GetStockObject, HBRUSH};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Power::*;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BSTR, HSTRING, Interface, Result, w};

const FOTOS: [&str; 11] = ["jpg", "jpeg", "png", "bmp", "gif", "webp", "tif", "tiff", "heic", "avif", "ico"];
const VIDEOS: [&str; 9] = ["mp4", "m4v", "mov", "mkv", "webm", "avi", "wmv", "mpg", "mpeg"];
const BRANCO: Cor = cor(0xFFFFFF, 1.0);
const BOLHA: Cor = cor(0x141416, 0.92);
const T_RITMO: usize = 2;
const WM_VIDEO: u32 = WM_APP + 1;
const WM_DIALOGO: u32 = WM_APP + 2;
const RITMOS: [f64; 5] = [1.0, 1.25, 1.5, 2.0, 0.5];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Acao { Cheia, Dialogo, Minimizar, Fechar, Toque, Voltar, Avancar, Mudo, Ritmo, Posicao, Anterior, Proxima, Menos, Mais, Ajustar, Girar, Mover, Redimensionar }

struct Foto {
    lista: Vec<PathBuf>, i: usize, giro: u8,
    ajustada: Option<ID2D1Bitmap>, inteira: Option<ID2D1Bitmap>, // a inteira só é lida ao ampliar
    w: f32, h: f32, zoom: Option<f32>, dx: f32, dy: f32,
}
struct Video { motor: IMFMediaEngine, base: HWND, legendas: Vec<(f64, f64, String)>, ritmo: usize, pronto: bool, falhou: bool }
enum Conteudo { Foto(Foto), Video(Video) }

struct Visor {
    tela: Rc<Tela>, esc: f32, sup: Superficie, c: Conteudo, titulo: String,
    x: i32, y: i32, antes: Option<RECT>, // posição antes da tela cheia
    alvos: Vec<(R, Acao)>, mouse: Option<(f32, f32)>, apertado: Option<Acao>, arraste: f32,
    pega: (POINT, RECT), moveu: bool, clique: Option<Instant>, mexeu: Instant,
    anim: HashMap<String, f32>, animando: bool, quadro: Instant, passo: f32,
}

thread_local!(static V: RefCell<Option<Visor>> = const { RefCell::new(None) });

fn extensao(p: &Path) -> String { p.extension().unwrap_or_default().to_string_lossy().to_lowercase() }
fn tempo(s: f64) -> String { let s = s.max(0.0) as u64; if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) } }
fn tela_px() -> (i32, i32) { unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) } }

/// Lê um .srt com o mesmo nome do vídeo, se existir.
fn legendas(video: &Path) -> Vec<(f64, f64, String)> {
    let Ok(b) = std::fs::read(video.with_extension("srt")) else { return vec![] };
    let s = String::from_utf8(b).unwrap_or_else(|e| e.into_bytes().iter().map(|c| *c as char).collect());
    let seg = |t: &str| -> Option<f64> {
        let t = t.trim().replace(',', ".");
        let mut p = t.split(':').rev();
        let s: f64 = p.next()?.split_whitespace().next()?.parse().ok()?;
        let m: f64 = p.next()?.parse().ok()?;
        let h: f64 = p.next().unwrap_or("0").trim_start_matches('\u{feff}').parse().ok()?;
        Some(h * 3600.0 + m * 60.0 + s)
    };
    s.replace('\r', "").split("\n\n").filter_map(|bloco| {
        let mut l = bloco.lines().skip_while(|l| !l.contains("-->"));
        let (a, b) = l.next()?.split_once("-->")?;
        let texto = l.collect::<Vec<_>>().join("\n").replace("<i>", "").replace("</i>", "").replace("<b>", "").replace("</b>", "");
        Some((seg(a)?, seg(b.trim())?, texto))
    }).collect()
}

#[windows::core::implement(IMFMediaEngineNotify)]
struct Avisos(isize);
impl IMFMediaEngineNotify_Impl for Avisos_Impl {
    fn EventNotify(&self, evento: u32, _: usize, _: u32) -> Result<()> {
        unsafe { PostMessageW(Some(HWND(self.0 as *mut _)), WM_VIDEO, WPARAM(evento as usize), LPARAM(0)) }
    }
}

fn escolher() -> Option<PathBuf> {
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let lista = |v: &[&str]| HSTRING::from(v.iter().map(|e| format!("*.{e}")).collect::<Vec<_>>().join(";"));
        let (v, f) = (lista(&VIDEOS), lista(&FOTOS));
        let tudo = HSTRING::from(format!("{};{}", v.to_string_lossy(), f.to_string_lossy()));
        let p = |n: windows::core::PCWSTR, s: &HSTRING| COMDLG_FILTERSPEC { pszName: n, pszSpec: windows::core::PCWSTR(s.as_ptr()) };
        let n = ["Vídeos e fotos", "Vídeos", "Fotos"].map(|s| HSTRING::from(tr(s)));
        d.SetFileTypes(&[p(windows::core::PCWSTR(n[0].as_ptr()), &tudo), p(windows::core::PCWSTR(n[1].as_ptr()), &v), p(windows::core::PCWSTR(n[2].as_ptr()), &f)]).ok()?;
        d.Show(None).ok()?;
        let s = d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let r = s.to_string().ok();
        CoTaskMemFree(Some(s.0 as *const _));
        r.map(PathBuf::from)
    }
}

impl Visor {
    fn novo(arquivo: &Path) -> Result<Visor> {
        let esc = unsafe { GetDpiForSystem() } as f32 / 96.0;
        let tela = Rc::new(Tela::nova()?);
        let (sw, sh) = tela_px();
        let foto = FOTOS.contains(&extensao(arquivo).as_str());
        let nome = arquivo.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let (w, h) = ((800.0 * esc) as i32, (450.0 * esc) as i32);
        let estilo = WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU;
        let (sup, c) = if foto {
            let sup = Superficie::com("PrismaVisor", &nome, WS_EX_LAYERED | WS_EX_APPWINDOW, estilo, None, w, h)?;
            let mut lista: Vec<_> = arquivo.parent().and_then(|p| std::fs::read_dir(p).ok()).into_iter().flatten().flatten()
                .map(|e| e.path()).filter(|p| FOTOS.contains(&extensao(p).as_str())).collect();
            lista.sort_by_key(|p| p.to_string_lossy().to_lowercase());
            let i = lista.iter().position(|p| p == arquivo).unwrap_or_else(|| { lista.insert(0, arquivo.into()); 0 });
            (sup, Conteudo::Foto(Foto { lista, i, giro: 0, ajustada: None, inteira: None, w: 1.0, h: 1.0, zoom: None, dx: 0.0, dy: 0.0 }))
        } else {
            unsafe {
                let base = CreateWindowExW(WS_EX_APPWINDOW, w!("PrismaVideo"), &HSTRING::from(nome.as_str()), estilo, 0, 0, w, h, None, None, None, None)?;
                let _ = DwmSetWindowAttribute(base, DWMWA_WINDOW_CORNER_PREFERENCE, &DWMWCP_ROUND as *const _ as _, 4);
                let sup = Superficie::com("PrismaVisor", &nome, WS_EX_LAYERED | WS_EX_TOOLWINDOW, WS_POPUP, Some(base), w, h)?;
                MFStartup(MF_VERSION, MFSTARTUP_FULL)?;
                let mut at = None;
                MFCreateAttributes(&mut at, 3)?;
                let at = at.unwrap();
                let avisos: IMFMediaEngineNotify = Avisos(sup.hwnd.0 as isize).into();
                at.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &avisos)?;
                at.SetUINT64(&MF_MEDIA_ENGINE_PLAYBACK_HWND, base.0 as u64)?;
                at.SetUINT32(&MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, 87)?; // B8G8R8A8
                let f: IMFMediaEngineClassFactory = CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)?;
                let motor = f.CreateInstance(0, &at)?;
                motor.SetSource(&BSTR::from(arquivo.to_string_lossy().as_ref()))?;
                motor.Play()?;
                (sup, Conteudo::Video(Video { motor, base, legendas: legendas(arquivo), ritmo: 0, pronto: false, falhou: false }))
            }
        };
        let mut v = Visor {
            tela, esc, sup, c, titulo: nome, x: (sw - w) / 2, y: (sh - h) / 2, antes: None, alvos: vec![], mouse: None, apertado: None, arraste: 0.0,
            pega: Default::default(), moveu: false, clique: None, mexeu: Instant::now(), anim: Default::default(), animando: false, quadro: Instant::now(), passo: 0.24,
        };
        if foto { v.carregar(true); }
        Ok(v)
    }

    // ---------- Fotos ----------

    fn carregar(&mut self, dimensionar: bool) {
        let (sw, sh) = tela_px();
        let max = if dimensionar { ((sw as f32 * 0.7) as u32, (sh as f32 * 0.75) as u32) } else { (self.sup.w as u32, self.sup.h as u32) };
        let Conteudo::Foto(f) = &mut self.c else { return };
        (f.ajustada, f.inteira, f.zoom, f.dx, f.dy) = (None, None, None, 0.0, 0.0);
        let arq = f.lista[f.i].clone();
        self.titulo = arq.file_name().unwrap_or_default().to_string_lossy().into_owned();
        unsafe { let _ = SetWindowTextW(self.sup.hwnd, &HSTRING::from(self.titulo.as_str())); }
        let mut tam = (self.sup.w, self.sup.h);
        if let Ok((img, ow, oh)) = decodificar(&arq, max.0, max.1, f.giro) {
            f.ajustada = self.tela.bitmap(&img);
            (f.w, f.h) = (ow as f32, oh as f32);
            let min = (440.0 * self.esc) as i32;
            if dimensionar { tam = ((img.w as i32).max(min), (img.h as i32).max(min)); }
        }
        if dimensionar {
            let cx = self.x + self.sup.w / 2;
            let cy = self.y + self.sup.h / 2;
            self.geometria(RECT { left: cx - tam.0 / 2, top: cy - tam.1 / 2, right: cx + tam.0 - tam.0 / 2, bottom: cy + tam.1 - tam.1 / 2 });
        }
    }
    fn passar(&mut self, d: isize) {
        if let Conteudo::Foto(f) = &mut self.c {
            f.i = (f.i as isize + d).rem_euclid(f.lista.len() as isize) as usize;
            f.giro = 0;
        }
        self.carregar(false);
        self.anim.insert("entra".into(), 0.0);
    }
    fn zoom_ajustado(&self) -> f32 {
        let Conteudo::Foto(f) = &self.c else { return 1.0 };
        (self.sup.w as f32 / f.w).min(self.sup.h as f32 / f.h).min(1.0)
    }
    fn ampliar(&mut self, k: f32) {
        let base = self.zoom_ajustado();
        let Conteudo::Foto(f) = &mut self.c else { return };
        let velho = f.zoom.unwrap_or(base);
        let z = (velho * k).clamp(base.min(0.05), 8.0);
        f.zoom = if z <= base * 1.01 { None } else { Some(z) };
        let real = f.zoom.unwrap_or(base) / velho;
        (f.dx, f.dy) = if f.zoom.is_none() { (0.0, 0.0) } else { (f.dx * real, f.dy * real) };
        if f.zoom.is_some() && f.inteira.is_none() {
            f.inteira = decodificar(&f.lista[f.i], 4096, 4096, f.giro).ok().and_then(|(i, _, _)| self.tela.bitmap(&i));
        }
    }

    // ---------- Janela ----------

    fn geometria(&mut self, r: RECT) {
        (self.x, self.y) = (r.left, r.top);
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let _ = self.sup.redimensionar(w, h);
        if let Conteudo::Video(v) = &self.c {
            unsafe {
                let _ = SetWindowPos(v.base, None, r.left, r.top, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
                if let Ok(x) = v.motor.cast::<IMFMediaEngineEx>() { let _ = x.UpdateVideoStream(None, Some(&RECT { left: 0, top: 0, right: w, bottom: h }), None); }
            }
        }
        self.desenhar();
    }
    fn retangulo(&self) -> RECT { RECT { left: self.x, top: self.y, right: self.x + self.sup.w, bottom: self.y + self.sup.h } }
    fn principal(&self) -> HWND { if let Conteudo::Video(v) = &self.c { v.base } else { self.sup.hwnd } }

    fn tela_cheia(&mut self) {
        let (sw, sh) = tela_px();
        let alvo = match self.antes.take() {
            Some(r) => r,
            None => { self.antes = Some(self.retangulo()); RECT { left: 0, top: 0, right: sw, bottom: sh } }
        };
        if let Conteudo::Video(v) = &self.c {
            let canto = if self.antes.is_some() { DWMWCP_DONOTROUND } else { DWMWCP_ROUND };
            unsafe { let _ = DwmSetWindowAttribute(v.base, DWMWA_WINDOW_CORNER_PREFERENCE, &canto as *const _ as _, 4); }
        }
        self.geometria(alvo);
        if matches!(self.c, Conteudo::Foto(_)) { self.carregar(false); self.desenhar(); }
    }

    // ---------- Desenho ----------

    fn suave(&mut self, k: &str, alvo: f32) -> f32 {
        let v = self.anim.entry(k.into()).or_insert(alvo);
        if (*v - alvo).abs() < 0.005 * alvo.abs().max(1.0) { *v = alvo } else { *v += (alvo - *v) * self.passo; self.animando = true; }
        *v
    }
    fn botao(&mut self, r: R, g: &str, tam: f32, fundo: Cor, a: Acao) {
        let h = self.suave(&format!("h{a:?}"), if self.mouse.is_some_and(|m| r.contem(m)) { 1.0 } else { 0.0 });
        let e = self.suave(&format!("p{a:?}"), if self.apertado == Some(a) { 0.86 } else { 1.0 + 0.06 * h });
        let c = r.folga(-r.w * (1.0 - e) / 2.0);
        if fundo[3] > 0.0 { self.tela.caixa(c, c.h / 2.0, fundo); }
        if h > 0.0 { self.tela.caixa(c, c.h / 2.0, cor(0xFFFFFF, 0.16 * h)); }
        self.tela.icone(g, r, tam * e, BRANCO);
        self.alvos.push((r, a));
    }

    fn desenhar(&mut self) {
        // Pelo tempo real: em qualquer tela a animação dura o mesmo.
        let ms = if self.animando { self.quadro.elapsed().as_secs_f32() * 1000.0 } else { 8.0 };
        (self.quadro, self.passo) = (Instant::now(), 1.0 - 0.76f32.powf(ms.clamp(1.0, 60.0) / 15.6));
        self.animando = false;
        let t = self.tela.clone();
        let (w, h) = (self.sup.w as f32 / self.esc, self.sup.h as f32 / self.esc);
        let parado = match &self.c { Conteudo::Video(v) => unsafe { v.motor.IsPaused().as_bool() || v.falhou }, _ => false };
        let ativo = self.apertado.is_some() || parado || self.mexeu.elapsed() < Duration::from_millis(2400);
        let a = self.suave("controles", if ativo { 1.0 } else { 0.0 });
        let raio = if self.antes.is_some() { 0.0 } else { 8.0 };
        let tudo = R::new(0.0, 0.0, w, h);
        self.alvos.clear();
        t.comecar(&self.sup, self.esc);
        self.alvos.push((tudo, Acao::Mover));
        if self.antes.is_none() { self.alvos.push((R::new(w - 22.0, h - 22.0, 22.0, 22.0), Acao::Redimensionar)); }
        t.recortar(tudo, raio);
        if matches!(self.c, Conteudo::Foto(_)) { self.desenhar_foto(&t, tudo, a) } else { self.desenhar_video(&t, tudo, a) }
        t.soltar();
        t.terminar();
        self.sup.mostrar(self.x, self.y, 1.0);
    }

    fn cantos(&mut self, w: f32, bolha: Cor) {
        let l = if bolha[3] > 0.0 { 36.0 } else { 34.0 };
        for (k, (g, a)) in [("\u{E8BB}", Acao::Fechar), ("\u{E921}", Acao::Minimizar), ("\u{E700}", Acao::Dialogo)].into_iter().enumerate() {
            self.botao(R::new(w - 14.0 - l - (l + 9.0) * k as f32, 13.0, l, l), g, if k == 2 { 15.0 } else { 12.0 }, bolha, a);
        }
    }

    fn desenhar_foto(&mut self, t: &Tela, r: R, a: f32) {
        let base = self.zoom_ajustado();
        let entra = self.suave("entra", 1.0);
        t.caixa(r, 0.0, cor(0x111113, 1.0));
        let Conteudo::Foto(f) = &self.c else { return };
        let alvo = f.zoom.unwrap_or(base);
        let (iw, ih, i, n, dx, dy) = (f.w, f.h, f.i, f.lista.len(), f.dx, f.dy);
        let bmp = if f.zoom.is_some() { f.inteira.clone().or(f.ajustada.clone()) } else { f.ajustada.clone() };
        let z = self.suave("zoom", alvo) / self.esc;
        match bmp {
            Some(b) => {
                let (lw, lh) = (iw * z, ih * z);
                t.recortar_suave(r, 0.0, entra);
                t.imagem(&b, R::new((r.w - lw) / 2.0 + dx / self.esc, (r.h - lh) / 2.0 + dy / self.esc, lw, lh));
                t.soltar();
            }
            None => t.texto("Não consegui abrir esta foto", r, Fonte::Forte, 15.0, Lado::Centro, cor(0xFFFFFF, 0.7)),
        }
        if a < 0.01 { return; }
        t.recortar_suave(r, 0.0, a);
        self.cantos(r.w, BOLHA);
        if n > 1 {
            self.botao(R::new(14.0, r.h / 2.0 - 21.0, 42.0, 42.0), "\u{E76B}", 14.0, BOLHA, Acao::Anterior);
            self.botao(R::new(r.w - 56.0, r.h / 2.0 - 21.0, 42.0, 42.0), "\u{E76C}", 14.0, BOLHA, Acao::Proxima);
        }
        let c = R::new(r.w / 2.0 - 160.0, r.h - 62.0, 320.0, 44.0);
        t.caixa(c, 22.0, BOLHA);
        t.texto(&format!("{} / {n}", i + 1), R::new(c.x + 8.0, c.y, 62.0, 44.0), Fonte::Forte, 13.0, Lado::Centro, BRANCO);
        t.caixa(R::new(c.x + 72.0, c.y + 12.0, 1.0, 20.0), 0.0, cor(0xFFFFFF, 0.2));
        self.botao(R::new(c.x + 80.0, c.y + 5.0, 34.0, 34.0), "\u{E71F}", 16.0, cor(0, 0.0), Acao::Menos);
        t.texto(&format!("{} %", (alvo * 100.0).round()), R::new(c.x + 114.0, c.y, 58.0, 44.0), Fonte::Forte, 13.0, Lado::Centro, BRANCO);
        self.botao(R::new(c.x + 172.0, c.y + 5.0, 34.0, 34.0), "\u{E8A3}", 16.0, cor(0, 0.0), Acao::Mais);
        t.caixa(R::new(c.x + 215.0, c.y + 12.0, 1.0, 20.0), 0.0, cor(0xFFFFFF, 0.2));
        self.botao(R::new(c.x + 224.0, c.y + 5.0, 34.0, 34.0), if self.antes.is_some() { "\u{E73F}" } else { "\u{E740}" }, 15.0, cor(0, 0.0), Acao::Cheia);
        self.botao(R::new(c.x + 268.0, c.y + 5.0, 34.0, 34.0), "\u{E7AD}", 15.0, cor(0, 0.0), Acao::Girar);
        t.soltar();
    }

    fn desenhar_video(&mut self, t: &Tela, r: R, a: f32) {
        // Quase invisível, mas suficiente para a janela receber o mouse.
        t.caixa(r, 0.0, cor(0, 0.008));
        let Conteudo::Video(v) = &self.c else { return };
        let (pos, dur, pausado, vol, mudo) = unsafe { (v.motor.GetCurrentTime(), v.motor.GetDuration(), v.motor.IsPaused().as_bool(), v.motor.GetVolume(), v.motor.GetMuted().as_bool()) };
        let dur = if dur.is_finite() { dur } else { 0.0 };
        let (falhou, ritmo) = (v.falhou, RITMOS[v.ritmo]);
        let legenda = v.legendas.iter().find(|l| pos >= l.0 && pos <= l.1).map(|l| l.2.clone());
        if a > 0.01 {
            t.recortar_suave(r, 0.0, a);
            t.fundir(R::new(0.0, 0.0, r.w, 90.0), cor(0, 0.55), cor(0, 0.0));
            t.fundir(R::new(0.0, r.h - 170.0, r.w, 170.0), cor(0, 0.0), cor(0, 0.72));
            t.soltar();
        }
        if let Some(l) = legenda {
            for (k, linha) in l.lines().rev().enumerate() {
                let y = r.h - 48.0 - 82.0 * a - 28.0 * k as f32;
                for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (1.5, 1.5)] { t.texto(linha, R::new(20.0 + dx, y + dy, r.w - 40.0, 28.0), Fonte::Forte, 19.0, Lado::Centro, cor(0, 0.75)); }
                t.texto(linha, R::new(20.0, y, r.w - 40.0, 28.0), Fonte::Forte, 19.0, Lado::Centro, BRANCO);
            }
        }
        if falhou { t.texto("Não consegui reproduzir este vídeo", r, Fonte::Forte, 16.0, Lado::Centro, BRANCO); }
        if a < 0.01 { return; }
        t.recortar_suave(r, 0.0, a);
        let nada = cor(0, 0.0);
        self.botao(R::new(14.0, 13.0, 34.0, 34.0), if self.antes.is_some() { "\u{E73F}" } else { "\u{E740}" }, 15.0, nada, Acao::Cheia);
        self.cantos(r.w, nada);
        if !falhou {
            let (cx, cy, meio) = (r.w / 2.0, r.h / 2.0, cor(0x141416, 0.55)); // visível também em cena clara
            self.botao(R::new(cx - 30.0, cy - 30.0, 60.0, 60.0), if pausado { "\u{F5B0}" } else { "\u{F8AE}" }, 30.0, meio, Acao::Toque);
            self.botao(R::new(cx - 112.0, cy - 23.0, 46.0, 46.0), "\u{ED3C}", 23.0, meio, Acao::Voltar);
            self.botao(R::new(cx + 66.0, cy - 23.0, 46.0, 46.0), "\u{ED3D}", 23.0, meio, Acao::Avancar);
        }
        let y = r.h - 88.0;
        t.texto(&self.titulo, R::new(26.0, y, r.w - 220.0, 30.0), Fonte::Forte, 16.0, Lado::Esq, BRANCO);
        t.texto(&format!("{}%", if mudo { 0.0 } else { (vol * 100.0).round() }), R::new(r.w - 172.0, y, 42.0, 30.0), Fonte::Forte, 12.0, Lado::Dir, cor(0xFFFFFF, 0.8));
        self.botao(R::new(r.w - 126.0, y - 2.0, 34.0, 34.0), if mudo { "\u{E74F}" } else { "\u{E767}" }, 16.0, nada, Acao::Mudo);
        self.botao(R::new(r.w - 82.0, y - 2.0, 60.0, 34.0), "", 1.0, nada, Acao::Ritmo);
        t.texto(&format!("{}x", ritmo.to_string().replace('.', if ingles() { "." } else { "," })), R::new(r.w - 82.0, y - 2.0, 60.0, 34.0), Fonte::Forte, 13.5, Lado::Centro, BRANCO);
        let f = if self.apertado == Some(Acao::Posicao) { self.arraste } else if dur > 0.0 { (pos / dur) as f32 } else { 0.0 };
        let tr = R::new(26.0, r.h - 48.0, r.w - 52.0, 4.0);
        t.caixa(tr, 2.0, cor(0xFFFFFF, 0.35));
        t.caixa(R::new(tr.x, tr.y, tr.w * f, 4.0), 2.0, BRANCO);
        t.caixa(R::new(tr.x + tr.w * f - 7.0, tr.y - 5.0, 14.0, 14.0), 7.0, BRANCO);
        self.alvos.push((R::new(tr.x, tr.y - 10.0, tr.w, 24.0), Acao::Posicao));
        let l = R::new(26.0, r.h - 36.0, r.w - 52.0, 20.0);
        t.texto(&tempo(f as f64 * dur), l, Fonte::Forte, 12.0, Lado::Esq, BRANCO);
        t.texto(&tempo(dur), l, Fonte::Forte, 12.0, Lado::Dir, BRANCO);
        t.soltar();
    }

    // ---------- Ações ----------

    fn saltar(&self, d: f64) {
        if let Conteudo::Video(v) = &self.c {
            unsafe {
                let dur = v.motor.GetDuration();
                if dur.is_finite() { let _ = v.motor.SetCurrentTime((v.motor.GetCurrentTime() + d).clamp(0.0, dur)); }
            }
        }
    }
    fn volume(&self, d: f64) {
        if let Conteudo::Video(v) = &self.c {
            unsafe { let _ = v.motor.SetMuted(false); let _ = v.motor.SetVolume((v.motor.GetVolume() + d).clamp(0.0, 1.0)); }
        }
    }
    fn executar(&mut self, a: Acao) {
        match a {
            Acao::Cheia => self.tela_cheia(),
            Acao::Dialogo => unsafe { let _ = PostMessageW(Some(self.sup.hwnd), WM_DIALOGO, WPARAM(0), LPARAM(0)); },
            Acao::Minimizar => unsafe { let _ = PostMessageW(Some(self.principal()), WM_SYSCOMMAND, WPARAM(SC_MINIMIZE as usize), LPARAM(0)); },
            Acao::Fechar => unsafe { let _ = PostMessageW(Some(self.sup.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)); },
            Acao::Toque => {
                if let Conteudo::Video(v) = &self.c {
                    unsafe {
                        if v.motor.IsEnded().as_bool() { let _ = v.motor.SetCurrentTime(0.0); let _ = v.motor.Play(); }
                        else if v.motor.IsPaused().as_bool() { let _ = v.motor.Play(); } else { let _ = v.motor.Pause(); }
                    }
                }
            }
            Acao::Voltar => self.saltar(-10.0),
            Acao::Avancar => self.saltar(30.0),
            Acao::Mudo => if let Conteudo::Video(v) = &self.c { unsafe { let m = v.motor.GetMuted().as_bool(); let _ = v.motor.SetMuted(!m); } },
            Acao::Ritmo => if let Conteudo::Video(v) = &mut self.c { v.ritmo = (v.ritmo + 1) % RITMOS.len(); unsafe { let _ = v.motor.SetPlaybackRate(RITMOS[v.ritmo]); } },
            Acao::Posicao => if let Conteudo::Video(v) = &self.c { unsafe { let d = v.motor.GetDuration(); if d.is_finite() { let _ = v.motor.SetCurrentTime(d * self.arraste as f64); } } },
            Acao::Anterior => self.passar(-1),
            Acao::Proxima => self.passar(1),
            Acao::Menos => self.ampliar(0.8),
            Acao::Mais => self.ampliar(1.25),
            Acao::Ajustar => if let Conteudo::Foto(f) = &mut self.c { (f.zoom, f.dx, f.dy) = (None, 0.0, 0.0); },
            Acao::Girar => { if let Conteudo::Foto(f) = &mut self.c { f.giro = (f.giro + 1) % 4; } self.carregar(false); self.anim.remove("zoom"); }
            Acao::Mover | Acao::Redimensionar => {}
        }
        self.mexeu = Instant::now();
        self.desenhar();
    }

    fn tecla(&mut self, k: VIRTUAL_KEY) {
        let foto = matches!(self.c, Conteudo::Foto(_));
        match k {
            VK_ESCAPE => self.executar(if self.antes.is_some() { Acao::Cheia } else { Acao::Fechar }),
            VK_F | VK_F11 => self.executar(Acao::Cheia),
            VK_O => self.executar(Acao::Dialogo),
            VK_LEFT if foto => self.executar(Acao::Anterior),
            VK_RIGHT | VK_SPACE if foto => self.executar(Acao::Proxima),
            VK_R if foto => self.executar(Acao::Girar),
            VK_0 | VK_NUMPAD0 if foto => self.executar(Acao::Ajustar),
            VK_ADD | VK_OEM_PLUS if foto => self.executar(Acao::Mais),
            VK_SUBTRACT | VK_OEM_MINUS if foto => self.executar(Acao::Menos),
            VK_SPACE | VK_K => self.executar(Acao::Toque),
            VK_LEFT => { self.saltar(-5.0); self.desenhar() }
            VK_RIGHT => { self.saltar(5.0); self.desenhar() }
            VK_UP => { self.volume(0.05); self.desenhar() }
            VK_DOWN => { self.volume(-0.05); self.desenhar() }
            VK_M => self.executar(Acao::Mudo),
            _ => {}
        }
    }

    fn mexer(&mut self, x: f32, y: f32) {
        if self.mouse != Some((x, y)) { self.mexeu = Instant::now(); }
        self.mouse = Some((x, y));
        let mut p = POINT::default();
        unsafe { let _ = GetCursorPos(&mut p); }
        let (dx, dy) = (p.x - self.pega.0.x, p.y - self.pega.0.y);
        let r = self.pega.1;
        match self.apertado {
            Some(Acao::Posicao) => if let Some((b, _)) = self.alvos.iter().find(|(_, a)| *a == Acao::Posicao) { self.arraste = ((x - b.x) / b.w).clamp(0.0, 1.0); },
            Some(Acao::Mover) if self.moveu || dx.abs() + dy.abs() > 5 => {
                self.moveu = true;
                let ampliada = matches!(&self.c, Conteudo::Foto(f) if f.zoom.is_some());
                if ampliada {
                    if let Conteudo::Foto(f) = &mut self.c { f.dx += dx as f32; f.dy += dy as f32; }
                    self.pega.0 = p;
                } else if self.antes.is_none() {
                    return self.geometria(RECT { left: r.left + dx, top: r.top + dy, right: r.right + dx, bottom: r.bottom + dy });
                }
            }
            Some(Acao::Redimensionar) => {
                let (w, h) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
                let k = ((w + dx as f32) / w).max((h + dy as f32) / h).max(440.0 * self.esc / w.min(h * 1.6)).min(4.0);
                return self.geometria(RECT { right: r.left + (w * k) as i32, bottom: r.top + (h * k) as i32, ..r });
            }
            _ => {}
        }
        self.desenhar();
    }

    fn mensagem(&mut self, h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> bool {
        let (x, y) = ((lp.0 & 0xFFFF) as i16 as f32 / self.esc, ((lp.0 >> 16) & 0xFFFF) as i16 as f32 / self.esc);
        match msg {
            WM_KEYDOWN => self.tecla(VIRTUAL_KEY(wp.0 as u16)),
            WM_TIMER => {
                // Só redesenha se há algo na tela: controles, legenda ou uma animação.
                let visivel = self.anim.get("controles").is_some_and(|a| *a > 0.0);
                let legenda = matches!(&self.c, Conteudo::Video(v) if !v.legendas.is_empty());
                if visivel || legenda { self.desenhar(); }
                if let Conteudo::Video(v) = &self.c {
                    // Não deixa a tela apagar no meio do vídeo.
                    let toca = unsafe { !v.motor.IsPaused().as_bool() };
                    unsafe { SetThreadExecutionState(if toca { ES_CONTINUOUS | ES_DISPLAY_REQUIRED } else { ES_CONTINUOUS }); }
                }
            }
            WM_VIDEO => {
                let Conteudo::Video(v) = &mut self.c else { return true };
                let e = wp.0 as i32;
                if e == MF_MEDIA_ENGINE_EVENT_ERROR.0 as i32 { v.falhou = true; }
                if e == MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA.0 as i32 && !v.pronto {
                    v.pronto = true;
                    let (mut vw, mut vh) = (0, 0);
                    unsafe { let _ = v.motor.GetNativeVideoSize(Some(&mut vw), Some(&mut vh)); }
                    if vw > 0 && vh > 0 {
                        let (sw, sh) = tela_px();
                        let k = (sw as f32 * 0.62 / vw as f32).min(sh as f32 * 0.72 / vh as f32);
                        let (w, h) = ((vw as f32 * k) as i32, (vh as f32 * k) as i32);
                        let (x, y) = ((sw - w) / 2, (sh - h) / 2);
                        self.geometria(RECT { left: x, top: y, right: x + w, bottom: y + h });
                    }
                }
                self.desenhar();
            }
            _ if h != self.sup.hwnd => return false,
            WM_MOUSEMOVE => {
                if self.mouse.is_none() {
                    let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                    unsafe { let _ = TrackMouseEvent(&mut t); }
                }
                self.mexer(x, y);
            }
            WM_MOUSELEAVE => { self.mouse = None; self.mexeu -= Duration::from_millis(1900); self.desenhar(); }
            WM_LBUTTONDOWN => {
                self.apertado = self.alvos.iter().rev().find(|(r, _)| r.contem((x, y))).map(|a| a.1);
                self.moveu = false;
                unsafe { let _ = GetCursorPos(&mut self.pega.0); SetCapture(h); }
                self.pega.1 = self.retangulo();
                self.mexer(x, y);
            }
            WM_LBUTTONUP => {
                unsafe { let _ = ReleaseCapture(); }
                let Some(a) = self.apertado.take() else { return true };
                if a == Acao::Mover {
                    if !self.moveu {
                        // Dois cliques: tela cheia. Um clique no vídeo: pausa ou toca.
                        if self.clique.take().is_some_and(|c| c.elapsed() < Duration::from_millis(350)) {
                            if matches!(self.c, Conteudo::Video(_)) { self.executar(Acao::Toque); }
                            return { self.executar(Acao::Cheia); true };
                        }
                        self.clique = Some(Instant::now());
                        self.executar(Acao::Toque);
                    }
                } else if a == Acao::Redimensionar {
                    if matches!(self.c, Conteudo::Foto(_)) { self.carregar(false); }
                    self.desenhar();
                } else if a == Acao::Posicao || self.alvos.iter().rev().find(|(r, _)| r.contem((x, y))).is_some_and(|b| b.1 == a) {
                    self.executar(a);
                } else { self.desenhar(); }
            }
            WM_MOUSEWHEEL => {
                let d = (wp.0 >> 16) as i16 as f32 / 120.0;
                self.mexeu = Instant::now();
                if matches!(self.c, Conteudo::Foto(_)) { self.ampliar(1.15f32.powf(d)); } else { self.volume(0.05 * d as f64); }
                self.desenhar();
            }
            _ => return false,
        }
        true
    }
}

unsafe extern "system" fn janela(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_CLOSE { unsafe { PostQuitMessage(0) }; return LRESULT(0); }
    if msg == WM_DIALOGO {
        // Fora do empréstimo do estado: a caixa de diálogo processa mensagens enquanto está aberta.
        if let (Some(p), Ok(exe)) = (escolher(), std::env::current_exe()) && std::process::Command::new(exe).arg(p).spawn().is_ok() { unsafe { PostQuitMessage(0) }; }
        return LRESULT(0);
    }
    let tratou = V.with(|v| v.try_borrow_mut().is_ok_and(|mut v| v.as_mut().is_some_and(|v| v.mensagem(h, msg, wp, lp))));
    if tratou { LRESULT(0) } else { unsafe { DefWindowProcW(h, msg, wp, lp) } }
}

/// Abre um arquivo, ou pergunta qual abrir.
pub fn abrir(arquivo: Option<PathBuf>) -> Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let Some(arquivo) = arquivo.or_else(escolher) else { return Ok(()) };
        for (nome, fundo) in [(w!("PrismaVisor"), HBRUSH::default()), (w!("PrismaVideo"), HBRUSH(GetStockObject(BLACK_BRUSH).0))] {
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(janela), lpszClassName: nome, hCursor: LoadCursorW(None, IDC_ARROW)?, hbrBackground: fundo, ..Default::default() });
        }
        let v = Visor::novo(&arquivo)?;
        let (sup, base, r) = (v.sup.hwnd, v.principal(), v.retangulo());
        V.with(|x| {
            let mut x = x.borrow_mut();
            *x = Some(v);
            x.as_mut().unwrap().geometria(r);
        });
        if base != sup { let _ = ShowWindow(base, SW_SHOWNOACTIVATE); }
        let _ = ShowWindow(sup, SW_SHOW);
        let _ = SetForegroundWindow(sup);
        SetTimer(Some(sup), T_RITMO, 100, None);
        let mut m = MSG::default();
        let anima = || V.with(|x| x.try_borrow().is_ok_and(|x| x.as_ref().is_some_and(|v| v.animando)));
        'fim: loop {
            if !anima() {
                if !GetMessageW(&mut m, None, 0, 0).as_bool() { break; }
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
                continue;
            }
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                if m.message == WM_QUIT { break 'fim; }
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
            // Espera a tela. Uma foto grande custa caro: uns 90 quadros por segundo bastam.
            let q = Instant::now();
            while q.elapsed() < Duration::from_millis(7) { if DwmFlush().is_err() || q.elapsed() < Duration::from_millis(1) { std::thread::sleep(Duration::from_millis(7)); } }
            V.with(|x| if let Ok(mut x) = x.try_borrow_mut() && let Some(v) = x.as_mut() && v.animando { v.desenhar(); });
        }
        // Libera tudo antes do fim da thread.
        let v = V.with(|x| x.borrow_mut().take());
        if let Some(Visor { c: Conteudo::Video(v), .. }) = &v { let _ = v.motor.Shutdown(); }
        drop(v);
    }
    Ok(())
}
