//! Prisma: barra em cápsulas, cartão de música, painel rápido e janelas lado a lado.
#![windows_subsystem = "windows"]
#[macro_use]
mod idioma;
mod arte;
mod qr;
mod agenda;
mod animacao;
mod atualizar;
mod apps;
mod avisos;
mod baixando;
mod bandeja;
mod busca;
mod calc;
mod campo;
mod amostras;
mod cartao_midia;
mod cartoes;
mod capa_hd;
mod comandos;
mod lateral;
mod menus;
mod olhada;
mod organiza;
mod passagem;
mod pastas;
mod texto;
mod central;
mod config;
mod copias;
mod correio;
mod desenho;
mod desenhos;
mod desligar;
mod espera;
mod espacos;
mod ferramentas;
mod icones;
mod fila;
mod fontes;
mod ilha;
mod inicio;
mod instalador;
mod instalar;
mod lancador;
mod letra;
mod letras;
mod logo;
mod loja;
mod medir;
mod midia;
mod mosaico;
mod nitidez;
mod notas;
mod onda;
mod paineis;
mod pesquisa;
mod pets;
mod pessoal;
mod ponteiro;
mod prateleira;
mod previas;
mod reflexo;
mod sistema;
mod som;
mod teclado;
mod temas;
mod trocador;
mod unidades;
mod uso;
mod video;
mod vidro;
mod visor;
mod widgets;

use nitidez::Icone;
use config::{Config, Op};
use desenho::*;
use idioma::{ingles, tr};
use ilha::{Aviso, Ilha};
use lancador::Lancador;
use medir::medir;
use midia::{Cmd, Estado, Midia};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use trocador::Trocador;
use vidro::Vidro;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::ID2D1Bitmap;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::System::Com::*;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{Result, w};

// ---------- Aparência: mexa aqui para mudar o visual ----------
const ALTURA: f32 = 48.0; // faixa reservada no rodapé
const PILULA: f32 = 38.0;
const FOLGA: f32 = 26.0; // espaço transparente além da barra, para os ícones que crescem
const VAO: f32 = 6.0;
/// Quanto o maior ícone cresce em cada escolha da onda.
const FORCAS: [f32; 4] = [0.0, 0.4, 0.75, 1.1];
const CARTAO: Cor = cor(0xFFFFFF, 0.08);
const BRANCO: Cor = cor(0xFFFFFF, 1.0);
const SUAVE: Cor = cor(0xC4C4CC, 1.0);
const VAZIA: Cor = cor(0, 0.0);
const LINHA: Cor = cor(0xFFFFFF, 0.12);
const ESCURO: Cor = temas::TINTA; // texto sobre a cor de destaque; cada tema escolhe a sua
const PRETO: Cor = cor(0x0B0B0C, 1.0);
const SOMBRA: f32 = 20.0; // margem em volta dos painéis

const CLASSE: &str = "PrismaBarra";
const T_RITMO: usize = 2;
const T_LEITURA: usize = 3;
const T_BORDA: usize = 43; // o mouse na divisa entre dois monitores
const T_SOBE: usize = 41; // o mouse parou na música da barra
const T_PREVIA: usize = 44; // o mouse parou em um programa aberto
const T_CENA: usize = 40; // quadros dos pets na central
const WM_MIDIA: u32 = WM_APP + 1;
const WM_COMANDO: u32 = WM_APP + 2;
const WM_SOM: u32 = WM_APP + 3;
const WM_APPS: u32 = WM_APP + 5; // WM_APP + 4 é do teclado
const WM_PAPEL: u32 = WM_APP + 6;
const WM_VOLUME: u32 = WM_APP + 7;
const WM_FONTES: u32 = WM_APP + 8;
const WM_QUADRO: u32 = WM_APP + 9;
const WM_CODIGO: u32 = WM_APP + 10;
const COMANDOS: [&str; 26] = ["musica", "rapido", "menu", "organizar", "desfazer", "sair", "ilha", "chamada", "aparencia", "launcher", "config", "widgets", "central", "espacos", "retomar", "auto", "atualizar", "relogio", "busca", "copias", "roda", "texto", "copiou", "sem-texto", "pets", "bandeja"];

#[derive(Clone, PartialEq, Debug)]
enum Acao {
    Iniciar, Busca, Tarefas, App(usize), Musica, Bandeja, NaBandeja(isize, u32), MinimizarCentral, Rapido, Relogio,
    PlayPause, Proxima, Anterior, Aleatorio, Repetir, Posicao, Volume, Mudo,
    Abrir(String), FecharJanelas(String), Organizar, Desfazer, Sair, Desinstalar, Ilha, LigarIlha,
    Chamada, MicMudo, Padrao(String), IrPara(String, String), Ajuste(usize), LigarInicio, AbrirArquivo,
    Launcher(usize), FecharLauncher, Aba(usize), Secao(usize), Opcao(Op, u8), TemaWindows(bool), Padroes, Energia(u8), TrocarPara(usize),
    Widget(&'static str), LigarWidget(&'static str), MoverWidget(&'static str, i32), JuntarWidget(&'static str), Grupo(usize), Faz(&'static str, i32), EscolherTema(u8),
    Brilho, VerLetra, Responder(i32), Copiar(String, String), Auto, VerAtalhos, Baixando, Atualizar, AbrirAviso(u32), ApagarAviso(u32), AbrirSel, TodosApps, Mostrar(String), Novidade, VerNovidades, DepoisVersao, FecharPainel,
    Desligar, CopiarCodigo, VerAvisos, Janela(isize), FecharJanela(isize), Admin(String), MinimizarJanelas(String), Ferramenta(&'static str),
    PetGesto(usize), PetMuda(usize, i32), AbrirSecao(usize), VerAjuste(usize, &'static str),
    Pedir(comandos::Pedido), MenuTopo(usize, i32), MenuDentro(isize), MenuItem(isize, u32), Tecla(&'static str), JanelaPara(isize, u8),
}
/// De onde um painel sai: da barra, dos menus do topo ou do meio da tela.
#[derive(Clone, Copy, PartialEq, Default)]
enum Onde { #[default] Barra, Topo, Centro }

/// Parte da barra, widget ou ícone sendo arrastado: onde o mouse pegou e se já saiu do lugar.
/// `icone` é o programa, e `casa`, onde ele está na fila.
struct Arraste { parte: usize, widget: Option<&'static str>, icone: Option<String>, casa: f32, x0: f32, pega: f32, ativo: bool }

#[derive(Clone, PartialEq)]
enum Tipo { Musica, Rapido, Chamada, Menu(Vec<Item>), Cartao(cartoes::Cartao), Versao, Previas(String), Bandeja }

#[derive(Clone, PartialEq)]
struct Item { icone: &'static str, nome: String, atalho: std::borrow::Cow<'static, str>, acao: Acao }

struct Painel { tipo: Tipo, onde: Onde, centro: f32, w: f32, h: f32, inicio: Instant, fechando: Option<Instant>, vidro: Option<Vidro>, mexia: bool, /// Aberto só de passar o mouse: sobe da barra e some quando ele sai.
    sobe: bool }

/// Um programa da barra. Com `membros`, é um grupo deles; `oculto`, aparece só dentro de um grupo.
struct Falta { caminho: String, vezes: u32, quando: Instant, aberto: bool }
#[derive(Default)]
struct Grupo { chave: String, abrir: String, nome: String, janelas: Vec<HWND>, membros: Vec<String>, oculto: bool }

/// As barrinhas da música: altura de cada uma, de 0 a 1, e o que as move.
#[derive(Default)]
struct Danca { n: [f32; 4], fase: f32, teto: f32, medidor: som::Medidor, tentou: bool, vistas: Cell<bool>, em: [bool; 6] }
impl Danca {
    /// Sobem depressa e descem devagar, como um medidor de som; sem som que se possa medir, balançam de leve.
    fn passo(&mut self, dt: f32, toca: bool, pico: f32) {
        self.fase += dt;
        // O volume baixo também dança: vale quanto o som muda perto do mais alto que houve há pouco.
        self.teto = pico.max(self.teto * (-dt * 0.25).exp()).max(0.05);
        let forca = if toca { (pico / self.teto).powf(1.6).max(0.28) } else { 0.0 };
        for (i, n) in self.n.iter_mut().enumerate() {
            let (v, f) = [(5.3, 0.4), (7.4, 2.1), (6.2, 4.0), (8.6, 5.5)][i];
            let alvo = forca * (0.30 + 0.70 * (0.5 + 0.5 * (self.fase * v + f).sin()));
            *n += (alvo - *n) * (1.0 - (-dt * if alvo > *n { 20.0 } else { 9.0 }).exp());
        }
    }
}

struct App {
    tela: Rc<Tela>, esc: f32, sw: i32, sh: i32,
    barra: Superficie, sup: Superficie, painel: Option<Painel>, ilha: Ilha, onde: Onde,
    /// Menus do topo: janela, de quem são (janela, nome e cada menu) e a hora mostrada.
    menus: Superficie, menus_na_tela: bool, menu_de: (isize, String, Vec<(String, isize)>), menu_hora: (String, String),
    olhada: Option<olhada::Olhada>, olhada_img: Option<(ID2D1Bitmap, f32, f32)>,
    v_barra: Option<Vidro>, papel: String, cfg: Config, inicia: bool,
    som: som::Som, som_lido: Arc<Mutex<som::Som>>, medidores: som::Medidores, danca: Danca,
    enumera: sistema::Janelas, fixados: Vec<sistema::Fixado>, grupos: Vec<Grupo>, icones: HashMap<String, Option<Icone>>,
    midia: Midia, m: Estado, capa: Option<(Arc<Imagem>, ID2D1Bitmap)>,
    vol: (f32, bool), bat: Option<(u8, bool)>, rede: Arc<AtomicBool>,
    alvos: [Vec<(R, Acao)>; 6], // cliques possíveis: [barra, painel, ilha, launcher, alt+tab, menus]
    lanc: Lancador, apps: apps::Apps, troca: Trocador, anim_windows: bool,
    // Quadros: o que precisa ser redesenhado, o que ainda se anima e há quanto tempo foi o último.
    suja: Cell<[bool; 6]>, quente: [bool; 6], correndo: Cell<bool>, ultimo: Cell<Instant>, passo: f32, dt: f32,
    fundos: [Option<(String, ID2D1Bitmap)>; 6], sob: Option<(usize, Acao)>, carregador: apps::Icones,
    // Capa da música já reduzida: de qual faixa, tamanho e imagem.
    capinhas: Vec<(Arc<desenho::Imagem>, u32, ID2D1Bitmap)>, do_video: bool,
    wd: widgets::Widgets, tom: temas::Tom, realce_antes: Option<u8>,
    papel_pronto: Arc<Mutex<Option<(String, (Imagem, f32), temas::Tom, Imagem)>>>, vol_lido: Arc<Mutex<(f32, bool)>>, vol_meu: Instant,
    /// Quanto a barra está aberta (de 0 a 1) e se a janela dela ainda está na tela.
    abre: f32, barra_na_tela: bool,
    /// Painel que abriu com o mouse, e quando ele esteve em cima pela última vez.
    por_mouse: Option<Instant>, vem_do_mouse: bool,
    bandeja: HashMap<(isize, u32), (u32, Icone)>, bandeja_clique: Option<(isize, u32, Instant)>, mica: Option<Vidro>,
    livre: bool, recolhida: bool, recolher_em: Instant, // livre: nada em tela cheia; recolhida: modo automático
    mouse: Option<(usize, f32, f32)>, apertado: Option<(usize, Acao)>, aperto: (f32, f32), arraste: f32,
    anim: HashMap<String, f32>, animando: bool,
    esp: espacos::Espacos, nt: notas::Notas, auto: mosaico::Auto,
    letra: String, ver_letra: bool, papel_img: Option<ID2D1Bitmap>, capa_fundo: Option<(usize, ID2D1Bitmap)>,
    vol_app: (String, String, f32), vol_tx: std::sync::mpsc::Sender<(String, String, f32)>,
    previas: Vec<previas::Previa>, arr: Option<Arraste>,
    /// Ordem dos ícones escolhida por você, onde a fila deles começa, a largura de cada casa e a última troca.
    ordem_icones: Vec<String>, fila: (f32, f32), mudou_fila: Instant, partes: Vec<(usize, f32, f32)>, mudou_ordem: Instant, usado_em: Option<Instant>,
    nova: Option<(atualizar::Nova, bool)>, procurou: Option<Instant>, // versão nova e se já perguntou
    atras: bool, onda_x: f32, pets_img: HashMap<(usize, usize, usize), ID2D1Bitmap>,
    espera: Option<espera::Espera>, falta_icone: HashMap<String, Falta>, foco: HWND, visivel: bool, filtro: Option<String>, inicio: Instant, resumo: String, tinha_rede: bool,
}

/// Ritmo dos quadros: uma linha de execução espera cada atualização do monitor e pede um quadro, na
/// velocidade dele (60, 144, 180 Hz...). Um relógio comum do Windows não passa de 64 por segundo.
static ANIMANDO: AtomicBool = AtomicBool::new(false);
static PEDIDO: AtomicBool = AtomicBool::new(false);
static RITMISTA: std::sync::OnceLock<std::thread::Thread> = std::sync::OnceLock::new();
/// Só há movimento pequeno na tela: os quadros vêm mais espaçados.
static LEVE: AtomicBool = AtomicBool::new(false);
fn iniciar_ritmo(alvo: isize) {
    let mut ultimo = Instant::now();
    let t = std::thread::spawn(move || { unsafe { let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST); } loop {
        if !ANIMANDO.load(Ordering::Acquire) { std::thread::park(); continue; }
        let i = Instant::now();
        let ok = unsafe { DwmFlush() }.is_ok();
        // Com a tela desligada a espera volta na hora: não pode virar um laço sem fim.
        if !ok || i.elapsed() < Duration::from_millis(2) { std::thread::sleep(Duration::from_millis(5)); }
        if LEVE.load(Ordering::Acquire) && ultimo.elapsed() < Duration::from_millis(12) { continue; }
        ultimo = Instant::now();
        // Um pedido por vez: se o desenho atrasar, pula quadros em vez de acumular.
        if ANIMANDO.load(Ordering::Acquire) && !PEDIDO.swap(true, Ordering::AcqRel) && unsafe { PostMessageW(Some(HWND(alvo as *mut _)), WM_QUADRO, WPARAM(0), LPARAM(0)) }.is_err() { PEDIDO.store(false, Ordering::Release); }
    } });
    let _ = RITMISTA.set(t.thread().clone());
}

thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });

fn mola(p: f32) -> f32 { let q = p - 1.0; 1.0 + 2.2 * q * q * q + 1.2 * q * q }
fn tempo(s: f64) -> String {
    let s = s as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}
fn com_alfa(c: Cor, a: f32) -> Cor { [c[0], c[1], c[2], a] }

impl App {
    /// Aproxima um valor do alvo a cada quadro; pede novos quadros até chegar.
    fn suave(&mut self, chave: String, alvo: f32) -> f32 {
        let v = self.anim.entry(chave).or_insert(alvo);
        if (*v - alvo).abs() < 0.004 * alvo.abs().max(1.0) { *v = alvo } else { *v += (alvo - *v) * self.passo; self.animando = true; }
        *v
    }
    pub fn esc_ilha(&self) -> f32 { self.esc * self.cfg.escala_ilha() }
    /// Escala da barra, que tem tamanho próprio.
    fn esc_barra(&self) -> f32 { self.esc * self.cfg.escala_barra() }
    /// Altura da barra em pixels, e a do espaço transparente da janela dela.
    fn barra_px(&self) -> i32 { (ALTURA * self.esc_barra()) as i32 }
    fn folga_px(&self) -> i32 { (FOLGA * self.esc_barra()).ceil() as i32 }
    /// Onde a barra começa dentro da janela dela: a folga fica do lado de dentro da tela.
    fn desvio_barra(&self) -> (i32, i32) { match self.lateral() { 1 => (0, 0), 2 => (self.folga_px(), 0), _ if self.no_topo() => (0, 0), _ => (0, self.folga_px()) } }
    /// Quanto a barra ocupa no rodapé.
    pub fn altura_barra(&self) -> f32 {
        match self.cfg.op(Op::Barra) { 2 => 0.0, 3 => ALTURA, _ if self.lateral() > 0 => 0.0, _ => ALTURA * self.cfg.escala_barra() }
    }
    pub fn no_topo(&self) -> bool { self.cfg.op(Op::BarraLugar) == 1 && self.cfg.op(Op::Barra) != 3 }
    /// Curva de entrada dos painéis: solta (passa do ponto e volta), calma ou nenhuma.
    pub fn entrada(&self, k: f32) -> f32 { match self.cfg.op(Op::Movimento) { 0 => mola(k), 1 => 1.0 - (1.0 - k).powi(3), _ => 1.0 } }
    fn sobre(&self, onde: usize, r: R) -> bool { self.mouse.is_some_and(|(j, x, y)| j == onde && r.contem((x, y))) }
    fn apertando(&self, onde: usize, a: &Acao) -> bool { self.apertado.as_ref().is_some_and(|(j, b)| *j == onde && a == b) }

    /// Área clicável com realce suave; devolve a escala do conteúdo.
    fn botao(&mut self, onde: usize, r: R, raio: f32, base: Cor, realce: Cor, acao: Acao) -> f32 {
        let k = format!("{onde}{acao:?}");
        let h = if self.sobre(onde, r) { 1.0 } else { 0.0 };
        let v = self.suave(format!("h{k}"), h);
        let alvo = if self.apertando(onde, &acao) { 0.86 } else { 1.0 };
        let e = self.suave(format!("p{k}"), alvo);
        let area = r.folga(-r.h * (1.0 - e) / 2.0);
        if base[3] > 0.0 { self.tela.caixa(area, raio * e, base); }
        if v > 0.0 { self.tela.caixa(area, raio * e, com_alfa(realce, realce[3] * v)); }
        self.alvos[onde].push((r, acao));
        e
    }

    // ---------- Barra ----------

    fn desenhar_barra(&mut self) {
        if self.lateral() > 0 { return self.desenhar_lateral(); }
        let _m = medir("desenho barra");
        let vista = self.a_vista();
        let quer = if self.visivel && !self.recolhida { 1.0 } else { 0.0 };
        if self.abre != quer {
            let s = self.dt.min(0.034);
            self.abre = if self.cfg.op(Op::Movimento) == 2 { quer } else if quer > 0.0 { (self.abre + s / 0.50).min(1.0) } else { (self.abre - s / 0.32).max(0.0) };
            self.animando |= self.abre != quer;
        }
        let t = self.tela.clone();
        self.alvos[0].clear();
        let eb = self.esc_barra();
        let [ver_busca, ver_musica, ver_estado, ver_relogio] = [Op::MostraBusca, Op::MostraMusica, Op::MostraEstado, Op::MostraRelogio].map(|o| self.cfg.op(o) == 1);
        let botoes = if ver_busca { 3 } else { 1 };
        let hover = cor(0xFFFFFF, 0.13);
        // Formatos: 0 cápsulas soltas, 1 uma peça só, 2 só os ícones, 3 de ponta a ponta.
        let formato = self.cfg.op(Op::Formato);
        let compacta = formato == 2;
        let canto = PILULA / 2.0 * [1.0, 0.5, 0.16][self.cfg.op(Op::BarraCantos) as usize % 3];
        let y = (ALTURA - PILULA) / 2.0;
        let cy = ALTURA / 2.0;

        let (hora, data) = relogio();
        let bat = self.bat.map(|b| if compacta { String::new() } else { b.0.to_string() });
        let l_hora = t.medir(&hora, Fonte::Forte, 13.0, 90.0).0;
        let l_data = t.medir(&data, Fonte::Normal, 12.5, 90.0).0;
        let l_bat = bat.as_ref().map_or(0.0, |b| if compacta { 30.0 } else { 34.0 + t.medir(b, Fonte::Forte, 12.5, 40.0).0 });
        // Botões dos apps em pixels inteiros: todos do mesmo tamanho, à mesma distância e com o ícone no centro.
        let largo = [31.0, 34.0, 41.0][self.cfg.op(Op::Espaco) as usize % 3];
        let passo = (largo * eb).round() / eb;
        let lado = ((largo.min(35.0) * eb).round() - 2.0) / eb;
        let folga = ((passo - lado) / 2.0 * eb).floor() / eb;
        let topo = ((cy - lado / 2.0) * eb).round() / eb;
        let l_icone = { let n = (22.0 * eb).round(); (if (n - lado * eb).round() as i32 % 2 == 0 { n } else { n + 1.0 }) / eb };
        let w_apps = self.suave("apps".into(), 8.0 + passo * (botoes + vista.len()) as f32 + 11.0);
        let l_tit = t.medir(&self.m.titulo, Fonte::Forte, 12.5, 130.0).0;
        let l_art = t.medir(&self.m.artista, Fonte::Normal, 12.0, 90.0).0;
        let w_mus = self.suave("musica".into(), if self.m.ativa && ver_musica && compacta { 38.0 } else if self.m.ativa && ver_musica { 74.0 + l_tit + l_art + if l_art > 0.0 { 6.0 } else { 0.0 } } else if ver_musica && self.sem_ilha() { 38.0 } else { 0.0 });
        let w_est = 12.0 + 30.0 + 28.0 * 2.0 + l_bat + if self.som.chamada.is_some() { 32.0 } else { 0.0 };
        let w_rel = if compacta { 28.0 + l_hora } else { 36.0 + l_hora + l_data };
        let baixa = self.wd.l.baixando.first().cloned().filter(|_| self.cfg.op(Op::Downloads) == 1);
        let w_bai = self.suave("baixando".into(), if baixa.is_some() { if compacta { 40.0 } else { 122.0 } } else { 0.0 });
        // De quem são as notificações: até três ícones, um por cima do outro, e quantas são.
        let (pilha, n_avisos) = if self.cfg.op(Op::Pilha) == 1 && self.cfg.op(Op::Avisos) < 2 { self.pilha_de_avisos() } else { (vec![], 0) };
        let l_navisos = if n_avisos > 0 { t.medir(&n_avisos.to_string(), Fonte::Forte, 12.5, 60.0).0 } else { 0.0 };
        let w_avi = self.suave("avisos".into(), if n_avisos > 0 { 16.0 + 24.0 + 15.0 * pilha.len().saturating_sub(1) as f32 + if compacta { 0.0 } else { 9.0 + l_navisos } } else { 0.0 });
        let parte_nova = atualizar::PARTE.load(Ordering::Relaxed);
        let rotulo = self.nova.as_ref().map(|n| if parte_nova < 0 { f!("Instalar {}", "Install {}", n.0.versao) } else { format!("{}%", parte_nova.min(100)) });
        let l_rot = if compacta { 0.0 } else { rotulo.as_ref().map_or(0.0, |s| t.medir(s, Fonte::Forte, 12.5, 130.0).0 + 6.0) };
        let w_nova = self.suave("versao".into(), if rotulo.is_some() { 38.0 + l_rot + if compacta { 0.0 } else { 4.0 } } else { 0.0 });
        let total = w_apps + [(w_nova, w_nova > 1.0), (w_mus, w_mus > 1.0), (w_bai, w_bai > 1.0), (w_avi, w_avi > 1.0), (w_est, ver_estado), (w_rel, ver_relogio)].iter().map(|(w, v)| if *v { w + VAO } else { 0.0 }).sum::<f32>();
        // Os widgets ocupam o que sobra na largura da tela.
        let caps = self.widgets_que_cabem(&t, if self.mostra_widgets() { self.sw as f32 / eb - 16.0 - total } else { 0.0 });
        let largura_cap = |c: &[(&'static str, widgets::Bloco, f32)]| 8.0 + c.iter().map(|x| x.2).sum::<f32>();
        let w_wid = caps.iter().map(|c| largura_cap(c) + VAO).sum::<f32>();
        let total = total + w_wid;
        let meio = ((self.sw as f32 / eb - total) / 2.0).max(4.0);
        let inicio = self.suave("barra_x".into(), if self.cfg.op(Op::Lado) == 1 { 8.0 } else { meio });
        // Onde cada parte fica, na ordem escolhida. Ao trocar de ordem elas deslizam até o lugar novo.
        let larguras = [w_apps, if w_mus > 1.0 { w_mus } else { 0.0 }, w_wid - VAO, if w_bai > 1.0 { w_bai } else { 0.0 }, if ver_estado { w_est } else { 0.0 }, if ver_relogio { w_rel } else { 0.0 }, if w_nova > 1.0 { w_nova } else { 0.0 }, if w_avi > 1.0 { w_avi } else { 0.0 }];
        let mut lugar = vec![];
        let mut dx = 0.0;
        let antes_apps = self.partes.iter().find(|p| p.0 == 0).copied();
        for p in self.cfg.ordem {
            if larguras[p] <= 0.0 { continue; }
            let k = format!("pt{p}");
            let o = if self.mudou_ordem.elapsed() < Duration::from_millis(500) { self.animando = true; self.suave(k, dx) } else { self.anim.insert(k, dx); dx };
            lugar.push((p, inicio + o, larguras[p]));
            dx += larguras[p] + VAO;
        }
        // Onda: os botões perto do mouse crescem, e o que está dos lados abre espaço.
        let forca = FORCAS[self.cfg.op(Op::Onda) as usize & 3];
        let segura = self.arr.as_ref().is_some_and(|a| a.ativo);
        let dentro = self.mouse.filter(|m| m.0 == 0 && !segura && !self.recolhida && forca > 0.0 && antes_apps.is_some_and(|p| (p.1..=p.1 + p.2).contains(&m.1)));
        if let Some(m) = dentro { self.onda_x = m.1; }
        let forca = forca * self.suave("onda".into(), if dentro.is_some() { 1.0 } else { 0.0 });
        let risco = (11.0 * eb).round() / eb;
        let k0 = lugar.iter().position(|l| l.0 == 0).unwrap_or(0);
        let px0 = ((lugar[k0].1 + 4.0) * eb).round() / eb;
        let casas: Vec<f32> = (0..botoes + vista.len()).map(|i| px0 + passo * i as f32 + if i >= botoes { risco } else { 0.0 }).collect();
        self.fila = (px0 + passo * botoes as f32 + risco, passo);
        let fim = lugar.iter().map(|l| l.1 + l.2).fold(0.0, f32::max);
        let onda = onda::onda(&casas, passo, l_icone, forca, self.onda_x, ((lugar[0].1 - 4.0).max(0.0), (self.sw as f32 / eb - 4.0 - fim).max(0.0)));
        let cresceu = onda.total();
        for (i, l) in lugar.iter_mut().enumerate() { l.1 += onda.desvio + if i > k0 { cresceu } else { 0.0 }; if i == k0 { l.2 += cresceu; } }
        let (inicio, w_apps, dx) = (inicio + onda.desvio, w_apps + cresceu, dx + cresceu);
        self.partes = lugar.clone();
        // A que está sendo arrastada segue o mouse e fica por cima.
        if let Some(a) = self.arr.as_ref().filter(|a| a.ativo && a.widget.is_none() && a.icone.is_none()) && let Some(i) = lugar.iter().position(|l| l.0 == a.parte) {
            let mut l = lugar.remove(i);
            if let Some((0, mx, _)) = self.mouse { l.1 = (mx - a.pega).clamp(4.0, (self.sw as f32 / eb - l.2 - 4.0).max(4.0)); }
            lugar.push(l);
        }

        t.comecar(&self.barra, eb);
        if !self.no_topo() { t.deslocar((0.0, self.folga_px() as f32 / eb)); }
        let v = self.v_barra.clone();
        let fundo = self.fundo_da_barra();
        let liquido = self.cfg.op(Op::Acabamento) == 4;
        let (abre, anima, chega) = (self.abre, self.cfg.op(Op::BarraAnima), |k: f32| 1.0 - (1.0 - k.clamp(0.0, 1.0)).powi(3));
        let mut camadas = 0;
        if anima == 0 && abre < 1.0 {
            // Do centro: nasce uma gota no meio, ela se estica e o conteúdo aparece dentro. Ao sumir, o contrário.
            let (a, b) = if formato == 3 { (0.0, self.sw as f32 / eb) } else { (inicio, inicio + (dx - VAO).max(PILULA)) };
            let (nasce, estica) = (chega(abre / 0.34), chega((abre - 0.16) / 0.84));
            let alto = if formato == 3 { ALTURA } else { PILULA };
            let (w, h) = ((PILULA + (b - a - PILULA) * estica) * nasce, alto * nasce);
            let gota = R::new((a + b - w) / 2.0, cy - h / 2.0, w, h);
            let raio = if formato == 3 { h / 2.0 * (1.0 - estica) } else { (canto * nasce).min(h / 2.0) };
            let dentro = ((estica - 0.2) / 0.6).clamp(0.0, 1.0);
            t.recortar_suave(gota, raio, nasce);
            if dentro < 1.0 { t.recortar_suave(gota, 0.0, 1.0 - dentro); t.vidro(gota, raio, v.as_ref(), fundo); t.soltar(); }
            t.recortar_suave(gota, 0.0, dentro);
            camadas = 2;
        }
        // Cascata: cada parte sobe (ou desce) um pouco depois da vizinha.
        let base = t.desvio();
        let quantas = lugar.len();
        let chamada = self.som.chamada.is_some();
        let peca = |r: R, raio: f32| { t.vidro(r, raio, v.as_ref(), fundo); if liquido { arte::liquido(&t, r, raio); } };
        let pilula = |x: f32, w: f32| if formato == 0 { peca(R::new(x, y, w, PILULA), canto) };
        if formato == 3 { peca(R::new(0.0, 0.0, self.sw as f32 / eb, ALTURA), 0.0); }
        else if formato != 0 { peca(R::new(inicio, y, (dx - VAO).max(PILULA), PILULA), canto); }
        // Um risco fino separa as partes que ficam na mesma peça.
        if formato != 0 { for l in &lugar { if l.1 > inicio + 1.0 { t.caixa(R::new(l.1 - VAO / 2.0 - 0.5, cy - 8.0, 1.0, 16.0), 0.0, LINHA); } } }

        for (i, (parte, x, _)) in lugar.into_iter().enumerate() {
        let mut x = x;
        if anima == 2 && abre < 1.0 {
            let k = chega(abre * (1.0 + 0.14 * quantas as f32) - 0.14 * i as f32);
            t.deslocar((base.0, base.1 + ((ALTURA + 2.0) * (1.0 - k) * if self.no_topo() { -1.0 } else { 1.0 } * eb).round() / eb));
        }
        match parte {
        // Sistema e apps
        0 => {
        pilula(x, w_apps);
        // O recorte só limita os lados: os ícones da onda passam da borda da cápsula.
        t.recortar(R::new(x, -FOLGA, w_apps, ALTURA + 2.0 * FOLGA), 0.0);
        let (cima, viva) = (self.no_topo(), forca > 0.0);
        let chao = R::new(x, y, w_apps, PILULA);
        let hover = if self.cfg.op(Op::Onda) > 0 { cor(0, 0.0) } else { hover };
        // Cada um cresce para dentro da tela, apoiado na linha dos outros.
        let cresce = |s: f32| (s - 1.0) * l_icone / 2.0 * if cima { 1.0 } else { -1.0 };
        // Com reflexo os ícones ficam um pouco mais altos e aparecem espelhados no chão da cápsula.
        let reflexo = self.com_reflexo();
        let topo_r = topo;
        let topo = if reflexo { topo - (reflexo::SOBE * eb).round() / eb } else { topo };
        let mut andou = onda.desvio;
        let mut bx = casas[0];
        for (i, (acao, g)) in [(Acao::Iniciar, ""), (Acao::Busca, "\u{E721}"), (Acao::Tarefas, "\u{E7C4}")].into_iter().take(botoes).enumerate() {
            let (s, sobra) = (onda.escala[i], onda.sobra[i]);
            bx = casas[i] + andou;
            let r = R::new(bx + folga, topo_r, lado + sobra, lado);
            let e = self.botao(0, r, 10.0, cor(0, 0.0), hover, acao);
            let s = if viva { s * e } else { s };
            let (mx, my, px) = (r.x + r.w / 2.0, topo + lado / 2.0 + cresce(s), |v: f32| if viva { v } else { (v * eb).round() / eb });
            if g.is_empty() {
                let (l, m) = (px(7.0 * s), px(8.0 * s));
                let q = [(-m, -m), (m - l, -m), (-m, m - l), (m - l, m - l)].map(|(dx, dy)| R::new(mx + dx, my + dy, l, l));
                if reflexo { t.recortar(chao, 0.0); Self::reflexo_caixas(&t, &q[2..], 1.5 * s, my + m + 0.5, 2.0 * m * reflexo::ALCANCE, REALCE); t.soltar(); }
                for q in q { t.caixa(q, 1.5 * s, REALCE); }
            } else {
                let q = R::new(mx - 30.0, my - 30.0, 60.0, 60.0);
                if reflexo { t.recortar(chao, 0.0); Self::reflexo_glifo(&t, g, q, 15.0 * s, my + 8.0 * s, 15.0 * s * reflexo::ALCANCE, BRANCO); t.soltar(); }
                t.icone(g, q, 15.0 * s, BRANCO);
            }
            andou += sobra;
            bx += passo + sobra;
        }
        t.caixa(R::new(bx + 5.0, cy - 8.0, 1.0, 16.0), 0.0, LINHA);
        let mut lugares = vec![];
        // Cada ícone anda sozinho: o que está na mão segue o mouse e os outros deslizam para o lugar novo.
        let andou_ate: Vec<f32> = onda.sobra[botoes..].iter().map(|s| { let a = andou; andou += s; a }).collect();
        for (k, i) in self.por_cima(&vista) {
            let (casa, s, sobra) = (casas[botoes + k], onda.escala[botoes + k], onda.sobra[botoes + k]);
            let chave = self.grupos[i].chave.clone();
            let (onde, leva) = self.casa_do(&chave, k);
            let anda = (onde - k as f32) * passo;
            let js = self.janelas_de(i);
            let r = R::new(casa + andou_ate[k] + anda + folga, topo_r, lado + sobra, lado);
            let meio = r.x + r.w / 2.0;
            let (px, py) = (((casa + folga + lado / 2.0) * eb) as i32, if cima { (ALTURA / 2.0 * eb) as i32 } else { self.sh - (ALTURA / 2.0 * eb) as i32 });
            lugares.extend(js.iter().map(|h| (h.0 as isize, px, py)));
            let e = self.botao(0, r, 10.0, cor(0, 0.0), hover, Acao::App(i));
            // O que passa da barra também é clicável.
            if s > 1.05 { let a = l_icone * s; self.alvos[0].push((R::new(r.x, if cima { topo } else { cy + l_icone / 2.0 - a }, r.w, a), Acao::App(i))); }
            // Na mão ele cresce e sai um pouco do chão.
            let viva = viva || anda != 0.0 || leva > 0.0;
            let s = if viva { s * e } else { s } * (1.0 + 0.14 * leva);
            let (n, ativo) = (js.len(), js.contains(&self.foco));
            let l = l_icone * s;
            let pe = topo + (lado + l) / 2.0 + cresce(s);
            let c = R::new(meio - l / 2.0, pe - l + 3.0 * leva * if cima { 1.0 } else { -1.0 }, l, l);
            if reflexo { t.recortar(chao, 0.0); self.reflexo_do_grupo(&t, i, c, pe + 0.5 + if cima { 3.0 * leva } else { 0.0 }, 1.0 - 0.35 * leva, viva); t.soltar(); }
            self.icone_do_grupo(&t, i, c, viva);
            self.selo(&t, i, c);
            let w = self.suave(format!("i{chave}"), if n == 0 { 0.0 } else if ativo { 12.0 } else { 4.0 });
            let marca = if cima { (topo_r + lado - 3.5).max(c.y + l + 1.0) } else { topo_r + lado - 3.5 };
            if w > 0.5 { t.caixa(R::new(meio - w / 2.0, marca, w, 2.5), 1.25, if ativo { REALCE } else { SUAVE }); }
        }
        *animacao::ICONES.lock().unwrap() = lugares;
        t.soltar();
        }
        1 => {
            pilula(x, w_mus);
            t.recortar(R::new(x, y, w_mus, PILULA), canto);
            self.botao(0, R::new(x, y, w_mus, PILULA), canto, cor(0, 0.0), cor(0xFFFFFF, 0.08), Acao::Musica);
            let c = R::new(x + 6.0, cy - 13.0, 26.0, 26.0);
            self.capa_em(&t, c, 13.0);
            if !compacta && self.m.ativa {
            t.texto(&self.m.titulo, R::new(x + 40.0, y, l_tit + 1.0, PILULA), Fonte::Forte, 12.5, Lado::Esq, BRANCO);
            t.texto(&self.m.artista, R::new(x + 46.0 + l_tit, y, l_art + 1.0, PILULA), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
            self.ondas(&t, x + w_mus - 28.0, cy);
            }
            t.soltar();
        }
        2 => for c in &caps {
            let w = largura_cap(c);
            pilula(x, w);
            self.desenhar_widgets(&t, c, x + 4.0);
            x += w + VAO;
        },
        3 => {
            pilula(x, w_bai);
            t.recortar(R::new(x, y, w_bai, PILULA), canto);
            self.botao(0, R::new(x, y, w_bai, PILULA), canto, cor(0, 0.0), cor(0xFFFFFF, 0.08), Acao::Baixando);
            if let Some(b) = &baixa {
                let p = (x + 20.0, cy);
                t.arco(p, 9.0, 3.0, 0.0, 1.0, LINHA);
                match b.parte() { Some(f) => if f > 0.01 { t.arco(p, 9.0, 3.0, 0.0, f, REALCE) }, None => { let g = self.inicio.elapsed().as_secs_f32() % 2.0 / 2.0; t.arco(p, 9.0, 3.0, g, g + 0.25, REALCE); } }
                if !compacta {
                let s = match b.parte() { Some(f) => format!("{}%", (f * 100.0).round()), None => widgets::tamanho(b.tem as f64) };
                t.texto(&s, R::new(x + 38.0, y + 4.0, 80.0, 17.0), Fonte::Forte, 12.0, Lado::Esq, BRANCO);
                t.texto(&format!("{}/s", widgets::tamanho(b.vel)), R::new(x + 38.0, y + 18.0, 80.0, 16.0), Fonte::Normal, 10.5, Lado::Esq, SUAVE);
                }
            }
            t.soltar();
        }
        // Estado do PC
        4 => {
        pilula(x, w_est);
        let mut bx = x + 6.0;
        let r = R::new(bx, cy - 15.0, 30.0, 30.0);
        let e = self.botao(0, r, 15.0, cor(0, 0.0), hover, Acao::Bandeja);
        t.icone("\u{E70E}", r, 10.0 * e, SUAVE);
        bx += 30.0;
        if chamada {
            let r = R::new(bx, cy - 13.0, 28.0, 26.0);
            let mudo = self.som.mic_mudo;
            let e = self.botao(0, r, 13.0, if mudo { cor(0xE5484D, 0.9) } else { cor(0x2FA84F, 0.9) }, hover, Acao::Chamada);
            t.icone(if mudo { "\u{EC54}" } else { "\u{E720}" }, r, 13.0 * e, BRANCO);
            bx += 32.0;
        }
        self.botao(0, R::new(bx, cy - 15.0, x + w_est - 4.0 - bx, 30.0), 15.0, cor(0, 0.0), hover, Acao::Rapido);
        let rede = self.rede.load(Ordering::Relaxed);
        t.icone(if rede { "\u{E701}" } else { "\u{EB55}" }, R::new(bx, cy - 15.0, 28.0, 30.0), 15.0, if rede { BRANCO } else { SUAVE });
        t.icone(self.icone_volume(), R::new(bx + 28.0, cy - 15.0, 28.0, 30.0), 15.0, BRANCO);
        if let (Some(txt), Some((pct, tomada))) = (&bat, self.bat) {
            let b = R::new(bx + 60.0, cy - 5.5, 21.0, 11.0);
            t.caixa(b, 3.5, cor(0xFFFFFF, 0.28));
            t.caixa(R::new(b.x + 22.0, cy - 2.0, 1.5, 4.0), 0.7, cor(0xFFFFFF, 0.28));
            let c = if tomada { cor(0x3DDC6A, 1.0) } else if pct <= 20 { cor(0xFF5A52, 1.0) } else { BRANCO };
            t.caixa(R::new(b.x, b.y, (21.0 * pct as f32 / 100.0).max(4.0), 11.0), 3.5, c);
            t.texto(txt, R::new(bx + 88.0, y, 40.0, PILULA), Fonte::Forte, 12.5, Lado::Esq, BRANCO);
        }
        }
        // Versão nova do Prisma: um clique mostra o que mudou e instala.
        6 => {
            pilula(x, w_nova);
            let q = R::new(x + 4.0, y + 4.0, w_nova - 8.0, PILULA - 8.0);
            t.recortar(q, canto);
            let acao = Acao::Novidade;
            self.botao(0, q, (canto - 4.0).max(2.0), midia::CORAL, cor(0xFFFFFF, 0.22), acao);
            let i = R::new(x + 4.0, y, 30.0, PILULA);
            if parte_nova >= 0 { t.arco((i.x + 15.0, cy), 8.0, 2.5, 0.0, 1.0, cor(0, 0.22)); if parte_nova > 1 { t.arco((i.x + 15.0, cy), 8.0, 2.5, 0.0, parte_nova.min(100) as f32 / 100.0, PRETO); } }
            else { t.icone("\u{E896}", i, 14.0, ESCURO); }
            if let Some(s) = rotulo.as_ref().filter(|_| !compacta) { t.texto(s, R::new(x + 34.0, y, l_rot, PILULA), Fonte::Forte, 12.5, Lado::Esq, ESCURO); }
            t.soltar();
        }
        7 => {
            pilula(x, w_avi);
            t.recortar(R::new(x, y, w_avi, PILULA), canto);
            self.botao(0, R::new(x, y, w_avi, PILULA), canto, cor(0, 0.0), cor(0xFFFFFF, 0.08), Acao::VerAvisos);
            for (k, n) in pilha.iter().enumerate() {
                let c = R::new(x + 8.0 + 15.0 * k as f32, cy - 12.0, 24.0, 24.0);
                // O anel escuro separa um ícone do outro.
                if k > 0 { t.caixa(c.folga(2.0), 14.0, cor(0x0B0B0C, 1.0)); }
                match self.icone_do_aviso(n) { Some(b) => t.icone_app(&b, c.folga(-1.0)), None => { t.caixa(c, 12.0, cor(0xFFFFFF, 0.18)); t.icone("\u{EA8F}", c, 12.0, BRANCO); } }
            }
            if !compacta { t.texto(&n_avisos.to_string(), R::new(x + w_avi - 8.0 - l_navisos, y, l_navisos + 2.0, PILULA), Fonte::Forte, 12.5, Lado::Esq, BRANCO); }
            t.soltar();
        }
        // Relógio
        _ => {
        pilula(x, w_rel);
        self.botao(0, R::new(x, y, w_rel, PILULA), canto, cor(0, 0.0), cor(0xFFFFFF, 0.08), Acao::Relogio);
        t.texto(&hora, R::new(x + 14.0, y, l_hora + 2.0, PILULA), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
        if !compacta { t.texto(&data, R::new(x + 22.0 + l_hora, y, l_data + 2.0, PILULA), Fonte::Normal, 12.5, Lado::Esq, SUAVE); }
        // Ponto: há notificações que você ainda não viu.
        if self.wd.x.nao_vistos > 0 && n_avisos == 0 { t.caixa(R::new(x + w_rel - 11.0, y + 5.0, 6.0, 6.0), 3.0, REALCE); }
        }
        }
        }
        t.deslocar(base);
        for _ in 0..camadas { t.soltar(); }
        t.terminar();
        let alto = self.barra_px() as f32;
        let some = if abre <= 0.0 { alto } else { match anima { 1 => alto * (1.0 - chega(abre)), 3 => 16.0 * eb * (1.0 - chega(abre)), _ => 0.0 } } as i32;
        self.barra.mostrar(0, if self.no_topo() { -some } else { self.sh - self.barra_px() - self.folga_px() + some }, if anima == 3 || abre <= 0.0 { chega(abre) } else { 1.0 });
        if abre <= 0.0 && !self.visivel { self.barra_na_tela = false; unsafe { let _ = ShowWindow(self.barra.hwnd, SW_HIDE); } }
        self.situar_pets();
    }

    /// Uma notificação por programa, da mais nova para a mais velha, e o total.
    fn pilha_de_avisos(&self) -> (Vec<avisos::Notif>, usize) {
        let l = avisos::LISTA.lock().unwrap();
        let mut v: Vec<avisos::Notif> = vec![];
        for n in l.iter() { if v.len() < 3 && !v.iter().any(|x| x.aumid == n.aumid) { v.push(n.clone()); } }
        (v, l.len())
    }

    // ---------- Arrastar partes da barra ----------

    /// `q` é a posição do mouse ao longo da barra, deitada ou em pé.
    fn pegar(&mut self, q: f32) {
        self.arr = None;
        if self.cfg.op(Op::Arrastar) == 0 { return; }
        // Um ícone sai sozinho; o bloco inteiro vai pelos botões do começo dele.
        if let Some((0, Acao::App(i))) = self.apertado && let Some(g) = self.grupos.get(i) {
            let em_pe = self.lateral() > 0;
            let meio = self.alvos[0].iter().find(|a| a.1 == Acao::App(i)).map_or(q, |(r, _)| if em_pe { r.y + r.h / 2.0 } else { r.x + r.w / 2.0 });
            self.arr = Some(Arraste { parte: 0, widget: None, icone: Some(g.chave.clone()), casa: 0.0, x0: q, pega: q - meio, ativo: false });
            return;
        }
        if self.lateral() > 0 { return; }
        let x = q;
        let Some((parte, px, _)) = self.partes.iter().find(|p| x >= p.1 && x <= p.1 + p.2).copied() else { return };
        let widget = match &self.apertado { Some((0, Acao::Widget(id))) => Some(*id), _ => None };
        self.arr = Some(Arraste { parte, widget, icone: None, casa: 0.0, x0: x, pega: x - px, ativo: false });
    }
    fn arrastar(&mut self, x: f32) {
        let Some(a) = &mut self.arr else { return };
        if !a.ativo && (x - a.x0).abs() < if a.icone.is_some() { 6.0 } else { 9.0 } { return; }
        if a.icone.is_some() {
            if !a.ativo {
                // Começa de onde o ícone está, sem salto, e a prévia dele sai do caminho.
                a.pega += x - a.x0;
                a.ativo = true;
                self.apertado = None;
                if matches!(self.painel, Some(Painel { tipo: Tipo::Previas(_), .. })) { self.por_mouse = None; self.fechar_painel(); }
            }
            self.arrastar_icone(x);
            return self.pedir(0);
        }
        a.ativo = true;
        let (parte, widget, pega) = (a.parte, a.widget, a.pega);
        if let Some(id) = widget {
            // O widget troca com o vizinho quando o mouse passa do meio dele.
            let meio = |v: &str| self.alvos[0].iter().find(|(_, a)| matches!(a, Acao::Widget(w) if *w == v)).map(|(r, _)| r.x + r.w / 2.0);
            let p = self.pilhas();
            let Some(i) = p.iter().position(|w| w.contains(&id)) else { return };
            let (ant, seg) = (i.checked_sub(1).map(|k| self.da_vez(&p[k])), p.get(i + 1).map(|p| self.da_vez(p)));
            if ant.and_then(meio).is_some_and(|m| x < m) { self.mover_widget(id, -1); self.wd.resumo_limpo(); }
            else if seg.and_then(meio).is_some_and(|m| x > m) { self.mover_widget(id, 1); self.wd.resumo_limpo(); }
        } else if let Some(k) = self.partes.iter().position(|p| p.0 == parte) {
            let (esq, dir) = (x - pega, x - pega + self.partes[k].2);
            let troca = if k > 0 && esq < self.partes[k - 1].1 + self.partes[k - 1].2 / 2.0 { Some(self.partes[k - 1].0) }
                else if k + 1 < self.partes.len() && dir > self.partes[k + 1].1 + self.partes[k + 1].2 / 2.0 { Some(self.partes[k + 1].0) } else { None };
            // Um passo por vez: espera a vizinha sair do caminho.
            if let Some(o) = troca && self.mudou_ordem.elapsed() > Duration::from_millis(180) {
                let p = |v: usize| self.cfg.ordem.iter().position(|x| *x == v).unwrap_or(0);
                let (i, j) = (p(parte), p(o));
                // As partes escondidas entre as duas não mudam a conta: a arrastada entra no lugar da outra.
                let mut v = self.cfg.ordem.to_vec();
                let x = v.remove(i);
                v.insert(j, x);
                self.cfg.ordem = v.try_into().unwrap_or(self.cfg.ordem);
                self.mudou_ordem = Instant::now();
            }
        }
        self.pedir(0);
    }
    /// Verdadeiro se foi um arraste, e não um clique.
    fn largar(&mut self) -> bool {
        let sim = self.arr.take().is_some_and(|a| a.ativo);
        if sim { (self.mudou_ordem, self.mudou_fila) = (Instant::now(), Instant::now()); self.cfg.salvar(); self.pedir(0); }
        sim
    }

    fn capa_em(&mut self, t: &Tela, r: R, raio: f32) {
        // No tamanho certo antes, com o mesmo filtro dos ícones: encolher na hora serrilha, e esticar borra.
        let Some(i) = self.m.capa.clone() else {
            t.caixa(r, raio, self.m.cor);
            return t.icone("\u{E8D6}", r, r.w * 0.46, cor(0x0B0B0C, 0.75));
        };
        let n = (r.w.max(r.h) * t.escala_atual()).round() as u32;
        if self.do_video && n >= i.w.min(i.h) { if let Some(b) = self.bitmap_capa() { t.imagem_redonda(&b, r, raio); } return; }
        self.capinhas.retain(|c| Arc::ptr_eq(&c.0, &i));
        if !self.capinhas.iter().any(|c| c.1 == n) && let Some(b) = t.bitmap(&nitidez::reduzir(&nitidez::centro(&i), n as usize)) {
            if self.capinhas.len() >= 8 { self.capinhas.remove(0); }
            self.capinhas.push((i, n, b));
        }
        if let Some(c) = self.capinhas.iter().find(|c| c.1 == n) { t.imagem_redonda(&c.2, r, raio); }
    }
    /// Troca a capa pequena do navegador pela grande, se você ligou isso e ela já chegou.
    fn capa_grande(&mut self) {
        if self.cfg.op(Op::CapaHd) == 0 || self.do_video { return; }
        if let Some(g) = self.m.capa.as_ref().and_then(|c| capa_hd::grande(&self.m.titulo, &self.m.app, self.m.marca, c)) { self.m.capa = Some(g); }
    }
    /// Sem capa do site, usa a imagem do próprio vídeo. Verdadeiro quando chegou uma nova.
    fn por_video(&mut self) -> bool {
        if !self.m.ativa || self.cfg.op(Op::Video) == 0 { video::esquecer(); if self.do_video { self.m.capa = None; } self.do_video = false; return false; }
        // A mídia acabou de ser lida e trouxe a capa de verdade.
        if self.m.capa.is_some() && !self.do_video { video::pedir("", "", 0); return false; }
        let perto = self.vendo_musica() || matches!(self.ilha.modo, ilha::Modo::Aberta | ilha::Modo::Aviso(Aviso::Faixa));
        let na_barra = self.visivel && !self.recolhida && self.cfg.op(Op::MostraMusica) == 1;
        video::pedir(&self.m.titulo, &self.m.app, if !self.m.tocando { 0 } else if perto { 2 } else { na_barra as u8 });
        let Some(q) = video::quadro(&self.m.titulo) else { self.do_video = false; return false };
        let nova = self.m.capa.as_ref().is_none_or(|c| !Arc::ptr_eq(c, &q.img));
        (self.m.capa, self.m.cor, self.do_video) = (Some(q.img), q.cor, true);
        nova
    }
    /// Barrinhas que dançam com o som enquanto toca.
    fn ondas(&self, t: &Tela, x: f32, cy: f32) {
        self.danca.vistas.set(true);
        for (i, n) in self.danca.n.iter().enumerate() {
            let h = 3.0 + 13.0 * n;
            t.caixa(R::new(x + i as f32 * 4.5, cy - h / 2.0, 2.6, h), 1.3, self.m.cor);
        }
    }
    /// Um passo das barrinhas, no tempo do quadro. Verdadeiro enquanto elas se mexem.
    fn dancar(&mut self) -> bool {
        let toca = self.m.tocando;
        if !toca && self.danca.n.iter().all(|n| *n < 0.004) { self.danca.n = [0.0; 4]; self.danca.medidor = None; return false; }
        if toca && !std::mem::replace(&mut self.danca.tentou, true) { self.danca.medidor = som::medidor_da_saida(); }
        if !toca { self.danca.tentou = false; }
        let p = if toca { som::pico(&self.danca.medidor) } else { 0.0 };
        self.danca.passo(self.dt, toca, p);
        true
    }

    fn icone_volume(&self) -> &'static str {
        match self.vol { (_, true) => "\u{E74F}", (v, _) if v < 0.01 => "\u{E992}", (v, _) if v < 0.34 => "\u{E993}", (v, _) if v < 0.67 => "\u{E994}", _ => "\u{E995}" }
    }
    fn icone(&mut self, chave: &str, caminho: &str) -> Option<Icone> {
        if let Some(i) = self.icones.get(chave) { return i.clone(); }
        self.icones.insert(chave.into(), None); // aparece assim que ficar pronto
        self.carregador.pedir(chave, caminho);
        None
    }
    /// Ícone que ainda não veio (o Windows acabou de ligar, ou o programa só o mostra na janela): tenta
    /// de novo, cada vez mais espaçado, e recomeça quando o programa abre.
    fn buscar_icones(&mut self) {
        for (k, f) in &mut self.falta_icone {
            let aberto = self.grupos.iter().any(|g| g.chave == *k && !g.janelas.is_empty());
            if aberto && !f.aberto { (f.vezes, f.quando) = (1, Instant::now()); }
            f.aberto = aberto;
            if (1..=6).contains(&f.vezes) && f.quando.elapsed() > Duration::from_secs(1 << f.vezes) {
                f.quando = Instant::now() + Duration::from_secs(60); // até a resposta chegar
                self.carregador.pedir(k, &f.caminho);
            }
        }
    }
    fn bitmap_capa(&mut self) -> Option<ID2D1Bitmap> {
        let i = self.m.capa.as_ref()?;
        if self.capa.as_ref().is_none_or(|c| !Arc::ptr_eq(&c.0, i)) { self.capa = Some((i.clone(), self.tela.bitmap(i)?)); }
        self.capa.as_ref().map(|c| c.1.clone())
    }

    // ---------- Painéis ----------

    fn abrir_painel(&mut self, tipo: Tipo, centro: f32) {
        let onde = std::mem::take(&mut self.onde);
        if onde != Onde::Centro { (self.olhada, self.olhada_img) = (None, None); }
        // Clicar de novo no mesmo botão fecha.
        if self.painel.as_ref().is_some_and(|p| p.fechando.is_none() && std::mem::discriminant(&p.tipo) == std::mem::discriminant(&tipo) && !matches!(tipo, Tipo::Menu(_)) && (p.tipo == tipo || !matches!(tipo, Tipo::Cartao(_) | Tipo::Previas(_)))) {
            // Já tinha aberto com o mouse: o clique o deixa fixo.
            if self.por_mouse.take().is_some() { sistema::frente(self.sup.hwnd); return; }
            return self.fechar_painel();
        }
        let com_mouse = std::mem::take(&mut self.vem_do_mouse);
        // De uma prévia para a do ícone vizinho a troca é direta, sem subir tudo de novo.
        let troca = com_mouse && matches!((&tipo, &self.painel), (Tipo::Previas(_), Some(Painel { tipo: Tipo::Previas(_), fechando: None, .. })));
        self.por_mouse = com_mouse.then(Instant::now);
        if !matches!(tipo, Tipo::Menu(_)) { self.esconder_lancador(); }
        self.nt.guardar(true);
        if let Tipo::Cartao(c) = tipo { self.preparar_cartao(c); }
        let (w, h) = match &tipo {
            Tipo::Musica => self.tamanho_musica(),
            Tipo::Rapido => self.tamanho_rapido(),
            Tipo::Chamada => (340.0, self.altura_chamada()),
            Tipo::Versao => self.tamanho_versao(),
            Tipo::Bandeja => self.tamanho_bandeja(),
            Tipo::Previas(c) => self.tamanho_previas(c),
            Tipo::Menu(i) => (276.0, 12.0 + 34.0 * i.len() as f32),
            // Em telas baixas, a lista de notificações encolhe.
            Tipo::Cartao(c) => { let (w, h) = c.tamanho(); (w, h.min(self.sh as f32 / self.esc - self.altura_barra() - self.alto_menus() - 14.0)) }
        };
        self.soltar_previas();
        if tipo == Tipo::Chamada {
            self.wd.x.rola_som = 0.0;
            self.medidores = som::medidores();
            unsafe { SetTimer(Some(self.barra.hwnd), T_RITMO, 50, None); } // medidores mais fluidos
        }
        let px = |v: f32| ((v + 2.0 * SOMBRA) * self.esc).ceil() as i32;
        if self.painel.is_some() {
            // Some com o painel atual antes de fotografar o fundo do novo.
            unsafe { let _ = ShowWindow(self.sup.hwnd, SW_HIDE); let _ = DwmFlush(); }
        }
        let (x, y) = self.posicao_painel(onde, centro, w, h, self.sobra_da_onda(&tipo));
        // O aviso de versão nova chega sozinho: não pode tirar o teclado do que você está usando.
        let quieto = tipo == Tipo::Versao || com_mouse;
        let vidro = vidro::capturar((x * self.esc) as i32, (y * self.esc) as i32, px(w), px(h)).and_then(|f| Vidro::novo(&self.tela, &f, self.esc, self.cfg.raio()));
        let _ = self.sup.redimensionar(px(w), px(h));
        self.painel = Some(Painel { tipo, onde, centro, w, h, inicio: Instant::now(), fechando: None, vidro, mexia: false, sobe: com_mouse });
        self.fundos[1] = None;
        self.anim.retain(|k, _| !k.starts_with("h1") && !k.starts_with("p1"));
        self.pedir_fontes();
        if let Some(Tipo::Previas(c)) = self.painel.as_ref().map(|p| p.tipo.clone()) { self.registrar_previas(&c); }
        self.desenhar_painel();
        // Conta a partir de agora: com o painel pronto, o começo do movimento não se perde.
        if let Some(p) = &mut self.painel { p.inicio = Instant::now() - Duration::from_millis(if troca { 220 } else { 0 }); }
        self.mover_painel(true);
        self.pedir(1);
        unsafe {
            let _ = ShowWindow(self.sup.hwnd, SW_SHOWNA);
            if !quieto { let _ = SetForegroundWindow(self.sup.hwnd); }
        }
        self.mover_painel(true); // as miniaturas voltam para cima do painel
    }
    /// Na onda forte o ícone passa do alto da barra: a prévia dele fica acima disso.
    fn sobra_da_onda(&self, tipo: &Tipo) -> f32 {
        if !matches!(tipo, Tipo::Previas(_)) { return 0.0; }
        let pe = 35.0 - if self.com_reflexo() && self.lateral() == 0 { reflexo::SOBE } else { 0.0 };
        ((22.0 * (1.0 + FORCAS[self.cfg.op(Op::Onda) as usize & 3]) - pe) * self.cfg.escala_barra()).max(0.0)
    }
    fn posicao_painel(&self, onde: Onde, centro: f32, w: f32, h: f32, sobra: f32) -> (f32, f32) {
        let (larg, alt) = (self.sw as f32 / self.esc, self.sh as f32 / self.esc);
        let (esq, dir) = self.lados();
        if onde == Onde::Centro { return ((larg - w) / 2.0 - SOMBRA, (alt - h) / 2.0 - SOMBRA); }
        if onde == Onde::Topo { return ((centro - w / 2.0).clamp(esq + 6.0, (larg - dir - w - 6.0).max(esq + 6.0)) - SOMBRA, self.alto_menus() + 4.0 - SOMBRA); }
        if self.lateral() > 0 {
            // Em pé, o painel sai ao lado da barra, na altura do botão.
            let topo = self.alto_menus() + 8.0;
            return (if self.lateral() == 1 { esq + 6.0 + sobra } else { larg - dir - 6.0 - sobra - w } - SOMBRA, (centro - h / 2.0).clamp(topo, (alt - h - 8.0).max(topo)) - SOMBRA);
        }
        let y = if self.no_topo() { self.altura_barra() + 6.0 + sobra } else { self.sh as f32 / self.esc - self.altura_barra() - 6.0 - sobra - h };
        ((centro - w / 2.0).clamp(8.0, (larg - w - 8.0).max(8.0)) - SOMBRA, y - SOMBRA)
    }
    fn fechar_painel(&mut self) {
        if let Some(p) = &mut self.painel && p.fechando.is_none() { p.fechando = Some(Instant::now()); }
        self.pedir_quadro();
    }

    fn desenhar_painel(&mut self) {
        let _m = self.painel.as_ref().map(|_| medir("desenho painel"));
        let Some(p) = &self.painel else { return };
        let (w, h, tipo, v) = (p.w, p.h, p.tipo.clone(), p.vidro.clone());
        let t = self.tela.clone();
        self.alvos[1].clear();
        self.wd.caixa.sumir();
        self.nt.caixa.sumir();
        let c = R::new(SOMBRA, SOMBRA, w, h);
        t.comecar(&self.sup, self.esc);
        let raio = if matches!(tipo, Tipo::Menu(_)) { 16.0 } else { 26.0 };
        if tipo == Tipo::Versao || tipo == Tipo::Musica && self.cfg.op(Op::PainelMusica) == 0 { t.sombra(c, self.canto(raio)); } else { self.fundo_vidro(1, &t, c, raio, v.as_ref()); }
        match tipo {
            // O cartão usa a cor da capa, não o tema.
            Tipo::Musica => {
                let estilo = self.cfg.op(Op::PainelMusica);
                // A letra ganha uma coluna à direita do desenho escolhido.
                let m = R::new(c.x, c.y, c.w - if self.ver_letra { desenhos::LARGURA_LETRA } else { 0.0 }, c.h);
                let l = R::new(m.x + m.w + 6.0, c.y + 20.0, desenhos::LARGURA_LETRA - 28.0, c.h - 40.0);
                if estilo == 0 {
                    t.cru(true);
                    if self.ver_letra { t.vidro(c, self.canto(raio), v.as_ref(), com_alfa(self.m.cor, 0.72)); }
                    self.painel_musica(&t, m, if self.ver_letra { None } else { v.as_ref() });
                    self.botao_letra(&t, R::new(m.x + m.w / 2.0 - 17.0, m.y + 396.0, 34.0, 34.0), PRETO);
                    if self.ver_letra { self.coluna_letra(&t, l, PRETO, cor(0, 0.55)); }
                    t.cru(false);
                } else {
                    if estilo == 1 { self.musica_disco(&t, m); } else { self.musica_faixa(&t, m); }
                    self.botao_letra(&t, R::new(m.x + m.w - 46.0, m.y + 12.0, 34.0, 34.0), REALCE);
                    if self.ver_letra { self.coluna_letra(&t, l, BRANCO, SUAVE); }
                }
            }
            Tipo::Rapido => match self.cfg.op(Op::Rapido) { 1 => self.rapido_blocos(&t, c), 2 => self.rapido_medidores(&t, c), _ => self.painel_rapido(&t, c) },
            Tipo::Chamada => self.painel_chamada(&t, c),
            Tipo::Versao => { t.cru(true); self.cartao_versao(&t, c, v.as_ref()); t.cru(false); }
            Tipo::Cartao(k) => self.desenhar_cartao(&t, c, k),
            Tipo::Previas(k) => self.desenhar_previas(&t, c, &k),
            Tipo::Bandeja => self.painel_bandeja(&t, c),
            Tipo::Menu(itens) => {
                for (i, it) in itens.into_iter().enumerate() {
                    self.linha(&t, R::new(c.x + 6.0, c.y + 6.0 + 34.0 * i as f32, w - 12.0, 34.0), it.icone, BRANCO, &it.nome, &it.atalho, it.acao);
                }
            }
        }
        t.terminar();
    }
    /// Entrada e saída só movem o painel pronto, sem redesenhar; devolve se ainda está em movimento.
    fn mover_painel(&mut self, desenhou: bool) -> bool {
        let Some(p) = &self.painel else { return false };
        let dura = if p.sobe { 0.42 } else { 0.30 };
        let (alfa, dy) = match p.fechando {
            Some(i) => { let k = (i.elapsed().as_secs_f32() / if p.sobe { 0.20 } else { 0.13 }).min(1.0); (1.0 - k, if p.sobe { 60.0 } else { 22.0 } * k * k) }
            None => { let k = (p.inicio.elapsed().as_secs_f32() / dura).min(1.0); ((k * 2.6).min(1.0), if p.sobe { 84.0 } else { 40.0 } * (1.0 - self.entrada(k))) }
        };
        let (dx, dy) = match (p.onde, self.lateral()) { (Onde::Topo, _) => (0.0, -dy), (Onde::Barra, 1) => (-dy, 0.0), (Onde::Barra, 2) => (dy, 0.0), _ if self.no_topo() => (0.0, -dy), _ => (0.0, dy) };
        if p.fechando.is_some() && alfa <= 0.0 {
            if p.onde == Onde::Topo { self.pedir(5); }
            if p.tipo == Tipo::Cartao(cartoes::Cartao::Notas) { self.nt.guardar(true); }
            self.usado_em = Some(Instant::now());
            self.painel = None;
            self.fundos[1] = None;
            self.medidores = Default::default();
            self.alvos[1].clear();
            unsafe {
                SetTimer(Some(self.barra.hwnd), T_RITMO, 140, None);
                let _ = ShowWindow(self.sup.hwnd, SW_HIDE);
            }
            return false;
        }
        let mexe = p.fechando.is_some() || p.inicio.elapsed().as_secs_f32() < dura;
        if mexe || p.mexia || desenhou {
            let (x, y) = self.posicao_painel(p.onde, p.centro, p.w, p.h, self.sobra_da_onda(&p.tipo));
            let (px, py) = (((x + dx) * self.esc) as i32, ((y + dy) * self.esc) as i32);
            self.sup.mostrar(px, py, alfa);
            self.mover_previas(px, py, p.fechando.is_none() && alfa > 0.6);
        }
        if let Some(p) = &mut self.painel { p.mexia = mexe; }
        mexe
    }

    /// Sombra e vidro de uma janela. São a parte cara do desenho, então ficam guardados e só são
    /// refeitos quando algo neles muda.
    /// Canto dos painéis no estilo escolhido.
    pub fn canto(&self, raio: f32) -> f32 { raio * [1.0, 0.36, 0.0][self.cfg.op(Op::Cantos) as usize % 3] }
    /// Luz e contorno por cima do vidro.
    fn acabar(&self, t: &Tela, c: R, raio: f32) {
        let p = t.tema_atual();
        let (de, para) = match self.cfg.op(Op::Acabamento) {
            1 => (cor(0xFFFFFF, if p.claro { 0.55 } else { 0.13 }), cor(0xFFFFFF, 0.0)),
            2 => (com_alfa(p.realce, 0.26), com_alfa(p.realce, 0.0)),
            3 => (com_alfa(p.realce, 0.0), com_alfa(p.realce, 0.24)),
            _ => (VAZIA, VAZIA),
        };
        if de != para {
            t.recortar(c, raio);
            let h = c.h * 0.6;
            t.fundir(R::new(c.x, if de[3] > para[3] { c.y } else { c.y + c.h - h }, c.w, h), de, para);
            t.soltar();
        }
        self.liquido(t, c, raio);
        match self.cfg.op(Op::Contorno) { 1 => t.contorno(c, raio, 1.0, cor(0xFFFFFF, 0.20)), 2 => t.contorno(c, raio, 1.6, REALCE), _ => {} }
    }
    pub fn fundo_vidro(&mut self, j: usize, t: &Tela, c: R, raio: f32, v: Option<&Vidro>) {
        let (pelicula, raio) = (self.cfg.pelicula(), self.canto(raio));
        let imagem = self.chave_de_fundo();
        let chave = format!("{c:?}{raio}{pelicula:?}{imagem}{:?}{}{}", t.tema_atual(), self.cfg.op(Op::Acabamento), self.cfg.op(Op::Contorno));
        if let Some((k, b)) = &self.fundos[j] && *k == chave { return t.colar(b); }
        t.sombra(c, raio);
        if !self.fundo_com_imagem(t, c, raio) { t.vidro(c, raio, v, pelicula); }
        self.acabar(t, c, raio);
        let s = match j { 3 => &self.lanc.sup, 4 => &self.troca.sup, _ => &self.sup };
        self.fundos[j] = t.guardar(s).map(|b| (chave, b));
    }

    fn linha(&mut self, t: &Tela, r: R, icone: &str, c: Cor, nome: &str, detalhe: &str, acao: Acao) {
        self.botao(1, r, 10.0, cor(0, 0.0), cor(0xFFFFFF, 0.10), acao);
        t.icone(icone, R::new(r.x + 6.0, r.y, 26.0, r.h), 15.0, c);
        t.texto(nome, R::new(r.x + 40.0, r.y, r.w - 52.0, r.h), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
        t.texto(detalhe, R::new(r.x + 40.0, r.y, r.w - 52.0, r.h), Fonte::Normal, 12.0, Lado::Dir, SUAVE);
    }

    fn painel_musica(&mut self, t: &Tela, c: R, v: Option<&Vidro>) {
        let m = self.m.clone();
        let k = [0, 1, 2].map(|i| self.suave(format!("cor{i}"), m.cor[i]));
        let raio = self.canto(26.0);
        t.vidro(c, raio, v, [k[0], k[1], k[2], 0.72]);
        let (meio, leve, leve2) = (cor(0, 0.62), cor(0, 0.15), cor(0, 0.12));
        let x = c.x + 24.0;
        let (_, alt) = t.medir(&m.titulo, Fonte::Titulo, 31.0, c.w - 48.0);
        let alt = alt.min(84.0);
        t.texto(&m.titulo, R::new(x, c.y + 24.0, c.w - 48.0, alt), Fonte::Titulo, 31.0, Lado::Esq, PRETO);
        t.texto(&m.artista, R::new(x, c.y + 28.0 + alt, c.w - 48.0, 22.0), Fonte::Forte, 14.5, Lado::Esq, meio);

        // A capa encosta na borda direita do cartão.
        t.recortar(c, raio);
        let capa = R::new(c.x + c.w - 164.0, c.y + 160.0, 200.0, 176.0);
        match self.m.capa {
            Some(_) => { t.recortar(capa, 28.0); self.capa_em(t, R::new(capa.x, capa.y, 176.0, 176.0), 0.0); t.soltar(); }
            None => { t.caixa(capa, 28.0, leve); t.icone("\u{E8D6}", R::new(capa.x, capa.y, 164.0, 176.0), 44.0, cor(0, 0.45)); }
        }
        t.soltar();

        let r = R::new(x, c.y + 182.0, 92.0, 92.0);
        let e = self.botao(1, r, 46.0, PRETO, cor(0xFFFFFF, 0.10), Acao::PlayPause);
        t.icone(if m.tocando { "\u{F8AE}" } else { "\u{F5B0}" }, r, 28.0 * e, BRANCO);
        for (i, (a, g)) in [(Acao::Anterior, "\u{F8AC}"), (Acao::Proxima, "\u{F8AD}")].into_iter().enumerate() {
            let r = R::new(x + 50.0 * i as f32, c.y + 286.0, 42.0, 42.0);
            let e = self.botao(1, r, 21.0, leve, leve2, a);
            t.icone(g, r, 14.0 * e, PRETO);
        }

        let tr = R::new(x, c.y + 360.0, c.w - 48.0, 7.0);
        let arrastando = self.apertando(1, &Acao::Posicao);
        let f = if arrastando { self.arraste } else if m.dur > 0.0 { (m.agora() / m.dur) as f32 } else { 0.0 };
        // Lives e alguns sites não informam a duração: sem ela a linha não diz nada.
        if m.dur > 0.0 { t.caixa(tr, 3.5, cor(0, 0.24)); }
        if f > 0.0 { t.caixa(R::new(tr.x, tr.y, (tr.w * f).max(7.0), 7.0), 3.5, PRETO); }
        if m.dur > 0.0 {
            self.alvos[1].push((R::new(tr.x, tr.y - 8.0, tr.w, 23.0), Acao::Posicao));
            let pos = f as f64 * m.dur;
            let r = R::new(x, tr.y + 10.0, tr.w, 18.0);
            t.texto(&tempo(pos), r, Fonte::Forte, 12.0, Lado::Esq, meio);
            t.texto(&format!("-{}", tempo(m.dur - pos)), r, Fonte::Forte, 12.0, Lado::Dir, meio);
        }
        for (a, g, dx, ligado) in [(Acao::Aleatorio, "\u{E8B1}", -9.0, m.aleatorio), (Acao::Repetir, "\u{E8EE}", c.w - 48.0 - 25.0, m.repetir)] {
            let r = R::new(x + dx, c.y + 396.0, 34.0, 34.0);
            let e = self.botao(1, r, 17.0, cor(0, 0.0), leve, a);
            t.icone(g, r, 16.0 * e, cor(0, if ligado { 1.0 } else { 0.45 }));
        }
    }

    fn painel_rapido(&mut self, t: &Tela, c: R) {
        t.texto("Painel rápido", R::new(c.x + 20.0, c.y + 12.0, 200.0, 26.0), Fonte::Forte, 15.5, Lado::Esq, BRANCO);
        let v = R::new(c.x + 14.0, c.y + 46.0, c.w - 28.0, 48.0);
        t.caixa(v, 18.0, CARTAO);
        let r = R::new(v.x + 6.0, v.y + 7.0, 34.0, 34.0);
        let e = self.botao(1, r, 17.0, cor(0, 0.0), cor(0xFFFFFF, 0.10), Acao::Mudo);
        t.icone(self.icone_volume(), r, 16.0 * e, BRANCO);
        let nivel = self.deslizante(1, t, R::new(v.x + 48.0, v.y + 21.0, v.w - 48.0 - 48.0, 6.0), self.vol.0, if self.vol.1 { SUAVE } else { BRANCO }, Acao::Volume);
        t.texto(&format!("{}", (nivel * 100.0).round()), R::new(v.x + v.w - 42.0, v.y, 30.0, v.h), Fonte::Forte, 12.5, Lado::Dir, SUAVE);

        let rede = if self.rede.load(Ordering::Relaxed) { "Conectado" } else { "Sem internet" };
        let bat = self.bat.map(|(p, tomada)| format!("{p}%{}", if tomada { tr(", na tomada") } else { "" }));
        let mut linhas = vec![("\u{E701}", "Rede", tr(rede).to_string(), "ms-settings:network-status"), ("\u{E702}", "Bluetooth", String::new(), "ms-settings:bluetooth"),
            ("\u{E7F5}", "Som e chamada", String::new(), ""), ("\u{E706}", "Tela e brilho", String::new(), "ms-settings:display")];
        if let Some(b) = bat { linhas.push(("\u{E83F}", "Bateria", b, "ms-settings:powersleep")); }
        let l = R::new(c.x + 14.0, c.y + 102.0, c.w - 28.0, 8.0 + 40.0 * linhas.len() as f32);
        t.caixa(l, 18.0, CARTAO);
        for (i, (g, nome, det, uri)) in linhas.into_iter().enumerate() {
            self.linha(t, R::new(l.x + 4.0, l.y + 4.0 + 40.0 * i as f32, l.w - 8.0, 40.0), g, REALCE, nome, &det, if uri.is_empty() { Acao::Chamada } else { Acao::Abrir(uri.into()) });
        }
    }

    // ---------- Quadros e leituras ----------

    /// Pede para redesenhar tudo o que está na tela.
    fn pedir_quadro(&self) { self.suja.set([true; 6]); LEVE.store(false, Ordering::Release); self.ligar(); }
    /// Pede para redesenhar só uma janela (mesma numeração de `alvos`).
    pub fn pedir(&self, j: usize) {
        let mut s = self.suja.get();
        s[j] = true;
        self.suja.set(s);
        LEVE.store(false, Ordering::Release);
        self.ligar();
    }
    /// Liga o relógio de quadros. Nunca o reinicia: isso adiaria o próximo quadro.
    fn ligar(&self) {
        if self.correndo.replace(true) { return; }
        self.ultimo.set(Instant::now() - Duration::from_millis(6));
        ANIMANDO.store(true, Ordering::Release);
        if let Some(t) = RITMISTA.get() { t.unpark(); }
    }
    fn redesenhar(&mut self) {
        let _m = medir("quadro inteiro");
        // As animações andam pelo tempo real: com o PC ocupado elas pulam quadros, mas não demoram mais.
        let ms = self.ultimo.replace(Instant::now()).elapsed().as_secs_f32() * 1000.0;
        let ms = ms.clamp(1.0, 60.0);
        self.dt = ms / 1000.0;
        self.passo = 1.0 - 0.74f32.powf(ms / 15.6);
        let danca = self.dancar() && self.cfg.op(Op::Movimento) != 2;
        let suja = self.suja.replace([false; 6]);
        self.lanc.cheia = suja[3];
        let mut segue = false;
        for j in 0..6 {
            let desenha = suja[j] || self.quente[j] || danca && self.danca.em[j];
            self.animando = false;
            if desenha { self.danca.vistas.set(false); }
            if desenha {
                match j {
                    0 => if self.visivel || self.barra_na_tela { self.desenhar_barra() },
                    1 => self.desenhar_painel(),
                    2 => self.desenhar_ilha(),
                    3 => self.desenhar_lancador(),
                    4 => self.desenhar_troca(),
                    _ => if self.menus_na_tela { self.desenhar_menus() },
                }
            }
            if desenha { self.danca.em[j] = self.danca.vistas.get(); }
            self.quente[j] = self.animando;
            segue |= self.animando | match j { 1 => self.mover_painel(desenha), 3 => self.mover_lancador(desenha), _ => false };
        }
        if !matches!(self.painel, Some(Painel { tipo: Tipo::Previas(_), .. })) { self.soltar_previas(); }
        // Só com as barrinhas da música em movimento, uns 60 quadros por segundo bastam em qualquer tela.
        let so_danca = !segue && self.suja.get() == [false; 6];
        LEVE.store(so_danca, Ordering::Release);
        if so_danca && !(danca && self.danca.em.contains(&true)) {
            self.correndo.set(false);
            ANIMANDO.store(false, Ordering::Release);
        }
    }
    fn ler_sistema(&mut self) {
        let _m = medir("leitura total");
        unsafe {
            (self.sw, self.sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
            let _ = if self.lateral() > 0 { self.barra.redimensionar(self.barra_px() + self.folga_px(), self.sh) } else { self.barra.redimensionar(self.sw, self.barra_px() + self.folga_px()) };
            // Janelas auxiliares (diálogos, controles do vídeo) contam como a janela dona.
            let f = GetAncestor(GetForegroundWindow(), GA_ROOTOWNER);
            let mut pid = 0;
            GetWindowThreadProcessId(f, Some(&mut pid));
            if pid != std::process::id() || self.janela_central().is_some_and(|c| c.0 == f) { self.foco = f; }
            // Na área de testes nenhuma janela fica na frente; esta faz as vezes.
            if std::env::var_os("PRISMA_TESTE_MOUSE").is_some() { self.foco = FindWindowW(None, w!("Janela de teste")).unwrap_or(self.foco); }
        }
        // Aberto cedo demais, a barra do Windows ainda não obedecia; ela não pode ficar se recolhendo sozinha depois.
        if self.wd.p.n("nativa_recolhida", 0) == 1 && self.inicio.elapsed() < Duration::from_secs(60) && sistema::recolher_nativa(false) { self.wd.p.tirar("nativa_recolhida"); }
        let b = sistema::bateria();
        let trocou = b.map(|x| x.1) != self.bat.map(|x| x.1);
        self.bat = b;
        if trocou { self.avisar(Aviso::Energia); }
        let r = self.rede.load(Ordering::Relaxed);
        if r != self.tinha_rede { self.tinha_rede = r; self.avisar(Aviso::Rede); }

        // O papel de parede só é lido de novo quando muda.
        let _p = medir("leitura papel");
        let caminho = vidro::caminho_do_papel();
        let data = std::fs::metadata(&caminho).and_then(|m| m.modified()).ok();
        let (topo, lateral) = (self.no_topo(), self.lateral());
        let papel = format!("{caminho}{data:?}{}x{}/{}/{}/{topo}{lateral}", self.sw, self.sh, self.barra_px(), self.cfg.raio());
        if papel != self.papel {
            self.papel = papel.clone();
            // Abrir e desfocar o papel de parede leva mais de 100 ms: fica para outra linha de execução.
            let (saida, alvo, sw, sh, alt, raio) = (self.papel_pronto.clone(), self.barra.hwnd.0 as isize, self.sw, self.sh, self.barra_px(), self.cfg.raio());
            std::thread::spawn(move || unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                if let Ok(mut f) = vidro::faixa_do_papel(&caminho, sw, sh, sh) {
                    // A imagem inteira dá o tom dos temas; a barra só usa a faixa de baixo.
                    let tom = temas::tom_da_imagem(&f);
                    let inteira = vidro::metade(&f);
                    if lateral > 0 {
                        let de = if lateral == 1 { 0 } else { (sw - alt).max(0) as usize * 4 };
                        f.px = f.px.chunks_exact(sw as usize * 4).flat_map(|l| l[de..de + alt as usize * 4].iter().copied()).collect();
                        f.w = alt as u32;
                    } else if topo { f.px.truncate((alt * sw * 4) as usize); } else { f.px.drain(..((sh - alt).max(0) * sw * 4) as usize); }
                    if lateral == 0 { f.h = alt as u32; }
                    *saida.lock().unwrap() = Some((papel, vidro::desfocar(&f, raio), tom, inteira));
                    let _ = PostMessageW(Some(HWND(alvo as *mut _)), WM_PAPEL, WPARAM(0), LPARAM(0));
                }
            });
        }
        if matches!(self.cfg.op(Op::Tema), 2 | 5) { self.aplicar_tema(); }
        self.wd.p.salvar();

        // Fixados primeiro; depois os abertos, na ordem em que apareceram.
        drop(_p);
        let _j = medir("leitura janelas");
        let abertas = self.enumera.listar();
        drop(_j);
        self.guardar_sessao(&abertas);
        let mut abertas = abertas;
        abertas.extend(self.janela_central());
        let velhos = std::mem::take(&mut self.grupos);
        for f in &self.fixados {
            self.grupos.push(Grupo { chave: f.chave.clone(), abrir: f.alvo.clone(), nome: f.nome.clone(), ..Default::default() });
        }
        for g in velhos {
            if !self.grupos.iter().any(|x| x.chave == g.chave) && abertas.iter().any(|(_, p)| p.chave == g.chave) { self.grupos.push(Grupo { janelas: vec![], oculto: false, ..g }); }
        }
        for (h, p) in abertas {
            let i = self.grupos.iter().position(|g| g.chave == p.chave).unwrap_or_else(|| {
                let nome = if p.chave == central::CHAVE { tr("Personalizar").into() } else { std::path::Path::new(&p.exe).file_stem().unwrap_or_default().to_string_lossy().into_owned() };
                let abrir = if p.pacote { format!(r"shell:AppsFolder\{}", p.chave) } else { p.exe.clone() };
                self.grupos.push(Grupo { chave: p.chave.clone(), abrir, nome, ..Default::default() });
                self.grupos.len() - 1
            });
            self.grupos[i].janelas.push(h);
        }
        self.buscar_icones();
        self.montar_pastas();

        self.livre = !sistema::tela_cheia(self.sw, self.sh);
        avisos::LIVRE.store(self.livre, Ordering::Relaxed);
        let modo = self.cfg.op(Op::Barra);
        let mostrar = self.livre && modo <= 1;
        if modo == 3 {
            sistema::mostrar_original();
            sistema::area_original(None);
        } else {
            sistema::esconder_original();
            // Barra oculta ou automática não reserva espaço: as janelas usam a tela toda.
            let b = if modo == 0 { self.barra_px() } else { 0 };
            let m = (self.alto_menus() * self.esc).round() as i32;
            sistema::definir_area(match self.lateral() {
                1 => RECT { left: b, top: m, right: self.sw, bottom: self.sh }, 2 => RECT { left: 0, top: m, right: self.sw - b, bottom: self.sh },
                _ if self.no_topo() => RECT { left: 0, top: b, right: self.sw, bottom: self.sh }, _ => RECT { left: 0, top: m, right: self.sw, bottom: self.sh - b },
            });
        }
        self.conferir_menus();
        self.conferir_previas();
        self.conferir_auto();
        self.conferir_versao();
        // Alguns segundos depois de abrir, oferece voltar ao ponto em que você parou.
        if self.livre && self.inicio.elapsed() > Duration::from_secs(5) && self.wd.pergunta.is_none() && self.cfg.op(Op::Retomar) == 1 && self.esp.perguntar(&mut self.wd.p) {
            self.perguntar(widgets::Pergunta::nova("\u{E777}", tr("Continuar de onde parou?").into(), 120, &[("Sim", Acao::Responder(1)), ("Não", Acao::Responder(0))]));
        }
        if mostrar != self.visivel {
            self.visivel = mostrar;
            // Ao sumir, a janela só sai depois da animação.
            if mostrar { self.barra_na_tela = true; unsafe { let _ = ShowWindow(self.barra.hwnd, SW_SHOWNA); } }
            self.pedir(0);
        }
        self.situar_pets();
        // Com o menu de um programa aberto a ordem fica como está, para a barra não o cobrir.
        if mostrar && !self.espera_bandeja() { self.empilhar(); }
        // Só redesenha quando algo visível mudou.
        let janelas: Vec<_> = self.grupos.iter().map(|g| (&g.chave, g.janelas.len(), g.janelas.contains(&self.foco))).collect();
        let nova = format!("{:?}{janelas:?}{:?}{:?}{:?}{}{mostrar}{}{}", self.a_vista(), self.vol, self.bat, relogio(), self.rede.load(Ordering::Relaxed), self.sw, self.livre);
        if nova != self.resumo { self.resumo = nova; self.pedir(0); self.pedir(1); }
    }

    /// Modo automático: a barra desce quando o mouse sai dela e sobe quando ele toca o rodapé.
    fn atualizar_recuo(&mut self) {
        let mut p = POINT::default();
        unsafe { let _ = GetCursorPos(&mut p); }
        // A distância até a borda da barra, como se ela estivesse sempre embaixo.
        let y = match self.lateral() { 1 => self.sh - 1 - p.x, 2 => self.sh - self.sw + p.x, _ if self.no_topo() => self.sh - 1 - p.y, _ => p.y };
        let perto = y >= self.sh - 2 || (!self.recolhida && self.mouse.is_some_and(|m| m.0 == 0)) || (!self.recolhida && y >= self.sh - self.barra_px());
        if perto || self.arr.is_some() || self.painel.is_some() || (self.espera.is_some() && !self.recolhida) || self.lanc_por_cima() { self.recolher_em = Instant::now() + Duration::from_millis(600); }
        let quer = self.cfg.op(Op::Barra) == 1 && Instant::now() >= self.recolher_em;
        if quer != self.recolhida { self.recolhida = quer; self.pedir_quadro(); }
    }

    // ---------- Ações ----------

    fn centro(&self, a: &Acao) -> f32 {
        self.alvos[0].iter().find(|(_, x)| x == a).map_or(self.meio_barra(), |(r, _)| if self.lateral() > 0 { r.y + r.h / 2.0 } else { r.x + r.w / 2.0 } * self.cfg.escala_barra())
    }

    fn menu_geral(&mut self, x: f32) {
        let i = |icone, nome: &str, atalho: &'static str, acao| Item { icone, nome: tr(nome).into(), atalho: atalho.into(), acao };
        self.abrir_painel(Tipo::Menu(vec![
            i("\u{F5EF}", "Organizar janelas", "Ctrl+Alt+T", Acao::Organizar),
            i("\u{E737}", "Espaços", "Win+Ctrl+Alt+1…9", Acao::Widget("espacos")),
            i("\u{E7A7}", "Desfazer organização", "Ctrl+Alt+Z", Acao::Desfazer),
            i(if self.auto.ligado { "\u{E73E}" } else { "\u{F0E2}" }, "Janelas automáticas", "Ctrl+Alt+G", Acao::Auto),
            i("\u{E809}", "Roda de janelas", "Win+Alt+J", Acao::Ferramenta("roda")),
            i("\u{E8D2}", "Copiar texto da tela", "Win+Alt+O", Acao::Ferramenta("texto")),
            i("\u{EF3C}", "Conta-gotas", "Win+Alt+P", Acao::Ferramenta("cor")),
            i("\u{E77F}", "Copiados", "Win+Alt+V", Acao::Widget("transferencia")),
            i("\u{E8E5}", "Prateleira de arquivos", "", Acao::Widget("prateleira")),
            i(if self.wd.t.acordado { "\u{E73E}" } else { "\u{EC32}" }, "Manter o PC acordado", "", Acao::Widget("acordado")),
            i("\u{E8B9}", "Abrir vídeo ou foto", "", Acao::AbrirArquivo),
            i("\u{E8B7}", "Organizar downloads", "", Acao::Faz("org_ver", 0)),
            i("\u{E720}", "Som e chamada", "", Acao::Chamada),
            i("\u{E771}", "Personalizar", "", Acao::Launcher(1)),
            i("\u{E76E}", "Escolher pets", "", Acao::AbrirSecao(central::PETS)),
            i("\u{F246}", "Escolher widgets", "", Acao::Launcher(2)),
            i("\u{E9D9}", "Gerenciador de Tarefas", "", Acao::Abrir("taskmgr.exe".into())),
            i("\u{E713}", "Configurações do Windows", "", Acao::Abrir("ms-settings:".into())),
            i("\u{E7E8}", "Sair do Prisma", "", Acao::Sair),
        ]), x);
    }

    fn executar(&mut self, a: Acao) {
        let centro = self.centro(&a);
        // Painel aberto a partir de outro painel nasce no mesmo lugar.
        let centro_painel = self.painel.as_ref().map_or(centro, |p| p.centro);
        let toca = |c| { let _ = self.midia.cmd.send(c); };
        match a {
            Acao::Iniciar => if self.cfg.op(Op::Iniciar) == 0 { self.abrir_lancador(0) } else { sistema::tecla_win(None) },
            Acao::Busca => if self.cfg.op(Op::Pesquisa) == 0 { self.abrir_lancador(4) } else { sistema::tecla_win(Some(VK_S)) },
            Acao::Tarefas => sistema::tecla_win(Some(VK_TAB)),
            Acao::Relogio if self.cfg.op(Op::Avisos) == 2 => sistema::tecla_win(Some(VK_N)),
            Acao::Relogio => self.abrir_painel(Tipo::Cartao(cartoes::Cartao::Dia), centro),
            Acao::AbrirAviso(id) => {
                let n = avisos::LISTA.lock().unwrap().iter().find(|n| n.id == id).cloned();
                if let Some(n) = n { self.fechar_painel(); avisos::abrir(&n); }
            }
            Acao::ApagarAviso(id) => { avisos::apagar(id); self.pedir(1); }
            Acao::App(i) => self.clicar_app(i),
            Acao::Musica => self.abrir_painel(if self.sem_ilha() { Tipo::Cartao(cartoes::Cartao::Midia) } else { Tipo::Musica }, centro),
            Acao::Rapido => self.abrir_painel(Tipo::Rapido, centro),
            Acao::Bandeja => self.abrir_painel(Tipo::Bandeja, centro),
            Acao::NaBandeja(dono, id) => self.clicar_bandeja(dono, id, false),
            Acao::MinimizarCentral => unsafe { let _ = ShowWindow(self.lanc.sup.hwnd, SW_MINIMIZE); },
            Acao::PlayPause => { self.m.tocando = !self.m.tocando; toca(Cmd::PlayPause) }
            Acao::Proxima => toca(Cmd::Proxima),
            Acao::Anterior => toca(Cmd::Anterior),
            Acao::Aleatorio => toca(Cmd::Aleatorio),
            Acao::Repetir => toca(Cmd::Repetir),
            Acao::Posicao => {
                (self.m.pos, self.m.lido) = (self.arraste as f64 * self.m.dur, Instant::now());
                toca(Cmd::Ir(self.arraste as f64))
            }
            Acao::Volume => {}
            Acao::Brilho => {
                let b = (self.arraste * 100.0).round() as u8;
                self.wd.l.brilho = Some(b);
                self.wd.f.leitura.lock().unwrap().brilho = Some(b);
                std::thread::spawn(move || fontes::mudar_brilho(b));
            }
            Acao::VerLetra => {
                self.ver_letra = !self.ver_letra;
                let c = self.painel.take().map_or(centro, |p| p.centro);
                unsafe { let _ = ShowWindow(self.sup.hwnd, SW_HIDE); }
                self.abrir_painel(Tipo::Musica, c);
            }
            Acao::Responder(n) => {
                self.wd.pergunta = None;
                widgets::parar_alarme();
                match n {
                    1 => self.retomar_ontem(),
                    _ => {}
                }
                self.atualizar_ilha();
            }
            Acao::Auto => { self.fechar_painel(); self.alternar_auto(); }
            Acao::VerAtalhos => self.mostrar_atalhos(),
            Acao::Atualizar => self.atualizar(),
            Acao::Novidade => self.mostrar_versao(),
            Acao::VerNovidades => { self.ilha.versao = None; self.atualizar_ilha(); self.abrir_cartao_versao(); }
            Acao::DepoisVersao => { self.ilha.versao = None; self.atualizar_ilha(); }
            Acao::FecharPainel => self.fechar_painel(),
            Acao::Desligar => if let Some(c) = self.som.chamada.clone() {
                let hs = self.grupos.iter().filter(|g| g.chave == c.chave).flat_map(|g| g.janelas.iter().map(|h| h.0 as isize)).collect();
                self.recado_curto("\u{E778}", "Desligando...");
                desligar::desligar(hs, move |ok| correio::enviar(correio::Carta::Desligou(ok, c.chave, c.caminho)));
            },
            Acao::CopiarCodigo => self.copiar_codigo(),
            Acao::VerAvisos => self.abrir_painel(Tipo::Cartao(cartoes::Cartao::Dia), centro),
            Acao::Janela(h) => { self.fechar_painel(); self.mover_previas(0, 0, false); sistema::ativar(HWND(h as *mut _)); }
            Acao::FecharJanela(h) => unsafe { let _ = PostMessageW(Some(HWND(h as *mut _)), WM_CLOSE, WPARAM(0), LPARAM(0)); },
            Acao::Admin(s) => { self.fechar_painel(); if self.lanc_por_cima() { self.fechar_lancador(); } sistema::abrir_como(&s, true); }
            Acao::MinimizarJanelas(k) => {
                self.fechar_painel();
                for h in self.grupos.iter().filter(|g| g.chave == k).flat_map(|g| &g.janelas) { unsafe { let _ = ShowWindowAsync(*h, SW_MINIMIZE); } }
            }
            Acao::Ferramenta(f) => self.abrir_ferramenta(f),
            Acao::Pedir(p) => self.cumprir(p),
            Acao::MenuTopo(i, x) => self.abrir_menu_topo(i, x),
            Acao::MenuDentro(m) => self.abrir_menu_dentro(m),
            Acao::MenuItem(h, id) => self.item_do_menu(h, id),
            Acao::Tecla(q) => self.apertar(q),
            Acao::JanelaPara(h, n) => self.janela_para(h, n),
            Acao::Baixando => self.abrir_painel(Tipo::Cartao(cartoes::Cartao::Baixando), centro),
            Acao::Ilha if self.ilha.modo == ilha::Modo::Aviso(Aviso::Codigo) => self.copiar_codigo(),
            Acao::Ilha if self.ilha.modo == ilha::Modo::Aviso(Aviso::Notif) => if let Some(n) = self.ilha.soltar_notif() { avisos::abrir(&n); self.atualizar_ilha(); },
            Acao::Ilha if self.sem_ilha() => if !self.cartao_midia_aberto() { let c = self.centro(&Acao::Musica); self.abrir_painel(Tipo::Cartao(cartoes::Cartao::Midia), c); },
            Acao::Ilha => self.abrir_ilha(Duration::from_secs(3)),
            Acao::LigarIlha => {
                self.cfg.ilha = !self.cfg.ilha;
                self.cfg.salvar();
                // Cada jeito tem o seu lugar na tela: recomeça do zero.
                (self.ilha.modo, self.ilha.vaga) = (ilha::Modo::Nada, None);
                self.atualizar_ilha();
                self.pedir_quadro();
            }
            Acao::Chamada => self.abrir_painel(Tipo::Chamada, centro_painel),
            Acao::AbrirSecao(s) => self.abrir_secao(s),
            Acao::VerAjuste(s, nome) => self.ver_ajuste(s, nome),
            Acao::PetGesto(e) => { if self.painel.as_ref().is_some_and(|p| matches!(p.tipo, Tipo::Menu(_))) { self.fechar_painel(); } pets::gesto(e); }
            Acao::PetMuda(e, d) => { if self.painel.as_ref().is_some_and(|p| matches!(p.tipo, Tipo::Menu(_))) { self.fechar_painel(); } self.mudar_pet(e, d); }
            Acao::Launcher(2) => self.abrir_secao(central::WIDGETS),
            Acao::Launcher(1) | Acao::Aba(1) => { if !self.lanc.aberto || self.lanc.aba != 1 { self.lanc.secao = central::INICIO; } self.abrir_lancador(1); }
            Acao::Launcher(aba) => self.abrir_lancador(aba),
            Acao::FecharLauncher => self.fechar_mesmo(),
            Acao::Aba(i) => self.ir_para_aba(i),
            Acao::Secao(i) => { self.lanc.busca.clear(); self.lanc.secao = i; }
            Acao::Opcao(o, v) => {
                // Escolher de novo o lado em que ela já está a leva para o meio dele.
                if o == Op::IlhaLugar && self.cfg.op(o) == v { self.cfg.ponto_ilha[Config::lado_ilha(v)] = 0.5; }
                self.cfg.mudar(o, v);
                if self.painel.as_ref().is_some_and(|p| matches!(p.tipo, Tipo::Menu(_))) { self.fechar_painel(); }
                self.aplicar_opcoes();
                // Mostra na hora como ficou.
                if matches!(o, Op::IlhaLugar | Op::IlhaEstilo | Op::IlhaForma) { self.ver_ilha(); }
                if o == Op::BarraAnima { self.abre = 0.0; self.pedir(0); }
            }
            Acao::TemaWindows(claro) => if sistema::windows_claro() != claro { sistema::tema_windows(claro); self.aplicar_tema(); },
            Acao::Padroes => {
                // O idioma não é aparência nem comportamento: fica como está.
                let idioma = self.cfg.op(Op::Idioma);
                self.cfg = Config::default();
                self.cfg.mudar(Op::Idioma, idioma);
                self.aplicar_ajuste(2);
                self.aplicar_opcoes();
            }
            Acao::Energia(k) => self.energia(k),
            Acao::TrocarPara(i) => self.trocar_para(i),
            Acao::Widget(id) => self.clicar_widget(id),
            Acao::Faz(c, n) => self.fazer(c, n),
            Acao::Grupo(i) => self.wd.grupo = i,
            Acao::LigarWidget(id) => {
                if self.painel.as_ref().is_some_and(|p| matches!(p.tipo, Tipo::Menu(_))) { self.fechar_painel(); }
                self.ligar_widget(id);
                self.mudou_widgets();
            }
            Acao::JuntarWidget(id) => { self.fechar_painel(); self.juntar_widget(id); self.mudou_widgets(); }
            Acao::MoverWidget(id, d) => {
                self.fechar_painel();
                self.mover_widget(id, d);
                self.mudou_widgets();
            }
            Acao::EscolherTema(i) => {
                let r = self.cfg.op(Op::Realce);
                // Os temas da coleção vêm com a sua cor; ao voltar aos do Prisma, volta a que você tinha.
                if i > 2 { if r != 8 { self.realce_antes = Some(r); } self.cfg.mudar(Op::Realce, 8); } else if r == 8 && let Some(a) = self.realce_antes.take() { self.cfg.mudar(Op::Realce, a); }
                self.cfg.mudar(Op::Tema, i);
                self.aplicar_opcoes();
            }
            Acao::MicMudo => { som::alternar_microfone(); self.som.mic_mudo = !self.som.mic_mudo; }
            Acao::Padrao(id) => if som::definir_padrao(&id).is_ok() {
                for l in [&mut self.som.mics, &mut self.som.saidas] {
                    if l.iter().any(|d| d.id == id) { for d in l.iter_mut() { d.padrao = d.id == id; } }
                }
                self.medidores = som::medidores();
                self.vol = sistema::volume();
            },
            Acao::IrPara(chave, caminho) => {
                self.fechar_painel();
                match self.grupos.iter().find(|g| g.chave == chave).and_then(|g| g.janelas.first()) { Some(h) => sistema::ativar(*h), None => sistema::abrir(&caminho) }
            }
            Acao::Ajuste(k) => self.aplicar_ajuste(k),
            Acao::LigarInicio => { let _ = config::alternar_inicio(); self.inicia = config::inicia_com_windows(); }
            Acao::AbrirArquivo => { self.fechar_painel(); if let Ok(e) = std::env::current_exe() { let _ = std::process::Command::new(e).arg("--abrir").spawn(); } }
            Acao::Mudo => { sistema::alternar_mudo(); self.vol = sistema::volume(); }
            Acao::Abrir(s) => { self.fechar_painel(); self.fechar_lancador(); sistema::abrir(&s); }
            Acao::FecharJanelas(k) => {
                self.fechar_painel();
                self.fechar_lancador();
                for h in self.grupos.iter().filter(|g| g.chave == k).flat_map(|g| &g.janelas) {
                    unsafe { let _ = PostMessageW(Some(*h), WM_CLOSE, WPARAM(0), LPARAM(0)); }
                }
            }
            Acao::Mostrar(s) => { self.fechar_painel(); self.fechar_lancador(); sistema::mostrar(&s); }
            Acao::AbrirSel => self.abrir_escolhido(),
            Acao::TodosApps => self.lanc_todos(),
            Acao::Copiar(conta, v) => { self.anotar_conta(&conta, &v); self.copiar(&v); self.fechar_lancador(); }
            Acao::Organizar => {
                self.fechar_painel();
                self.organizar_agora();
            }
            Acao::Desfazer => { self.fechar_painel(); mosaico::desfazer(); }
            Acao::Desinstalar => { self.fechar_painel(); self.fechar_lancador(); if let Ok(e) = std::env::current_exe() { let _ = std::process::Command::new(e).arg("--desinstalar").spawn(); } }
            Acao::Sair => unsafe { let _ = PostMessageW(Some(self.barra.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)); },
        }
        self.pedir_quadro();
    }

    fn clicar_app(&mut self, i: usize) {
        let Some(g) = self.grupos.get(i) else { return };
        if !g.membros.is_empty() { return self.abrir_pasta(i); }
        // Com uma janela só, o clique vai direto a ela e a prévia que o mouse abriu sai.
        if g.janelas.len() < 2 && self.por_mouse.is_some() && matches!(self.painel, Some(Painel { tipo: Tipo::Previas(_), .. })) { self.por_mouse = None; self.fechar_painel(); }
        let Some(g) = self.grupos.get(i) else { return };
        match g.janelas.as_slice() {
            [] => sistema::abrir(&g.abrir),
            [h] if *h == self.foco => unsafe { let _ = ShowWindowAsync(*h, SW_MINIMIZE); },
            js if js.len() > 1 && self.cfg.op(Op::Previas) == 1 => { let k = g.chave.clone(); let c = self.centro(&Acao::App(i)); self.abrir_painel(Tipo::Previas(k), c); }
            // Várias janelas: cada clique passa para a seguinte (a lista vem da frente para trás).
            js => sistema::ativar(if js.contains(&self.foco) { js[js.len() - 1] } else { js[0] }),
        }
    }

    fn mouse_mexeu(&mut self, j: usize, x: f32, y: f32) {
        self.mouse = Some((j, x, y));
        if j == 0 && self.arr.is_some() { self.arrastar(if self.lateral() > 0 { y } else { x }); }
        if j == 1 && self.pegar_da_prateleira(x, y) { return; }
        if matches!(j, 1 | 3) {
            // O botão foi solto fora da janela.
            if !campo::apertada(VK_LBUTTON) { self.campo_soltar(); }
            if self.campo_puxar(j, x, y) { return; }
        }
        if j == 3 && self.levar_central() { return; }
        if j == 3 && self.lanc_arrastar(y) { self.apertado = None; return; }
        // Mover dentro do mesmo botão não muda nada na tela.
        let sob = self.alvo(j, x, y).map(|a| (j, a));
        if sob == self.sob && self.apertado.is_none() { if j == 0 && self.cfg.op(Op::Onda) > 0 { self.pedir(0); } return; }
        if let Some((k, _)) = &self.sob && *k != j { self.pedir(*k); }
        self.sob = sob;
        if self.sob == Some((0, Acao::Musica)) && self.cfg.op(Op::MusicaMouse) == 1 { unsafe { SetTimer(Some(self.barra.hwnd), T_SOBE, 110, None); } }
        // Com uma prévia já aberta, passar para o ícone vizinho troca quase na hora.
        if matches!(self.sob, Some((0, Acao::App(_)))) && self.cfg.op(Op::Previas) == 1 { unsafe { SetTimer(Some(self.barra.hwnd), T_PREVIA, if self.por_mouse.is_some() { 110 } else { 320 }, None); } }
        if let Some((q, a @ (Acao::Volume | Acao::Brilho | Acao::Posicao | Acao::Ajuste(_)))) = self.apertado.clone() {
            // Um controle em pé enche de baixo para cima.
            if let Some((r, _)) = self.alvos[q].iter().find(|(_, b)| *b == a) { self.arraste = if r.h > r.w * 1.5 { 1.0 - (y - r.y) / r.h } else { (x - r.x) / r.w }.clamp(0.0, 1.0); }
            if let Acao::Ajuste(k) = a { self.ajustar(k, self.arraste); }
            if a == Acao::Volume { sistema::mudar_volume(self.arraste); self.vol.0 = self.arraste; self.vol_meu = Instant::now(); }
            if matches!(a, Acao::Ajuste(_)) { self.pedir_quadro(); }
        }
        self.pedir(j);
    }
    /// O mouse parou na música da barra: o painel dela sobe, sem tirar o foco do que está em uso.
    fn subir_musica(&mut self) {
        let em_cima = self.mouse.is_some_and(|m| m.0 == 0) && self.sob == Some((0, Acao::Musica));
        if !em_cima || self.apertado.is_some() || self.painel.as_ref().is_some_and(|p| p.fechando.is_none() && (self.por_mouse.is_none() || p.tipo == Tipo::Musica)) || self.lanc_por_cima() || !(self.m.ativa || self.sem_ilha()) || self.recolhida { return; }
        self.vem_do_mouse = true;
        self.executar(Acao::Musica);
        self.vem_do_mouse = false;
    }
    /// O mouse parou em um programa aberto: as janelas dele aparecem acima da barra, sem tirar o foco do que está em uso.
    fn subir_previa(&mut self) {
        let (Some((0, Acao::App(i))), Some((0, ..))) = (&self.sob, self.mouse) else { return };
        let i = *i;
        let Some(g) = self.grupos.get(i).filter(|g| g.membros.is_empty() && !g.janelas.is_empty()) else { return };
        let tipo = Tipo::Previas(g.chave.clone());
        // O que você abriu com um clique fica; o que abriu com o mouse dá lugar.
        let ocupado = self.painel.as_ref().is_some_and(|p| p.fechando.is_none() && (self.por_mouse.is_none() || p.tipo == tipo));
        if ocupado || self.apertado.is_some() || self.arr.is_some() || self.troca.aberto || self.lanc_por_cima() || self.recolhida || self.cfg.op(Op::Previas) == 0 { return; }
        let c = self.centro(&Acao::App(i));
        self.vem_do_mouse = true;
        self.abrir_painel(tipo, c);
        self.vem_do_mouse = false;
    }
    /// Fecha o que abriu com o mouse pouco depois de ele sair do painel e do botão de onde veio.
    fn conferir_mouse(&mut self) {
        let Some(t) = self.por_mouse else { return };
        if self.painel.as_ref().is_none_or(|p| p.fechando.is_some()) { self.por_mouse = None; return; }
        let no_botao = match (self.painel.as_ref().map(|p| &p.tipo), &self.sob) {
            (Some(Tipo::Previas(k)), Some((0, Acao::App(i)))) => self.grupos.get(*i).is_some_and(|g| g.chave == *k),
            (Some(Tipo::Previas(_)), _) => false,
            (_, s) => *s == Some((0, Acao::Musica)),
        };
        let em_cima = self.apertado.is_some() || self.mouse.is_some_and(|m| m.0 == 1 || m.0 == 0 && no_botao);
        if em_cima { self.por_mouse = Some(Instant::now()); } else if t.elapsed() > Duration::from_millis(320) { self.por_mouse = None; self.fechar_painel(); }
    }
    fn alvo(&self, j: usize, x: f32, y: f32) -> Option<Acao> {
        self.alvos[j].iter().rev().find(|(r, _)| r.contem((x, y))).map(|(_, a)| a.clone())
    }

    fn mensagem(&mut self, h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> bool {
        let j = if h == self.barra.hwnd { 0 } else if h == self.ilha.sup.hwnd { 2 } else if h == self.lanc.sup.hwnd { 3 } else if h == self.troca.sup.hwnd { 4 } else if h == self.menus.hwnd { 5 } else { 1 };
        let e = match j { 0 => self.esc_barra(), 2 => self.esc_ilha(), _ => self.esc };
        let d = if j == 0 { self.desvio_barra() } else { (0, 0) };
        let (x, y) = (((lp.0 & 0xFFFF) as i16 as i32 - d.0) as f32 / e, (((lp.0 >> 16) & 0xFFFF) as i16 as i32 - d.1) as f32 / e);
        match msg {
            WM_TIMER => match wp.0 {
                T_LEITURA => { self.ler_sistema(); ponteiro::conferir(); }
                T_BORDA => self.olhar_borda(),
                T_SOBE => { unsafe { let _ = KillTimer(Some(self.barra.hwnd), T_SOBE); } self.subir_musica(); }
                T_PREVIA => { unsafe { let _ = KillTimer(Some(self.barra.hwnd), T_PREVIA); } self.subir_previa(); }
                T_CENA => if self.central_viva() {
                    if self.lanc.fixo.is_some() { self.quente[3] = true; self.ligar(); } else if self.pagina() != 5 || self.folha_velha() { self.pedir(3); }
                },
                T_RITMO => {
                    self.atualizar_ilha();
                    self.conferir_espera();
                    self.atualizar_recuo();
                    self.conferir_mouse();
                    self.voltar_central();
                    self.tique();
                    self.ver_atras();
                    if self.painel.as_ref().is_some_and(|p| p.tipo == Tipo::Chamada) { self.pedir(1); }
                    if self.por_video() { self.pedir(0); if self.vendo_musica() { self.pedir(1); } }
                    if self.ilha.modo == ilha::Modo::Versao && self.cartao_midia_aberto() { self.pedir(1); }
                    if atualizar::PARTE.load(Ordering::Relaxed) >= 0 { self.pedir(0); self.pedir(2); if self.painel.as_ref().is_some_and(|p| p.tipo == Tipo::Versao) { self.pedir(1); } }
                    if self.m.tocando {
                        if self.tem("letra") && !self.wd.x.letra.is_empty() { self.conferir_widgets(); }
                        if self.painel.as_ref().is_some_and(|p| p.tipo == Tipo::Cartao(cartoes::Cartao::Letra)) { self.pedir(1); }
                        // Com os movimentos desligados, as barrinhas e o tempo mudam só aqui.
                        let parado = self.cfg.op(Op::Movimento) == 2;
                        if parado && self.visivel && !self.recolhida && self.danca.em[0] { self.pedir(0); }
                        if parado && !matches!(self.ilha.modo, ilha::Modo::Nada | ilha::Modo::Fio) || parado && self.ilha.modo == ilha::Modo::Fio && self.cfg.op(Op::IlhaRepouso) == 1 { self.pedir(2); }
                    }
                }
                _ => {}
            },
            WM_QUADRO => self.redesenhar(),
            WM_MIDIA => {
                let velho = std::mem::replace(&mut self.m, self.midia.estado.lock().unwrap().clone());
                self.do_video = false;
                self.por_video();
                self.capa_grande();
                let igual = velho.ativa == self.m.ativa && velho.tocando == self.m.tocando && velho.titulo == self.m.titulo && velho.artista == self.m.artista && match (&velho.capa, &self.m.capa) { (Some(a), Some(b)) => Arc::ptr_eq(a, b), (a, b) => a.is_none() && b.is_none() };
                if !self.m.ativa && self.painel.as_ref().is_some_and(|p| p.tipo == Tipo::Musica) { self.fechar_painel(); }
                if self.m.titulo != velho.titulo || self.m.artista != velho.artista { self.buscar_letra(); }
                if self.m.tocando && self.m.titulo != velho.titulo { self.avisar(Aviso::Faixa); }
                self.pedir_letra();
                if !igual { self.pedir_quadro(); } else if self.painel.is_some() { self.pedir(1); }
            }
            WM_SOM => {
                let novo = self.som_lido.lock().unwrap().clone();
                let comecou = novo.chamada.is_some() && self.som.chamada.as_ref().map(|c| &c.chave) != novo.chamada.as_ref().map(|c| &c.chave);
                let antes = self.altura_chamada();
                self.som = novo;
                // A saída de som pode ter mudado: o medidor é pego de novo.
                self.danca.tentou = false;
                if comecou { self.avisar(Aviso::Chamada); }
                // O painel tem altura fixa: se a lista mudou de tamanho, fecha para não cortar nada.
                if self.painel.as_ref().is_some_and(|p| p.tipo == Tipo::Chamada) && self.altura_chamada() != antes { self.fechar_painel(); }
                self.pedir_quadro();
            }
            WM_APPS => {
                let novos = std::mem::take(&mut *self.carregador.prontos.lock().unwrap());
                if !novos.is_empty() { self.pedir_quadro(); }
                for (k, caminho, i, certo) in novos {
                    if certo { self.falta_icone.remove(&k); } else {
                        let f = self.falta_icone.entry(k.clone()).or_insert(Falta { caminho, vezes: 0, quando: Instant::now(), aberto: false });
                        (f.vezes, f.quando) = (f.vezes + 1, Instant::now());
                    }
                    // Uma tentativa que falhou não apaga o ícone que já estava lá.
                    if i.is_some() || !self.icones.contains_key(&k) { self.icones.insert(k, i.map(Icone::novo)); }
                }
                if self.lanc.aberto { self.lanc_chegou(); self.pedir(3); }
            }
            WM_PAPEL => {
                let pronto = self.papel_pronto.lock().unwrap().take();
                if let Some((qual, f, tom, inteira)) = pronto && qual == self.papel {
                    self.v_barra = Vidro::pronto(&self.tela, &f, self.esc_barra());
                    self.papel_img = self.tela.bitmap(&inteira);
                    // Vem com metade do tamanho da tela: cada ponto vale o dobro.
                    self.mica = Vidro::pronto(&self.tela, &vidro::desfocar(&inteira, self.cfg.raio().max(4)), self.esc / 2.0);
                    self.fundos = Default::default();
                    self.tom = tom;
                    self.aplicar_tema();
                    self.pedir(0);
                }
            }
            WM_FONTES => self.receber_fontes(),
            bandeja::WM_BANDEJA => if self.painel.as_ref().is_some_and(|p| p.tipo == Tipo::Bandeja) { self.pedir(1); },
            WM_CODIGO => if let Some((c, n)) = avisos::CHEGOU.lock().unwrap().take() { self.icone_do_aviso(&n); (self.wd.x.codigo, self.wd.x.codigo_de) = (Some(c), n); self.avisar(Aviso::Codigo); },
            WM_VOLUME => {
                let v = *self.vol_lido.lock().unwrap();
                // Enquanto você arrasta, vale o que a barra mostra, não o eco dela.
                if self.vol_meu.elapsed() > Duration::from_millis(400) && ((v.0 - self.vol.0).abs() > 0.004 || v.1 != self.vol.1) {
                    self.vol = v;
                    self.avisar(Aviso::Volume);
                    self.pedir_quadro();
                }
            }
            correio::WM_CARTA => for c in correio::abrir() { self.receber(c); },
            teclado::WM_TECLA => match wp.0 {
                20.. => self.atalho(wp.0 - 20),
                4 => self.executar(Acao::Launcher(0)),
                7 => self.executar(Acao::Launcher(4)),
                8 => olhada::pedir(),
                9 => self.troca_tecla(VIRTUAL_KEY(lp.0 as u16)),
                10 => self.avisar_trava(VIRTUAL_KEY(lp.0 as u16)),
                6 => { if self.lanc.aberto { self.fechar_lancador(); } self.executar(Acao::Relogio); if self.painel.is_some() { sistema::frente(self.sup.hwnd); } }
                // O menu nativo conseguiu abrir: o launcher toma o lugar dele.
                5 => if self.cfg.op(Op::Barra) != 3 && (!self.lanc_por_cima() || self.lanc.fechando.is_some()) { if self.lanc.aba != 1 { self.lanc.aberto = false; } self.abrir_lancador(0); },
                n => self.trocar(n),
            },
            WM_COMANDO => match COMANDOS.get(wp.0) {
                Some(&"copiou") => { let s = widgets::colado().unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" "); self.recado("\u{E8C8}", &f!("Copiado: {s}", "Copied: {s}"), false); }
                Some(&"sem-texto") => self.recado_curto("\u{E783}", "Nenhum texto encontrado"),
                Some(&"menu") => self.menu_geral(self.meio_barra()),
                Some(c) => {
                    let a = match *c { "bandeja" => Acao::Bandeja, "copias" => Acao::Widget("transferencia"), "roda" => Acao::Ferramenta("roda"), "texto" => Acao::Ferramenta("texto"), "musica" => Acao::Musica, "rapido" => Acao::Rapido, "organizar" => Acao::Organizar, "desfazer" => Acao::Desfazer, "ilha" => Acao::Ilha, "chamada" => Acao::Chamada, "aparencia" => Acao::AbrirSecao(1), "pets" => Acao::AbrirSecao(central::PETS), "launcher" => Acao::Launcher(0), "config" => Acao::Launcher(1), "widgets" => Acao::Launcher(2), "central" => Acao::Widget("central"), "espacos" => Acao::Launcher(3), "retomar" => Acao::Responder(1), "auto" => Acao::Auto, "atualizar" => Acao::Atualizar, "relogio" => Acao::Relogio, "busca" => Acao::Launcher(4), _ => Acao::Sair };
                    self.executar(a)
                }
                None => if let Some(w) = wp.0.checked_sub(100).and_then(|i| widgets::TODOS.get(i)) && w.cartao.is_some() { self.executar(Acao::Widget(w.id)) },
            },
            WM_HOTKEY => self.executar(match wp.0 { 1 => Acao::Organizar, 2 => Acao::Desfazer, 4 => Acao::Auto, _ => Acao::Launcher(0) }),
            WM_MOUSEMOVE => {
                if self.mouse.is_none_or(|m| m.0 != j) {
                    let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                    unsafe { let _ = TrackMouseEvent(&mut t); }
                }
                self.mouse_mexeu(j, x, y);
                if j == 2 { if wp.0 & 1 == 1 { self.levar_ilha(x, y); } else { self.largar_ilha(); } }
            }
            // Nos testes o mouse é simulado, e o Windows diria na hora que ele saiu.
            WM_MOUSELEAVE if std::env::var_os("PRISMA_TESTE_MOUSE").is_some() => {}
            WM_MOUSELEAVE => { if self.mouse.is_some_and(|m| m.0 == j) { self.mouse = None; self.sob = None; } self.pedir(j); }
            WM_SETCURSOR if lp.0 & 0xFFFF == HTCLIENT as isize && self.mouse.is_some_and(|m| m.0 == j && self.no_campo(j, m.1, m.2)) => unsafe { SetCursor(LoadCursorW(None, IDC_IBEAM).ok()); },
            WM_LBUTTONDOWN if self.campo_pegar(j, x, y) => {
                // No cartão de mídia o clique também traz o teclado para ele.
                self.apertado = if self.cartao_aberto() == Some(cartoes::Cartao::Midia) { self.alvo(j, x, y).map(|a| (j, a)) } else { None };
                unsafe { SetCapture(h); }
                self.pedir_quadro();
            }
            WM_LBUTTONDOWN => {
                self.apertado = self.alvo(j, x, y).map(|a| (j, a));
                self.aperto = (x, y);
                if j == 0 { unsafe { let _ = KillTimer(Some(self.barra.hwnd), T_PREVIA); } self.pegar(if self.lateral() > 0 { y } else { x }); }
                if j == 2 { self.pegar_ilha(x, y); }
                if j == 3 { self.lanc_pegar(x, y); }
                if j == 3 && self.lanc.aba == 1 && self.apertado.is_none() {
                    let (mut p, mut r) = (POINT::default(), RECT::default());
                    unsafe { let _ = GetCursorPos(&mut p); let _ = GetWindowRect(h, &mut r); }
                    self.lanc.leva = Some((p.x - r.left, p.y - r.top));
                }
                unsafe { SetCapture(h); }
                self.mouse_mexeu(j, x, y);
            }
            // Outra janela tomou o mouse no meio do caminho.
            WM_CAPTURECHANGED if j == 2 => { self.largar_ilha(); }
            WM_LBUTTONUP => {
                if self.largar_ilha() { self.apertado = None; }
                unsafe { let _ = ReleaseCapture(); }
                if self.largar() { self.apertado = None; }
                self.campo_soltar();
                if j == 3 { self.lanc_soltar(); self.soltar_central(); }
                if let Some((k, a)) = self.apertado.take() {
                    let arrasto = matches!(a, Acao::Volume | Acao::Brilho | Acao::Posicao | Acao::Ajuste(_));
                    if k == j && (arrasto || self.alvo(j, x, y).as_ref() == Some(&a)) { self.executar(a); }
                }
                self.pedir_quadro();
            }
            WM_RBUTTONUP if j == 1 => { if let Some(Acao::NaBandeja(d, i)) = self.alvo(1, x, y) { self.clicar_bandeja(d, i, true); } }
            // Restaurada pela barra: a janela volta com o desenho de agora.
            WM_SIZE if j == 3 => { self.pedir(3); return false; }
            WM_DROPFILES => self.soltaram(j, windows::Win32::UI::Shell::HDROP(wp.0 as *mut _)),
            WM_MBUTTONUP if j == 0 => {
                match self.alvo(0, x, y) { Some(Acao::App(i)) if !self.grupos[i].membros.is_empty() => { self.wd.x.pasta = self.grupos[i].nome.clone(); self.fazer_pasta("pasta_todos", 0); } Some(Acao::App(i)) => sistema::abrir(&self.grupos[i].abrir), Some(Acao::Widget(id)) => self.meio_widget(id), _ => {} }
            }
            WM_RBUTTONUP if j == 0 => match self.alvo(0, x, y) {
                Some(Acao::App(i)) if !self.grupos[i].membros.is_empty() => self.menu_da_pasta(i),
                Some(Acao::App(i)) => {
                    let g = &self.grupos[i];
                    let mut v = vec![Item { icone: "\u{E8A7}", nome: f!("Abrir {}", "Open {}", g.nome), atalho: "".into(), acao: Acao::Abrir(g.abrir.clone()) }];
                    for (nome, caminho) in fontes::recentes_do(&g.chave) {
                        let nome = if nome.chars().count() > 30 { format!("{}…", nome.chars().take(29).collect::<String>()) } else { nome };
                        v.push(Item { icone: "\u{E81C}", nome, atalho: "".into(), acao: Acao::Abrir(caminho) });
                    }
                    // Atalho ou programa comum; os da Store não têm um arquivo para mostrar nem abrem como administrador.
                    if std::path::Path::new(&g.abrir).is_file() {
                        v.push(Item { icone: "\u{E7EF}", nome: tr("Executar como administrador").into(), atalho: "".into(), acao: Acao::Admin(g.abrir.clone()) });
                        v.push(Item { icone: "\u{E838}", nome: tr("Abrir o local do arquivo").into(), atalho: "".into(), acao: Acao::Mostrar(g.abrir.clone()) });
                    }
                    if g.chave != central::CHAVE {
                        v.push(Item { icone: "\u{F168}", nome: tr("Colocar em um grupo").into(), atalho: "".into(), acao: Acao::Faz("pasta_escolhe", i as i32) });
                        v.push(Item { icone: if self.distrai(&g.chave) { "\u{E73E}" } else { "\u{E7BE}" }, nome: tr("Esperar durante o foco").into(), atalho: "".into(), acao: Acao::Faz("foco_marca", i as i32) });
                    }
                    if !g.janelas.is_empty() {
                        if g.janelas.len() > 1 { v.push(Item { icone: "\u{E7C4}", nome: tr("Ver as janelas").into(), atalho: "".into(), acao: Acao::App(i) }); }
                        v.push(Item { icone: "\u{E921}", nome: tr("Minimizar").into(), atalho: "".into(), acao: Acao::MinimizarJanelas(g.chave.clone()) });
                        let nome = if g.janelas.len() > 1 { "Fechar todas as janelas" } else { "Fechar janela" };
                        v.push(Item { icone: "\u{E711}", nome: tr(nome).into(), atalho: "".into(), acao: Acao::FecharJanelas(g.chave.clone()) });
                    }
                    let c = self.centro(&Acao::App(i));
                    self.abrir_painel(Tipo::Menu(v), c);
                }
                Some(Acao::Widget(id)) => self.menu_widget(id),
                _ => self.menu_geral(if self.lateral() > 0 { y } else { x } * self.cfg.escala_barra()),
            },
            WM_MOUSEWHEEL if j == 3 => self.lanc_roda((wp.0 >> 16) as i16 as f32 / 120.0),
            WM_MOUSEWHEEL => {
                // Roda do mouse sobre a barra muda o volume.
                let passos = (wp.0 >> 16) as i16 as f32 / 120.0;
                if j == 1 && self.painel.as_ref().is_some_and(|p| p.tipo == Tipo::Cartao(cartoes::Cartao::Notas)) {
                    // Sobre a lista passa as notas; sobre o texto, rola.
                    if self.mouse.is_some_and(|m| m.1 < self.nt.area.x - 16.0) { self.nt.rol_lista = (self.nt.rol_lista as i32 - passos.signum() as i32).max(0) as usize; } else { self.nt.rol -= passos * 54.0; }
                    self.pedir(1);
                    return true;
                }
                if j == 1 && self.cartao_aberto() == Some(cartoes::Cartao::Copias) { self.wd.x.rola_copias = (self.wd.x.rola_copias - passos * 72.0).max(0.0); self.pedir(1); return true; }
                if j == 1 && self.cartao_aberto() == Some(cartoes::Cartao::Prateleira) { self.wd.x.rola_prat = (self.wd.x.rola_prat - passos * 72.0).max(0.0); self.pedir(1); return true; }
                if j == 1 && self.painel.as_ref().is_some_and(|p| p.tipo == Tipo::Chamada) && self.sobra_som() > 0.0 { self.wd.x.rola_som = (self.wd.x.rola_som - passos * 40.0).clamp(0.0, self.sobra_som()); self.pedir(1); return true; }
                if j == 1 && self.cartao_aberto() == Some(cartoes::Cartao::Midia) { self.wd.x.rola_midia = (self.wd.x.rola_midia - passos * 66.0).max(0.0); self.pedir(1); return true; }
                if j == 1 && self.cartao_aberto() == Some(cartoes::Cartao::Dia) { self.wd.x.rola_avisos = (self.wd.x.rola_avisos - passos * 58.0).max(0.0); self.pedir(1); return true; }
                // Sobre um aplicativo, muda só o volume dele.
                if j == 0 && self.cfg.op(Op::VolumeApp) == 1 && let Some((0, mx, my)) = self.mouse && let Some(Acao::App(i)) = self.alvo(0, mx, my) && let Some(g) = self.grupos.get(i) && !g.janelas.is_empty() {
                    let _ = self.vol_tx.send((g.chave.clone(), g.nome.clone(), 0.04 * passos));
                    return true;
                }
                // Na mensagem da roda a posição vem em pixels da tela; vale a última vista na barra.
                if j == 0 && let Some((0, mx, my)) = self.mouse && let Some(Acao::Widget(id)) = self.alvo(0, mx, my) && self.roda_widget(id, passos) { return true; }
                sistema::mudar_volume(self.vol.0 + 0.02 * passos);
                self.vol = sistema::volume();
                self.avisar(Aviso::Volume);
                self.pedir_quadro();
            }
            WM_ACTIVATE if j == 1 && wp.0 & 0xFFFF == 0 => if !self.espera_bandeja() { self.fechar_painel(); },
            WM_ACTIVATE if j == 3 && wp.0 & 0xFFFF == 0 => self.fechar_lancador(),
            WM_CHAR if j == 3 => if let Some(c) = char::from_u32(wp.0 as u32) { self.lanc_letra(c) },
            WM_KEYDOWN if j == 3 => self.lanc_tecla(VIRTUAL_KEY(wp.0 as u16)),
            WM_KEYDOWN if j == 1 => match VIRTUAL_KEY(wp.0 as u16) {
                VK_ESCAPE => self.fechar_painel(),
                VK_F1 => self.mostrar_atalhos(),
                k => { if self.cartao_aberto() == Some(cartoes::Cartao::Notas) { self.nota_tecla(k); } else { self.cartao_tecla(k); } return false; }
            },
            WM_CHAR if j == 1 => if let Some(c) = char::from_u32(wp.0 as u32) { self.cartao_letra(c) },
            _ => return false,
        }
        true
    }

    // ---------- Atalhos e recados de fundo ----------

    fn atalho(&mut self, n: usize) {
        use cartoes::Cartao;
        let c = match n {
            0 => return self.retomar_ontem(),
            1..=9 => return self.abrir_espaco(n - 1),
            10 => Cartao::Notas, 11 => Cartao::Relogio, 12 => Cartao::Agenda, 13 => Cartao::Tarefas, 14 => Cartao::Calculadora,
            19 => return self.abrir_ferramenta("roda"), 21 => return self.abrir_ferramenta("texto"), 22 => return self.abrir_ferramenta("cor"), 20 => Cartao::Copias,
            15 => return self.trocar_lugar(-1), 16 => return self.trocar_lugar(1), 17 => return self.proxima_disposicao(),
            _ => return self.executar(Acao::Launcher(3)),
        };
        if self.lanc.aberto { self.fechar_lancador(); }
        // Abre sobre o widget dele, se estiver na barra; senão, no meio.
        let x = widgets::TODOS.iter().find(|w| w.cartao == Some(c) && self.cfg.widgets.contains(&w.id)).map_or(self.meio_barra(), |w| self.centro(&Acao::Widget(w.id)));
        self.abrir_painel(Tipo::Cartao(c), x);
        sistema::frente(self.sup.hwnd);
    }
    fn receber(&mut self, c: correio::Carta) {
        use correio::Carta;
        match c {
            Carta::Recado(g, s) => self.recado(g, &s, false),
            Carta::Nova(n, pedido) => self.chegou_versao(n, pedido),
            Carta::Trocado(exe) => if atualizar::reabrir(&exe, self.levar()) { SAIDA.store(CONTINUA, Ordering::Relaxed); self.executar(Acao::Sair); } else { self.recado("\u{E783}", "A versão nova não abriu; a anterior continua", false); atualizar::PARTE.store(-1, Ordering::Relaxed); },
            Carta::NaoTrocou(e) => { atualizar::PARTE.store(-1, Ordering::Relaxed); self.ilha.versao = None; self.pedir(0); self.pedir(1); self.recado("\u{E783}", e, false); }
            Carta::Notif(n) => self.notificar(n),
            Carta::Organizou(v, volta, total) => self.organizou(v, volta, total),
            Carta::Olhada(o) => self.chegou_olhada(*o),
            Carta::Avisos(novas) => {
                let aberto = matches!(self.cartao_aberto(), Some(cartoes::Cartao::Dia | cartoes::Cartao::Midia));
                let total = avisos::LISTA.lock().unwrap().len();
                self.wd.x.nao_vistos = if aberto { 0 } else { (self.wd.x.nao_vistos + novas).min(total) };
                self.pedir(0);
                if aberto { self.pedir(1); }
            }
            Carta::VolumeApp(c, n, v) => { self.vol_app = (c, n, v); self.avisar(Aviso::App); }
            // O programa não está tocando nada: a roda volta a mudar o volume geral.
            Carta::SemVolume(d) => { sistema::mudar_volume(self.vol.0 + d / 2.0); self.vol = sistema::volume(); self.avisar(Aviso::Volume); }
            Carta::Capa => { self.capa_grande(); self.pedir_quadro(); }
            Carta::Letra(k, v) => if k == self.letra && self.wd.x.letra.is_empty() { self.wd.x.letra = v; self.pedir_quadro(); },
            Carta::Desligou(true, ..) => { self.fechar_painel(); self.recado_curto("\u{E778}", "Chamada desligada"); }
            Carta::Desligou(false, chave, caminho) => { self.executar(Acao::IrPara(chave, caminho)); self.recado("\u{E783}", "Desligue pela janela do programa", false); }
            Carta::MenuPet(e, x) => self.menu_pet(e, x),
            Carta::Aprendi(a, c) => self.aprender(&a, &c),
        }
    }
    /// Busca a letra quando a música muda. Lives e vídeos sem duração não têm.
    pub fn pedir_letra(&mut self) {
        if self.cfg.op(Op::Letras) == 0 || !self.wd.x.letra.is_empty() || !self.m.ativa || !(45.0..=900.0).contains(&self.m.dur) || self.m.artista.is_empty() { return; }
        let k = letras::chave(&self.m.titulo, &self.m.artista);
        if self.letra == k { return; }
        self.letra = k;
        letras::pedir(&self.m.titulo, &self.m.artista, self.m.dur);
    }
    /// Um tempo depois de fechar os painéis, devolve ao Windows a memória que eles usaram.
    pub fn arejar(&mut self) {
        if self.painel.is_some() || self.lanc.aberto || !self.usado_em.is_some_and(|t| t.elapsed() > Duration::from_secs(20)) { return; }
        self.usado_em = None;
        self.capa_fundo = None;
        unsafe { let _ = windows::Win32::System::ProcessStatus::EmptyWorkingSet(GetCurrentProcess()); }
    }
}


fn relogio() -> (String, String) {
    let t = unsafe { GetLocalTime() };
    let dia = ["dom.", "seg.", "ter.", "qua.", "qui.", "sex.", "sáb."][t.wDayOfWeek as usize % 7];
    let dia = tr(dia);
    (format!("{:02}:{:02}", t.wHour, t.wMinute), format!("{dia} {}", t.wDay))
}

unsafe extern "system" fn janela(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_MOUSEACTIVATE && unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) } as u32 & WS_EX_NOACTIVATE.0 != 0 { return LRESULT(MA_NOACTIVATE as isize); }
    if msg == WM_CLOSE && sistema::classe(h) != CLASSE {
        // Alt+F4 no launcher ou em um painel fecha só ele.
        APP.with(|a| if let Ok(mut a) = a.try_borrow_mut() && let Some(a) = a.as_mut() { if h == a.lanc.sup.hwnd { a.fechar_mesmo(); } a.fechar_painel(); });
        return LRESULT(0);
    }
    if msg == prateleira::WM_LEVAR { prateleira::levar(h); return LRESULT(0); }
    // O PC está desligando: a partir daqui os programas fecham e a sessão guardada não muda mais.
    if msg == WM_QUERYENDSESSION { APP.with(|a| if let Ok(mut a) = a.try_borrow_mut() && let Some(a) = a.as_mut() { a.esp.fim = true; a.wd.p.salvar(); a.nt.guardar(false); }); return LRESULT(1); }
    if msg == WM_ENDSESSION {
        // Com wParam zero o desligamento foi cancelado, e o Prisma continua.
        if wp.0 == 0 { APP.with(|a| if let Ok(mut a) = a.try_borrow_mut() && let Some(a) = a.as_mut() { a.esp.fim = false; }); return LRESULT(0); }
        // O PC segue ligado: o Windows só quer fechar o Prisma, para atualizar ou desinstalar. A barra dele volta.
        if lp.0 as u32 & ENDSESSION_CLOSEAPP != 0 { unsafe { PostQuitMessage(0) }; return LRESULT(0); }
        // Pela loja não há como desfazer isto se o Prisma for desinstalado depois, então fica como está.
        // Daqui até o próximo início ninguém esconde a barra do Windows: ela mesma se recolhe, e o Prisma desfaz isso ao abrir.
        if sistema::ESCONDIDA.load(Ordering::Relaxed) && !loja::empacotado() && config::inicia_com_windows() && sistema::recolher_nativa(true) {
            APP.with(|a| if let Ok(mut a) = a.try_borrow_mut() && let Some(a) = a.as_mut() { a.wd.p.por("nativa_recolhida", 1); a.wd.p.salvar(); });
        }
        SAIDA.store(CONTINUA, Ordering::Relaxed);
        unsafe { PostQuitMessage(0) };
        return LRESULT(0);
    }
    if msg == WM_CLOSE { unsafe { PostQuitMessage(0) }; return LRESULT(0); }
    // Mensagens que chegam no meio de outra (reentrância) seguem o caminho padrão.
    let tratou = APP.with(|a| a.try_borrow_mut().is_ok_and(|mut a| a.as_mut().is_some_and(|a| a.mensagem(h, msg, wp, lp))));
    // Libera aqui, mesmo que a mensagem tenha chegado no meio de outra: senão as animações parariam.
    if msg == WM_QUADRO { PEDIDO.store(false, Ordering::Release); }
    if tratou { LRESULT(0) } else { unsafe { DefWindowProcW(h, msg, wp, lp) } }
}

unsafe extern "system" fn vazia(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT { unsafe { DefWindowProcW(h, msg, wp, lp) } }

/// Como o Prisma saiu. Com `CONTINUA` a barra do Windows não volta: uma versão nova já vai abrir, ou a sessão acabou.
static SAIDA: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
const CONTINUA: u32 = 77;

/// Devolve a barra, a área das janelas e as animações do Windows como estavam.
fn devolver(anim: bool) {
    // Os ponteiros, a área das janelas e a barra seguem como estão para a versão nova.
    if SAIDA.load(Ordering::Relaxed) == CONTINUA { animacao::do_windows(Some(anim)); return; }
    sistema::mostrar_original();
    sistema::area_original(Some(reservado()));
    ponteiro::restaurar();
    animacao::do_windows(Some(anim));
}
fn reservado() -> (i32, i32, i32) {
    let r = sistema::area_util();
    // O que a configuração diz que o Prisma reservava; mais que uma barra é de outro programa.
    let (c, sw) = (Config::ler(), sistema::tela().0);
    let (lugar, meu) = (c.op(Op::BarraLugar), |v: i32, sim: bool| if sim && v > 0 && v < 200 { v } else { 0 });
    (meu(r.left, lugar == 2), meu(r.top, lugar == 1 || c.op(Op::Menus) == 1), meu(sw - r.right, lugar == 3))
}

/// Este código de saída é de uma falha? Fechar pelo Gerenciador de Tarefas não é.
fn caiu(codigo: u32) -> bool { codigo >= 0xC000_0000 && codigo < 0xD000_0000 || codigo == 101 }
fn aberto() -> bool { unsafe { FindWindowW(w!("PrismaBarra"), None) }.is_ok_and(|h| !h.is_invalid()) }
/// Processo auxiliar: se o Prisma sair, devolve tudo ao Windows; se cair, abre de novo.
fn vigiar(pid: u32, anim: bool) {
    let (inicio, mut codigo) = (Instant::now(), 0u32);
    unsafe {
        if let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, false, pid) { WaitForSingleObject(p, INFINITE); let _ = GetExitCodeProcess(p, &mut codigo); }
    }
    if codigo == CONTINUA {
        // A próxima versão assume a barra. Se ela não aparecer, a do Windows volta.
        for _ in 0..300 { if aberto() { return; } std::thread::sleep(Duration::from_millis(100)); }
    }
    if aberto() { return; }
    devolver(anim);
    // Caindo logo depois de abrir, tentar de novo só repetiria a falha.
    if caiu(codigo) && inicio.elapsed() > Duration::from_secs(30) && let Ok(exe) = std::env::current_exe() { let _ = std::process::Command::new(exe).spawn(); }
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    match args.as_slice() {
        ["--vigia", pid, anim] => { unsafe { let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); } vigiar(pid.parse().unwrap_or(0), *anim == "1"); return Ok(()); }
        ["--abrir"] => return visor::abrir(None),
        [arq] if std::path::Path::new(arq).is_file() => return visor::abrir(std::path::absolute(arq).ok()),
        ["--ferramenta", tipo, h] => return ferramentas::abrir(tipo, h.parse().unwrap_or(0)),
        [inicio::ARGUMENTO] => if !inicio::minha_vez() { return Ok(()); },
        ["--desinstalar"] => { instalador::abrir(instalador::Modo::Remover)?; return Ok(()); }
        ["--restaurar"] => { devolver(true); return Ok(()); }
        [c] if c.starts_with("--") => {
            // Controla o Prisma que já está aberto: --rapido, --organizar, --sair, --widget=clima...
            let i = match c.strip_prefix("--widget=") { Some(id) => widgets::TODOS.iter().position(|w| w.id == id).map(|i| i + 100), None => COMANDOS.iter().position(|x| *x == &c[2..]) };
            if let (Some(i), Ok(h)) = (i, unsafe { FindWindowW(w!("PrismaBarra"), None) }) {
                unsafe { PostMessageW(Some(h), WM_COMANDO, WPARAM(i), LPARAM(0))?; }
            }
            return Ok(());
        }
        ["--depois", pid, resto @ ..] => {
            let estado = resto.contains(&"--estado");
            atualizar::esperar(pid, estado);
            // A anterior deixou a área das janelas como estava: o espaço reservado nela é do Prisma.
            if estado { unsafe { let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); } sistema::lembrar_area(reservado()); }
        }
        _ => {}
    }
    // Na primeira vez nada muda no PC antes de a pessoa ver o que o Prisma faz e aceitar.
    if args.is_empty() && let Some(modo) = instalador::primeira_vez() && !instalador::abrir(modo)? { return Ok(()); }
    if let Ok(h) = unsafe { FindWindowW(w!("PrismaBarra"), None) } && !h.is_invalid() {
        // Já está aberto: mostra o launcher.
        let i = COMANDOS.iter().position(|c| *c == "launcher").unwrap_or(0);
        return unsafe { PostMessageW(Some(h), WM_COMANDO, WPARAM(i), LPARAM(0)) };
    }

    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let _ = windows::Win32::System::Ole::OleInitialize(None); // para arrastar arquivos
        for nome in [w!("PrismaBarra"), w!("PrismaPainel"), w!("PrismaIlha"), w!("PrismaLauncher"), w!("PrismaTroca"), w!("PrismaMenus")] {
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(janela), lpszClassName: nome, hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() });
        }
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(vazia), lpszClassName: w!("PrismaVitrine"), ..Default::default() });
    }
    // Quem devolve a barra do Windows entra antes de ela sumir.
    let anim_windows = animacao::do_windows(None);
    if let Ok(exe) = std::env::current_exe() { let _ = std::process::Command::new(exe).args(["--vigia", &std::process::id().to_string(), if anim_windows { "1" } else { "0" }]).spawn(); }
    if Config::ler().op(Op::Barra) != 3 { sistema::esconder_original(); }
    bandeja::vigiar_nativa();
    let esc = unsafe { GetDpiForSystem() } as f32 / 96.0;
    let sw = unsafe { GetSystemMetrics(SM_CXSCREEN) };
    let barra = Superficie::nova(CLASSE, false, sw, (ALTURA * esc) as i32)?;
    let sup = Superficie::nova("PrismaPainel", true, 10, 10)?;
    let menus = Superficie::nova("PrismaMenus", false, sw, (menus::ALTO * esc) as i32)?;
    let cfg = Config::ler();
    let ei = esc * cfg.escala_ilha();
    let sup_ilha = Superficie::nova("PrismaIlha", false, (ilha::LARG * ei) as i32, (ilha::ALT * ei) as i32)?;
    let hwnd = barra.hwnd;
    let alvo = hwnd.0 as isize;
    let midia = Midia::iniciar(move || unsafe { let _ = PostMessageW(Some(HWND(alvo as *mut _)), WM_MIDIA, WPARAM(0), LPARAM(0)); });
    let rede = Arc::new(AtomicBool::new(true));
    let r = rede.clone();
    let som_lido = Arc::new(Mutex::new(som::Som::default()));
    let sl = som_lido.clone();
    std::thread::spawn(move || {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        for n in 0u32.. {
            if n % 4 == 0 { r.store(sistema::conectado(), Ordering::Relaxed); }
            let velho = sl.lock().unwrap().clone();
            let novo = som::ler(&velho);
            if n == 0 || !novo.igual(&velho) {
                *sl.lock().unwrap() = novo;
                unsafe { let _ = PostMessageW(Some(HWND(alvo as *mut _)), WM_SOM, WPARAM(0), LPARAM(0)); }
            }
            std::thread::sleep(Duration::from_millis(1300));
        }
    });
    let lanc = Lancador::novo(Superficie::nova("PrismaLauncher", true, 10, 10)?);
    let troca = Trocador::novo(Superficie::nova("PrismaTroca", false, 10, 10)?, animacao::vitrine()?);
    let carregador = apps::Icones::iniciar(move || unsafe { let _ = PostMessageW(Some(HWND(alvo as *mut _)), WM_APPS, WPARAM(0), LPARAM(0)); });
    let vol_lido = Arc::new(Mutex::new((0.0, false)));
    let vl = vol_lido.clone();
    std::thread::spawn(move || {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        sistema::vigiar_volume(|v| { *vl.lock().unwrap() = v; unsafe { let _ = PostMessageW(Some(HWND(alvo as *mut _)), WM_VOLUME, WPARAM(0), LPARAM(0)); } });
    });
    let apps = apps::Apps::iniciar(move || unsafe { let _ = PostMessageW(Some(HWND(alvo as *mut _)), WM_APPS, WPARAM(0), LPARAM(0)); });
    let wd = widgets::Widgets::novo(fontes::Fontes::iniciar(move || unsafe { let _ = PostMessageW(Some(HWND(alvo as *mut _)), WM_FONTES, WPARAM(0), LPARAM(0)); }));
    teclado::iniciar(hwnd);
    bandeja::iniciar(alvo);
    correio::iniciar(hwnd);
    inicio::conferir();
    atualizar::limpar(args.first() == Some(&"--depois"));
    iniciar_ritmo(alvo);
    avisos::iniciar(move || unsafe { let _ = PostMessageW(Some(HWND(alvo as *mut _)), WM_CODIGO, WPARAM(0), LPARAM(0)); });
    animacao::iniciar();
    let mut wd = wd;
    let ordem_icones: Vec<String> = wd.p.s("ordem_icones").lines().map(String::from).collect();
    if wd.p.n("nativa_recolhida", 0) == 1 && sistema::recolher_nativa(false) { wd.p.tirar("nativa_recolhida"); wd.p.salvar(); }
    let mut nt = notas::Notas::nova();
    nt.ler(&wd.p.s("nota"));

    let app = App {
        tela: Rc::new(Tela::nova()?), esc, sw, sh: 0, barra, sup, painel: None, onde: Onde::Barra, menus, menus_na_tela: false, menu_de: (0, String::new(), vec![]), menu_hora: Default::default(), olhada: None, olhada_img: None, ilha: Ilha::nova(sup_ilha), v_barra: None, papel: String::new(), cfg, inicia: config::inicia_com_windows(),
        som: Default::default(), som_lido, medidores: Default::default(), danca: Default::default(),
        enumera: Default::default(), fixados: sistema::fixados(), grupos: vec![], icones: HashMap::from([(central::CHAVE.to_string(), Some(Icone::novo(central::icone_central())))]),
        midia, m: Estado::default(), capa: None, vol: sistema::volume(), bat: None, rede,
        suja: Cell::new([true; 6]), quente: [false; 6], correndo: Cell::new(false), ultimo: Cell::new(Instant::now()), passo: 0.26, dt: 0.0156,
        fundos: Default::default(), sob: None, carregador, capinhas: vec![], do_video: false, wd, tom: None, realce_antes: None, papel_pronto: Default::default(), vol_lido, vol_meu: Instant::now() - Duration::from_secs(1),
        lanc, apps, troca, anim_windows, livre: false, recolhida: false, recolher_em: Instant::now() + Duration::from_secs(2),
        alvos: Default::default(), mouse: None, apertado: None, aperto: (0.0, 0.0), arraste: 0.0, anim: Default::default(), animando: false,
        esp: espacos::Espacos::ler(), nt, auto: Default::default(), letra: Default::default(), ver_letra: false, papel_img: None, capa_fundo: None,
        vol_app: Default::default(), vol_tx: som::volume_dos_apps(), previas: vec![], arr: None, ordem_icones, fila: (0.0, 1.0), mudou_fila: Instant::now() - Duration::from_secs(1), partes: vec![], mudou_ordem: Instant::now() - Duration::from_secs(1), usado_em: None, nova: None, procurou: None,
        abre: 0.0, barra_na_tela: false, por_mouse: None, vem_do_mouse: false, espera: None, falta_icone: HashMap::new(), bandeja: Default::default(), bandeja_clique: None, mica: None,
        atras: false, onda_x: 0.0, pets_img: Default::default(), foco: HWND::default(), visivel: false,
        filtro: args.iter().position(|a| *a == "--filtro").and_then(|i| args.get(i + 1)).map(|s| s.to_string()), inicio: Instant::now(), resumo: String::new(), tinha_rede: true,
    };
    let mut app = app;
    app.trazer(&std::mem::take(&mut *passagem::CHEGOU.lock().unwrap()));
    APP.with(|a| *a.borrow_mut() = Some(app));
    unsafe {
        // A barra responde primeiro quando o processador está ocupado; ela quase não o usa.
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
        let _ = RegisterHotKey(Some(hwnd), 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_T.0 as u32);
        let _ = RegisterHotKey(Some(hwnd), 2, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_Z.0 as u32);
        let _ = RegisterHotKey(Some(hwnd), 3, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_SPACE.0 as u32);
        let _ = RegisterHotKey(Some(hwnd), 4, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_G.0 as u32);
        SetTimer(Some(hwnd), T_LEITURA, 400, None);
        SetTimer(Some(hwnd), T_RITMO, 140, None);
        APP.with(|a| a.borrow_mut().as_mut().unwrap().aplicar_opcoes());
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
    }
    devolver(anim_windows);
    avisos::devolver();
    medir::gravar();
    // Libera os objetos graficos agora: no fim da thread seria tarde e o processo falharia ao sair.
    let mut app = APP.with(|a| a.borrow_mut().take());
    if let Some(a) = &mut app { a.wd.p.salvar(); a.nt.guardar(true); }
    unsafe { let _ = DestroyWindow(hwnd); }
    drop(app);
    if SAIDA.load(Ordering::Relaxed) == CONTINUA { std::process::exit(CONTINUA as i32); }
    Ok(())
}
