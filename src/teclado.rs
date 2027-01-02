//! Alt+Tab, tecla Windows e Ctrl+Esc. Win+Alt com letras, Win+Ctrl+Alt com números e setas. O gancho de teclado só existe
//! enquanto uma das opções está ligada, e só olha para essas teclas: nada é guardado.
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering::Relaxed};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Shell::{AppVisibility, IAppVisibility};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Marca as teclas enviadas pelo próprio Prisma, para o gancho ignorá-las.
pub const MARCA: usize = 0x5052_534D;
/// Mensagens para a barra: wParam 0 confirma, 1 avança, 2 volta, 3 cancela, 4 abre ou fecha o
/// launcher, 5 o menu Iniciar nativo apareceu, 6 abre o painel do relógio, 7 a pesquisa, 8 a olhada em um arquivo,
/// 9 uma tecla no Alt+Tab e 10 uma trava que mudou (o lParam diz qual); de 20 em diante, os atalhos com Win+Alt.
pub const WM_TECLA: u32 = WM_APP + 4;
const NEUTRA: VIRTUAL_KEY = VIRTUAL_KEY(0xE8); // código sem função, evita abrir menus

static ALTTAB: AtomicBool = AtomicBool::new(false);
static WIN: AtomicBool = AtomicBool::new(false);
static ATALHOS: AtomicBool = AtomicBool::new(false);
static PESQUISA: AtomicBool = AtomicBool::new(false);
pub static OLHADA: AtomicBool = AtomicBool::new(false);
/// Avisar quando o Caps Lock ou o Num Lock mudam.
pub static TRAVAS: AtomicBool = AtomicBool::new(false);
static ESPACO: AtomicBool = AtomicBool::new(false);
/// Só quando foi a última tecla, para o espaço no meio de um nome digitado não contar.
static ULTIMA: AtomicU64 = AtomicU64::new(0);
static ESPACOS: AtomicBool = AtomicBool::new(false);
pub static BARRA_NATIVA: AtomicBool = AtomicBool::new(false);
static TROCANDO: AtomicBool = AtomicBool::new(false);
static WIN_DESCE: AtomicBool = AtomicBool::new(false);
static WIN_SO: AtomicBool = AtomicBool::new(false);
static BARRA: AtomicIsize = AtomicIsize::new(0);
static FIO: AtomicU32 = AtomicU32::new(0);

pub fn enviar(teclas: &[(VIRTUAL_KEY, bool)]) {
    let v: Vec<INPUT> = teclas.iter().map(|(vk, solta)| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: *vk, dwFlags: if *solta { KEYEVENTF_KEYUP } else { Default::default() }, dwExtraInfo: MARCA, ..Default::default() } },
    }).collect();
    unsafe { SendInput(&v, size_of::<INPUT>() as i32) };
}

/// Aperta uma tecla que não faz nada.
pub fn neutra() { enviar(&[(NEUTRA, false), (NEUTRA, true)]); }

static NATIVO_ATE: AtomicU64 = AtomicU64::new(0);
/// O próprio Prisma vai abrir algo do Windows: por um instante o menu nativo pode aparecer.
pub fn permitir_nativo() { NATIVO_ATE.store(unsafe { GetTickCount64() } + 1500, Relaxed); }

/// Rede de segurança: com um programa de administrador na frente o gancho não recebe as teclas e o
/// menu nativo abre. Aqui isso é percebido, e o launcher toma o lugar dele.
unsafe extern "system" fn frente_mudou(_: HWINEVENTHOOK, _: u32, h: HWND, _: i32, _: i32, _: u32, _: u32) {
    // Com a barra do Windows escolhida, o botão Iniciar dela continua valendo.
    if !WIN.load(Relaxed) || BARRA_NATIVA.load(Relaxed) || unsafe { GetTickCount64() } < NATIVO_ATE.load(Relaxed) { return; }
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(h, Some(&mut pid)); }
    let exe = crate::sistema::identificar(pid).exe.to_lowercase();
    if !exe.ends_with("startmenuexperiencehost.exe") && !exe.ends_with("searchhost.exe") { return; }
    // A pesquisa (Win+S) usa a mesma janela; só o Windows sabe dizer se é o menu. A espera fica
    // em outra linha de execução para nunca segurar o teclado.
    std::thread::spawn(|| unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        if let Ok(v) = CoCreateInstance::<_, IAppVisibility>(&AppVisibility, None, CLSCTX_INPROC_SERVER) {
            for _ in 0..15 {
                if v.IsLauncherVisible().is_ok_and(|x| x.as_bool()) {
                    // Fecha o nativo antes: ele fica acima de qualquer janela e seguraria o foco.
                    enviar(&[(VK_ESCAPE, false), (VK_ESCAPE, true)]);
                    for _ in 0..40 {
                        std::thread::sleep(std::time::Duration::from_millis(10));
                        if !v.IsLauncherVisible().is_ok_and(|x| x.as_bool()) { break; }
                    }
                    avisar(5);
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }
    });
}

fn avisar(o_que: usize) { avisar_com(o_que, 0); }
fn avisar_com(o_que: usize, vk: u16) { unsafe { let _ = PostMessageW(Some(HWND(BARRA.load(Relaxed) as *mut _)), WM_TECLA, WPARAM(o_que), LPARAM(vk as isize)); } }
/// As que o Alt+Tab usa: letras e espaço filtram, números escolhem, Backspace apaga e Delete fecha.
fn do_filtro(vk: VIRTUAL_KEY) -> bool { matches!(vk.0, 0x08 | 0x20 | 0x2E | 0x31..=0x39 | 0x41..=0x5A | 0x61..=0x69) }
fn apertada(k: VIRTUAL_KEY) -> bool { unsafe { GetAsyncKeyState(k.0 as i32) < 0 } }

/// Win+Alt com letras; Win+Ctrl+Alt com números e setas. Só combinações sem dono no Windows: com Win+Alt,
/// ele e a Game Bar usam B, D, F, G, H, K, M, R, T, W e Y, os números, as setas, Enter e Print Screen.
fn atalho(vk: VIRTUAL_KEY, ctrl: bool) -> Option<usize> {
    Some(match (ctrl, vk) {
        (true, v) if (VK_0.0..=VK_9.0).contains(&v.0) => (v.0 - VK_0.0) as usize,
        (true, VK_LEFT) => 15, (true, VK_RIGHT) => 16,
        (false, VK_N) => 10, (false, VK_S) => 11, (false, VK_A) => 12, (false, VK_X) => 13, (false, VK_C) => 14, (false, VK_L) => 17,
        (false, VK_E) => 18, (false, VK_J) => 19, (false, VK_V) => 20, (false, VK_O) => 21, (false, VK_P) => 22,
        _ => return None,
    })
}

/// Devolve `true` quando a tecla não deve seguir para o Windows.
fn tratar(k: &KBDLLHOOKSTRUCT, desce: bool) -> bool {
    let vk = VIRTUAL_KEY(k.vkCode as u16);
    let e_alt = matches!(vk, VK_MENU | VK_LMENU | VK_RMENU);
    if OLHADA.load(Relaxed) { olhada(vk, desce); }
    // Só ao soltar: aí a trava já mudou.
    if !desce && matches!(vk, VK_CAPITAL | VK_NUMLOCK) && TRAVAS.load(Relaxed) { avisar_com(10, vk.0); }
    if TROCANDO.load(Relaxed) {
        if e_alt && !desce { TROCANDO.store(false, Relaxed); avisar(0); return false; }
        if !e_alt && !apertada(VK_MENU) { TROCANDO.store(false, Relaxed); avisar(3); return false; } // a soltura do Alt se perdeu
        if do_filtro(vk) { if desce { avisar_com(9, vk.0); } return true; }
        let passo = match vk { VK_TAB if apertada(VK_SHIFT) => 2, VK_TAB | VK_RIGHT | VK_DOWN => 1, VK_LEFT | VK_UP => 2, VK_ESCAPE => 3, _ => return false };
        if desce { avisar(passo); }
        if passo == 3 { TROCANDO.store(false, Relaxed); }
        return true;
    }
    if ALTTAB.load(Relaxed) && vk == VK_TAB && desce && k.flags.contains(LLKHF_ALTDOWN) && !apertada(VK_CONTROL) {
        TROCANDO.store(true, Relaxed);
        enviar(&[(NEUTRA, false), (NEUTRA, true)]);
        avisar(if apertada(VK_SHIFT) { 2 } else { 1 });
        return true;
    }
    // O Ctrl junto não depende da marca do Alt: com os dois apertados, o Windows nem sempre a põe.
    if (ATALHOS.load(Relaxed) || ESPACOS.load(Relaxed)) && (k.flags.contains(LLKHF_ALTDOWN) || apertada(VK_MENU)) && (apertada(VK_LWIN) || apertada(VK_RWIN)) && !apertada(VK_SHIFT) {
        let n = atalho(vk, apertada(VK_CONTROL)).filter(|n| *n < 10 || ATALHOS.load(Relaxed)).unwrap_or(99);
        if n != 99 {
            // Sem a tecla neutra, soltar o Alt abriria o menu da janela da frente.
            if desce { WIN_SO.store(false, Relaxed); neutra(); avisar(20 + n); }
            return true;
        }
    }
    // Win+N é a central de notificações.
    if crate::avisos::MODO.load(Relaxed) < 2 && vk == VK_N && (apertada(VK_LWIN) || apertada(VK_RWIN)) && !apertada(VK_CONTROL) && !apertada(VK_SHIFT) && !apertada(VK_MENU) {
        if desce { WIN_SO.store(false, Relaxed); neutra(); avisar(6); }
        return true;
    }
    // Win+S e Win+Q são a pesquisa; com Shift, Win+S é a captura de tela e segue para o Windows.
    if PESQUISA.load(Relaxed) && matches!(vk, VK_S | VK_Q) && (apertada(VK_LWIN) || apertada(VK_RWIN)) && !apertada(VK_MENU) && !apertada(VK_CONTROL) && !apertada(VK_SHIFT) {
        // Só o primeiro aperto conta: segurar a tecla não abre e fecha sem parar.
        if desce && WIN_SO.swap(false, Relaxed) { neutra(); avisar(7); }
        return true;
    }
    // Ctrl+Esc é o outro atalho do menu Iniciar (com Shift é o Gerenciador de Tarefas).
    if WIN.load(Relaxed) && vk == VK_ESCAPE && apertada(VK_CONTROL) && !apertada(VK_SHIFT) && !apertada(VK_MENU) {
        if desce { avisar(4); }
        return true;
    }
    if matches!(vk, VK_LWIN | VK_RWIN) {
        if desce {
            if !WIN_DESCE.swap(true, Relaxed) { WIN_SO.store(true, Relaxed); }
        } else {
            WIN_DESCE.store(false, Relaxed);
            if WIN.load(Relaxed) && WIN_SO.swap(false, Relaxed) {
                // Solta a tecla "acompanhada", para o menu Iniciar não abrir junto.
                enviar(&[(NEUTRA, false), (NEUTRA, true), (vk, true)]);
                avisar(4);
                return true;
            }
        }
    } else if desce { WIN_SO.store(false, Relaxed); }
    false
}

/// Espaço no Explorador ou na área de trabalho. A tecla segue o caminho dela: o item já está selecionado.
fn olhada(vk: VIRTUAL_KEY, desce: bool) {
    if vk != VK_SPACE { if desce && (0x30..=0x5A).contains(&vk.0) { ULTIMA.store(unsafe { GetTickCount64() }, Relaxed); } return; }
    if !desce { ESPACO.store(false, Relaxed); return; }
    if ESPACO.swap(true, Relaxed) || [VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN].into_iter().any(apertada) || unsafe { GetTickCount64() }.saturating_sub(ULTIMA.load(Relaxed)) < 1200 { return; }
    if matches!(crate::sistema::classe(unsafe { GetForegroundWindow() }).as_str(), "CabinetWClass" | "Progman" | "WorkerW") { avisar(8); }
}

unsafe extern "system" fn gancho(n: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if n == HC_ACTION as i32 {
        let k = unsafe { &*(lp.0 as *const KBDLLHOOKSTRUCT) };
        if k.dwExtraInfo != MARCA && tratar(k, matches!(wp.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN)) { return LRESULT(1); }
    }
    unsafe { CallNextHookEx(None, n, wp, lp) }
}

pub fn iniciar(barra: HWND) {
    BARRA.store(barra.0 as isize, Relaxed);
    let (tx, rx) = std::sync::mpsc::channel();
    // Linha de execução própria: o teclado nunca espera pelo desenho da barra.
    std::thread::spawn(move || unsafe {
        let mut m = MSG::default();
        let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE); // cria a fila de mensagens
        FIO.store(GetCurrentThreadId(), Relaxed);
        let _ = tx.send(());
        // O Windows descarta em silêncio um gancho que demora; por isso prioridade alta aqui.
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        SetTimer(None, 0, 20_000, None);
        let mut g: Option<HHOOK> = None;
        let mut f: Option<HWINEVENTHOOK> = None;
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            if m.message == WM_TIMER {
                // E, por garantia, ele é refeito de tempos em tempos, com nenhuma tecla em uso.
                if g.is_some() && !TROCANDO.load(Relaxed) && !WIN_DESCE.load(Relaxed) && let Ok(novo) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(gancho), None, 0) {
                    if let Some(velho) = g.replace(novo) { let _ = UnhookWindowsHookEx(velho); }
                }
                continue;
            }
            if m.message != WM_APP { continue; }
            if WIN.load(Relaxed) && f.is_none() { f = Some(SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(frente_mudou), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS)); }
            if !WIN.load(Relaxed) && let Some(h) = f.take() { let _ = UnhookWinEvent(h); }
            let quer = ALTTAB.load(Relaxed) || WIN.load(Relaxed) || ATALHOS.load(Relaxed) || PESQUISA.load(Relaxed) || ESPACOS.load(Relaxed) || OLHADA.load(Relaxed) || TRAVAS.load(Relaxed) || crate::avisos::MODO.load(Relaxed) < 2;
            if quer && g.is_none() { g = SetWindowsHookExW(WH_KEYBOARD_LL, Some(gancho), None, 0).ok(); }
            if !quer && let Some(h) = g.take() { let _ = UnhookWindowsHookEx(h); }
        }
    });
    let _ = rx.recv();
}

/// `espacos`: há algum espaço guardado, para Win+Ctrl+Alt+número valer mesmo sem os outros atalhos.
pub fn configurar(alttab: bool, win: bool, atalhos: bool, pesquisa: bool, espacos: bool) {
    PESQUISA.store(pesquisa, Relaxed);
    ATALHOS.store(atalhos, Relaxed);
    ESPACOS.store(espacos, Relaxed);
    ALTTAB.store(alttab, Relaxed);
    WIN.store(win, Relaxed);
    unsafe { let _ = PostThreadMessageW(FIO.load(Relaxed), WM_APP, WPARAM(0), LPARAM(0)); }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn atalhos_sem_dono_no_windows() {
        for c in *b"BDFGHKMRTWY0123456789" { assert_eq!(atalho(VIRTUAL_KEY(c as u16), false), None, "Win+Alt+{}", c as char); }
        for v in [VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN, VK_RETURN, VK_SNAPSHOT] { assert_eq!(atalho(v, false), None); }
        let mut v: Vec<usize> = (0..=0xFFu16).flat_map(|c| [atalho(VIRTUAL_KEY(c), false), atalho(VIRTUAL_KEY(c), true)]).flatten().collect();
        v.sort();
        assert_eq!(v, (0..=22).collect::<Vec<_>>());
    }
}
