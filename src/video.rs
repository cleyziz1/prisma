//! A imagem do vídeo que está tocando, para quando o site não envia uma capa e o Windows só tem o ícone do
//! navegador. Olha a janela que tem o título do vídeo e acha a parte dela que está em movimento.
//! As imagens ficam só na memória: nada é gravado nem enviado.
use crate::desenho::{Cor, Imagem};
use crate::{midia, nitidez};
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Win32::System::Threading::*;
use windows::core::{BOOL, PWSTR};

const LADO: usize = 24; // tamanho, em pixels, de cada pedaço comparado
const PONTOS: usize = 4; // pontos olhados por lado em cada pedaço
const SAIDA: usize = 352;

#[derive(Clone)]
pub struct Quadro { pub titulo: String, pub img: Arc<Imagem>, pub cor: Cor }

/// 0 parado, 1 devagar (só a barra mostra), 2 fluido (painel ou ilha abertos).
static RITMO: AtomicU8 = AtomicU8::new(0);
static TITULO: Mutex<(String, String)> = Mutex::new((String::new(), String::new())); // título e programa
static QUADRO: Mutex<Option<Quadro>> = Mutex::new(None);
static LINHA: OnceLock<std::thread::Thread> = OnceLock::new();

pub fn pedir(titulo: &str, app: &str, ritmo: u8) {
    if ritmo > 0 {
        let mut t = TITULO.lock().unwrap();
        if t.0 != titulo || t.1 != app { *t = (titulo.into(), app.into()); *QUADRO.lock().unwrap() = None; }
    }
    if RITMO.swap(ritmo, Relaxed) < ritmo { LINHA.get_or_init(|| std::thread::spawn(laco).thread().clone()).unpark(); }
}
pub fn quadro(titulo: &str) -> Option<Quadro> { QUADRO.lock().unwrap().clone().filter(|q| q.titulo == titulo) }
pub fn esquecer() { RITMO.store(0, Relaxed); *QUADRO.lock().unwrap() = None; }

fn laco() {
    let (mut r, mut de, mut cor, mut sem) = (Rastro::default(), (String::new(), 0isize), None, 0u32);
    loop {
        let ritmo = RITMO.load(Relaxed);
        if ritmo == 0 { std::thread::park(); continue; }
        let (titulo, app) = TITULO.lock().unwrap().clone();
        let (h, certa) = janela_com(&titulo, &app);
        if (&titulo, h.0 as isize) != (&de.0, de.1) {
            if titulo != de.0 { cor = None; }
            (r, de, sem) = (Rastro { exigente: !certa, ..Default::default() }, (titulo.clone(), h.0 as isize), 0);
        }
        if let Some(i) = fotografar(h) {
            r.passo(&i);
            if let Some(q) = r.recorte(&i) {
                sem = 0;
                let c = *cor.get_or_insert_with(|| midia::cor_da_capa(&q));
                if TITULO.lock().unwrap().0 == titulo && RITMO.load(Relaxed) > 0 { *QUADRO.lock().unwrap() = Some(Quadro { titulo, img: Arc::new(q), cor: c }); }
            } else { sem += 1; }
        }
        // Enquanto procura olha mais vezes; se não achar em alguns segundos, desiste de insistir.
        let ms = if h.is_invalid() || sem > 40 { 2000 } else if r.area.is_none() { 200 } else if ritmo == 2 { 160 } else { 1500 };
        std::thread::park_timeout(Duration::from_millis(ms));
    }
}

/// Se a janela é do programa que está tocando. O Firefox usa um código no lugar do nome.
fn mesmo_programa(h: HWND, app: &str) -> bool {
    unsafe {
        let (mut pid, mut b, mut n) = (0, [0u16; 520], 520u32);
        GetWindowThreadProcessId(h, Some(&mut pid));
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return false };
        let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok();
        let _ = CloseHandle(p);
        let exe = String::from_utf16_lossy(&b[..n as usize]).to_lowercase();
        let nome = exe.rsplit('\\').next().unwrap_or("").trim_end_matches(".exe");
        ok && nome.len() >= 3 && (app.contains(nome) || nome == "firefox" && app.starts_with("308046b0"))
    }
}

/// A maior janela aberta com esse título, e se o título bate. Alguns sites dão outro nome à aba: aí vale a
/// janela da frente do mesmo programa, com mais exigência sobre o que conta como vídeo.
fn janela_com(titulo: &str, app: &str) -> (HWND, bool) {
    struct Busca { titulo: String, app: String, melhor: (i64, HWND), outra: HWND }
    unsafe extern "system" fn ver(h: HWND, l: LPARAM) -> BOOL {
        unsafe {
            let b = &mut *(l.0 as *mut Busca);
            if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() { return true.into(); }
            let mut t = [0u16; 512];
            let n = GetWindowTextW(h, &mut t) as usize;
            let mut r = RECT::default();
            if n == 0 { return true.into(); }
            // As janelas vêm da mais recente para a mais antiga.
            if b.outra.is_invalid() && mesmo_programa(h, &b.app) { b.outra = h; }
            if String::from_utf16_lossy(&t[..n]).contains(&b.titulo) && GetClientRect(h, &mut r).is_ok() {
                let a = r.right as i64 * r.bottom as i64;
                if a > b.melhor.0 { b.melhor = (a, h); }
            }
            true.into()
        }
    }
    let mut b = Busca { titulo: titulo.trim().chars().take(120).collect(), app: app.into(), melhor: (0, HWND::default()), outra: HWND::default() };
    if b.titulo.chars().count() >= 3 { unsafe { let _ = EnumWindows(Some(ver), LPARAM(&mut b as *mut _ as isize)); } }
    if b.melhor.1.is_invalid() { (b.outra, false) } else { (b.melhor.1, true) }
}

fn fotografar(h: HWND) -> Option<Imagem> {
    unsafe {
        let mut r = RECT::default();
        if h.is_invalid() || IsHungAppWindow(h).as_bool() || GetClientRect(h, &mut r).is_err() { return None; }
        let (w, a) = (r.right, r.bottom);
        if !(200..=8000).contains(&w) || !(120..=8000).contains(&a) { return None; }
        let tela = GetDC(None);
        let dc = CreateCompatibleDC(Some(tela));
        let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -a, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut p = std::ptr::null_mut();
        let mut img = None;
        if let Ok(b) = CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut p, None, 0) {
            let velho = SelectObject(dc, b.into());
            // 1: só o conteúdo da janela; 2: inclui o que a placa de vídeo desenhou.
            if PrintWindow(h, dc, PRINT_WINDOW_FLAGS(1 | 2)).as_bool() {
                let _ = GdiFlush();
                img = Some(Imagem { w: w as u32, h: a as u32, px: std::slice::from_raw_parts(p as *const u8, (w * a * 4) as usize).to_vec() });
            }
            SelectObject(dc, velho);
            let _ = DeleteObject(b.into());
        }
        let _ = DeleteDC(dc);
        ReleaseDC(None, tela);
        img
    }
}

/// Acompanha quais pedaços da janela mudam sem parar: um vídeo muda sempre; rolar a página, só por um instante.
#[derive(Default)]
struct Rastro { tam: (usize, usize), antes: Vec<u8>, muda: Vec<f32>, area: Option<[usize; 4]>, outra: u32, exigente: bool }
impl Rastro {
    fn passo(&mut self, i: &Imagem) {
        let (w, h) = (i.w as usize, i.h as usize);
        let (c, l) = (w / LADO, h / LADO);
        let mut agora = Vec::with_capacity(c * l * PONTOS * PONTOS);
        for y in 0..l { for x in 0..c { for p in 0..PONTOS * PONTOS {
            let q = ((y * LADO + 3 + p / PONTOS * 6) * w + x * LADO + 3 + p % PONTOS * 6) * 4;
            agora.push(((i.px[q] as u32 + 2 * i.px[q + 1] as u32 + i.px[q + 2] as u32) / 4) as u8);
        } } }
        if self.tam != (w, h) { *self = Rastro { tam: (w, h), antes: agora, muda: vec![0.0; c * l], exigente: self.exigente, ..Default::default() }; return; }
        for (k, m) in self.muda.iter_mut().enumerate() {
            let f = k * PONTOS * PONTOS..(k + 1) * PONTOS * PONTOS;
            let mudou = self.antes[f.clone()].iter().zip(&agora[f]).any(|(a, b)| a.abs_diff(*b) > 5);
            *m += (if mudou { 1.0 } else { 0.0 } - *m) * 0.3;
        }
        self.antes = agora;
        let nova = self.maior(c, l);
        self.area = match (self.area, nova) {
            (None, n) => n,
            (a, None) => a,
            (Some(a), Some(n)) => {
                let cruza = a[0] < n[2] && n[0] < a[2] && a[1] < n[3] && n[1] < a[3];
                let t = |r: [usize; 4]| (r[2] - r[0]) * (r[3] - r[1]);
                // Uma cena parada encolhe o movimento por um tempo; só muda de lugar quando isso persiste.
                self.outra = if !cruza || t(n) * 2 < t(a) { self.outra + 1 } else { 0 };
                if self.outra > 12 { self.outra = 0; Some(n) } else if cruza { Some([a[0].min(n[0]), a[1].min(n[1]), a[2].max(n[2]), a[3].max(n[3])]) } else { Some(a) }
            }
        };
    }
    /// O maior grupo de pedaços vizinhos em movimento: [esquerda, topo, direita, base].
    fn maior(&self, c: usize, l: usize) -> Option<[usize; 4]> {
        let mut visto = vec![false; c * l];
        let mut melhor = (0, [0; 4]);
        for k in 0..c * l {
            if visto[k] || self.muda[k] < 0.5 { continue; }
            let (mut pilha, mut n, mut r) = (vec![k], 0, [c, l, 0, 0]);
            visto[k] = true;
            while let Some(p) = pilha.pop() {
                let (x, y) = (p % c, p / c);
                n += 1;
                r = [r[0].min(x), r[1].min(y), r[2].max(x + 1), r[3].max(y + 1)];
                for (v, vale) in [(p.wrapping_sub(1), x > 0), (p + 1, x + 1 < c), (p.wrapping_sub(c), y > 0), (p + c, y + 1 < l)] {
                    if vale && !visto[v] && self.muda[v] >= 0.5 { visto[v] = true; pilha.push(v); }
                }
            }
            if n > melhor.0 { melhor = (n, r); }
        }
        let (n, r) = melhor;
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        // Um anúncio pequeno, um texto piscando ou uma barra de progresso não são o vídeo.
        let (mw, mh) = if self.exigente { (14, 8) } else { (6, 4) };
        (w >= mw && h >= mh && n * 3 >= w * h).then_some(r)
    }
    /// O quadrado do meio do vídeo, já no tamanho de uma capa.
    fn recorte(&self, i: &Imagem) -> Option<Imagem> {
        let [e, t, d, b] = self.area?;
        // Os pedaços da beirada podem ter um pouco da página: ficam de fora.
        let a = [e + 1, t + 1, d - 1, b - 1].map(|v| v * LADO);
        let n = (a[2] - a[0]).min(a[3] - a[1]);
        let (x, y) = ((a[0] + a[2] - n) / 2, (a[1] + a[3] - n) / 2);
        let mut px = Vec::with_capacity(n * n * 4);
        for l in y..y + n { let de = (l * i.w as usize + x) * 4; px.extend_from_slice(&i.px[de..de + n * 4]); }
        for p in px.chunks_exact_mut(4) { p[3] = 255; }
        let q = Imagem { w: n as u32, h: n as u32, px };
        Some(if n > SAIDA { nitidez::reduzir(&q, SAIDA) } else { q })
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    /// Página parada com um "vídeo" que muda a cada quadro, em (x, y, w, h).
    fn pagina(n: u32, v: (u32, u32, u32, u32), rola: u32) -> Imagem {
        let (w, h) = (1200, 800);
        let px = (0..w * h).flat_map(|p| {
            let (x, y) = (p % w, p / w);
            if x >= v.0 && x < v.0 + v.2 && y >= v.1 && y < v.1 + v.3 { let c = ((x / 7 + y / 5 + n * 37) % 200) as u8; [c, 30, 200, 0] }
            else { let c = (((y + rola) / 9 * 31) % 255) as u8; [c, c, c, 0] }
        }).collect();
        Imagem { w, h, px }
    }
    #[test]
    fn acha_o_video() {
        let v = (240, 96, 640, 360);
        let mut r = Rastro::default();
        r.passo(&pagina(0, v, 0));
        assert!(r.recorte(&pagina(0, v, 0)).is_none());
        for n in 1..6 { r.passo(&pagina(n, v, 0)); }
        let a = r.area.unwrap().map(|x| (x * LADO) as i32);
        for (p, q) in a.into_iter().zip([240, 96, 880, 456]) { assert!((p - q).abs() <= LADO as i32, "{a:?}"); }
        let q = r.recorte(&pagina(6, v, 0)).unwrap();
        assert!(q.w == q.h && q.px.chunks(4).all(|p| p[2] > 150 && p[3] == 255));
        // Rolar um instante não faz a página inteira virar vídeo.
        r.passo(&pagina(7, v, 40));
        for n in 8..12 { r.passo(&pagina(n, v, 40)); }
        assert_eq!(r.area.unwrap().map(|x| (x * LADO) as i32), a);
    }
    #[test]
    fn ignora_o_que_nao_e_video() {
        // Parada, ou só com uma faixa fina se mexendo.
        for v in [(0, 0, 0, 0), (100, 700, 900, 30)] {
            let mut r = Rastro::default();
            for n in 0..8 { r.passo(&pagina(n, v, 0)); }
            assert!(r.area.is_none());
        }
        // Sem o título para confirmar, uma área pequena também não vale.
        for (exigente, acha) in [(false, true), (true, false)] {
            let mut r = Rastro { exigente, ..Default::default() };
            for n in 0..8 { r.passo(&pagina(n, (240, 96, 240, 144), 0)); }
            assert_eq!(r.area.is_some(), acha);
        }
    }
}
