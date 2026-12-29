//! Notificações do Windows: aparecem na ilha e ficam no painel do calendário. O texto é lido na
//! memória, nada é gravado nem enviado. O aviso da lateral é levado para fora da tela enquanto o da
//! ilha está no lugar dele; nenhuma configuração do Windows muda.
//! Daqui também saem os códigos de verificação, que só são copiados se você clicar.
use crate::correio::{Carta, enviar};
use crate::idioma::tr;
use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU8, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;
use windows::UI::Notifications::Management::{UserNotificationListener as Ouvinte, UserNotificationListenerAccessStatus as Acesso};
use windows::UI::Notifications::{NotificationKinds, UserNotification};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::{GetSystemTimeAsFileTime, GetTickCount64};
use windows::Win32::System::Threading::*;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, Result, s, w};

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Notif {
    pub id: u32, pub app: String, pub aumid: String, pub titulo: String, pub texto: String,
    /// Quando chegou, em décimos de microssegundo desde 1601.
    pub quando: i64,
}
enum Pedido { Ler, Apagar(u32), Limpar }

/// Da mais nova para a mais velha.
pub static LISTA: Mutex<Vec<Notif>> = Mutex::new(vec![]);
/// 0 na ilha, 1 só no painel, 2 do jeito do Windows.
pub static MODO: AtomicU8 = AtomicU8::new(0);
pub static CODIGOS: AtomicBool = AtomicBool::new(false);
/// A ilha pode aparecer agora. Com um vídeo em tela cheia, quem decide é o Windows.
pub static LIVRE: AtomicBool = AtomicBool::new(false);
/// 0 tudo certo, 1 desligadas no Windows, 2 sem permissão de leitura.
pub static FALTA: AtomicU8 = AtomicU8::new(0);
pub static CHEGOU: Mutex<Option<(String, Notif)>> = Mutex::new(None);
static PEDIR: Mutex<Option<Sender<Pedido>>> = Mutex::new(None);

fn pedir(p: Pedido) { if let Some(t) = &*PEDIR.lock().unwrap() { let _ = t.send(p); } }
pub fn ler() { pedir(Pedido::Ler); }
pub fn apagar(id: u32) { LISTA.lock().unwrap().retain(|n| n.id != id); pedir(Pedido::Apagar(id)); }
pub fn limpar() { LISTA.lock().unwrap().clear(); pedir(Pedido::Limpar); }

pub fn iniciar(avisar: impl Fn() + Send + 'static) {
    let (tx, rx) = channel();
    *PEDIR.lock().unwrap() = Some(tx);
    std::thread::spawn(move || {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        ouvir(rx, avisar);
    });
    std::thread::spawn(|| unsafe { vigiar_janela() });
}

fn ouvir(rx: Receiver<Pedido>, avisar: impl Fn()) {
    let mut vistos: Option<HashSet<u32>> = None;
    loop {
        // A janela do Windows avisa na hora; a espera é só para as que chegam em silêncio.
        let mut p = rx.recv_timeout(Duration::from_millis(3000)).ok();
        while let Some(x) = p {
            if let Ok(o) = Ouvinte::Current() { match x { Pedido::Ler => {} Pedido::Apagar(id) => { let _ = o.RemoveNotification(id); } Pedido::Limpar => {
                // Uma a uma: o "limpar tudo" do Windows não funciona para programas sem pacote.
                let v = o.GetNotificationsAsync(NotificationKinds::Toast).and_then(|a| a.join());
                for id in v.into_iter().flatten().filter_map(|u| u.Id().ok()) { let _ = o.RemoveNotification(id); }
            } } }
            p = rx.try_recv().ok();
        }
        if MODO.load(Relaxed) == 2 && !CODIGOS.load(Relaxed) { vistos = None; continue; }
        let falta = if ligadas_no_windows() { 0 } else { 1 };
        match reler(&mut vistos) {
            Ok(novas) => {
                FALTA.store(falta, Relaxed);
                for n in novas {
                    DESDE.fetch_max(if DESDE.load(Relaxed) > 0 { agora() } else { 0 }, Relaxed);
                    let c = if CODIGOS.load(Relaxed) { codigo(&format!("{}\n{}", n.titulo, n.texto)) } else { None };
                    if nao_perturbe() || sem_faixa(&n.aumid) { continue; }
                    if let Some(c) = c { *CHEGOU.lock().unwrap() = Some((c, n)); avisar(); }
                    else if MODO.load(Relaxed) == 0 { enviar(Carta::Notif(n)); }
                }
            }
            Err(_) => FALTA.store(if falta == 1 { 1 } else { 2 }, Relaxed),
        }
    }
}

/// Atualiza a lista e devolve as que acabaram de chegar, da mais velha para a mais nova.
fn reler(vistos: &mut Option<HashSet<u32>>) -> Result<Vec<Notif>> {
    let o = Ouvinte::Current()?;
    if o.GetAccessStatus()? != Acesso::Allowed && o.RequestAccessAsync()?.join()? != Acesso::Allowed { return Err(E_ACCESSDENIED.into()); }
    let antes = LISTA.lock().unwrap().clone();
    let (mut ids, mut lista, mut novas) = (HashSet::new(), vec![], vec![]);
    for u in o.GetNotificationsAsync(NotificationKinds::Toast)?.join()? {
        let id = u.Id()?;
        let quando = u.CreationTime().map_or(0, |t| t.universal_time);
        ids.insert(id);
        let velha = antes.iter().find(|n| n.id == id && n.quando == quando).cloned();
        let n = velha.unwrap_or_else(|| abrir_uma(&u, id, quando));
        if vistos.as_ref().is_some_and(|v| !v.contains(&id)) { novas.push(n.clone()); }
        lista.push(n);
    }
    lista.sort_by_key(|n| -n.quando);
    novas.sort_by_key(|n| n.quando);
    *vistos = Some(ids);
    if lista != antes { *LISTA.lock().unwrap() = lista; enviar(Carta::Avisos(novas.len())); }
    Ok(novas)
}
fn abrir_uma(u: &UserNotification, id: u32, quando: i64) -> Notif {
    let mut n = Notif { id, quando, ..Default::default() };
    if let Ok(a) = u.AppInfo() {
        n.aumid = a.AppUserModelId().map(|s| s.to_string_lossy()).unwrap_or_default();
        n.app = a.DisplayInfo().and_then(|d| d.DisplayName()).map(|s| s.to_string_lossy()).unwrap_or_default();
    }
    let linhas = || -> Result<Vec<String>> {
        let v = u.Notification()?.Visual()?.GetBinding(&HSTRING::from("ToastGeneric"))?.GetTextElements()?;
        Ok(v.into_iter().filter_map(|t| t.Text().ok()).map(|t| t.to_string_lossy()).filter(|t| !t.trim().is_empty()).collect())
    };
    let mut l = linhas().unwrap_or_default().into_iter();
    n.titulo = l.next().unwrap_or_else(|| if n.app.is_empty() { tr("Notificação").into() } else { n.app.clone() });
    n.texto = l.collect::<Vec<_>>().join(" · ").replace(['\r', '\n'], " ");
    n
}

fn numero(chave: &str, nome: &str) -> Option<u32> {
    let (mut v, mut n) = (0u32, 4u32);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(chave), &HSTRING::from(nome), RRF_RT_REG_DWORD, None, Some(&mut v as *mut _ as _), Some(&mut n)) }.ok().ok()?;
    Some(v)
}
fn ligadas_no_windows() -> bool { numero(r"Software\Microsoft\Windows\CurrentVersion\PushNotifications", "ToastEnabled") != Some(0) }
/// Programas em que você desligou a faixa no Windows vão só para o painel.
fn sem_faixa(aumid: &str) -> bool { !aumid.is_empty() && numero(&format!(r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\{aumid}"), "ShowBanner") == Some(0) }
/// O "Não perturbe" do Windows vale para a ilha também.
fn nao_perturbe() -> bool {
    type Ler = unsafe extern "system" fn(*const u64, *const u8, *const u8, *mut u32, *mut u32, *mut u32) -> i32;
    const ESTADO: u64 = 0x0D83_063E_A3BF_1C75;
    unsafe {
        let Some(f) = GetModuleHandleW(w!("ntdll.dll")).ok().and_then(|m| GetProcAddress(m, s!("NtQueryWnfStateData"))) else { return false };
        let f: Ler = std::mem::transmute(f);
        let (mut vez, mut v, mut n) = (0, 0, 4);
        f(&ESTADO, std::ptr::null(), std::ptr::null(), &mut vez, &mut v, &mut n) == 0 && v != 0
    }
}

/// "agora", "5 min", "3 h", "ontem"...
pub fn ha_quanto(quando: i64) -> String {
    let t = unsafe { GetSystemTimeAsFileTime() };
    let m = (((t.dwHighDateTime as i64) << 32 | t.dwLowDateTime as i64) - quando) / 600_000_000;
    match m { ..1 => "agora".into(), 1..60 => format!("{m} min"), 60..1440 => format!("{} h", m / 60), 1440..2880 => tr("1 dia").into(), _ => f!("{} dias", "{} days", m / 1440) }
}

// ---------- O aviso da lateral ----------

static JANELA: AtomicIsize = AtomicIsize::new(0);
/// Quando o aviso atual apareceu; 0 sem nenhum.
static DESDE: AtomicU64 = AtomicU64::new(0);
static DEVOLVIDA: AtomicBool = AtomicBool::new(false);
static LUGAR: Mutex<(i32, i32)> = Mutex::new((0, 0));
const FORA: i32 = -9000;

fn agora() -> u64 { unsafe { GetTickCount64() } }
fn janela() -> HWND { HWND(JANELA.load(Relaxed) as *mut _) }
fn mover(h: HWND, x: i32, y: i32) { unsafe { let _ = SetWindowPos(h, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS); } }
fn escondida(h: HWND) -> bool {
    let mut v = 0u32;
    unsafe { DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut v as *mut _ as _, 4).is_err() || v != 0 || !IsWindowVisible(h).as_bool() }
}
/// Pelo nome nos idiomas conhecidos; em outro, o aviso do Windows continua aparecendo junto.
fn e_aviso(h: HWND) -> bool {
    let mut b = [0u16; 80];
    let n = unsafe { GetWindowTextW(h, &mut b) } as usize;
    let t = String::from_utf16_lossy(&b[..n]).to_lowercase();
    ["nova notifica", "new notification", "nueva notifica"].iter().any(|x| t.starts_with(x))
}
unsafe extern "system" fn mexeu(_: HWINEVENTHOOK, ev: u32, h: HWND, obj: i32, _: i32, _: u32, _: u32) {
    if obj != OBJID_WINDOW.0 || h.is_invalid() { return; }
    if h != janela() { if !e_aviso(h) { return; } JANELA.store(h.0 as isize, Relaxed); }
    if ev == EVENT_OBJECT_DESTROY { JANELA.store(0, Relaxed); }
    if ev == EVENT_OBJECT_DESTROY || escondida(h) { DESDE.store(0, Relaxed); DEVOLVIDA.store(false, Relaxed); return; }
    let mut r = RECT::default();
    unsafe { let _ = GetWindowRect(h, &mut r); }
    if r.right - r.left < 50 || r.bottom - r.top < 30 || r.left <= FORA || DEVOLVIDA.load(Relaxed) { return; }
    DESDE.store(agora(), Relaxed);
    *LUGAR.lock().unwrap() = (r.left, r.top);
    if MODO.load(Relaxed) < 2 && LIVRE.load(Relaxed) && FALTA.load(Relaxed) == 0 { mover(h, FORA, r.top); }
    ler();
}
fn processo() -> Option<u32> {
    unsafe {
        let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let (mut achou, mut ok) = (None, Process32FirstW(s, &mut e).is_ok());
        while ok && achou.is_none() {
            let n = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(0);
            if String::from_utf16_lossy(&e.szExeFile[..n]).eq_ignore_ascii_case("ShellExperienceHost.exe") { achou = Some(e.th32ProcessID); }
            ok = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s);
        achou
    }
}
unsafe fn vigiar_janela() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let mut dura = 5u32;
        let _ = SystemParametersInfoW(SPI_GETMESSAGEDURATION, 0, Some(&mut dura as *mut _ as _), Default::default());
        let mut g: Option<(HANDLE, HWINEVENTHOOK)> = None;
        SetTimer(None, 0, 2000, None);
        let mut m = MSG::default();
        let mut atual = String::new();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if m.message != WM_TIMER { DispatchMessageW(&m); continue; }
            // O processo que mostra os avisos fecha e abre de vez em quando.
            if let Some((p, x)) = g && WaitForSingleObject(p, 0) == WAIT_OBJECT_0 { let _ = UnhookWinEvent(x); let _ = CloseHandle(p); JANELA.store(0, Relaxed); DESDE.store(0, Relaxed); g = None; }
            if g.is_none() && let Some(id) = processo() && let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, id) {
                g = Some((p, SetWinEventHook(EVENT_OBJECT_DESTROY, EVENT_OBJECT_UNCLOAKED, None, Some(mexeu), id, 0, WINEVENT_OUTOFCONTEXT)));
            }
            // Chamadas e alarmes ficam até você responder: esses voltam para a tela, com os botões.
            // Várias seguidas usam a mesma janela, então o tempo conta por aviso.
            if DESDE.load(Relaxed) > 0 && !DEVOLVIDA.load(Relaxed) && let Ok(n) = aviso_atual().and_then(|e| e.CurrentName()) {
                let n = String::from_utf16_lossy(&n);
                if n != atual { atual = n; DESDE.store(agora(), Relaxed); }
            }
            let d = DESDE.load(Relaxed);
            if d > 0 && !DEVOLVIDA.load(Relaxed) && agora().saturating_sub(d) > dura.clamp(5, 300) as u64 * 1000 + 2500 {
                if escondida(janela()) { DESDE.store(0, Relaxed); } else { mostrar_nativa(); }
            }
        }
    }
}
fn mostrar_nativa() {
    DEVOLVIDA.store(true, Relaxed);
    let (x, y) = *LUGAR.lock().unwrap();
    mover(janela(), x, y);
}
/// O Prisma vai fechar: um aviso que ainda esteja fora da tela volta para o lugar.
pub fn devolver() { if DESDE.load(Relaxed) > 0 && !DEVOLVIDA.load(Relaxed) { mostrar_nativa(); } }

/// Clica no aviso do Windows, para abrir a mensagem certa. Se ele já saiu, abre o programa.
pub fn abrir(n: &Notif) {
    let n = n.clone();
    std::thread::spawn(move || {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        if clicar(&n).is_err() && !n.aumid.is_empty() { crate::sistema::abrir(&caminho(&n)); }
        apagar(n.id);
    });
}
pub fn caminho(n: &Notif) -> String { format!(r"shell:AppsFolder\{}", n.aumid) }
fn aviso_atual() -> Result<IUIAutomationElement> {
    let h = janela();
    if h.is_invalid() || escondida(h) { return Err(E_FAIL.into()); }
    unsafe {
        let a: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
        let c = a.CreatePropertyCondition(UIA_ClassNamePropertyId, &VARIANT::from("FlexibleToastView"))?;
        a.ElementFromHandle(h)?.FindFirst(TreeScope_Descendants, &c)
    }
}
fn clicar(n: &Notif) -> Result<()> {
    unsafe {
        let e = aviso_atual()?;
        // Pode já ser outra, que chegou depois.
        if !String::from_utf16_lossy(&e.CurrentName()?).contains(&n.titulo) { return Err(E_FAIL.into()); }
        e.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)?.Invoke()
    }
}

/// O código em um texto que fala de código. Preços, datas, horas e telefones não contam.
pub fn codigo(texto: &str) -> Option<String> {
    let c: Vec<char> = texto.chars().collect();
    let baixo: Vec<char> = c.iter().map(|x| match x.to_ascii_lowercase() { 'ó' | 'Ó' => 'o', 'ç' | 'Ç' => 'c', 'ã' | 'Ã' => 'a', x => x }).collect();
    let chaves = ["codigo", "code", "verificacao", "verification", "otp", "token", "2fa", "autenticacao"];
    let onde: Vec<usize> = chaves.iter().flat_map(|k| { let k: Vec<char> = k.chars().collect(); let n = k.len(); baixo.windows(n).enumerate().filter(move |(_, w)| *w == k.as_slice()).map(|x| x.0).collect::<Vec<_>>() }).collect();
    if onde.is_empty() { return None; }
    let mut melhor: Option<(usize, String)> = None;
    let mut i = 0;
    while i < c.len() {
        if !c[i].is_ascii_digit() { i += 1; continue; }
        let de = i;
        while i < c.len() && c[i].is_ascii_digit() { i += 1; }
        let mut s: String = c[de..i].iter().collect();
        // "123 456" e "123-456" são um código só.
        if s.len() == 3 && i + 3 < c.len() && matches!(c[i], ' ' | '-') && c[i + 1..i + 4].iter().all(|x| x.is_ascii_digit()) && c.get(i + 4).is_none_or(|x| !x.is_ascii_digit()) { s.extend(&c[i + 1..i + 4]); i += 4; }
        if !(4..=8).contains(&s.len()) { continue; }
        let antes = c[..de].iter().rev().find(|x| **x != ' ');
        let colado = |x: Option<&char>, y: Option<&char>| x.is_some_and(|x| ",./:-".contains(*x)) && y.is_some_and(|y| y.is_ascii_digit());
        if antes == Some(&'$') || colado(c.get(i), c.get(i + 1)) || (de > 1 && colado(c.get(de - 1), c.get(de - 2))) { continue; }
        let longe = onde.iter().map(|o| o.abs_diff(de)).min().unwrap_or(usize::MAX);
        if melhor.as_ref().is_none_or(|m| longe < m.0) { melhor = Some((longe, s)); }
    }
    melhor.map(|m| m.1)
}

#[cfg(test)]
mod testes {
    use super::codigo;
    #[test]
    fn codigos() {
        for (t, r) in [("Seu código é 482913", "482913"), ("Use 123-456 como código de verificação", "123456"), ("G-551200 is your verification code", "551200"), ("Compra de R$ 1500 aprovada. Código: 9081", "9081"), ("CÓDIGO 77 12 e 4410", "4410")] { assert_eq!(codigo(t).as_deref(), Some(r), "{t}"); }
        for t in ["Reunião às 15:00 na sala 4021", "Código promocional", "Código válido até 12/05/2027", "Seu código expira em 10 minutos", ""] { assert_eq!(codigo(t), None, "{t}"); }
    }
}
