//! Espaços: conjuntos de programas que reabrem cada um no seu lugar. Win+Alt+1 a 9 abre os que você
//! guardou; Win+Alt+0 traz de volta o que estava aberto na última vez que o PC foi usado.
//! Ficam em `prisma-espacos.txt`, ao lado do programa: só o caminho e a posição, nunca o título.
use super::*;
use std::collections::BTreeMap;
use windows::Win32::Security::*;

const PASSADA: &str = "ontem";
const ATUAL: &str = "atual";

#[derive(Clone, PartialEq, Debug)]
pub struct Item { pub abrir: String, pub chave: String, modo: u32, r: [i32; 4] }

pub struct Espacos { v: BTreeMap<String, Vec<Item>>, sessao: String, vez: Instant, pub parado: bool }

fn arquivo() -> Option<std::path::PathBuf> { Some(std::env::current_exe().ok()?.with_file_name("prisma-espacos.txt")) }

/// Muda a cada entrada no Windows. O tempo ligado não serve: a inicialização rápida não o zera.
fn sessao() -> String {
    unsafe {
        let mut t = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut t).is_err() { return String::new(); }
        let (mut e, mut n) = (TOKEN_STATISTICS::default(), 0);
        let ok = GetTokenInformation(t, TokenStatistics, Some(&mut e as *mut _ as _), size_of::<TOKEN_STATISTICS>() as u32, &mut n).is_ok();
        let _ = CloseHandle(t);
        if ok { format!("{:x}-{:x}", e.AuthenticationId.HighPart, e.AuthenticationId.LowPart) } else { String::new() }
    }
}

fn ler_linhas(texto: &str) -> (String, BTreeMap<String, Vec<Item>>) {
    let (mut s, mut v) = (String::new(), BTreeMap::<String, Vec<Item>>::new());
    for l in texto.lines() {
        let c: Vec<_> = l.split('\t').collect();
        match c.as_slice() {
            ["sessao", x] => s = x.to_string(),
            [nome, abrir, chave, modo, r] => {
                let r: Vec<i32> = r.split(' ').filter_map(|x| x.parse().ok()).collect();
                if let (Ok(modo), Ok(r)) = (modo.parse(), r.try_into()) { v.entry(nome.to_string()).or_default().push(Item { abrir: abrir.to_string(), chave: chave.to_string(), modo, r }); }
            }
            _ => {}
        }
    }
    (s, v)
}

fn nome(n: usize) -> String { if n == 0 { PASSADA.into() } else { n.to_string() } }

impl Espacos {
    pub fn ler() -> Espacos {
        let (antes, mut v) = ler_linhas(&arquivo().and_then(|a| std::fs::read_to_string(a).ok()).unwrap_or_default());
        let sessao = sessao();
        // Outra entrada no Windows: o que estava aberto passa a ser "a última sessão".
        if antes != sessao && let Some(x) = v.remove(ATUAL) { v.insert(PASSADA.into(), x); }
        Espacos { v, sessao, vez: Instant::now(), parado: false }
    }
    fn salvar(&self) {
        let mut t = format!("sessao\t{}\n", self.sessao);
        for (n, itens) in &self.v { for i in itens { t += &format!("{n}\t{}\t{}\t{}\t{}\n", i.abrir, i.chave, i.modo, i.r.map(|x| x.to_string()).join(" ")); } }
        if let Some(a) = arquivo() {
            let novo = a.with_extension("novo");
            if std::fs::write(&novo, t).is_ok() { let _ = std::fs::rename(&novo, &a); }
        }
    }
    pub fn itens(&self, n: usize) -> &[Item] { self.v.get(&nome(n)).map_or(&[], |v| v) }
    /// O atalho só ocupa o teclado quando há algo para abrir.
    pub fn algum(&self) -> bool { (0..10).any(|n| !self.itens(n).is_empty()) }
}

fn fotografar(j: &mut sistema::Janelas) -> Vec<Item> {
    j.listar().into_iter().filter_map(|(h, p)| {
        let mut w = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        unsafe { GetWindowPlacement(h, &mut w).ok()?; }
        let r = w.rcNormalPosition;
        let abrir = if p.pacote { format!(r"shell:AppsFolder\{}", p.chave) } else { p.exe };
        Some(Item { abrir, chave: p.chave, modo: w.showCmd, r: [r.left, r.top, r.right, r.bottom] })
    }).collect()
}

fn posicionar(h: HWND, i: &Item) {
    let modo = match i.modo { 2 => SW_SHOWMINNOACTIVE, 3 => SW_SHOWMAXIMIZED, _ => SW_SHOWNOACTIVATE };
    let w = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, flags: WPF_ASYNCWINDOWPLACEMENT, showCmd: modo.0 as u32, rcNormalPosition: RECT { left: i.r[0], top: i.r[1], right: i.r[2], bottom: i.r[3] }, ..Default::default() };
    unsafe { let _ = SetWindowPlacement(h, &w); }
}

/// Põe no lugar o que já está aberto e abre o que falta, um programa depois do outro.
fn montar(itens: Vec<Item>) {
    std::thread::spawn(move || {
        let mut j = sistema::Janelas::default();
        let mut usadas: Vec<isize> = vec![];
        let casar = |j: &mut sistema::Janelas, usadas: &mut Vec<isize>, i: &Item| {
            let h = j.listar().into_iter().find(|(h, p)| p.chave == i.chave && !usadas.contains(&(h.0 as isize)))?.0;
            usadas.push(h.0 as isize);
            posicionar(h, i);
            Some(h)
        };
        let faltam: Vec<Item> = itens.into_iter().filter(|i| casar(&mut j, &mut usadas, i).is_none()).collect();
        for i in faltam {
            sistema::abrir(&i.abrir);
            let t = Instant::now();
            // Programa que não abre janela nova não segura os outros por muito tempo.
            while t.elapsed() < Duration::from_secs(12) {
                std::thread::sleep(Duration::from_millis(250));
                if let Some(h) = casar(&mut j, &mut usadas, &i) {
                    // Muitos programas se reposicionam logo depois de abrir.
                    std::thread::sleep(Duration::from_millis(500));
                    posicionar(h, &i);
                    break;
                }
            }
        }
    });
}

impl App {
    /// Guarda de tempos em tempos o que está aberto, para a última sessão.
    pub fn lembrar_sessao(&mut self) {
        if self.esp.parado || self.esp.vez.elapsed() < Duration::from_secs(20) { return; }
        self.esp.vez = Instant::now();
        let v = fotografar(&mut self.enumera);
        if v.is_empty() || self.esp.v.get(ATUAL) == Some(&v) { return; }
        self.esp.v.insert(ATUAL.into(), v);
        self.esp.salvar();
    }
    pub fn abrir_espaco(&mut self, n: usize) {
        let v = self.esp.itens(n).to_vec();
        self.fechar_painel();
        self.fechar_lancador();
        let qual = if n == 0 { "Última sessão".to_string() } else { format!("Espaço {n}") };
        if v.is_empty() { return self.recado("\u{E737}", &format!("{qual}: nada guardado"), false); }
        self.recado("\u{E737}", &format!("{qual}: abrindo {}", if v.len() == 1 { "1 janela".into() } else { format!("{} janelas", v.len()) }), false);
        montar(v);
    }
    pub fn guardar_espaco(&mut self, n: usize) {
        let v = fotografar(&mut self.enumera);
        if v.is_empty() { return; }
        self.esp.v.insert(nome(n), v);
        self.esp.salvar();
        self.ligar_teclado();
    }
    pub fn esquecer_espaco(&mut self, n: usize) {
        self.esp.v.remove(&nome(n));
        self.esp.salvar();
        self.ligar_teclado();
    }
    pub fn ligar_teclado(&self) { teclado::configurar(self.cfg.op(Op::AltTab) > 0, self.cfg.op(Op::TeclaWin) == 1, self.cfg.op(Op::Pesquisa) == 0, self.esp.algum()); }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn linhas() {
        let (s, v) = ler_linhas("sessao\tab-1\n1\tC:\\a b.exe\tc:\\a b.exe\t3\t0 -5 100 200\nruim\n2\tx\ty\tz\t1 2 3 4\n");
        assert_eq!(s, "ab-1");
        assert_eq!(v.len(), 1);
        assert_eq!(v["1"][0], Item { abrir: "C:\\a b.exe".into(), chave: "c:\\a b.exe".into(), modo: 3, r: [0, -5, 100, 200] });
        assert!(!sessao().is_empty());
        assert_eq!(sessao(), sessao());
    }
}
