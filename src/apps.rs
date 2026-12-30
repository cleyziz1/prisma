//! Lista de aplicativos instalados e seus ícones, e os nomes dos seus arquivos, lidos em segundo plano.
use crate::desenho::Imagem;
use crate::sistema;
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::core::{Result, w};

#[derive(Clone)]
pub struct AppInst { pub nome: String, pub caminho: String, pub busca: String }

pub struct Apps {
    pub lista: Arc<Mutex<Vec<AppInst>>>,
    pub icones: Arc<Mutex<HashMap<String, Option<Imagem>>>>,
    /// Arquivos e pastas suas, só pelo nome; nada disso sai da memória.
    pub arquivos: Arc<Mutex<Vec<AppInst>>>,
    pedir: Sender<()>,
    pedir_arq: Sender<()>,
    lida: std::cell::Cell<Instant>,
}

/// Chave, caminho, ícone e se ele é mesmo o do programa.
pub type Pronto = (String, String, Option<Imagem>, bool);
/// Ícones da barra e do Alt+Tab, carregados fora da linha de execução do desenho.
pub struct Icones { pedir: Sender<(String, String)>, pub prontos: Arc<Mutex<Vec<Pronto>>> }
impl Icones {
    pub fn iniciar(avisar: impl Fn() + Send + 'static) -> Icones {
        let (pedir, rx) = channel::<(String, String)>();
        let prontos: Arc<Mutex<Vec<_>>> = Default::default();
        let p = prontos.clone();
        std::thread::spawn(move || {
            unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
            while let Ok((chave, caminho)) = rx.recv() {
                let (i, certo) = crate::icones::achar(&caminho);
                p.lock().unwrap().push((chave, caminho, i, certo));
                avisar();
            }
        });
        Icones { pedir, prontos }
    }
    pub fn pedir(&self, chave: &str, caminho: &str) { let _ = self.pedir.send((chave.into(), caminho.into())); }
}

/// Minúsculas e sem acento, para "calculadora" achar "Calculadora" e "video" achar "Vídeo".
pub fn simples(s: &str) -> String {
    s.to_lowercase().chars().map(|c| match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a', 'é' | 'ê' | 'è' | 'ë' => 'e', 'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ô' | 'õ' | 'ò' | 'ö' => 'o', 'ú' | 'ù' | 'û' | 'ü' => 'u', 'ç' => 'c', 'ñ' => 'n', c => c,
    }).collect()
}

fn listar() -> Result<Vec<AppInst>> {
    unsafe {
        let pasta: IShellItem = SHCreateItemFromParsingName(w!("shell:AppsFolder"), None)?;
        let e: IEnumShellItems = pasta.BindToHandler(None, &BHID_EnumItems)?;
        let nome = |i: &IShellItem, tipo| -> Result<String> {
            let p = i.GetDisplayName(tipo)?;
            let s = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as *const _));
            Ok(s)
        };
        let mut v = vec![];
        loop {
            let mut um = [None];
            let mut n = 0;
            if e.Next(&mut um, Some(&mut n)).is_err() || n == 0 { break; }
            let Some(i) = um[0].take() else { break };
            let (Ok(n), Ok(id)) = (nome(&i, SIGDN_NORMALDISPLAY), nome(&i, SIGDN_PARENTRELATIVEPARSING)) else { continue };
            let busca = simples(&n);
            if id.starts_with("http") || busca.contains("uninstall") || busca.contains("desinstalar") { continue; }
            v.push(AppInst { nome: n, caminho: format!(r"shell:AppsFolder\{id}"), busca });
        }
        v.sort_by(|a, b| a.busca.cmp(&b.busca));
        Ok(v)
    }
}

/// Percorre as pastas pessoais. Pastas de programa e ocultas ficam de fora.
fn listar_arquivos() -> Vec<AppInst> {
    use std::os::windows::fs::MetadataExt;
    const MAXIMO: usize = 30_000;
    let pasta = |id| unsafe { SHGetKnownFolderPath(&id, KF_FLAG_DEFAULT, None).map(|p| { let s = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as _)); std::path::PathBuf::from(s) }) };
    let mut fila: std::collections::VecDeque<_> = [FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Pictures, FOLDERID_Music, FOLDERID_Videos].into_iter().filter_map(|i| pasta(i).ok()).map(|p| (p, 0)).collect();
    let mut v = vec![];
    // Em largura: se passar do limite, fica o que está mais perto da superfície.
    while let Some((p, fundo)) = fila.pop_front() {
        for e in std::fs::read_dir(p).into_iter().flatten().flatten() {
            if v.len() >= MAXIMO { return v; }
            let nome = e.file_name().to_string_lossy().into_owned();
            let Ok(m) = e.metadata() else { continue };
            if m.file_attributes() & 6 != 0 || nome.starts_with('.') || m.is_symlink() { continue; }
            if m.is_dir() && fundo < 4 && !matches!(nome.as_str(), "node_modules" | "target" | "__pycache__" | "venv") { fila.push_back((e.path(), fundo + 1)); }
            v.push(AppInst { busca: simples(&nome), nome, caminho: e.path().to_string_lossy().into_owned() });
        }
    }
    v
}

impl Apps {
    pub fn iniciar(avisar: impl Fn() + Send + 'static) -> Apps {
        let (pedir, rx) = channel();
        let (pedir_arq, rx_arq) = channel();
        let arquivos: Arc<Mutex<Vec<AppInst>>> = Default::default();
        let saida = arquivos.clone();
        std::thread::spawn(move || {
            unsafe { let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST); }
            while rx_arq.recv().is_ok() {
                while rx_arq.try_recv().is_ok() {}
                let v = listar_arquivos();
                *saida.lock().unwrap() = v;
            }
        });
        let a = Apps { lista: Default::default(), icones: Default::default(), arquivos, pedir_arq, pedir, lida: std::cell::Cell::new(Instant::now()) };
        let (lista, icones) = (a.lista.clone(), a.icones.clone());
        std::thread::spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                // Trabalho de fundo: cede a vez para tudo o que estiver em uso.
                let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST);
            }
            let mut feitos: HashSet<String> = HashSet::new();
            while rx.recv().is_ok() {
                while rx.try_recv().is_ok() {}
                let Ok(v) = listar() else { continue };
                *lista.lock().unwrap() = v.clone();
                avisar();
                for (n, x) in v.iter().filter(|x| !feitos.contains(&x.caminho)).enumerate() {
                    let i = sistema::icone(&x.caminho);
                    icones.lock().unwrap().insert(x.caminho.clone(), i);
                    if n % 14 == 13 { avisar(); }
                }
                feitos.extend(v.into_iter().map(|x| x.caminho));
                avisar();
            }
        });
        let _ = a.pedir.send(());
        let _ = a.pedir_arq.send(());
        a
    }
    /// Relê a lista; só busca os ícones que ainda faltam.
    pub fn atualizar(&self) {
        if self.lida.get().elapsed() < Duration::from_secs(300) { return; }
        self.lida.set(Instant::now());
        let _ = self.pedir.send(());
        let _ = self.pedir_arq.send(());
    }
}
