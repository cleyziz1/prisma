//! Recados das linhas de execução de fundo para a barra.
use std::sync::Mutex;
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const WM_CARTA: u32 = WM_APP + 11;
pub enum Carta {
    Recado(&'static str, String),
    /// Programa, nome e novo volume (de 0 a 1).
    VolumeApp(String, String, f32),
    SemVolume(f32),
    /// Música e as linhas com o segundo em que começam.
    Letra(String, Vec<(f64, String)>),
    /// A capa em alta definição chegou.
    Capa,
    /// O programa aberto por este caminho usa esta chave.
    Aprendi(String, String),
    /// Versão nova do Prisma, e se foi você quem mandou procurar.
    Nova(crate::atualizar::Nova, bool),
    Trocado(std::path::PathBuf),
    NaoTrocou(&'static str),
    Notif(crate::avisos::Notif),
    /// Downloads que mudaram de lugar (de, para), se foi para desfazer e quantos eram.
    Organizou(Vec<(String, String)>, bool, usize),
    Olhada(Box<crate::olhada::Olhada>),
    /// A lista de notificações mudou; quantas são novas.
    Avisos(usize),
    /// Se a chamada foi desligada, e o programa dela (chave e caminho).
    Desligou(bool, String, String),
    /// Botão direito em um pet: qual, e onde ele está na tela.
    MenuPet(usize, f32),
}
static CAIXA: Mutex<Vec<Carta>> = Mutex::new(vec![]);
static BARRA: AtomicIsize = AtomicIsize::new(0);

pub fn iniciar(barra: HWND) { BARRA.store(barra.0 as isize, Relaxed); }
pub fn enviar(c: Carta) {
    CAIXA.lock().unwrap().push(c);
    unsafe { let _ = PostMessageW(Some(HWND(BARRA.load(Relaxed) as *mut _)), WM_CARTA, WPARAM(0), LPARAM(0)); }
}
pub fn abrir() -> Vec<Carta> { std::mem::take(&mut *CAIXA.lock().unwrap()) }
