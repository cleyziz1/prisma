//! Lista de aplicativos instalados e seus ícones, lidos em segundo plano.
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
    pedir: Sender<()>,
    lida: std::cell::Cell<Instant>,
}

/// Ícones da barra e do Alt+Tab, carregados fora da linha de execução do desenho.
pub struct Icones { pedir: Sender<(String, String)>, pub prontos: Arc<Mutex<Vec<(String, Option<Imagem>)>>> }
impl Icones {
    pub fn iniciar(avisar: impl Fn() + Send + 'static) -> Icones {
        let (pedir, rx) = channel::<(String, String)>();
        let prontos: Arc<Mutex<Vec<_>>> = Default::default();
        let p = prontos.clone();
        std::thread::spawn(move || {
            unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
            while let Ok((chave, caminho)) = rx.recv() {
                let i = sistema::icone(&caminho);
                p.lock().unwrap().push((chave, i));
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

impl Apps {
    pub fn iniciar(avisar: impl Fn() + Send + 'static) -> Apps {
        let (pedir, rx) = channel();
        let a = Apps { lista: Default::default(), icones: Default::default(), pedir, lida: std::cell::Cell::new(Instant::now()) };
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
        a
    }
    /// Relê a lista; só busca os ícones que ainda faltam.
    pub fn atualizar(&self) {
        if self.lida.get().elapsed() < Duration::from_secs(300) { return; }
        self.lida.set(Instant::now());
        let _ = self.pedir.send(());
    }
}
