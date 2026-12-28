//! Atualização do próprio Prisma: olha a release mais nova no GitHub, baixa, confere e troca o programa.
//! Só funciona com o endereço do projeto; nada sobre você ou o PC é enviado.
use super::*;
use correio::{Carta, enviar};
use std::path::{Path, PathBuf};
use windows::Win32::Security::Cryptography::*;

const API: &str = "https://api.github.com/repos/cleyziz1/prisma/releases/latest";
const ORIGEM: &str = "https://github.com/cleyziz1/prisma/releases/download/";
const MAXIMO: usize = 64 << 20;
pub const ATUAL: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, PartialEq)]
pub struct Nova { pub versao: String, url: String, sha: String, tamanho: usize }

/// "v0.10.2" vira [0, 10, 2]; versões de teste ("0.3.0-beta") não contam.
fn numeros(s: &str) -> Option<[u32; 3]> {
    let v: Vec<u32> = s.trim_start_matches('v').split('.').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    v.try_into().ok()
}
fn mais_nova(j: &fontes::J, atual: &str) -> Option<Nova> {
    let versao = j.em("tag_name").txt()?;
    if numeros(&versao)? <= numeros(atual)? { return None; }
    let a = j.em("assets").lista().iter().find(|a| a.em("name").txt().as_deref() == Some("prisma.exe"))?;
    let (url, sha) = (a.em("browser_download_url").txt()?, a.em("digest").txt()?.strip_prefix("sha256:")?.to_lowercase());
    (url.starts_with(ORIGEM) && sha.len() == 64).then(|| Nova { versao: versao.trim_start_matches('v').into(), url, sha, tamanho: a.em("size").num().unwrap_or(0.0) as usize })
}
fn sha256(b: &[u8]) -> String {
    let mut h = [0u8; 32];
    if unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, b, &mut h) }.is_err() { return String::new(); }
    h.iter().map(|x| format!("{x:02x}")).collect()
}

/// `pedido`: você clicou em procurar, então a resposta aparece mesmo sem novidade.
pub fn procurar(pedido: bool) {
    std::thread::spawn(move || match fontes::json(API) {
        Some(j) => match mais_nova(&j, ATUAL) {
            Some(n) => enviar(Carta::Nova(n, pedido)),
            None => if pedido { enviar(Carta::Recado("\u{E73E}", "Você já tem a versão mais nova".into())); }
        },
        None => if pedido { enviar(Carta::Recado("\u{E783}", "Sem resposta do GitHub".into())); }
    });
}

fn baixar(n: &Nova, exe: &Path) -> std::result::Result<(), &'static str> {
    let b = fontes::baixar_ate(&n.url, MAXIMO).ok_or("O download falhou")?;
    if b.len() != n.tamanho || !b.starts_with(b"MZ") || sha256(&b) != n.sha { return Err("O arquivo baixado veio com defeito"); }
    let (novo, antigo) = (exe.with_extension("novo"), exe.with_extension("antigo"));
    std::fs::write(&novo, &b).map_err(|_| "Sem permissão para gravar na pasta do Prisma")?;
    let _ = std::fs::remove_file(&antigo);
    // Um programa aberto não pode ser apagado, mas pode mudar de nome.
    if std::fs::rename(exe, &antigo).is_err() { let _ = std::fs::remove_file(&novo); return Err("Não deu para trocar o programa"); }
    if std::fs::rename(&novo, exe).is_err() { let _ = std::fs::rename(&antigo, exe); return Err("Não deu para trocar o programa"); }
    Ok(())
}
/// Baixa, confere e troca o arquivo; no fim avisa a barra para abrir a versão nova.
pub fn instalar(n: Nova) {
    let Ok(exe) = std::env::current_exe() else { return };
    std::thread::spawn(move || match baixar(&n, &exe) {
        Ok(()) => enviar(Carta::Trocado(exe)),
        Err(e) => enviar(Carta::NaoTrocou(e)),
    });
}
/// Abre a versão nova, que espera esta fechar. Se ela não abrir, a anterior volta.
pub fn reabrir(exe: &PathBuf) -> bool {
    if std::process::Command::new(exe).args(["--depois", &std::process::id().to_string()]).spawn().is_ok() { return true; }
    let antigo = exe.with_extension("antigo");
    if antigo.exists() { let _ = std::fs::remove_file(exe); let _ = std::fs::rename(&antigo, exe); }
    false
}
/// Na versão nova: espera a anterior sair e devolver a barra ao Windows.
pub fn esperar(pid: &str) {
    unsafe { if let Some(p) = pid.parse().ok().and_then(|p| OpenProcess(PROCESS_SYNCHRONIZE, false, p).ok()) { WaitForSingleObject(p, 20_000); let _ = CloseHandle(p); } }
    std::thread::sleep(Duration::from_millis(900));
}
/// Apaga o que a última atualização deixou e conta que ela terminou.
pub fn limpar(contar: bool) {
    std::thread::spawn(move || {
        let Ok(exe) = std::env::current_exe() else { return };
        let _ = std::fs::remove_file(exe.with_extension("novo"));
        for _ in 0..10 { let a = exe.with_extension("antigo"); if !a.exists() || std::fs::remove_file(a).is_ok() { break; } std::thread::sleep(Duration::from_secs(1)); }
        if contar { std::thread::sleep(Duration::from_secs(3)); enviar(Carta::Recado("\u{E73E}", format!("Prisma atualizado para {ATUAL}"))); }
    });
}

impl App {
    /// Chamado junto com a leitura do sistema: procura uma vez por dia e pergunta na hora certa.
    pub fn conferir_versao(&mut self) {
        let modo = self.cfg.op(Op::Atualizar);
        if modo == 2 && self.nova.is_none() { return; }
        if modo != 2 && self.inicio.elapsed() > Duration::from_secs(40) && self.procurou.is_none_or(|t| t.elapsed() > Duration::from_secs(24 * 3600)) {
            self.procurou = Some(Instant::now());
            procurar(false);
        }
        if self.nova.is_none() || !self.livre || self.wd.pergunta.is_some() { return; }
        // Sozinho, só quando não há nada do Prisma aberto na tela.
        if modo == 1 { if self.painel.is_none() && !self.lanc.aberto { self.atualizar(); } return; }
        let Some((n, false)) = &self.nova else { return };
        let texto = format!("Prisma {} disponível", n.versao);
        if let Some(n) = &mut self.nova { n.1 = true; }
        self.perguntar(widgets::Pergunta::nova("\u{E896}", texto, 120, &[("Atualizar", Acao::Atualizar), ("Depois", Acao::Responder(0))]));
    }
    pub fn atualizar(&mut self) {
        self.wd.pergunta = None;
        let Some((n, _)) = self.nova.take() else { return procurar(true) };
        self.recado("\u{E896}", &format!("Baixando o Prisma {}", n.versao), false);
        instalar(n);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn versoes() {
        assert!(numeros("v0.10.0") > numeros("0.9.9"));
        assert_eq!(numeros("0.3.0-beta"), None);
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let j = |tag: &str, url: &str| fontes::ler_json(format!(r#"{{"tag_name":"{tag}","assets":[{{"name":"prisma.exe","size":5,"digest":"sha256:{}","browser_download_url":"{url}"}}]}}"#, "a".repeat(64)).as_bytes()).unwrap();
        let certo = "https://github.com/cleyziz1/prisma/releases/download/v0.3.0/prisma.exe";
        assert_eq!(mais_nova(&j("v0.3.0", certo), "0.2.0").unwrap().versao, "0.3.0");
        assert!(mais_nova(&j("v0.3.0", certo), "0.3.0").is_none());
        assert!(mais_nova(&j("v0.3.0", "https://exemplo.com/prisma.exe"), "0.2.0").is_none());
    }
    #[test]
    fn troca_de_arquivo() {
        let d = std::env::temp_dir().join(format!("prisma-troca-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let exe = d.join("prisma.exe");
        std::fs::write(&exe, "velho").unwrap();
        // Com a conferência errada, o programa instalado não muda.
        let n = Nova { versao: "9.9.9".into(), url: format!("{ORIGEM}v0.2.0/prisma.exe"), sha: "0".repeat(64), tamanho: 5552640 };
        assert!(baixar(&n, &exe).is_err());
        assert_eq!(std::fs::read(&exe).unwrap(), b"velho");
        let n = Nova { sha: "010efa87be1e972fe099b26324ddf4e46aabbe19e18b2d1d3aaefa5c6e523a0b".into(), ..n };
        assert_eq!(baixar(&n, &exe), Ok(()));
        assert_eq!(std::fs::read(&exe).unwrap().len(), 5552640);
        assert_eq!(std::fs::read(exe.with_extension("antigo")).unwrap(), b"velho");
        let _ = std::fs::remove_dir_all(d);
    }
}
