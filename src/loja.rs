//! O Prisma instalado pela loja da Microsoft: a pasta do programa é só de leitura, quem atualiza é a
//! loja e o início com o Windows passa pelo próprio Windows. Fora dela, nada disto muda o comportamento.
use std::path::PathBuf;
use std::sync::OnceLock;
use windows::ApplicationModel::{StartupTask, StartupTaskState};
use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFamilyName;
use windows::core::{HSTRING, PWSTR};

/// O nome da tarefa no `AppxManifest.xml`.
const TAREFA: &str = "PrismaInicio";
/// Onde o Windows mostra as atualizações da loja.
pub const ATUALIZACOES: &str = "ms-windows-store://downloadsandupdates";

fn familia() -> Option<&'static str> {
    static F: OnceLock<Option<String>> = OnceLock::new();
    F.get_or_init(|| {
        let (mut b, mut n) = ([0u16; 256], 256u32);
        let ok = unsafe { GetCurrentPackageFamilyName(&mut n, Some(PWSTR(b.as_mut_ptr()))) }.0 == 0;
        (ok && n > 1).then(|| String::from_utf16_lossy(&b[..n as usize - 1]))
    }).as_deref()
}
pub fn empacotado() -> bool { familia().is_some() }

/// Um arquivo pessoal: ao lado do programa ou, no pacote, na pasta que o Windows apaga ao desinstalar.
pub fn dado(nome: &str) -> Option<PathBuf> {
    let Some(f) = familia() else { return Some(std::env::current_exe().ok()?.with_file_name(nome)) };
    let p = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Packages").join(f).join("LocalState");
    let _ = std::fs::create_dir_all(&p);
    Some(p.join(nome))
}

/// Pergunta em outra linha: a resposta do Windows não pode esperar pela janela que a pediu.
fn com_tarefa<T: Send + 'static>(f: impl FnOnce(StartupTask) -> windows::core::Result<T> + Send + 'static) -> Option<T> {
    std::thread::spawn(move || StartupTask::GetAsync(&HSTRING::from(TAREFA))?.join().and_then(f)).join().ok()?.ok()
}
fn ligada(e: StartupTaskState) -> bool { matches!(e, StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy) }
pub fn inicia() -> bool { com_tarefa(|t| t.State()).is_some_and(ligada) }
/// Devolve como ficou: quem desligou pelo Gerenciador de Tarefas só consegue religar por lá.
pub fn iniciar_com_windows(sim: bool) -> bool {
    com_tarefa(move |t| if sim { t.RequestEnableAsync()?.join() } else { t.Disable()?; t.State() }).is_some_and(ligada)
}

#[cfg(test)]
mod testes {
    #[test]
    fn fora_da_loja() {
        assert!(!super::empacotado());
        let a = super::dado("prisma-dados.txt").unwrap();
        assert_eq!(a.parent(), std::env::current_exe().unwrap().parent());
    }
}
