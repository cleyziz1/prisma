//! Conversa com o Windows: janelas, ícones, barra original, volume, bateria e rede.
use crate::desenho::Imagem;
use crate::idioma::tr;
use std::collections::HashMap;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::*;
use windows::Win32::Networking::NetworkListManager::*;
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Com::*;
use windows::Win32::System::Power::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, Interface, PCWSTR, PWSTR, Result, w};

pub fn texto(b: &[u16]) -> String { String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())]) }

pub fn classe(h: HWND) -> String {
    let mut b = [0u16; 128];
    unsafe { GetClassNameW(h, &mut b) };
    texto(&b)
}

// ---------- Barra original: só é escondida, nunca alterada ----------

/// A barra do Windows deve ficar fora da tela? Quem vigia o Explorer consulta aqui.
pub static ESCONDIDA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn barras_originais() -> Vec<HWND> {
    let (mut v, meu) = (vec![], std::process::id());
    for c in [w!("Shell_TrayWnd"), w!("Shell_SecondaryTrayWnd")] {
        let mut ant = None;
        while let Ok(h) = unsafe { FindWindowExW(None, ant, c, None) } {
            ant = Some(h);
            // A bandeja do Prisma tem uma janela com o mesmo nome.
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(h, Some(&mut pid)); }
            if pid != meu { v.push(h); }
        }
    }
    v
}
pub fn esconder_original() {
    ESCONDIDA.store(true, std::sync::atomic::Ordering::Relaxed);
    for h in barras_originais() {
        unsafe { if IsWindowVisible(h).as_bool() { let _ = ShowWindow(h, SW_HIDE); } }
    }
}
pub fn mostrar_original() {
    ESCONDIDA.store(false, std::sync::atomic::Ordering::Relaxed);
    for h in barras_originais() { unsafe { if !IsWindowVisible(h).as_bool() { let _ = ShowWindow(h, SW_SHOWNA); } } }
}

/// Liga ou desliga o "ocultar automaticamente" da barra do Windows. Verdadeiro se mudou; se o usuário já a deixava assim, nada muda.
pub fn recolher_nativa(sim: bool) -> bool {
    unsafe {
        let mut a = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, ..Default::default() };
        let estado = SHAppBarMessage(ABM_GETSTATE, &mut a) as u32;
        if (estado & ABS_AUTOHIDE != 0) == sim { return !sim; }
        a.lParam = LPARAM(if sim { estado | ABS_AUTOHIDE } else { estado & !ABS_AUTOHIDE } as isize);
        SHAppBarMessage(ABM_SETSTATE, &mut a);
        a.lParam = LPARAM(0);
        (SHAppBarMessage(ABM_GETSTATE, &mut a) as u32 & ABS_AUTOHIDE != 0) == sim
    }
}

pub fn tela() -> (i32, i32) { unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) } }

/// Área que as janelas maximizadas ocupam.
pub fn area_util() -> RECT {
    let mut r = RECT::default();
    unsafe { let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut r as *mut _ as _), Default::default()); }
    r
}
/// Topo da barra original, se ela fica embaixo e não se oculta sozinha.
fn topo_original() -> Option<i32> {
    unsafe {
        let mut a = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, ..Default::default() };
        if SHAppBarMessage(ABM_GETSTATE, &mut a) as u32 & ABS_AUTOHIDE != 0 { return None; }
        let mut r = RECT::default();
        GetWindowRect(barras_originais().into_iter().next()?, &mut r).ok()?;
        (r.top > tela().1 / 2).then_some(r.top)
    }
}
/// Quanto o próprio Prisma reservou à esquerda, em cima e à direita.
static MEU: std::sync::Mutex<(i32, i32, i32)> = std::sync::Mutex::new((0, 0, 0));
pub fn lembrar_area(m: (i32, i32, i32)) { *MEU.lock().unwrap() = m; }
/// Muda de onde até onde vão as janelas maximizadas. Vale só nesta sessão; nada é gravado.
pub fn definir_area(nova: RECT) {
    let (antes, sw) = (area_util(), tela().0);
    let meu = *MEU.lock().unwrap();
    // Se outro programa reservou espaço nas bordas, não mexe.
    let dele = |v: i32, m: i32| v != 0 && v != m;
    if antes == nova || dele(antes.left, meu.0) || dele(antes.top, meu.1) || dele(sw - antes.right, meu.2) || topo_original().is_none() { return; }
    let mut r = nova;
    *MEU.lock().unwrap() = (nova.left, nova.top, sw - nova.right);
    unsafe {
        // Sem aviso geral: avisado, o Explorer desfaz a mudança na hora e os dois ficam brigando.
        if SystemParametersInfoW(SPI_SETWORKAREA, 0, Some(&mut r as *mut _ as _), Default::default()).is_err() { return; }
        // Por isso as janelas já maximizadas são esticadas (ou encolhidas) aqui.
        let mut todas: Vec<HWND> = vec![];
        let _ = EnumWindows(Some(coletar), LPARAM(&mut todas as *mut _ as isize));
        for h in todas.into_iter().filter(|h| IsZoomed(*h).as_bool() && !IsIconic(*h).as_bool() && do_usuario(*h)) {
            let mut j = RECT::default();
            if GetWindowRect(h, &mut j).is_err() || !(antes.bottom..=antes.bottom + 16).contains(&j.bottom) || !(antes.top - 16..=antes.top).contains(&j.top) || !(antes.left - 16..=antes.left).contains(&j.left) || !(antes.right..=antes.right + 16).contains(&j.right) { continue; }
            let (x, y) = (j.left + nova.left - antes.left, j.top + nova.top - antes.top);
            let (fx, fy) = (j.right + nova.right - antes.right, j.bottom + nova.bottom - antes.bottom);
            let _ = SetWindowPos(h, None, x, y, fx - x, fy - y, SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
        }
    }
}
/// Com `meu`, o que o Prisma reservava nas bordas (o vigia não tem como saber sozinho).
pub fn area_original(meu: Option<(i32, i32, i32)>) {
    if let Some(m) = meu { *MEU.lock().unwrap() = m; }
    if let Some(t) = topo_original() { definir_area(RECT { left: 0, top: 0, right: tela().0, bottom: t }); }
}

/// Manda um arquivo para a Lixeira. Se ele não couber nela, o Windows pergunta antes de apagar.
pub fn para_lixeira(a: &std::path::Path) -> bool {
    use std::os::windows::ffi::OsStrExt;
    let de: Vec<u16> = a.as_os_str().encode_wide().chain([0, 0]).collect();
    let mut o = SHFILEOPSTRUCTW { wFunc: FO_DELETE, pFrom: PCWSTR(de.as_ptr()), fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOF_WANTNUKEWARNING).0 as u16, ..Default::default() };
    unsafe { SHFileOperationW(&mut o) == 0 && !o.fAnyOperationsAborted.as_bool() }
}

// ---------- Tema do Windows e energia ----------

const PERSONALIZAR: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
pub fn windows_claro() -> bool {
    let (mut v, mut n) = (0u32, 4u32);
    unsafe { let _ = RegGetValueW(HKEY_CURRENT_USER, PERSONALIZAR, w!("AppsUseLightTheme"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)); }
    v != 0
}
pub fn tema_windows(claro: bool) {
    let v = claro as u32;
    unsafe { for nome in [w!("AppsUseLightTheme"), w!("SystemUsesLightTheme")] { let _ = RegSetKeyValueW(HKEY_CURRENT_USER, PERSONALIZAR, nome, REG_DWORD.0, Some(&v as *const _ as _), 4); } }
    // Avisa os programas abertos, sem travar a barra se algum demorar.
    std::thread::spawn(|| unsafe {
        let nome = w!("ImmersiveColorSet");
        SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(nome.0 as isize), SMTO_ABORTIFHUNG, 300, None);
    });
}
pub fn energia(k: u8) {
    use std::os::windows::process::CommandExt;
    unsafe {
        match k {
            0 => { let _ = LockWorkStation(); }
            1 => { std::thread::spawn(|| SetSuspendState(0, 0, 0)); }
            _ => { let _ = std::process::Command::new("shutdown").args([if k == 2 { "/r" } else { "/s" }, "/t", "0"]).creation_flags(0x0800_0000).spawn(); }
        }
    }
}

// ---------- Janelas abertas ----------

#[derive(Clone, Default)]
pub struct Programa { pub chave: String, pub exe: String, pub pacote: bool }

#[derive(Default)]
pub struct Janelas { cache: HashMap<u32, Programa> }

unsafe extern "system" fn coletar(h: HWND, l: LPARAM) -> BOOL {
    unsafe { (*(l.0 as *mut Vec<HWND>)).push(h) };
    true.into()
}

impl Janelas {
    pub fn listar(&mut self) -> Vec<(HWND, Programa)> {
        let mut todas: Vec<HWND> = vec![];
        unsafe { let _ = EnumWindows(Some(coletar), LPARAM(&mut todas as *mut _ as isize)); }
        let meu = std::process::id();
        let (mut r, mut vivos) = (vec![], vec![]);
        for h in todas {
            if !do_usuario(h) { continue; }
            let pid = pid_real(h);
            if pid == 0 || pid == meu { continue; }
            vivos.push(pid);
            let p = self.cache.entry(pid).or_insert_with(|| identificar(pid)).clone();
            if !p.chave.is_empty() { r.push((h, p)); }
        }
        self.cache.retain(|k, _| vivos.contains(k));
        r
    }
}

pub fn do_usuario(h: HWND) -> bool {
    unsafe {
        if !IsWindowVisible(h).as_bool() { return false; }
        let ex = WINDOW_EX_STYLE(GetWindowLongPtrW(h, GWL_EXSTYLE) as u32);
        if !ex.contains(WS_EX_APPWINDOW)
            && (ex.contains(WS_EX_TOOLWINDOW) || ex.contains(WS_EX_NOACTIVATE) || GetWindow(h, GW_OWNER).is_ok_and(|o| !o.is_invalid()))
        {
            return false;
        }
        let mut oculta = 0u32;
        if DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut oculta as *mut _ as _, 4).is_ok() && oculta != 0 { return false; }
        if GetWindowTextLengthW(h) == 0 { return false; }
    }
    !matches!(classe(h).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd")
}

/// Apps da Store ficam dentro de uma moldura que pertence a outro processo.
fn pid_real(h: HWND) -> u32 {
    let pid_de = |h: HWND| { let mut p = 0; unsafe { GetWindowThreadProcessId(h, Some(&mut p)) }; p };
    let moldura = pid_de(h);
    if classe(h) != "ApplicationFrameWindow" { return moldura; }
    let mut filhas: Vec<HWND> = vec![];
    unsafe { let _ = EnumChildWindows(Some(h), Some(coletar), LPARAM(&mut filhas as *mut _ as isize)); }
    filhas.into_iter().map(pid_de).find(|p| *p != moldura).unwrap_or(moldura)
}

pub fn identificar(pid: u32) -> Programa {
    let mut r = Programa::default();
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return r };
        let mut b = [0u16; 1024];
        let mut n = b.len() as u32;
        if QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n).is_ok() {
            r.exe = texto(&b);
            r.chave = r.exe.to_lowercase();
        }
        let mut b = [0u16; 512];
        let mut n = b.len() as u32;
        if GetApplicationUserModelId(p, &mut n, Some(PWSTR(b.as_mut_ptr()))) == ERROR_SUCCESS {
            r.chave = texto(&b);
            r.pacote = true;
        }
        let _ = CloseHandle(p);
    }
    r
}

pub fn ativar(h: HWND) {
    unsafe {
        if IsIconic(h).as_bool() {
            if crate::animacao::restaurar(h) { return; }
            let _ = ShowWindowAsync(h, SW_RESTORE);
        }
    }
    frente(h);
}
/// Traz a janela para a frente, mesmo quando o Windows não daria essa permissão de primeira.
pub fn frente(h: HWND) {
    unsafe {
        if SetForegroundWindow(h).as_bool() && GetForegroundWindow() == h { return; }
        // Uma tecla sem função conta como uso recente e costuma bastar para o Windows permitir.
        crate::teclado::neutra();
        if SetForegroundWindow(h).as_bool() && GetForegroundWindow() == h { return; }
        let atual = GetForegroundWindow();
        let (eu, outro) = (GetCurrentThreadId(), GetWindowThreadProcessId(atual, None));
        if outro == 0 || outro == eu || IsHungAppWindow(atual).as_bool() { return; }
        let _ = AttachThreadInput(eu, outro, true);
        let _ = BringWindowToTop(h);
        let _ = SetForegroundWindow(h);
        let _ = AttachThreadInput(eu, outro, false);
    }
}

/// Jogo ou vídeo em tela cheia na frente: a barra deve sumir.
pub fn tela_cheia(sw: i32, sh: i32) -> bool {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_invalid() || IsZoomed(h).as_bool() { return false; }
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        if pid == std::process::id() { return false; }
        if matches!(classe(h).as_str(), "Progman" | "WorkerW" | "XamlExplorerHostIslandWindow" | "Windows.UI.Core.CoreWindow") { return false; }
        let mut r = RECT::default();
        let _ = GetWindowRect(h, &mut r);
        r.left <= 0 && r.top <= 0 && r.right >= sw && r.bottom >= sh
    }
}

// ---------- Apps fixados e ícones ----------

pub struct Fixado { pub chave: String, pub alvo: String, pub nome: String }

/// Lê os atalhos que o usuário já fixou na barra do Windows.
pub fn fixados() -> Vec<Fixado> {
    let pasta = format!(r"{}\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar", std::env::var("APPDATA").unwrap_or_default());
    let mut v = vec![];
    for e in std::fs::read_dir(pasta).into_iter().flatten().flatten() {
        let lnk = e.path();
        if lnk.extension().is_none_or(|x| !x.eq_ignore_ascii_case("lnk")) { continue; }
        let nome = lnk.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let mut alvo = alvo_do_atalho(&lnk.to_string_lossy()).unwrap_or_default();
        if alvo.is_empty() && nome == "File Explorer" {
            alvo = format!(r"{}\explorer.exe", std::env::var("WINDIR").unwrap_or_default());
        }
        if !std::path::Path::new(&alvo).exists() { alvo = lnk.to_string_lossy().into_owned(); }
        let nome = if nome == "File Explorer" { tr("Explorador de Arquivos").into() } else { nome };
        v.push(Fixado { chave: alvo.to_lowercase(), alvo, nome });
    }
    v
}

fn alvo_do_atalho(lnk: &str) -> Result<String> {
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.cast::<IPersistFile>()?.Load(&HSTRING::from(lnk), STGM_READ)?;
        let mut b = [0u16; 1024];
        l.GetPath(&mut b, std::ptr::null_mut(), 0)?;
        Ok(texto(&b))
    }
}

/// O ícone do programa, sem margem e pronto para ser reduzido ao tamanho em que vai aparecer.
/// A miniatura que o Explorador mostraria (fotos, vídeos, PDF...), com até `lado` pontos.
pub fn miniatura(caminho: &str, lado: i32) -> Option<Imagem> {
    unsafe {
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(caminho), None).ok()?;
        let bmp = f.GetImage(SIZE { cx: lado, cy: lado }, SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK).ok()?;
        let mut b = BITMAP::default();
        let n = GetObjectW(bmp.into(), size_of::<BITMAP>() as i32, Some(&mut b as *mut _ as _));
        let (w, h) = (b.bmWidth, b.bmHeight.abs());
        let mut px = vec![0u8; if n > 0 && (1..=4096).contains(&w) && (1..=4096).contains(&h) { (w * h * 4) as usize } else { 0 }];
        let mut bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let dc = CreateCompatibleDC(None);
        let ok = !px.is_empty() && GetDIBits(dc, bmp, 0, h as u32, Some(px.as_mut_ptr() as _), &mut bi, DIB_RGB_COLORS) != 0;
        let _ = DeleteDC(dc);
        let _ = DeleteObject(bmp.into());
        if !ok { return None; }
        if px.iter().skip(3).step_by(4).all(|a| *a == 0) { px.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255); }
        multiplicar(&mut px);
        Some(Imagem { w: w as u32, h: h as u32, px })
    }
}
pub fn icone(caminho: &str) -> Option<Imagem> { ler_icone(caminho, 64).map(crate::nitidez::aparar) }
fn ler_icone(caminho: &str, lado: usize) -> Option<Imagem> {
    unsafe {
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(caminho), None).ok()?;
        let bmp = f.GetImage(SIZE { cx: lado as i32, cy: lado as i32 }, SIIGBF_ICONONLY).ok()?;
        let (w, h) = (lado, lado);
        let mut px = vec![0u8; w * h * 4];
        let mut bi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w as i32, biHeight: -(h as i32), biPlanes: 1, biBitCount: 32, ..Default::default()
            },
            ..Default::default()
        };
        let dc = CreateCompatibleDC(None);
        let n = GetDIBits(dc, bmp, 0, h as u32, Some(px.as_mut_ptr() as _), &mut bi, DIB_RGB_COLORS);
        let _ = DeleteDC(dc);
        let _ = DeleteObject(bmp.into());
        if n == 0 { return None; }
        if px.iter().skip(3).step_by(4).all(|a| *a == 0) { px.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255); }
        multiplicar(&mut px);
        Some(sem_moldura(Imagem { w: w as u32, h: h as u32, px }))
    }
}
/// O Windows quase sempre entrega a cor ainda não multiplicada pelo alfa. Usada assim, a borda suave
/// do ícone acende e vira um contorno claro e serrilhado.
fn multiplicar(px: &mut [u8]) {
    // Cor maior que o alfa só existe quando falta multiplicar.
    if !px.chunks(4).any(|p| p[..3].iter().any(|c| *c > p[3])) { return; }
    for p in px.chunks_mut(4) { for c in 0..3 { p[c] = (p[c] as u32 * p[3] as u32).div_ceil(255).min(p[3] as u32) as u8; } }
}
/// Programas que só têm ícone pequeno chegam com ele no meio e um contorno claro em volta, desenhado
/// pelo Windows. Aqui fica só o ícone.
fn sem_moldura(i: Imagem) -> Imagem {
    let l = i.w as usize;
    let p = |x: usize, y: usize| &i.px[(y * l + x) * 4..][..4];
    // O contorno tem dois pixels, cada volta de uma cor só e translúcida; depois dele vem o vazio.
    let volta = |d: usize| { let c = p(l / 2, d); (d + 1..l - d - 1).all(|k| p(k, d) == c && p(k, l - 1 - d) == c && p(d, k) == c && p(l - 1 - d, k) == c).then(|| c[3]) };
    if !volta(0).is_some_and(|a| (1..200).contains(&a)) || !volta(1).is_some_and(|a| (1..200).contains(&a)) || volta(2) != Some(0) { return i; }
    let vazio = |d: usize| (d..l - d).all(|k| [p(k, d), p(k, l - 1 - d), p(d, k), p(l - 1 - d, k)].iter().all(|c| c[3] == 0));
    let Some(d) = (2..l / 2).find(|d| !vazio(*d)) else { return i };
    // Corta em um tamanho comum de ícone, para ele manter a margem própria.
    let lado = [16, 24, 32, 40, 48, 60].into_iter().find(|t| *t >= l - 2 * d).unwrap_or(60);
    let m = (l - lado) / 2;
    Imagem { w: lado as u32, h: lado as u32, px: (m..m + lado).flat_map(|y| i.px[(y * l + m) * 4..][..lado * 4].iter().copied()).collect() }
}

/// Enquanto ligado, a tela não apaga e o PC não dorme sozinho.
pub fn acordado(sim: bool) {
    use windows::Win32::System::Power::*;
    unsafe { SetThreadExecutionState(if sim { ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED } else { ES_CONTINUOUS }); }
}

/// Mostra um arquivo ou pasta já selecionado no Explorador, sem abrir. Mandar "abrir" o caminho de
/// uma pasta poderia executar um programa de mesmo nome ao lado dela.
pub fn mostrar(alvo: &str) {
    use std::os::windows::process::CommandExt;
    // Caminho completo: só o nome aceitaria um "explorer.exe" qualquer ao lado do Prisma.
    let mut b = [0u16; 260];
    let n = unsafe { windows::Win32::System::SystemInformation::GetWindowsDirectoryW(Some(&mut b)) } as usize;
    if n == 0 || n > b.len() { return; }
    let _ = std::process::Command::new(format!(r"{}\explorer.exe", String::from_utf16_lossy(&b[..n]))).raw_arg(format!("/select,\"{alvo}\"")).spawn();
}
/// Com a barra no fim, o Windows só aceita a pasta; sem ela, "Fotos" poderia virar "Fotos.exe".
pub fn so_pasta(alvo: &str) -> String {
    let pasta = !alvo.ends_with('\\') && std::path::Path::new(alvo).is_absolute() && std::path::Path::new(alvo).is_dir();
    if pasta { format!("{alvo}\\") } else { alvo.into() }
}
pub fn abrir(alvo: &str) { abrir_como(alvo, false) }
/// `admin`: o Windows pergunta antes se pode.
pub fn abrir_como(alvo: &str, admin: bool) {
    // Abrir um programa pode levar meio segundo; o desenho não espera, e a barra automática só desce depois.
    crate::espera::abrindo();
    let alvo = alvo.to_string();
    std::thread::spawn(move || unsafe {
        let alvo = HSTRING::from(so_pasta(&alvo));
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let mut i = SHELLEXECUTEINFOW { cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_LOG_USAGE, lpVerb: if admin { w!("runas") } else { w!("open") }, lpFile: PCWSTR(alvo.as_ptr()), nShow: SW_SHOWNORMAL.0, ..Default::default() };
        let _ = ShellExecuteExW(&mut i);
        CoUninitialize();
    });
}

/// Abre os arquivos com o programa escolhido.
pub fn abrir_com(programa: &str, arquivos: &[String]) {
    let programa = programa.to_string();
    let lista = arquivos.iter().map(|a| format!("\"{a}\"")).collect::<Vec<_>>().join(" ");
    std::thread::spawn(move || unsafe {
        let (programa, lista) = (HSTRING::from(programa), HSTRING::from(lista));
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let mut i = SHELLEXECUTEINFOW { cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOASYNC, lpVerb: w!("open"), lpFile: PCWSTR(programa.as_ptr()), lpParameters: PCWSTR(lista.as_ptr()), nShow: SW_SHOWNORMAL.0, ..Default::default() };
        let _ = ShellExecuteExW(&mut i);
        CoUninitialize();
    });
}

/// Aperta um atalho do Windows (Win, Win+S, Win+Tab...).
pub fn tecla_win(extra: Option<VIRTUAL_KEY>) {
    crate::teclado::permitir_nativo();
    let mut v = vec![(VK_LWIN, false)];
    if let Some(k) = extra { v.push((k, false)); v.push((k, true)); }
    v.push((VK_LWIN, true));
    crate::teclado::enviar(&v);
}

// ---------- Volume, bateria e rede ----------

/// Pega a saída padrão a cada uso, para acompanhar a troca de fone e caixa.
pub fn saida() -> Result<IAudioEndpointVolume> {
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER)?;
        e.GetDefaultAudioEndpoint(eRender, eMultimedia)?.Activate(CLSCTX_INPROC_SERVER, None)
    }
}
/// Avisa quando o volume muda, sem ocupar a barra com a leitura.
pub fn vigiar_volume(mudou: impl Fn((f32, bool))) {
    let mut antes = (-1.0, false);
    loop {
        // A saída padrão pode mudar (fone, caixa): pega de novo a cada 2 segundos.
        let s = saida();
        for _ in 0..5 {
            let v = match &s { Ok(s) => unsafe { (s.GetMasterVolumeLevelScalar().unwrap_or(0.0), s.GetMute().is_ok_and(|m| m.as_bool())) }, Err(_) => (0.0, true) };
            if v != antes { antes = v; mudou(v); }
            std::thread::sleep(std::time::Duration::from_millis(400));
        }
    }
}
pub fn volume() -> (f32, bool) {
    unsafe {
        saida().map(|s| (s.GetMasterVolumeLevelScalar().unwrap_or(0.0), s.GetMute().is_ok_and(|m| m.as_bool()))).unwrap_or((0.0, true))
    }
}
pub fn mudar_volume(v: f32) {
    unsafe { if let Ok(s) = saida() { let _ = s.SetMasterVolumeLevelScalar(v.clamp(0.0, 1.0), std::ptr::null()); } }
}
pub fn alternar_mudo() {
    unsafe { if let Ok(s) = saida() { let mudo = s.GetMute().is_ok_and(|m| m.as_bool()); let _ = s.SetMute(!mudo, std::ptr::null()); } }
}

/// Porcentagem e se está na tomada; `None` em PC sem bateria.
pub fn bateria() -> Option<(u8, bool)> {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s).ok()? };
    if s.BatteryFlag & 128 != 0 || s.BatteryLifePercent > 100 { return None; }
    Some((s.BatteryLifePercent, s.ACLineStatus == 1))
}

pub fn conectado() -> bool {
    unsafe {
        let r: Result<INetworkListManager> = CoCreateInstance(&NetworkListManager, None, CLSCTX_ALL);
        r.and_then(|n| n.IsConnectedToInternet()).is_ok_and(|v| v.as_bool())
    }
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn borda() {
        let mut px = vec![255, 255, 255, 51, 200, 100, 0, 255, 9, 9, 9, 0];
        multiplicar(&mut px);
        assert_eq!(px, [51, 51, 51, 51, 200, 100, 0, 255, 0, 0, 0, 0]);
        // Quem já veio multiplicado não escurece de novo.
        let antes = px.clone();
        multiplicar(&mut px);
        assert_eq!(px, antes);
    }
    #[test]
    fn moldura() {
        // Um ícone de 32 no meio de 64, com o contorno que o Windows desenha em volta.
        let mut px = vec![0u8; 64 * 64 * 4];
        for y in 0..64usize { for x in 0..64usize {
            let d = x.min(y).min(63 - x).min(63 - y);
            let c = match d { 0 => [0xa0, 0xa0, 0xa0, 0x33], 1 => [0xff, 0xff, 0xff, 0x07], 16.. => [x as u8, y as u8, 9, 255], _ => [0; 4] };
            px[(y * 64 + x) * 4..][..4].copy_from_slice(&c);
        } }
        let i = sem_moldura(Imagem { w: 64, h: 64, px: px.clone() });
        assert_eq!((i.w, i.h, &i.px[..4]), (32, 32, &[16, 16, 9, 255][..]));
        // Ícone que ocupa tudo fica como está.
        px.iter_mut().for_each(|p| *p = 255);
        assert_eq!(sem_moldura(Imagem { w: 64, h: 64, px }).w, 64);
    }
}

#[cfg(test)]
mod testes_abrir {
    /// Uma pasta com um programa de mesmo nome ao lado: só a pasta pode abrir.
    #[test]
    fn pasta_ganha_barra() {
        let d = std::env::temp_dir().join("prisma-teste-pasta");
        std::fs::create_dir_all(d.join("Fotos")).unwrap();
        let s = d.join("Fotos").to_string_lossy().into_owned();
        assert_eq!(super::so_pasta(&s), format!("{s}\\"));
        for s in ["ms-settings:sound", r"shell:AppsFolder\Brave", "taskmgr.exe", "https://a.b/c"] { assert_eq!(super::so_pasta(s), s); }
        let _ = std::fs::remove_dir_all(d);
    }
}
