//! Bandeja própria: os ícones que os programas deixam ao lado do relógio, sem a barra do Windows.
//! Uma janela oculta recebe os pedidos deles (o Windows manda para a primeira "Shell_TrayWnd"), anota
//! cada um e repassa ao Windows, que continua com a bandeja dele em ordem para quando o Prisma fechar.
use super::*;
use desenho::Imagem;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering::Relaxed};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::UI::Accessibility::*;

pub struct Item { pub dono: isize, pub id: u32, guid: Option<[u8; 16]>, volta: u32, versao: u32, pub dica: String, oculto: bool, icone: Option<Arc<Imagem>>, serie: u32 }
pub static LISTA: Mutex<Vec<Item>> = Mutex::new(vec![]);
static BARRA: AtomicIsize = AtomicIsize::new(0);
static SERIE: AtomicU32 = AtomicU32::new(0);
pub const WM_BANDEJA: u32 = WM_APP + 21;

/// O que interessa de um pedido. Os números seguem o formato de 32 bits que o Windows usa entre processos.
struct Pedido { o_que: u32, dono: isize, id: u32, usa: u32, volta: u32, icone: isize, dica: String, oculto: Option<bool>, versao: u32, guid: Option<[u8; 16]> }
fn ler_pedido(b: &[u8]) -> Option<Pedido> {
    let n = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()));
    if n(0)? != 0x3475_3423 { return None; }
    let usa = n(20)?;
    let dica: Vec<u16> = b.get(32..288).unwrap_or_default().as_chunks::<2>().0.iter().map(|x| u16::from_le_bytes(*x)).take_while(|c| *c != 0).collect();
    Some(Pedido {
        o_que: n(4)?, dono: n(12)? as i32 as isize, id: n(16)?, usa, volta: n(24)?, icone: n(28)? as i32 as isize, dica: String::from_utf16_lossy(&dica),
        oculto: (usa & 8 != 0 && n(292).unwrap_or(0) & 1 != 0).then(|| n(288).unwrap_or(0) & 1 != 0),
        versao: n(808).unwrap_or(0), guid: (usa & 0x20 != 0).then(|| b.get(944..960).and_then(|g| g.try_into().ok())).flatten(),
    })
}
/// Só mensagens próprias de programas: as do sistema (fechar, comando...) nunca são enviadas em nome de um ícone.
fn aceita(volta: u32) -> bool { (WM_USER..=0xFFFF).contains(&volta) }
/// O processo dono da janela; 0 se ela não existe mais.
fn processo(h: isize) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(HWND(h as *mut _), Some(&mut pid)); }
    pid
}
/// Aplica o pedido à lista; devolve se ele valeu.
fn anotar(v: &mut Vec<Item>, p: Pedido, imagem: impl Fn(isize) -> Option<Imagem>) -> bool {
    let i = v.iter().position(|x| if p.guid.is_some() { x.guid == p.guid } else { x.dono == p.dono && x.id == p.id });
    // Um ícone com GUID não passa para outro programa enquanto o dono dele estiver aberto.
    if let Some(x) = i.map(|i| &v[i]) && x.dono != p.dono && ![0, processo(p.dono)].contains(&processo(x.dono)) { return false; }
    match p.o_que {
        0 | 1 => {
            let i = i.unwrap_or_else(|| { v.push(Item { dono: p.dono, id: p.id, guid: p.guid, volta: 0, versao: 0, dica: String::new(), oculto: false, icone: None, serie: 0 }); v.len() - 1 });
            let x = &mut v[i];
            (x.dono, x.id) = (p.dono, p.id);
            if p.usa & 1 != 0 && aceita(p.volta) { x.volta = p.volta; }
            if p.usa & 2 != 0 { x.icone = imagem(p.icone).map(Arc::new); x.serie = SERIE.fetch_add(1, Relaxed) + 1; }
            if p.usa & 4 != 0 { x.dica = p.dica.trim().into(); }
            if let Some(o) = p.oculto { x.oculto = o; }
            true
        }
        2 => { if let Some(i) = i { v.remove(i); } i.is_some() }
        4 => { if let Some(i) = i { v[i].versao = p.versao; } i.is_some() }
        _ => false,
    }
}

/// Desenha o ícone em preto e em branco: a diferença entre os dois é a transparência, com ou sem canal alfa.
pub fn imagem_do_icone(h: isize) -> Option<Imagem> {
    unsafe {
        let h = HICON(h as *mut _);
        let mut inf = ICONINFO::default();
        GetIconInfo(h, &mut inf).ok()?;
        let mut b = BITMAP::default();
        let (qual, dobro) = if inf.hbmColor.is_invalid() { (inf.hbmMask, 2) } else { (inf.hbmColor, 1) };
        GetObjectW(qual.into(), size_of::<BITMAP>() as i32, Some(&mut b as *mut _ as _));
        let _ = DeleteObject(inf.hbmColor.into());
        let _ = DeleteObject(inf.hbmMask.into());
        let (w, a) = (b.bmWidth, b.bmHeight / dobro);
        if !(1..=256).contains(&w) || !(1..=256).contains(&a) { return None; }
        let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -a, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let dc = CreateCompatibleDC(None);
        let mut bits = std::ptr::null_mut();
        let Ok(bmp) = CreateDIBSection(None, &bi, DIB_RGB_COLORS, &mut bits, None, 0) else { let _ = DeleteDC(dc); return None };
        let velho = SelectObject(dc, bmp.into());
        let n = (w * a * 4) as usize;
        let em = |fundo: u8| {
            std::ptr::write_bytes(bits as *mut u8, fundo, n);
            let _ = DrawIconEx(dc, 0, 0, h, w, a, 0, None, DI_NORMAL);
            let _ = GdiFlush();
            std::slice::from_raw_parts(bits as *const u8, n).to_vec()
        };
        let (mut px, claro) = (em(0), em(255));
        SelectObject(dc, velho);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dc);
        for (p, c) in px.as_chunks_mut::<4>().0.iter_mut().zip(claro.as_chunks::<4>().0) {
            let alfa = 255 - (0..3).map(|i| c[i].saturating_sub(p[i])).max().unwrap_or(0);
            for x in &mut p[..3] { *x = (*x).min(alfa); }
            p[3] = alfa;
        }
        Some(Imagem { w: w as u32, h: a as u32, px })
    }
}

/// A barra do Windows de verdade, e não a janela daqui.
fn verdadeira() -> Option<HWND> { sistema::barras_originais().into_iter().find(|h| sistema::classe(*h) == "Shell_TrayWnd") }
fn passar(msg: u32, wp: WPARAM, lp: LPARAM) -> isize {
    let mut r = 0usize;
    if let Some(h) = verdadeira() { unsafe { SendMessageTimeoutW(h, msg, wp, lp, SMTO_ABORTIFHUNG, 3000, Some(&mut r)); } }
    r as isize
}
fn mudou() { unsafe { let _ = PostMessageW(Some(HWND(BARRA.load(Relaxed) as *mut _)), WM_BANDEJA, WPARAM(0), LPARAM(0)); } }

unsafe extern "system" fn recebe(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_COPYDATA if lp.0 != 0 => {
            let r = passar(msg, wp, lp);
            let c = unsafe { &*(lp.0 as *const COPYDATASTRUCT) };
            if c.dwData == 1 && !c.lpData.is_null() && let Some(p) = ler_pedido(unsafe { std::slice::from_raw_parts(c.lpData as *const u8, c.cbData as usize) }) {
                let valeu = anotar(&mut LISTA.lock().unwrap(), p, imagem_do_icone);
                if valeu { mudou(); return LRESULT(1); }
            }
            LRESULT(r)
        }
        WM_TIMER => { conferir(h); LRESULT(0) }
        WM_CLOSE => LRESULT(0),
        WM_COMMAND | WM_USER..=0xBFFF => LRESULT(passar(msg, wp, lp)),
        _ => unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
}

/// Continua sendo a primeira que os programas encontram, e tira os ícones de quem já fechou.
fn conferir(h: HWND) {
    unsafe {
        if FindWindowW(w!("Shell_TrayWnd"), None).is_ok_and(|p| p != h) { let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
        let mut v = LISTA.lock().unwrap();
        let n = v.len();
        v.retain(|x| IsWindow(Some(HWND(x.dono as *mut _))).as_bool());
        if v.len() != n { mudou(); }
    }
}
/// A barra do Windows às vezes é mostrada de novo (ao abrir um menu, ao reiniciar o Explorer, por outro
/// programa): ela é escondida na hora.
unsafe extern "system" fn apareceu(_: HWINEVENTHOOK, _: u32, h: HWND, objeto: i32, _: i32, _: u32, _: u32) {
    if objeto == 0 && sistema::ESCONDIDA.load(Relaxed) && matches!(sistema::classe(h).as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") { unsafe { let _ = ShowWindow(h, SW_HIDE); } }
}

/// Só para isso há uma linha de execução: a da bandeja pode ficar esperando o Explorer, e a barra ficaria à vista.
pub fn vigiar_nativa() {
    std::thread::spawn(|| unsafe {
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        SetWinEventHook(EVENT_OBJECT_SHOW, EVENT_OBJECT_SHOW, None, Some(apareceu), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        SetTimer(None, 0, 150, None);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if m.message == WM_TIMER && sistema::ESCONDIDA.load(Relaxed) { sistema::esconder_original(); }
            DispatchMessageW(&m);
        }
    });
}

pub fn iniciar(barra: isize) {
    BARRA.store(barra, Relaxed);
    // Linha de execução própria: um programa que mexe na bandeja nunca espera pelo desenho da barra.
    std::thread::spawn(|| unsafe {
        let mut r = RECT::default();
        if let Some(h) = verdadeira() { let _ = GetWindowRect(h, &mut r); }
        for (nome, f) in [(w!("Shell_TrayWnd"), recebe as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT), (w!("TrayNotifyWnd"), vazia)] {
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(f), lpszClassName: nome, ..Default::default() });
        }
        let ex = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
        let Ok(h) = CreateWindowExW(ex, w!("Shell_TrayWnd"), w!(""), WS_POPUP, r.left, r.top, r.right - r.left, r.bottom - r.top, None, None, None, None) else { return };
        let _ = CreateWindowExW(Default::default(), w!("TrayNotifyWnd"), w!(""), WS_CHILD, 0, 0, 10, 10, Some(h), None, None, None);
        // Sem abrir exceção no filtro do Windows: programas com menos permissão que o Prisma não registram ícones aqui.
        conferir(h);
        SetTimer(Some(h), 1, 1000, None);

        // Pede a todos que anunciem o ícone de novo, como quando o Explorer reinicia.
        let _ = SendNotifyMessageW(HWND_BROADCAST, RegisterWindowMessageW(w!("TaskbarCreated")), WPARAM(0), LPARAM(0));
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() { DispatchMessageW(&m); }
    });
}

/// As mensagens de um clique, no formato que o programa pediu ao registrar o ícone.
fn mensagens(versao: u32, id: u32, (x, y): (i32, i32), direito: bool, duplo: bool) -> Vec<(usize, isize)> {
    let mut v = if direito { vec![WM_RBUTTONDOWN, WM_RBUTTONUP] } else if duplo { vec![WM_LBUTTONDBLCLK, WM_LBUTTONUP] } else { vec![WM_LBUTTONDOWN, WM_LBUTTONUP] };
    if versao >= 3 { if direito { v.push(WM_CONTEXTMENU); } else if !duplo { v.push(WM_USER); } }
    let ponto = (x as u16 as usize) | (y as u16 as usize) << 16;
    v.into_iter().map(|m| if versao >= 4 { (ponto, (m | (id & 0xFFFF) << 16) as i32 as isize) } else { (id as usize, m as isize) }).collect()
}
const CELA: f32 = 48.0;
fn colunas(n: usize) -> usize { n.clamp(4, 6) }

impl App {
    fn da_bandeja(&self) -> Vec<(isize, u32, String, Option<Arc<Imagem>>, u32)> {
        LISTA.lock().unwrap().iter().filter(|x| !x.oculto && x.icone.is_some() && x.volta != 0).map(|x| (x.dono, x.id, x.dica.clone(), x.icone.clone(), x.serie)).collect()
    }
    pub fn tamanho_bandeja(&self) -> (f32, f32) {
        let n = self.da_bandeja().len();
        (24.0 + CELA * colunas(n) as f32, 52.0 + CELA * n.div_ceil(colunas(n)).max(1) as f32)
    }
    pub fn painel_bandeja(&mut self, t: &Tela, c: R) {
        let v = self.da_bandeja();
        self.bandeja.retain(|k, _| v.iter().any(|x| (x.0, x.1) == *k));
        let k = colunas(v.len());
        let mut nome = if v.is_empty() { tr("Nenhum programa em segundo plano").to_string() } else { tr("Em segundo plano").into() };
        for (i, (dono, id, dica, img, serie)) in v.into_iter().enumerate() {
            let r = R::new(c.x + 12.0 + CELA * (i % k) as f32, c.y + 12.0 + CELA * (i / k) as f32, CELA, CELA);
            if r.y + r.h > c.y + c.h { break; }
            if self.sobre(1, r) { nome = dica.lines().next().unwrap_or_default().into(); }
            let e = self.botao(1, r.folga(-3.0), 13.0, cor(0, 0.0), cor(0xFFFFFF, 0.13), Acao::NaBandeja(dono, id));
            if self.bandeja.get(&(dono, id)).is_none_or(|x| x.0 != serie) && let Some(m) = img {
                self.bandeja.insert((dono, id), (serie, Icone::novo(Imagem { w: m.w, h: m.h, px: m.px.clone() })));
            }
            let l = 22.0 * e;
            if let Some((_, b)) = self.bandeja.get(&(dono, id)) { t.icone_app(b, R::new(r.x + (CELA - l) / 2.0, r.y + (CELA - l) / 2.0, l, l)); }
        }
        t.texto(&nome, R::new(c.x + 14.0, c.y + c.h - 36.0, c.w - 28.0, 26.0), Fonte::Normal, 12.0, Lado::Centro, SUAVE);
    }
    /// Entrega o clique ao programa dono do ícone; o menu ou a janela que abrir é dele.
    pub fn clicar_bandeja(&mut self, dono: isize, id: u32, direito: bool) {
        let Some((volta, versao)) = LISTA.lock().unwrap().iter().find(|x| (x.dono, x.id) == (dono, id)).map(|x| (x.volta, x.versao)).filter(|x| aceita(x.0)) else { return };
        self.esperar_bandeja();
        let duplo = !direito && self.bandeja_clique.is_some_and(|(d, i, t)| (d, i) == (dono, id) && t.elapsed().as_millis() < unsafe { GetDoubleClickTime() } as u128);
        self.bandeja_clique = (!direito && !duplo).then(|| (dono, id, Instant::now()));
        unsafe {
            let h = HWND(dono as *mut _);
            let (mut pid, mut p) = (0, POINT::default());
            GetWindowThreadProcessId(h, Some(&mut pid));
            // Sem isto o menu do programa abriria atrás ou não fecharia ao clicar fora.
            let _ = AllowSetForegroundWindow(pid);
            let _ = GetCursorPos(&mut p);
            for (w, l) in mensagens(versao, id, (p.x, p.y), direito, duplo) { let _ = SendNotifyMessageW(h, volta, WPARAM(w), LPARAM(l)); }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn bytes(o_que: u32, id: u32, usa: u32, dica: &str) -> Vec<u8> {
        let mut b = vec![0u8; 964];
        let mut n = |i: usize, v: u32| b[i..i + 4].copy_from_slice(&v.to_le_bytes());
        for (i, v) in [(0, 0x3475_3423), (4, o_que), (8, 956), (12, 77), (16, id), (20, usa), (24, 1025), (28, 9), (808, 4)] { n(i, v); }
        for (i, c) in dica.encode_utf16().enumerate() { b[32 + i * 2..34 + i * 2].copy_from_slice(&c.to_le_bytes()); }
        b
    }
    #[test]
    fn pedidos_viram_itens() {
        let mut v = vec![];
        let img = |_: isize| Some(Imagem { w: 1, h: 1, px: vec![0; 4] });
        assert!(anotar(&mut v, ler_pedido(&bytes(0, 5, 7, "Som")).unwrap(), img));
        assert!(v.len() == 1 && v[0].dica == "Som" && v[0].volta == 1025 && v[0].dono == 77 && v[0].icone.is_some());
        // Só a dica muda; o resto fica.
        assert!(anotar(&mut v, ler_pedido(&bytes(1, 5, 4, "Mudo")).unwrap(), img));
        assert!(v.len() == 1 && v[0].dica == "Mudo" && v[0].volta == 1025);
        assert!(anotar(&mut v, ler_pedido(&bytes(4, 5, 0, "")).unwrap(), img) && v[0].versao == 4);
        assert!(!anotar(&mut v, ler_pedido(&bytes(2, 6, 0, "")).unwrap(), img) && v.len() == 1);
        assert!(anotar(&mut v, ler_pedido(&bytes(2, 5, 0, "")).unwrap(), img) && v.is_empty());
        // Um ícone que pede para "devolver" WM_CLOSE fica sem mensagem, e por isso nem aparece.
        let mut b = bytes(0, 5, 7, "Falso");
        b[24..28].copy_from_slice(&WM_CLOSE.to_le_bytes());
        assert!(anotar(&mut v, ler_pedido(&b).unwrap(), img) && v[0].volta == 0);
        assert!(!aceita(WM_COMMAND) && aceita(WM_USER) && aceita(0xC123));
        assert!(ler_pedido(&[1, 2, 3]).is_none() && ler_pedido(&[0; 964]).is_none());
    }
    #[test]
    fn clique_no_formato_de_cada_versao() {
        assert_eq!(mensagens(0, 5, (10, 20), false, false), [(5, 0x201), (5, 0x202)]);
        assert_eq!(mensagens(4, 5, (10, 20), true, false).last(), Some(&(20 << 16 | 10, 5 << 16 | 0x7B)));
    }
}
