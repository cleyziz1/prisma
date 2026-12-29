//! Arruma a pasta Downloads em subpastas por tipo. Mostra antes o que vai mudar, nunca substitui um
//! arquivo e guarda de onde cada um saiu, para desfazer.
use super::*;
use cartoes::Cartao;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use windows::Win32::Storage::FileSystem::*;
use windows::core::HSTRING;

pub const TIPOS: [(&str, &str, &[&str]); 6] = [
    ("Imagens", "\u{EB9F}", &["png", "jpg", "jpeg", "gif", "webp", "bmp", "svg", "heic", "avif", "ico", "tif", "tiff", "psd", "ai"]),
    ("Vídeos", "\u{E714}", &["mp4", "mkv", "avi", "mov", "webm", "wmv", "flv", "m4v", "srt"]),
    ("Músicas", "\u{E8D6}", &["mp3", "wav", "flac", "ogg", "m4a", "aac", "opus", "wma"]),
    ("Documentos", "\u{E8A5}", &["pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "odp", "txt", "md", "csv", "rtf", "epub", "xml", "json"]),
    ("Compactados", "\u{F012}", &["zip", "rar", "7z", "tar", "gz", "xz", "bz2", "iso"]),
    ("Programas", "\u{E7B8}", &["exe", "msi", "msix", "appx", "msixbundle", "appxbundle", "bat", "cmd", "ps1", "jar", "apk"]),
];

/// O que está solto na pasta e para qual tipo vai. O que mudou no último minuto pode ainda estar baixando.
pub fn plano(pasta: &Path) -> Vec<(PathBuf, usize)> {
    let mut v: Vec<_> = std::fs::read_dir(pasta).into_iter().flatten().flatten().filter_map(|e| {
        let m = e.metadata().ok()?;
        if !m.is_file() || m.file_attributes() & (FILE_ATTRIBUTE_HIDDEN.0 | FILE_ATTRIBUTE_SYSTEM.0) != 0 || m.modified().ok()?.elapsed().is_ok_and(|d| d.as_secs() < 60) { return None; }
        let x = e.path().extension()?.to_string_lossy().to_lowercase();
        Some((e.path(), TIPOS.iter().position(|t| t.2.contains(&x.as_str()))?))
    }).collect();
    v.sort();
    v
}
/// Muda de lugar sem nunca passar por cima de outro: com nome repetido, vira "nome (2)".
fn mudar(de: &Path, pasta: &Path) -> Option<PathBuf> {
    let (nome, ext) = (de.file_stem()?.to_string_lossy().into_owned(), de.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default());
    for n in 1..200 {
        let para = pasta.join(if n == 1 { format!("{nome}{ext}") } else { format!("{nome} ({n}){ext}") });
        if para.exists() { continue; }
        // Sem a opção de substituir, o Windows recusa se o destino aparecer nesse meio-tempo.
        return unsafe { MoveFileExW(&HSTRING::from(de.as_os_str()), &HSTRING::from(para.as_os_str()), Default::default()) }.is_ok().then_some(para);
    }
    None
}
fn organizar(pasta: &Path, v: &[(PathBuf, usize)]) -> Vec<(String, String)> {
    v.iter().filter_map(|(de, t)| {
        let sub = pasta.join(tr(TIPOS[*t].0));
        std::fs::create_dir_all(&sub).ok()?;
        Some((de.to_string_lossy().into_owned(), mudar(de, &sub)?.to_string_lossy().into_owned()))
    }).collect()
}
/// Devolve o que sobrou sem voltar.
fn desfazer(v: &[(String, String)]) -> Vec<(String, String)> {
    v.iter().filter(|(antes, agora)| Path::new(agora).exists() && unsafe { MoveFileExW(&HSTRING::from(agora.as_str()), &HSTRING::from(antes.as_str()), Default::default()) }.is_err()).cloned().collect()
}

impl App {
    pub fn ver_downloads(&mut self) { self.wd.x.organiza = fontes::pasta_downloads().map(|p| plano(&p)).unwrap_or_default(); }
    pub fn organizou(&mut self, v: Vec<(String, String)>, volta: bool, total: usize) {
        self.wd.p.por("organizou", v.iter().map(|(a, b)| format!("{a}|{b}")).collect::<Vec<_>>().join("\n"));
        self.ver_downloads();
        self.recado_curto("\u{E8B7}", &if volta { if v.is_empty() { tr("Tudo voltou ao lugar").into() } else { f!("{} não voltaram", "{} didn't go back", v.len()) } } else { f!("{} de {total} organizados", "{} of {total} organized", v.len()) });
        self.pedir_quadro();
    }
    pub fn fazer_organiza(&mut self, cmd: &str) {
        let Some(p) = fontes::pasta_downloads() else { return };
        match cmd {
            "org_ver" => { let x = self.painel.as_ref().map_or(self.meio_barra(), |p| p.centro); self.abrir_painel(Tipo::Cartao(Cartao::Organiza), x); }
            "org_pasta" => { self.fechar_painel(); sistema::abrir(&p.to_string_lossy()); }
            "org_vai" => { let v = std::mem::take(&mut self.wd.x.organiza); std::thread::spawn(move || { let r = organizar(&p, &v); correio::enviar(correio::Carta::Organizou(r, false, v.len())); }); }
            _ => {
                let v: Vec<(String, String)> = self.wd.p.s("organizou").lines().filter_map(|l| l.split_once('|')).map(|(a, b)| (a.into(), b.into())).collect();
                std::thread::spawn(move || { let r = desfazer(&v); correio::enviar(correio::Carta::Organizou(r, true, v.len())); });
            }
        }
    }
    pub fn c_organiza(&mut self, t: &Tela, r: R) {
        self.titulo(t, r, "Organizar downloads");
        let n = self.wd.x.organiza.len();
        for (i, (nome, g, _)) in TIPOS.into_iter().enumerate() {
            let q = R::new(r.x, r.y + 34.0 + 36.0 * i as f32, r.w, 34.0);
            let k = self.wd.x.organiza.iter().filter(|x| x.1 == i).count();
            t.icone(g, R::new(q.x, q.y, 26.0, q.h), 15.0, if k > 0 { REALCE } else { SUAVE });
            t.texto(nome, R::new(q.x + 38.0, q.y, 180.0, q.h), Fonte::Normal, 13.5, Lado::Esq, if k > 0 { BRANCO } else { SUAVE });
            t.texto(&if k > 0 { k.to_string() } else { "–".into() }, q, Fonte::Forte, 13.0, Lado::Dir, if k > 0 { BRANCO } else { SUAVE });
        }
        self.aviso(t, R::new(r.x, r.y + 254.0, r.w, 20.0), if n > 0 { "Cada tipo vai para uma pasta em Downloads" } else { "Nada solto para organizar" });
        let b = R::new(r.x, r.y + r.h - 82.0, r.w, 38.0);
        if n > 0 { self.faz(t, b, &f!("Organizar {n} arquivo{}", "Organize {n} file{}", if n == 1 { "" } else { "s" }), true, "org_vai", 0); } else { self.faz(t, b, "Abrir Downloads", false, "org_pasta", 0); }
        if !self.wd.p.s("organizou").is_empty() { self.faz(t, R::new(r.x, r.y + r.h - 36.0, r.w, 36.0), "Desfazer a última vez", false, "org_volta", 0); }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn vai_e_volta_sem_substituir() {
        let p = std::env::temp_dir().join("prisma-teste-organiza");
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(p.join("Imagens")).unwrap();
        let velho = std::time::SystemTime::now() - Duration::from_secs(600);
        for n in ["a.PNG", "b.pdf", "c.xyz", "d.zip.crdownload", "Imagens/a.PNG"] { std::fs::write(p.join(n), n).unwrap(); std::fs::File::options().write(true).open(p.join(n)).unwrap().set_modified(velho).unwrap(); }
        std::fs::write(p.join("agora.pdf"), "x").unwrap();
        let v = plano(&p);
        assert_eq!(v.iter().map(|x| (x.0.file_name().unwrap().to_str().unwrap(), x.1)).collect::<Vec<_>>(), [("a.PNG", 0), ("b.pdf", 3)]);
        let f = organizar(&p, &v);
        assert_eq!((f.len(), std::fs::read_to_string(p.join("Imagens/a.PNG")).unwrap().as_str(), std::fs::read_to_string(p.join("Imagens/a (2).PNG")).unwrap().as_str()), (2, "Imagens/a.PNG", "a.PNG"));
        assert!(desfazer(&f).is_empty() && p.join("b.pdf").exists());
        assert_eq!((std::fs::read_to_string(p.join("a.PNG")).unwrap().as_str(), std::fs::read_to_string(p.join("Imagens/a.PNG")).unwrap().as_str()), ("a.PNG", "Imagens/a.PNG"));
        let _ = std::fs::remove_dir_all(p);
    }
}
