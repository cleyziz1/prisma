//! Abrir junto com o Windows. O atalho na pasta Inicializar liga e desliga, e aparece no Gerenciador de
//! Tarefas; mas o Windows só chega nele depois de abrir todos os outros programas, às vezes quase um
//! minuto depois. Por isso uma tarefa de logon abre o Prisma junto com a área de trabalho. Se ela não
//! puder ser criada, o atalho abre sozinho, como antes. Nada disto pede administrador.
use super::*;
use std::path::Path;
use windows::Win32::System::Registry::*;
use windows::Win32::System::TaskScheduler::*;
use windows::core::{BSTR, HSTRING};

/// O que o atalho e a tarefa passam ao Prisma: quem chegar em segundo sai sem abrir nada.
pub const ARGUMENTO: &str = "--inicio";

/// Cada conta do PC tem a sua tarefa.
fn nome() -> String {
    let u: String = std::env::var("USERNAME").unwrap_or_default().chars().filter(|c| !r#"\/:*?"<>|"#.contains(*c)).collect();
    format!("Prisma ({u})")
}
fn conta() -> String { format!("{}\\{}", std::env::var("USERDOMAIN").unwrap_or_default(), std::env::var("USERNAME").unwrap_or_default()) }
fn escapar(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }
fn pasta() -> Result<ITaskFolder> {
    unsafe {
        let s: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        let nada = Default::default();
        s.Connect(&nada, &nada, &nada, &nada)?;
        s.GetFolder(&BSTR::from("\\"))
    }
}
/// Prioridade 4 é a de um programa comum; sem ela a tarefa rodaria com menos processador e disco que os outros.
fn xml(exe: &Path) -> String {
    let (c, e, d) = (escapar(&conta()), escapar(&exe.to_string_lossy()), escapar(&exe.parent().unwrap_or(exe).to_string_lossy()));
    format!(r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
<RegistrationInfo><Description>Abre o Prisma junto com a area de trabalho</Description></RegistrationInfo>
<Triggers><LogonTrigger><Enabled>true</Enabled><UserId>{c}</UserId></LogonTrigger></Triggers>
<Principals><Principal id="Author"><UserId>{c}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
<Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries><AllowHardTerminate>false</AllowHardTerminate><ExecutionTimeLimit>PT0S</ExecutionTimeLimit><Priority>4</Priority></Settings>
<Actions Context="Author"><Exec><Command>{e}</Command><Arguments>{ARGUMENTO}</Arguments><WorkingDirectory>{d}</WorkingDirectory></Exec></Actions>
</Task>"#)
}
/// O programa que a tarefa abre.
fn da_tarefa(p: &ITaskFolder, nome: &str) -> Option<String> {
    let x = String::from_utf16_lossy(&unsafe { p.GetTask(&BSTR::from(nome)).ok()?.Xml().ok()? });
    Some(x.split_once("<Command>")?.1.split_once("</Command>")?.0.replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&"))
}
fn por_tarefa(p: &ITaskFolder, nome: &str, exe: &Path) -> Result<()> {
    let nada = Default::default();
    unsafe { p.RegisterTask(&BSTR::from(nome), &BSTR::from(xml(exe)), TASK_CREATE_OR_UPDATE.0, &nada, &nada, TASK_LOGON_INTERACTIVE_TOKEN, &nada)?; }
    Ok(())
}
fn igual(a: &str, exe: &Path) -> bool { a.trim_matches('"').eq_ignore_ascii_case(&exe.to_string_lossy()) }

/// Liga o início com o Windows para este programa.
pub fn ligar(exe: &Path) -> Result<()> {
    config::criar_atalho(exe, &config::atalho(), ARGUMENTO)?;
    let _ = pasta().and_then(|p| por_tarefa(&p, &nome(), exe));
    Ok(())
}
/// Tira a tarefa; com `so_de`, só se ela for desse programa.
pub fn tirar_tarefa(so_de: Option<&Path>) {
    let Ok(p) = pasta() else { return };
    let n = nome();
    if so_de.is_none_or(|e| da_tarefa(&p, &n).is_some_and(|a| igual(&a, e))) { unsafe { let _ = p.DeleteTask(&BSTR::from(n), 0); } }
}
/// Quem já abria com o Windows antes da tarefa existir, ou mudou o programa de pasta, passa a ter a tarefa certa.
pub fn conferir() {
    if loja::empacotado() { return; }
    std::thread::spawn(|| {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
        let Ok(exe) = std::env::current_exe() else { return };
        // O atalho de outra cópia do Prisma não é assunto desta.
        if !instalar::alvo(&config::atalho()).is_some_and(|a| igual(&a.to_string_lossy(), &exe)) { return; }
        let Ok(p) = pasta() else { return };
        if !da_tarefa(&p, &nome()).is_some_and(|a| igual(&a, &exe)) { let _ = ligar(&exe); }
    });
}
/// O início está ligado? O atalho também se desliga no Gerenciador de Tarefas, e a tarefa obedece.
fn ligado() -> bool {
    if !config::atalho().exists() { return false; }
    let (mut b, mut n) = ([0u8; 32], 32u32);
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder"), w!("Prisma.lnk"), RRF_RT_REG_BINARY, None, Some(b.as_mut_ptr() as _), Some(&mut n)) };
    // Ímpar é desligado; sem registro, está ligado.
    r.is_err() || b[0] & 1 == 0
}
/// Chamado pelo atalho ou pela tarefa. Verdadeiro se é este que deve abrir; espera a área de trabalho existir.
pub fn minha_vez() -> bool {
    if aberto() || !ligado() { return false; }
    unsafe {
        // Os dois podem chegar quase juntos. Fica reservado até este programa fechar.
        let trava = CreateMutexW(None, false, &HSTRING::from("PrismaInicio"));
        if trava.is_err() || GetLastError() == ERROR_ALREADY_EXISTS { return false; }
        // Antes da barra do Windows existir, a bandeja do Prisma ficaria no lugar dela.
        for _ in 0..3000 {
            if !GetShellWindow().is_invalid() && sistema::barras_originais().into_iter().any(|h| FindWindowExW(Some(h), None, w!("TrayNotifyWnd"), None).is_ok()) { break; }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    !aberto()
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn tarefa() {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        let n = format!("Prisma-teste-{}", std::process::id());
        let exe = std::env::temp_dir().join("Pasta & <teste>").join("prisma.exe");
        let p = pasta().unwrap();
        por_tarefa(&p, &n, &exe).unwrap();
        let achou = da_tarefa(&p, &n);
        let x = String::from_utf16_lossy(&unsafe { p.GetTask(&BSTR::from(&n)).unwrap().Xml().unwrap() });
        unsafe { p.DeleteTask(&BSTR::from(&n), 0).unwrap(); }
        assert!(igual(&achou.unwrap(), &exe));
        assert!(x.contains("<Priority>4</Priority>") && x.contains(ARGUMENTO) && !x.contains("HighestAvailable"), "{x}");
        assert!(da_tarefa(&p, &n).is_none());
    }
}
