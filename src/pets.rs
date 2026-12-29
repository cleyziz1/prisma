//! Pets em pixel art que passeiam em cima da barra. Cada um é uma janelinha própria, em outra linha de
//! execução: nada da barra é redesenhado, e com todos parados o programa quase não acorda.
use super::*;
use correio::{Carta, enviar};
use std::sync::OnceLock;
use std::sync::atomic::AtomicU32;
use windows::Win32::System::Threading::GetCurrentThreadId;

pub const LADO: usize = 24;
pub const QUANTOS: usize = 5;
/// Mais que isso lota a barra.
pub const MAX: u8 = 12;
const WM_MUDOU: u32 = WM_APP + 40;
const GRAVIDADE: f32 = 2400.0;

pub struct Anim { pub ms: u32, pub quadros: Vec<Imagem> }
/// `pe` é quantas linhas vazias o desenho tem embaixo; `esq`, se ele olha para a esquerda.
pub struct Especie { pub id: &'static str, pub nome: &'static str, pub tipo: &'static str, pub gesto: &'static str, intervalo: f32, vel: f32, esq: bool, pe: usize, pub anims: [Anim; 3] }

pub fn todos() -> &'static [Especie] {
    static V: OnceLock<Vec<Especie>> = OnceLock::new();
    V.get_or_init(|| include_str!("pets.txt").split("\n#").skip(1).filter_map(ler).collect())
}
fn ler(s: &'static str) -> Option<Especie> {
    // Com quebras de linha do Windows, a última linha do bloco ficaria com um ponto a mais.
    let mut l = s.trim_end_matches(['\r', '\n']).lines();
    let c: Vec<&str> = l.next()?.split('|').collect();
    let [id, nome, tipo, gesto, intervalo, vel, lado] = c[..] else { return None };
    let tinta: HashMap<u8, [u8; 4]> = l.next()?.split(' ').filter_map(|p| {
        let (k, h) = p.split_once('=')?;
        let h = u32::from_str_radix(h, 16).ok()?;
        Some((*k.as_bytes().first()?, [h as u8, (h >> 8) as u8, (h >> 16) as u8, 255]))
    }).collect();
    let (mut anims, mut linhas) = (vec![], vec![]);
    for x in l {
        if let Some(a) = x.strip_prefix('@') { anims.push(Anim { ms: a.split_once(' ')?.1.parse().ok()?, quadros: vec![] }); continue; }
        linhas.push(x);
        if linhas.len() == LADO {
            let px = linhas.drain(..).flat_map(|r| r.bytes()).flat_map(|b| tinta.get(&b).copied().unwrap_or([0; 4])).collect();
            anims.last_mut()?.quadros.push(Imagem { w: LADO as u32, h: LADO as u32, px });
        }
    }
    let pe = (0..LADO).rev().take_while(|y| anims[0].quadros[0].px[y * LADO * 4..][..LADO * 4].iter().all(|b| *b == 0)).count();
    Some(Especie { id, nome, tipo, gesto, intervalo: intervalo.parse().ok()?, vel: vel.parse().ok()?, esq: lado == "esq", pe, anims: anims.try_into().ok()? })
}
/// Cada ponto do desenho vira um quadrado de `k` pixels.
fn ampliar(i: &Imagem, k: usize, vira: bool) -> Imagem {
    let (w, h) = (i.w as usize, i.h as usize);
    let mut px = Vec::with_capacity(w * h * k * k * 4);
    for y in 0..h * k { for x in 0..w * k {
        let x = if vira { w - 1 - x / k } else { x / k };
        px.extend_from_slice(&i.px[(y / k * w + x) * 4..][..4]);
    } }
    Imagem { w: (w * k) as u32, h: (h * k) as u32, px }
}

/// O que os pets precisam saber: quais são, como andam e onde está o chão, em pixels da tela.
#[derive(Clone, PartialEq, Default, Debug)]
pub struct Cena { pub qtd: [u8; QUANTOS], pub ponto: i32, pub vel: f32, pub gestos: f32, pub anda: bool, pub mouse: bool, pub visivel: bool, pub largura: f32, pub chao: f32, pub degrau: Option<(f32, f32, f32)>, pub esc: f32 }
impl Cena {
    /// O chão embaixo do ponto `x`: a barra, onde ela existe, ou o rodapé da tela.
    fn piso(&self, x: f32) -> f32 { match self.degrau { Some((a, b, y)) if x >= a && x <= b => y, _ => self.chao } }
}
static CENA: Mutex<Option<Cena>> = Mutex::new(None);
static FIO: AtomicU32 = AtomicU32::new(0);
static GESTO: AtomicU32 = AtomicU32::new(0);
/// Janelas dos pets, para a barra ficar sempre logo abaixo delas.
pub static JANELAS: Mutex<Vec<isize>> = Mutex::new(vec![]);

pub fn situar(c: Cena) {
    let mut a = CENA.lock().unwrap();
    if a.as_ref() == Some(&c) { return; }
    // Sem nenhum pet escolhido a linha de execução nem começa.
    if a.is_none() { if c.qtd == [0; QUANTOS] { return; } std::thread::spawn(rodar); }
    *a = Some(c);
    avisar();
}
fn avisar() { let f = FIO.load(Ordering::Acquire); if f != 0 { unsafe { let _ = PostThreadMessageW(f, WM_MUDOU, WPARAM(0), LPARAM(0)); } } }
/// Pede o gesto a todos os da espécie.
pub fn gesto(e: usize) { GESTO.fetch_or(1 << e, Ordering::AcqRel); avisar(); }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Faz { Parado, Anda, Gesto }
struct Pet { e: usize, sup: Superficie, faz: Faz, quadro: usize, ate_quadro: f32, ate_mudar: f32, ate_gesto: f32, direita: bool, x: f32, y: f32, vy: f32, no_ar: bool, segura: Option<(f32, f32, bool)>, novo: bool, posto: (i32, i32) }
struct Mundo { v: Vec<Pet>, cena: Cena, acaso: u32 }
thread_local!(static MUNDO: RefCell<Option<Mundo>> = const { RefCell::new(None) });

impl Mundo {
    fn sorte(&mut self, de: f32, ate: f32) -> f32 {
        let mut x = self.acaso;
        x ^= x << 13; x ^= x >> 17; x ^= x << 5;
        self.acaso = x;
        de + (ate - de) * (x as f32 / u32::MAX as f32)
    }
    /// Refaz a turma quando a escolha muda; quem já está na tela continua onde estava.
    fn atualizar(&mut self) {
        let Some(c) = CENA.lock().unwrap().clone() else { return };
        let lado = LADO as i32 * c.ponto;
        let mudou_tam = c.ponto != self.cena.ponto;
        let (some, mouse) = (!c.visivel, c.mouse);
        self.cena = c;
        for e in 0..QUANTOS {
            let quer = self.cena.qtd[e] as usize;
            while self.v.iter().filter(|p| p.e == e).count() > quer { if let Some(i) = self.v.iter().rposition(|p| p.e == e) { self.v.remove(i).sup.fechar(); } }
            while self.v.iter().filter(|p| p.e == e).count() < quer {
                let Ok(sup) = Superficie::nova("PrismaPet", false, lado, lado) else { break };
                let x = self.sorte(0.2, 0.8) * self.cena.largura;
                let (a, b) = (self.sorte(1.0, 4.0), self.sorte(3.0, todos()[e].intervalo));
                let direita = self.sorte(0.0, 1.0) > 0.5;
                // O novo cai do alto até o chão.
                let y = self.cena.piso(x) - 220.0 * self.cena.esc;
                self.v.push(Pet { e, sup, faz: Faz::Parado, quadro: 0, ate_quadro: 0.0, ate_mudar: a, ate_gesto: b, direita, x, y, vy: 0.0, no_ar: true, segura: None, novo: true, posto: (i32::MIN, 0) });
            }
        }
        for p in &mut self.v {
            if mudou_tam { let _ = p.sup.redimensionar(lado, lado); }
            p.novo = true;
            unsafe {
                let ex = GetWindowLongPtrW(p.sup.hwnd, GWL_EXSTYLE);
                let t = WS_EX_TRANSPARENT.0 as isize;
                SetWindowLongPtrW(p.sup.hwnd, GWL_EXSTYLE, if mouse { ex & !t } else { ex | t });
                let _ = ShowWindow(p.sup.hwnd, if some { SW_HIDE } else { SW_SHOWNA });
            }
        }
        *JANELAS.lock().unwrap() = self.v.iter().map(|p| p.sup.hwnd.0 as isize).collect();
    }
    /// Avança o tempo e devolve em quantos milissegundos algo muda de novo.
    fn passo(&mut self, dt: f32) -> u32 {
        if !self.cena.visivel || self.v.is_empty() { return INFINITE; }
        let pedidos = GESTO.swap(0, Ordering::AcqRel);
        let c = self.cena.clone();
        let mut espera = 400.0f32;
        for i in 0..self.v.len() {
            let sorteios = [self.sorte(0.0, 1.0), self.sorte(2.6, 5.2), self.sorte(1.8, 3.8), self.sorte(0.0, 1.0)];
            let p = &mut self.v[i];
            let esp = &todos()[p.e];
            if pedidos & 1 << p.e != 0 && p.faz != Faz::Gesto { (p.faz, p.quadro, p.ate_quadro) = (Faz::Gesto, 0, 0.0); p.novo = true; }
            andar(p, esp, &c, dt, sorteios);
            let a = &esp.anims[p.faz as usize];
            let k = c.ponto as usize;
            if p.novo { p.sup.pintar(&ampliar(&a.quadros[p.quadro % a.quadros.len()], k, p.direita == esp.esq)); }
            let onde = ((p.x - (LADO * k) as f32 / 2.0).round() as i32, (p.y - ((LADO - esp.pe) * k) as f32).round() as i32);
            if p.novo || onde != p.posto { p.sup.mostrar(onde.0, onde.1, 1.0); p.posto = onde; }
            p.novo = false;
            // Andando, espera só o próximo pixel; parado, o próximo quadro.
            espera = espera.min(if p.no_ar || p.segura.is_some() { 8.0 } else if p.faz == Faz::Anda { 1000.0 / (esp.vel * c.vel * c.esc).max(10.0) } else { p.ate_quadro * 1000.0 });
        }
        espera.clamp(6.0, 400.0) as u32
    }
}
/// Um pet, um instante: escolhe o que fazer, troca o quadro, anda e cai.
fn andar(p: &mut Pet, esp: &Especie, c: &Cena, dt: f32, [chance, t_anda, t_para, lado]: [f32; 4]) {
    p.ate_quadro -= dt;
    if p.ate_quadro <= 0.0 {
        let a = &esp.anims[p.faz as usize];
        p.ate_quadro = a.ms as f32 / 1000.0 / if p.faz == Faz::Anda { c.vel.max(0.5) } else { 1.0 };
        p.quadro += 1;
        p.novo = true;
        if p.faz == Faz::Gesto && p.quadro >= a.quadros.len() { (p.faz, p.quadro, p.ate_mudar, p.ate_gesto) = (Faz::Parado, 0, t_para, esp.intervalo * c.gestos); }
    }
    if p.segura.is_some() { return; }
    if p.faz != Faz::Gesto {
        (p.ate_mudar, p.ate_gesto) = (p.ate_mudar - dt, p.ate_gesto - dt);
        if p.ate_gesto <= 0.0 && !p.no_ar { (p.faz, p.quadro, p.ate_quadro) = (Faz::Gesto, 0, 0.0); }
        else if p.ate_mudar <= 0.0 {
            (p.faz, p.ate_mudar) = if c.anda && chance < 0.62 { p.direita = lado > 0.5; (Faz::Anda, t_anda) } else { (Faz::Parado, t_para) };
            (p.quadro, p.ate_quadro) = (0, 0.0);
        } else if p.faz == Faz::Anda && !c.anda { (p.faz, p.ate_mudar) = (Faz::Parado, t_para); }
    }
    let meio = (LADO as i32 * c.ponto) as f32 / 2.0;
    if p.faz == Faz::Anda { p.x += esp.vel * c.vel * c.esc * dt * if p.direita { 1.0 } else { -1.0 }; }
    if p.x < meio { p.x = meio; if !p.direita { p.direita = true; p.novo = true; } }
    if p.x > c.largura - meio { p.x = (c.largura - meio).max(meio); if p.direita { p.direita = false; p.novo = true; } }
    let g = GRAVIDADE * c.esc;
    let piso = c.piso(p.x);
    if !p.no_ar && (p.y - piso).abs() > 0.5 {
        p.no_ar = true;
        // O chão subiu: um pulo que passa um pouco da altura. Desceu: só cai.
        p.vy = if p.y > piso { -(2.0 * g * (p.y - piso + 14.0 * c.esc)).sqrt() } else { 0.0 };
    }
    if p.no_ar {
        p.vy += g * dt;
        p.y += p.vy * dt;
        if p.vy >= 0.0 && p.y >= piso { (p.y, p.vy, p.no_ar) = (piso, 0.0, false); }
    }
}

fn rodar() {
    unsafe {
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(janela_pet), lpszClassName: w!("PrismaPet"), hCursor: LoadCursorW(None, IDC_HAND).unwrap_or_default(), ..Default::default() });
        let mut m = MSG::default();
        let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE); // cria a fila antes de dizer onde ela está
        FIO.store(GetCurrentThreadId(), Ordering::Release);
        let semente = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.subsec_nanos()) | 1;
        MUNDO.with(|w| *w.borrow_mut() = Some(Mundo { v: vec![], cena: Cena::default(), acaso: semente }));
        let com = |f: &mut dyn FnMut(&mut Mundo)| MUNDO.with(|w| if let Some(w) = w.borrow_mut().as_mut() { f(w) });
        com(&mut |w| w.atualizar());
        let mut antes = Instant::now();
        loop {
            let dt = antes.elapsed().as_secs_f32().min(0.45);
            antes = Instant::now();
            let mut espera = INFINITE;
            com(&mut |w| espera = w.passo(dt));
            MsgWaitForMultipleObjects(None, false, espera, QS_ALLINPUT);
            // Depois de um descanso longo o tempo parado não conta.
            if espera == INFINITE { antes = Instant::now(); }
            let mut mudou = false;
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                if m.message == WM_QUIT { return; }
                if m.hwnd.is_invalid() && m.message == WM_MUDOU { mudou = true; } else { DispatchMessageW(&m); }
            }
            if mudou { com(&mut |w| w.atualizar()); }
        }
    }
}

unsafe extern "system" fn janela_pet(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_MOUSEACTIVATE { return LRESULT(MA_NOACTIVATE as isize); }
    if msg == WM_CLOSE { return LRESULT(0); }
    if matches!(msg, WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSEMOVE | WM_RBUTTONUP | WM_CAPTURECHANGED) {
        let mut c = POINT::default();
        unsafe { let _ = GetCursorPos(&mut c); }
        let (cx, cy) = (c.x as f32, c.y as f32);
        let mut captura = None;
        MUNDO.with(|w| {
            let Ok(mut w) = w.try_borrow_mut() else { return };
            let Some(w) = w.as_mut() else { return };
            let esc = w.cena.esc;
            let Some(p) = w.v.iter_mut().find(|p| p.sup.hwnd == h) else { return };
            match msg {
                WM_LBUTTONDOWN => { p.segura = Some((cx - p.x, cy - p.y, false)); captura = Some(true); }
                WM_MOUSEMOVE => if let Some((dx, dy, mexeu)) = &mut p.segura {
                    if !*mexeu && (cx - *dx - p.x).hypot(cy - *dy - p.y) < 5.0 * esc { return; }
                    *mexeu = true;
                    if (cx - *dx - p.x).abs() > 1.0 { let d = cx - *dx > p.x; if d != p.direita { p.direita = d; p.novo = true; } }
                    (p.x, p.y) = (cx - *dx, cy - *dy);
                },
                // Um clique pede o gesto; arrastado, ele cai de onde foi solto.
                WM_LBUTTONUP => if let Some((_, _, mexeu)) = p.segura.take() {
                    if mexeu { (p.no_ar, p.vy) = (true, 0.0); } else if p.faz != Faz::Gesto { (p.faz, p.quadro, p.ate_quadro, p.novo) = (Faz::Gesto, 0, 0.0, true); }
                    captura = Some(false);
                },
                WM_CAPTURECHANGED => if p.segura.take().is_some_and(|s| s.2) { (p.no_ar, p.vy) = (true, 0.0); },
                _ => enviar(Carta::MenuPet(p.e, p.x / esc)),
            }
        });
        // Fora do empréstimo: estas chamadas voltam para cá.
        unsafe { match captura { Some(true) => { SetCapture(h); } Some(false) => { let _ = ReleaseCapture(); } None => {} } }
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(h, msg, wp, lp) }
}

impl App {
    /// Conta aos pets onde está o chão agora. Só tem efeito quando algo muda.
    pub fn situar_pets(&self) {
        let (eb, esc) = (self.esc_barra(), self.esc);
        let (modo, topo, dentro) = (self.cfg.op(Op::Barra), self.no_topo(), self.cfg.op(Op::PetLugar) == 1 && self.lateral() == 0);
        let (sh, h) = (self.sh as f32, self.barra_px() as f32);
        let folga = if self.cfg.op(Op::Formato) == 3 { 0.0 } else { (ALTURA - PILULA) / 2.0 * eb };
        let na_tela = self.visivel && !self.recolhida;
        let chao = match (dentro, topo) {
            (true, true) => h - folga - if na_tela { 0.0 } else { h },
            (true, false) => sh - folga + if na_tela { 0.0 } else { h },
            _ => if modo == 3 { sh - ALTURA * esc } else { sh },
        };
        let degrau = if dentro || topo || !na_tela || self.lateral() > 0 { None } else if self.cfg.op(Op::Formato) == 3 { Some((0.0, self.sw as f32, sh - h)) } else {
            let (a, b) = self.partes.iter().fold((f32::MAX, 0.0f32), |(a, b), p| (a.min(p.1), b.max(p.1 + p.2)));
            // Sem as pontas redondas, onde o pé ficaria no ar. A barra se ajeita aos poucos: arredonda para não avisar à toa.
            (b > a).then(|| (((a + 10.0) * eb / 4.0).round() * 4.0, ((b - 10.0) * eb / 4.0).round() * 4.0, (sh - h + folga).round()))
        };
        situar(Cena {
            qtd: self.cfg.pets, ponto: (([2.0, 3.0, 4.0, 5.0][self.cfg.op(Op::PetTam) as usize & 3] * esc).round() as i32).max(1),
            vel: [1.0, 0.6, 1.0, 1.7][self.cfg.op(Op::PetVel) as usize & 3], gestos: [2.5, 1.0, 0.4][self.cfg.op(Op::PetGesto) as usize % 3],
            anda: self.cfg.op(Op::PetVel) > 0, mouse: self.cfg.op(Op::PetMouse) == 1 && !dentro,
            visivel: self.livre && self.cfg.op(Op::Pets) == 1 && !(dentro && modo > 1), largura: self.sw as f32, chao, degrau, esc,
        });
    }
    /// A barra fica logo abaixo dos pets, sem nunca passar na frente deles.
    pub fn empilhar(&self) {
        let f = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        unsafe {
            let pets = JANELAS.lock().unwrap().clone();
            // Com um painel aberto eles ficam atrás dele.
            let sobe = self.painel.is_none() && !self.lanc_por_cima();
            let mut antes = HWND_TOPMOST;
            if sobe { for h in pets { if SetWindowPos(HWND(h as *mut _), Some(antes), 0, 0, 0, 0, f).is_ok() { antes = HWND(h as *mut _); } } }
            else if let Some(h) = pets.last() { antes = HWND(*h as *mut _); }
            let _ = SetWindowPos(self.barra.hwnd, Some(antes), 0, 0, 0, 0, f);
            if self.menus_na_tela { let _ = SetWindowPos(self.menus.hwnd, Some(if sobe { HWND_TOPMOST } else { self.barra.hwnd }), 0, 0, 0, 0, f); }
            let _ = SetWindowPos(self.ilha.sup.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, f);
        }
    }
    pub fn mudar_pet(&mut self, e: usize, d: i32) {
        let total: u8 = self.cfg.pets.iter().sum();
        if d > 0 && total >= MAX { return self.recado_curto("\u{E783}", "A barra já está cheia de pets"); }
        self.cfg.pets[e] = self.cfg.pets[e].saturating_add_signed(d as i8);
        if d > 0 { self.cfg.mudar(Op::Pets, 1); }
        self.cfg.salvar();
        self.situar_pets();
    }
    pub fn menu_pet(&mut self, e: usize, x: f32) {
        let p = &todos()[e];
        let i = |icone, nome: String, acao| Item { icone, nome, atalho: "".into(), acao };
        self.abrir_painel(Tipo::Menu(vec![
            i("\u{E734}", tr(p.gesto).to_string(), Acao::PetGesto(e)),
            i("\u{E710}", f!("Mais um {}", "One more {}", p.nome), Acao::PetMuda(e, 1)),
            i("\u{E738}", f!("Tirar {}", "Remove {}", p.nome), Acao::PetMuda(e, -1)),
            i("\u{E771}", tr("Escolher pets").into(), Acao::AbrirSecao(central::PETS)),
        ]), x);
    }
    /// Um quadro do pet para os desenhos do launcher, em pontos inteiros.
    pub fn desenhar_pet(&mut self, t: &Tela, e: usize, faz: usize, meio: f32, chao: f32, lado: f32, direita: bool) {
        let p = &todos()[e];
        let a = &p.anims[faz];
        let q = (self.inicio.elapsed().as_millis() / a.ms as u128) as usize % a.quadros.len();
        let b = match self.pets_img.get(&(e, faz, q)) { Some(b) => b.clone(), None => { let Some(b) = t.bitmap(&a.quadros[q]) else { return }; self.pets_img.insert((e, faz, q), b.clone()); b } };
        let esc = t.escala_atual();
        let k = (lado * esc / LADO as f32).round().max(1.0) / esc;
        let l = k * LADO as f32;
        t.pixelado(&b, R::new(((meio - l / 2.0) * esc).round() / esc, ((chao - k * (LADO - p.pe) as f32) * esc).round() / esc, l, l), direita == p.esq);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn os_cinco_pets() {
        let v = todos();
        assert_eq!(v.iter().map(|p| p.id).collect::<Vec<_>>(), ["kiko", "boba", "byte", "mochi", "puff"]);
        for p in v {
            assert_eq!(p.anims.each_ref().map(|a| a.quadros.len()), [2, 4, 5], "{}", p.id);
            assert!(p.anims.iter().flat_map(|a| &a.quadros).all(|q| q.px.len() == LADO * LADO * 4 && q.px.iter().any(|b| *b > 0)));
            assert!((1..6).contains(&p.pe) && p.vel > 0.0 && p.intervalo > 0.0);
        }
    }
    #[test]
    fn amplia_e_vira() {
        let i = Imagem { w: 2, h: 1, px: vec![1, 1, 1, 255, 2, 2, 2, 255] };
        let a = ampliar(&i, 2, true);
        assert_eq!((a.w, a.h, a.px[0], a.px[12]), (4, 2, 2, 1));
        assert_eq!(ampliar(&i, 1, false).px, i.px);
    }
    #[test]
    fn sobe_na_barra_e_cai() {
        let c = Cena { ponto: 2, vel: 1.0, gestos: 1.0, anda: true, visivel: true, largura: 1000.0, chao: 1000.0, degrau: Some((300.0, 700.0, 960.0)), esc: 1.0, ..Default::default() };
        let mut p = Pet { e: 0, sup: Superficie::com("Static", "t", WS_EX_LAYERED | WS_EX_TOOLWINDOW, WS_POPUP, None, 48, 48).unwrap(), faz: Faz::Anda, quadro: 0, ate_quadro: 0.1, ate_mudar: 1e6, ate_gesto: 1e6, direita: true, x: 250.0, y: 700.0, vy: 0.0, no_ar: true, segura: None, novo: true, posto: (0, 0) };
        let roda = |p: &mut Pet, s: f32| for _ in 0..(s * 100.0) as i32 { andar(p, &todos()[0], &c, 0.01, [0.5; 4]); };
        roda(&mut p, 1.0);
        assert_eq!((p.y, p.no_ar), (1000.0, false)); // caiu no rodapé
        roda(&mut p, 2.0);
        assert_eq!((p.y, p.no_ar), (960.0, false)); // pulou para cima da barra
        roda(&mut p, 12.0);
        assert_eq!(p.y, 1000.0); // desceu na outra ponta
        roda(&mut p, 12.0);
        assert!(!p.direita && p.x >= 24.0 && p.x <= 976.0); // voltou na borda da tela
    }
}
