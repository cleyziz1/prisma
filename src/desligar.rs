//! Desligar a chamada: aperta o botão de desligar do próprio programa, como um leitor de tela faria.
//! Nunca fecha nem encerra o programa; se o botão não for achado, quem chamou mostra a janela dele.
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::*;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
use windows::core::Result;

/// Só nomes inteiros, para nunca apertar algo parecido, como "Sair da conta".
const CLAROS: [&str; 24] = ["sair da chamada", "encerrar chamada", "encerrar a chamada", "desligar chamada", "desligar a chamada", "encerrar ligacao", "encerrar a ligacao", "sair da reuniao", "sair da ligacao",
    "leave call", "end call", "hang up", "leave meeting", "disconnect call", "end the call", "leave the call", "finalizar llamada", "salir de la llamada", "colgar", "raccrocher", "quitter l'appel", "sair da conversa de voz", "leave voice channel", "sair do canal de voz"];
/// Em um navegador estes nomes podem ser de qualquer página; só valem nos outros programas.
const CURTOS: [&str; 5] = ["desconectar", "disconnect", "desligar", "desconectarse", "se deconnecter"];
const NAVEGADORES: [&str; 9] = ["chrome.exe", "msedge.exe", "brave.exe", "firefox.exe", "opera.exe", "vivaldi.exe", "arc.exe", "zen.exe", "chromium.exe"];

fn e_navegador(exe: &str) -> bool { let n = exe.rsplit('\\').next().unwrap_or_default().to_lowercase(); n.is_empty() || NAVEGADORES.contains(&n.as_str()) }

fn serve(nome: &str, id: &str, navegador: bool) -> bool {
    let n = crate::apps::simples(nome.trim());
    // O Teams põe o atalho no nome; só com ele "Sair" quer dizer sair da chamada.
    let (base, atalho) = n.split_once(" (").map_or((n.as_str(), ""), |(a, b)| (a, b));
    id == "hangup-button" || CLAROS.contains(&base) || (atalho.starts_with("ctrl+shift+h") && matches!(base, "sair" | "leave")) || (!navegador && CURTOS.contains(&base))
}

fn apertar(uia: &IUIAutomation, h: HWND, navegador: bool) -> Result<bool> {
    unsafe {
        let so_botoes = uia.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(UIA_ButtonControlTypeId.0))?;
        let v = uia.ElementFromHandle(h)?.FindAll(TreeScope_Descendants, &so_botoes)?;
        for i in 0..v.Length()? {
            let e = v.GetElement(i)?;
            let nome = e.CurrentName().map(|s| String::from_utf16_lossy(&s)).unwrap_or_default();
            let id = e.CurrentAutomationId().map(|s| String::from_utf16_lossy(&s)).unwrap_or_default();
            if !serve(&nome, &id, navegador) || !e.CurrentIsEnabled().is_ok_and(|x| x.as_bool()) { continue; }
            if let Ok(p) = e.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId) && p.Invoke().is_ok() { return Ok(true); }
        }
        Ok(false)
    }
}

/// Procura nas janelas do programa em outra linha de execução e conta se conseguiu.
pub fn desligar(janelas: Vec<isize>, pronto: impl FnOnce(bool) + Send + 'static) {
    std::thread::spawn(move || {
        // Os da Store têm outra chave: vale o arquivo de quem abriu a janela. Sem descobrir, é tratado como navegador.
        let navegador = |h: HWND| { let mut pid = 0; unsafe { GetWindowThreadProcessId(h, Some(&mut pid)); } e_navegador(&crate::sistema::identificar(pid).exe) };
        let ok = unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER).is_ok_and(|uia| (0..4).any(|n| {
                // Programas feitos com Chromium só montam a lista de botões depois da primeira pergunta.
                if n > 0 { std::thread::sleep(std::time::Duration::from_millis(450)); }
                janelas.iter().map(|h| HWND(*h as *mut _)).any(|h| apertar(&uia, h, navegador(h)).unwrap_or(false))
            }))
        };
        pronto(ok);
    });
}

#[cfg(test)]
mod testes {
    use super::{e_navegador, serve};
    #[test]
    fn reconhece_navegadores() {
        assert!(e_navegador(r"C:\Program Files\WindowsApps\Mozilla.Firefox_1\Firefox.exe") && e_navegador("") && !e_navegador(r"C:\Discord\Discord.exe"));
    }
    #[test]
    fn so_o_botao_certo() {
        for (n, nav) in [("Desconectar", false), ("Sair da chamada", true), ("Leave call", true), ("Sair (Ctrl+Shift+H)", false), ("Encerrar ligação", false), ("Leave (Ctrl+Shift+H)", true)] { assert!(serve(n, "", nav), "{n}"); }
        for (n, nav) in [("Desconectar", true), ("Sair", false), ("Sair da conta", false), ("Leave server", false), ("Leave", true), ("", false), ("Fechar", false), ("Desconectar conta", false)] { assert!(!serve(n, "", nav), "{n}"); }
        assert!(serve("", "hangup-button", true));
    }
}
