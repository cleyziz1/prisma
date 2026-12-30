//! Depois de um clique que abre algo, a barra automática e o quadro dos programas em segundo plano ficam
//! no lugar até a janela aparecer: quem clicou no ícone errado escolhe outro sem ter que chamar a barra de novo.
use super::*;

/// O que havia na tela na hora do clique, para saber quando algo novo abriu.
pub struct Espera { bandeja: bool, desde: Instant, parado: Instant, antes: isize, janelas: Vec<isize> }
/// Último programa que o Prisma mandou abrir; quem abre é outra linha de execução.
static ABRINDO: Mutex<Option<Espera>> = Mutex::new(None);
/// Tempo máximo com a barra à espera de um programa, e do quadro sem menu nem janela.
const PROGRAMA: Duration = Duration::from_secs(10);
const QUADRO: Duration = Duration::from_secs(6);

fn janelas() -> Vec<HWND> {
    unsafe extern "system" fn junta(h: HWND, l: LPARAM) -> windows::core::BOOL { unsafe { (*(l.0 as *mut Vec<HWND>)).push(h); } true.into() }
    let mut v: Vec<HWND> = vec![];
    unsafe { let _ = EnumWindows(Some(junta), LPARAM(&mut v as *mut _ as isize)); }
    v.retain(|h| !minha(*h) && sistema::do_usuario(*h));
    v
}
fn minha(h: HWND) -> bool { let mut p = 0; unsafe { GetWindowThreadProcessId(h, Some(&mut p)); } p == std::process::id() }
fn area_de_trabalho(h: HWND) -> bool { matches!(sistema::classe(h).as_str(), "Progman" | "WorkerW") }
/// Algum menu comum do Windows aberto, de qualquer programa.
fn menu_aberto() -> bool {
    let mut h = None;
    for _ in 0..64 {
        match unsafe { FindWindowExW(None, h, w!("#32768"), None) } { Ok(m) if !m.is_invalid() => { if unsafe { IsWindowVisible(m) }.as_bool() { return true; } h = Some(m); } _ => return false }
    }
    false
}

impl Espera {
    fn nova(bandeja: bool) -> Espera {
        let v = janelas();
        let f = unsafe { GetForegroundWindow() };
        let antes = if !f.is_invalid() && !minha(f) { f } else { v.first().copied().unwrap_or_default() };
        Espera { bandeja, desde: Instant::now(), parado: Instant::now(), antes: antes.0 as isize, janelas: v.iter().map(|h| h.0 as isize).collect() }
    }
    /// Uma janela nova, ou uma que já existia e veio para a frente.
    fn abriu(&self, frente: HWND, agora: &[HWND]) -> bool {
        agora.iter().any(|h| !self.janelas.contains(&(h.0 as isize))) || agora.contains(&frente) && frente.0 as isize != self.antes
    }
}
/// Chamado antes de abrir um programa.
pub fn abrindo() { *ABRINDO.lock().unwrap() = Some(Espera::nova(false)); }

#[derive(Debug, PartialEq)]
enum Faz { Fica, Espera, Fecha }
/// O destino do quadro. `em_cima`: o mouse está nele ou na barra; `nele`: o teclado está com o Prisma.
fn decidir(menu: bool, abriu: bool, fora: bool, em_cima: bool, nele: bool) -> Faz {
    if menu { Faz::Fica } else if abriu { Faz::Fecha } else if em_cima || nele { Faz::Fica } else if fora { Faz::Fecha } else { Faz::Espera }
}

impl App {
    pub fn esperar_bandeja(&mut self) { self.espera = Some(Espera::nova(true)); }
    pub fn espera_bandeja(&self) -> bool { self.espera.as_ref().is_some_and(|e| e.bandeja) && self.painel.as_ref().is_some_and(|p| p.tipo == Tipo::Bandeja && p.fechando.is_none()) }
    pub fn conferir_espera(&mut self) {
        if let Some(e) = ABRINDO.lock().unwrap().take() { self.espera = Some(e); }
        let quadro = self.espera_bandeja();
        let Some(e) = &mut self.espera else { return };
        let (frente, agora) = (unsafe { GetForegroundWindow() }, janelas());
        let abriu = e.abriu(frente, &agora);
        if !e.bandeja { if abriu || e.desde.elapsed() > PROGRAMA { self.espera = None; } return; }
        if !quadro { self.espera = None; return; }
        let mut p = POINT::default();
        let sob = unsafe { let _ = GetCursorPos(&mut p); WindowFromPoint(p) };
        let faz = decidir(menu_aberto(), abriu, agora.contains(&frente) || area_de_trabalho(frente), sob == self.sup.hwnd || sob == self.barra.hwnd, minha(frente));
        if faz == Faz::Fica { e.parado = Instant::now(); }
        if faz == Faz::Fecha || e.parado.elapsed() > QUADRO { self.espera = None; self.fechar_painel(); }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn quadro_fica_ate_abrir() {
        // Menu aberto: fica, mesmo que o programa tenha vindo para a frente com ele.
        assert_eq!(decidir(true, true, true, false, false), Faz::Fica);
        // O programa abriu: some, mesmo com o mouse em cima.
        assert_eq!(decidir(false, true, true, true, false), Faz::Fecha);
        // Menu fechado com Esc e o mouse no quadro: fica para escolher outro.
        assert_eq!(decidir(false, false, true, true, false), Faz::Fica);
        // Clicou em outra janela: some.
        assert_eq!(decidir(false, false, true, false, false), Faz::Fecha);
        // Escolheu algo no menu e a janela ainda não veio: espera.
        assert_eq!(decidir(false, false, false, false, false), Faz::Espera);
    }
    #[test]
    fn percebe_o_que_abriu() {
        let h = |n: isize| HWND(n as *mut _);
        let e = Espera { bandeja: false, desde: Instant::now(), parado: Instant::now(), antes: 1, janelas: vec![1, 2] };
        assert!(!e.abriu(h(1), &[h(1), h(2)]));
        assert!(e.abriu(h(2), &[h(2), h(1)]), "a que já existia veio para a frente");
        assert!(e.abriu(h(1), &[h(1), h(2), h(3)]), "janela nova");
        assert!(!e.abriu(h(9), &[h(1), h(2)]), "janela oculta do dono do menu não conta");
        assert!(!e.abriu(h(1), &[h(1)]), "fechar uma janela não é abrir");
    }
}
