//! Downloads em andamento: navegadores (arquivos pela metade em Downloads) e jogos da Steam.
use crate::idioma::tr;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;
use windows::Win32::System::Registry::*;
use windows::core::w;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Baixa { pub nome: String, pub tem: u64, pub total: Option<u64>, pub vel: f64 }
impl Baixa {
    pub fn parte(&self) -> Option<f32> { self.total.map(|t| (self.tem as f64 / t.max(1) as f64).clamp(0.0, 1.0) as f32) }
    pub fn falta(&self) -> Option<u64> { self.total.filter(|_| self.vel > 1024.0).map(|t| (t.saturating_sub(self.tem) as f64 / self.vel) as u64) }
}

/// Guarda o tamanho anterior de cada arquivo para saber a velocidade.
#[derive(Default)]
pub struct Vigia { antes: HashMap<String, (u64, Instant, f64, Instant)>, manifestos: Vec<PathBuf>, n: u32 }

/// Nome final de um arquivo ainda pela metade; `None` se não for um.
fn pela_metade(nome: &str) -> Option<String> {
    let (base, ext) = nome.rsplit_once('.')?;
    if !matches!(ext.to_lowercase().as_str(), "crdownload" | "part" | "partial" | "opdownload" | "!qb" | "!ut" | "aria2") { return None; }
    // "Não confirmado 123456" é o nome provisório dos navegadores.
    if base.is_empty() || base.starts_with("Não confirmado") || base.starts_with("Unconfirmed") { return Some("Download".into()); }
    Some(base.to_string())
}
fn campo(texto: &str, nome: &str) -> Option<String> {
    texto.lines().find_map(|l| { let mut p = l.split('"').skip(1).step_by(2); (p.next()? == nome).then(|| p.next().map(str::to_string)).flatten() })
}
fn pasta_da_steam() -> Option<PathBuf> {
    let (mut b, mut n) = ([0u16; 600], 1200u32);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, w!(r"Software\Valve\Steam"), w!("SteamPath"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)) }.ok().ok()?;
    Some(PathBuf::from(String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)])))
}
fn manifestos() -> Vec<PathBuf> {
    let Some(s) = pasta_da_steam() else { return vec![] };
    let mut pastas = vec![s.join("steamapps")];
    if let Ok(t) = std::fs::read_to_string(s.join("steamapps").join("libraryfolders.vdf")) {
        for l in t.lines() { let mut p = l.split('"').skip(1).step_by(2); if p.next() == Some("path") && let Some(c) = p.next() { let c = PathBuf::from(c.replace(r"\\", r"\")).join("steamapps"); if !pastas.contains(&c) { pastas.push(c); } } }
    }
    pastas.iter().filter_map(|p| std::fs::read_dir(p).ok()).flatten().flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("appmanifest_"))).collect()
}

impl Vigia {
    pub fn ler(&mut self, pasta: Option<PathBuf>) -> Vec<Baixa> {
        let mut v: Vec<(String, Baixa)> = vec![];
        if let Some(d) = pasta && let Ok(l) = std::fs::read_dir(d) {
            for e in l.flatten() {
                let Some(nome) = pela_metade(&e.file_name().to_string_lossy()) else { continue };
                // O tamanho na listagem demora a ser atualizado; o do arquivo aberto é o certo.
                let tem = std::fs::File::open(e.path()).and_then(|f| f.metadata()).or_else(|_| e.metadata()).map(|m| m.len()).unwrap_or(0);
                v.push((e.path().to_string_lossy().into_owned(), Baixa { nome, tem, ..Default::default() }));
            }
        }
        if self.n.is_multiple_of(30) { self.manifestos = manifestos(); }
        // A Steam grava o andamento de tempos em tempos.
        for m in &self.manifestos {
            let Ok(t) = std::fs::read_to_string(m) else { continue };
            let num = |k: &str| campo(&t, k).and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
            let (tem, total) = (num("BytesDownloaded"), num("BytesToDownload"));
            if total > 0 && tem < total { v.push((m.to_string_lossy().into_owned(), Baixa { nome: campo(&t, "name").unwrap_or_else(|| tr("Jogo da Steam").into()), tem, total: Some(total), vel: 0.0 })); }
        }
        self.n += 1;
        let agora = Instant::now();
        let vivos: Vec<String> = v.iter().map(|x| x.0.clone()).collect();
        self.antes.retain(|k, _| vivos.contains(k));
        v.into_iter().filter_map(|(k, mut b)| {
            // Um arquivo esquecido pela metade só aparece quando cresce.
            let a = self.antes.entry(k).or_insert((b.tem, agora, 0.0, agora - std::time::Duration::from_secs(600)));
            if b.tem != a.0 {
                let s = agora.duration_since(a.1).as_secs_f64().max(0.2);
                let nova = b.tem.saturating_sub(a.0) as f64 / s;
                *a = (b.tem, agora, if a.2 > 0.0 { a.2 * 0.6 + nova * 0.4 } else { nova }, agora);
            }
            b.vel = a.2;
            (agora.duration_since(a.3).as_secs() < 25).then_some(b)
        }).collect()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn andamento() {
        assert_eq!(pela_metade("filme.mkv.crdownload").as_deref(), Some("filme.mkv"));
        assert_eq!(pela_metade("Não confirmado 991.crdownload").as_deref(), Some("Download"));
        assert_eq!(pela_metade("foto.png"), None);
        assert_eq!(campo("\t\"name\"\t\t\"Half-Life 2\"\n\t\"BytesToDownload\"\t\t\"99\"", "BytesToDownload").as_deref(), Some("99"));
        let d = std::env::temp_dir().join("prisma-teste-baixa");
        let _ = std::fs::create_dir_all(&d);
        let a = d.join("x.zip.part");
        std::fs::write(&a, [0u8; 1000]).unwrap();
        let mut v = Vigia { n: 1, ..Default::default() };
        assert!(v.ler(Some(d.clone())).is_empty());
        std::thread::sleep(std::time::Duration::from_millis(300));
        std::fs::write(&a, vec![0u8; 900_000]).unwrap();
        let l = v.ler(Some(d.clone()));
        assert_eq!((l.len(), l[0].tem, l[0].nome.as_str()), (1, 900_000, "x.zip"));
        assert!(l[0].vel > 100_000.0);
        let _ = std::fs::remove_dir_all(d);
    }
}
