//! Atualização do próprio Prisma: olha a release mais nova no GitHub, baixa, confere e troca o programa.
//! Só funciona com o endereço do projeto; nada sobre você ou o PC é enviado.
use super::*;
use correio::{Carta, enviar};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicI32;
use windows::Win32::Security::Cryptography::*;

const API: &str = "https://api.github.com/repos/cleyziz1/prisma/releases/latest";
const ORIGEM: &str = "https://github.com/cleyziz1/prisma/releases/download/";
const ULTIMA: &str = "https://github.com/cleyziz1/prisma/releases/latest";
const ARQUIVOS: &str = "https://github.com/cleyziz1/prisma/releases/expanded_assets/";
const MAXIMO: usize = 64 << 20;
pub const ATUAL: &str = env!("CARGO_PKG_VERSION");

/// Quanto do download já veio, de 0 a 100; 101 é a troca do programa e -1, nada acontecendo.
pub static PARTE: AtomicI32 = AtomicI32::new(-1);
/// Procura a cada dez minutos: é uma consulta pequena, bem abaixo do limite do GitHub.
const PROCURAR_A_CADA: Duration = Duration::from_secs(600);

#[derive(Clone, Debug, PartialEq)]
pub struct Nova { pub versao: String, /// O que mudou: título e explicação de cada item.
    pub resumo: Vec<(String, String)>, url: String, sha: String, tamanho: usize }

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
    (url.starts_with(ORIGEM) && sha.len() == 64).then(|| Nova { versao: versao.trim_start_matches('v').into(), resumo: resumir(&j.em("body").txt().unwrap_or_default()), url, sha, tamanho: a.em("size").num().unwrap_or(0.0) as usize })
}
fn maiuscula(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |p| p.to_uppercase().chain(c).collect()) }
/// Os itens das notas da release, sem as marcas do texto e sem a parte que ensina a atualizar.
fn resumir(notas: &str) -> Vec<(String, String)> {
    let (mut v, mut vale) = (vec![], true);
    // As notas trazem o português primeiro e, depois de "## English", o mesmo em inglês.
    let notas = match notas.split_once("## English") { Some((_, en)) if ingles() => en, Some((pt, _)) => pt, None => notas };
    for l in notas.lines().map(str::trim) {
        if l.starts_with('#') { let l = l.to_lowercase(); vale = !l.contains("como atualizar") && !l.contains("how to update"); continue; }
        let Some(l) = l.strip_prefix("- ").or(l.strip_prefix("* ")).filter(|_| vale) else { continue };
        let limpo = |s: &str| s.replace("**", "").chars().filter(|c| !c.is_control() && *c != '`').take(160).collect::<String>().trim().to_string();
        let (nome, resto) = l.strip_prefix("**").and_then(|s| s.split_once("**")).or(l.split_once(": ").filter(|x| x.0.chars().count() <= 48)).unwrap_or((l, ""));
        v.push((limpo(nome).trim_end_matches([':', '.']).to_string(), maiuscula(&limpo(resto.trim_start_matches([':', ' '])))));
        if v.len() == 4 { break; }
    }
    v
}
pub fn sha256(b: &[u8]) -> String {
    let mut h = [0u8; 32];
    if unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, b, &mut h) }.is_err() { return String::new(); }
    h.iter().map(|x| format!("{x:02x}")).collect()
}

/// Dados do arquivo tirados da página da versão, para quando a API recusa a consulta.
fn da_pagina(html: &str, tag: &str) -> Option<Nova> {
    let url = format!("{ORIGEM}{tag}/prisma.exe");
    let depois = html.split_once(&format!("/releases/download/{tag}/prisma.exe\""))?.1;
    let sha = depois.split_once("sha256:")?.1.get(..64)?.to_lowercase();
    sha.bytes().all(|b| b.is_ascii_hexdigit()).then(|| Nova { versao: tag.trim_start_matches('v').into(), resumo: vec![], url, sha, tamanho: 0 })
}
/// `Some(None)`: respondeu, e não há nada novo. A API do GitHub só aceita 60 consultas por hora de cada
/// endereço de internet, dividido com quem mais o usa; por isso a versão vem do redirecionamento da
/// página, que não tem esse limite, e a API só é usada quando há novidade.
fn consultar() -> Option<Option<Nova>> {
    let Some(tag) = fontes::destino(ULTIMA).and_then(|d| d.rsplit_once("/tag/").map(|x| x.1.to_string())).filter(|t| numeros(t).is_some()) else {
        return fontes::json(API).map(|j| mais_nova(&j, ATUAL));
    };
    if numeros(&tag) <= numeros(ATUAL) { return Some(None); }
    // Logo depois de publicar, a API ainda pode responder com a versão anterior.
    if let Some(n) = fontes::json(API).and_then(|j| mais_nova(&j, ATUAL)) { return Some(Some(n)); }
    fontes::pagina(&format!("{ARQUIVOS}{tag}")).and_then(|h| da_pagina(&h, &tag)).map(Some)
}

/// `pedido`: você clicou em procurar, então a resposta aparece mesmo sem novidade.
pub fn procurar(pedido: bool) {
    std::thread::spawn(move || match consultar() {
        Some(Some(n)) => enviar(Carta::Nova(n, pedido)),
        Some(None) => if pedido { enviar(Carta::Recado("\u{E73E}", tr("Você já tem a versão mais nova").into())); }
        None => if pedido { enviar(Carta::Recado("\u{E783}", tr("Sem resposta do GitHub").into())); }
    });
}

fn baixar(n: &Nova, exe: &Path) -> std::result::Result<(), &'static str> {
    // Sem o tamanho certo, a barra de progresso usa o do programa atual.
    let total = if n.tamanho > 0 { n.tamanho } else { std::fs::metadata(exe).map_or(1, |m| m.len() as usize) }.max(1);
    let b = fontes::baixar_vendo(&n.url, MAXIMO, &|tem| PARTE.store((tem * 100 / total).min(100) as i32, Ordering::Relaxed)).ok_or("O download falhou")?;
    if (n.tamanho > 0 && b.len() != n.tamanho) || !b.starts_with(b"MZ") || sha256(&b) != n.sha { return Err("O arquivo baixado veio com defeito"); }
    PARTE.store(101, Ordering::Relaxed);
    if trocar(&b, exe).is_ok() { return Ok(()); }
    // A pasta não deixa trocar: o mesmo arquivo, já conferido, instala na pasta de programas da pessoa e leva os ajustes.
    let inst = std::env::temp_dir().join("Instalar-Prisma.exe");
    if std::fs::write(&inst, &b).is_ok() && std::process::Command::new(&inst).spawn().is_ok() { return Err("Esta pasta não deixa atualizar. Siga pelo instalador"); }
    Err("Não deu para trocar o programa. Reinicie o PC e tente de novo")
}
/// Põe o programa novo no lugar. Antivírus e sincronização seguram o arquivo por um instante, então insiste um pouco.
fn trocar(b: &[u8], exe: &Path) -> std::io::Result<()> {
    let insistir = |de: &Path, para: &Path| {
        let mut r = std::fs::rename(de, para);
        for _ in 0..12 { if !r.as_ref().is_err_and(|e| matches!(e.raw_os_error(), Some(5 | 32 | 33))) { break; } std::thread::sleep(Duration::from_millis(250)); r = std::fs::rename(de, para); }
        r
    };
    let novo = exe.with_extension("novo");
    std::fs::write(&novo, b)?;
    // A sobra da atualização anterior pode ainda estar aberta: aí o nome dela não serve.
    let antigo = antigos(exe).into_iter().find(|a| { let _ = std::fs::remove_file(a); !a.exists() }).ok_or(std::io::ErrorKind::AlreadyExists)?;
    // Um programa aberto não pode ser apagado, mas pode mudar de nome. Se ele já não está ali, basta pôr o novo.
    let r = if exe.exists() { insistir(exe, &antigo) } else { Ok(()) }.and_then(|_| insistir(&novo, exe).inspect_err(|_| { let _ = std::fs::rename(&antigo, exe); }));
    if r.is_err() { let _ = std::fs::remove_file(&novo); }
    r
}
/// Os nomes que o programa anterior pode ter ganhado.
pub fn antigos(exe: &Path) -> Vec<PathBuf> { ["antigo", "antigo2", "antigo3", "antigo4"].iter().map(|x| exe.with_extension(x)).collect() }
/// Baixa, confere e troca o arquivo; no fim avisa a barra para abrir a versão nova.
pub fn instalar(n: Nova) {
    let Ok(exe) = std::env::current_exe() else { return };
    PARTE.store(0, Ordering::Relaxed);
    std::thread::spawn(move || match baixar(&n, &exe) {
        Ok(()) => enviar(Carta::Trocado(exe)),
        Err(e) => enviar(Carta::NaoTrocou(e)),
    });
}
/// Abre a versão nova, que espera esta fechar. Se ela não abrir, a anterior volta.
pub fn reabrir(exe: &PathBuf, estado: String) -> bool {
    use std::io::Write;
    if let Ok(mut c) = std::process::Command::new(exe).args(["--depois", &std::process::id().to_string(), "--estado"]).stdin(std::process::Stdio::piped()).spawn() {
        let (foi, espera) = std::sync::mpsc::channel();
        if let Some(mut e) = c.stdin.take() { std::thread::spawn(move || { let _ = e.write_all(estado.as_bytes()); drop(e); let _ = foi.send(()); }); }
        let _ = espera.recv_timeout(Duration::from_secs(4));
        return true;
    }
    // O que acabou de sair é o que foi escrito por último.
    if let Some(antigo) = antigos(exe).into_iter().filter(|a| a.exists()).max_by_key(|a| std::fs::metadata(a).and_then(|m| m.modified()).ok()) { let _ = std::fs::remove_file(exe); let _ = std::fs::rename(&antigo, exe); }
    false
}
/// Na versão nova: espera a anterior sair e devolver a barra ao Windows.
pub fn esperar(pid: &str, com_estado: bool) {
    // Lê antes de esperar: a anterior só fecha depois de entregar tudo.
    if com_estado { let mut b = vec![]; let _ = std::io::Read::read_to_end(&mut std::io::stdin(), &mut b); *passagem::CHEGOU.lock().unwrap() = String::from_utf8_lossy(&b).into_owned(); }
    unsafe { if let Some(p) = pid.parse().ok().and_then(|p| OpenProcess(PROCESS_SYNCHRONIZE, false, p).ok()) { WaitForSingleObject(p, 20_000); let _ = CloseHandle(p); } }
    // Até a 0.8.3 era o auxiliar da versão anterior que devolvia tudo ao Windows, um pouco depois.
    if !com_estado { std::thread::sleep(Duration::from_millis(900)); }
}
/// Apaga o que a última atualização deixou e conta que ela terminou.
pub fn limpar(contar: bool) {
    if loja::empacotado() { return; }
    std::thread::spawn(move || {
        let Ok(exe) = std::env::current_exe() else { return };
        instalar::anotar_versao(&exe);
        let _ = std::fs::remove_file(exe.with_extension("novo"));
        for _ in 0..10 { if antigos(&exe).iter().filter(|a| a.exists() && std::fs::remove_file(a).is_err()).count() == 0 { break; } std::thread::sleep(Duration::from_secs(1)); }
        if contar { std::thread::sleep(Duration::from_secs(3)); enviar(Carta::Recado("\u{E73E}", f!("Prisma atualizado para {ATUAL}", "Prisma updated to {ATUAL}"))); }
    });
}

impl App {
    /// Chamado junto com a leitura do sistema: procura de tempos em tempos e mostra o cartão na hora certa.
    pub fn conferir_versao(&mut self) {
        // Pela loja, é ela que atualiza: aqui nada é baixado nem trocado.
        if loja::empacotado() { return; }
        let modo = self.cfg.op(Op::Atualizar);
        if modo != 2 && self.inicio.elapsed() > Duration::from_secs(15) && self.procurou.is_none_or(|t| t.elapsed() > PROCURAR_A_CADA) {
            self.procurou = Some(Instant::now());
            procurar(false);
        }
        if PARTE.load(Ordering::Relaxed) >= 0 || !self.livre || self.painel.is_some() || self.lanc_por_cima() { return; }
        let Some((n, false)) = &self.nova else { return };
        let versao = n.versao.clone();
        if let Some(n) = &mut self.nova { n.1 = true; }
        // Sozinho, uma vez só, para um download com defeito não se repetir sem fim; e só quando não há nada do Prisma aberto na tela.
        if modo == 1 { return self.atualizar(); }
        // O cartão se abre uma vez por versão; depois fica o botão na barra.
        if modo == 2 || self.wd.p.s("versao_vista") == versao { return; }
        self.wd.p.por("versao_vista", &versao);
        self.mostrar_versao();
    }
    /// Chegou a resposta do GitHub.
    pub fn chegou_versao(&mut self, n: Nova, pedido: bool) {
        if self.nova.as_ref().is_none_or(|v| v.0.versao != n.versao) { self.nova = Some((n, pedido)); }
        self.pedir(0);
        // A barra precisa mostrar o botão antes, para o cartão nascer em cima dele.
        if pedido { if self.visivel { self.desenhar_barra(); } self.fechar_lancador(); self.mostrar_versao(); }
    }
    /// A novidade chega pela ilha, como uma notificação, com os botões de instalar.
    pub fn mostrar_versao(&mut self) {
        if self.nova.is_none() { return; }
        // Aberto e fazendo as vezes da ilha, o cartão de mídia mostra o aviso nele mesmo.
        if !self.cartao_midia_aberto() { self.fechar_painel(); }
        self.ilha.mostrar_versao();
        self.atualizar_ilha();
    }
    /// O cartão com tudo o que mudou, aberto pelo botão "Novidades" da ilha.
    pub fn abrir_cartao_versao(&mut self) {
        let c = if self.visivel && !self.recolhida { self.centro(&Acao::Novidade) } else { self.sw as f32 / self.esc };
        self.abrir_painel(Tipo::Versao, c);
    }
    pub fn atualizar(&mut self) {
        if loja::empacotado() { self.fechar_lancador(); return sistema::abrir(loja::ATUALIZACOES); }
        if PARTE.load(Ordering::Relaxed) >= 0 { return; }
        let Some((n, _)) = self.nova.clone() else { return procurar(true) };
        instalar(n);
        if self.painel.as_ref().is_none_or(|p| p.tipo != Tipo::Versao) { self.ilha.mostrar_versao(); self.atualizar_ilha(); }
        self.pedir(2);
        self.pedir(0);
        self.pedir(1);
    }
    pub fn tamanho_versao(&self) -> (f32, f32) { (372.0, 210.0 + 42.0 * self.nova.as_ref().map_or(0, |n| n.0.resumo.len()) as f32) }

    /// Cartão da versão nova, no estilo do cartão de música.
    pub fn cartao_versao(&mut self, t: &Tela, c: R, v: Option<&Vidro>) {
        let Some((n, _)) = self.nova.clone() else { return };
        let (meio, leve) = (cor(0, 0.66), cor(0, 0.14));
        t.vidro(c, self.canto(26.0), v, com_alfa(midia::CORAL, 0.80));
        let (x, w) = (c.x + 24.0, c.w - 48.0);
        t.texto("Versão nova disponível", R::new(x, c.y + 18.0, w, 20.0), Fonte::Forte, 13.0, Lado::Esq, meio);
        t.texto(&format!("Prisma {}", n.versao), R::new(x, c.y + 38.0, w, 42.0), Fonte::Titulo, 31.0, Lado::Esq, PRETO);
        let mut y = c.y + 94.0;
        for (nome, resto) in &n.resumo {
            t.caixa(R::new(x, y + 8.0, 6.0, 6.0), 3.0, PRETO);
            t.texto(nome, R::new(x + 18.0, y, w - 18.0, if resto.is_empty() { 22.0 } else { 20.0 }), Fonte::Forte, 13.5, Lado::Esq, PRETO);
            t.texto(resto, R::new(x + 18.0, y + 18.0, w - 18.0, 18.0), Fonte::Normal, 12.0, Lado::Esq, meio);
            y += 42.0;
        }
        let y = c.y + c.h - 100.0;
        let parte = PARTE.load(Ordering::Relaxed);
        if parte >= 0 {
            let k = self.suave("versao_parte".into(), parte.min(100) as f32 / 100.0);
            let tr = R::new(x, y + 34.0, w, 7.0);
            t.texto(if parte > 100 { "Instalando" } else { "Baixando" }, R::new(x, y + 4.0, w, 22.0), Fonte::Forte, 13.5, Lado::Esq, PRETO);
            t.texto(&format!("{}%", parte.min(100)), R::new(x, y + 4.0, w, 22.0), Fonte::Forte, 13.5, Lado::Dir, PRETO);
            t.caixa(tr, 3.5, cor(0, 0.24));
            t.caixa(R::new(x, tr.y, (w * k).max(7.0), 7.0), 3.5, PRETO);
        } else {
            let b = R::new(x, y, w - 112.0, 46.0);
            self.botao(1, b, 23.0, PRETO, cor(0xFFFFFF, 0.14), Acao::Atualizar);
            t.texto("Instalar agora", b, Fonte::Forte, 14.0, Lado::Centro, BRANCO);
            let b = R::new(x + w - 104.0, y, 104.0, 46.0);
            self.botao(1, b, 23.0, leve, leve, Acao::FecharPainel);
            t.texto("Depois", b, Fonte::Forte, 14.0, Lado::Centro, PRETO);
        }
        t.texto("O Prisma baixa, confere e reabre sozinho", R::new(x, c.y + c.h - 42.0, w, 20.0), Fonte::Normal, 12.0, Lado::Esq, meio);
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
        let html = format!("<a href=\"/cleyziz1/prisma/releases/download/v0.3.0/prisma.exe\" x>prisma.exe</a><span>sha256:{}</span>", "b".repeat(64));
        assert_eq!(da_pagina(&html, "v0.3.0").map(|n| (n.url, n.sha)), Some((certo.to_string(), "b".repeat(64))));
        assert!(da_pagina("nada", "v0.3.0").is_none());
    }
    #[test]
    fn sem_a_api() {
        let tag = fontes::destino(ULTIMA).and_then(|d| d.rsplit_once("/tag/").map(|x| x.1.to_string())).unwrap();
        assert!(numeros(&tag) >= numeros("0.7.1"), "{tag}");
        let n = da_pagina(&fontes::pagina(&format!("{ARQUIVOS}v0.7.1")).unwrap(), "v0.7.1").unwrap();
        assert_eq!(n.sha, "752471657b9822d467bd9cc061a78301cb2b7cc7d509a6347da15b6b87398712");
    }
    #[test]
    fn resumo_das_notas() {
        let r = resumir("Intro\r\n\r\n## Novidades\r\n- **Pesquisa própria:** a lupa abre `ela`.\r\n- Só texto\r\n\r\n## Como atualizar\r\n- **Da 0.3.0:** clique\r\n");
        assert_eq!(r, [("Pesquisa própria".to_string(), "A lupa abre ela.".to_string()), ("Só texto".into(), String::new())]);
        assert!(resumir("").is_empty());
    }
    #[test]
    fn troca_de_arquivo() {
        let d = std::env::temp_dir().join(format!("prisma-troca-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let exe = d.join("prisma.exe");
        std::fs::write(&exe, "velho").unwrap();
        // Com a conferência errada, o programa instalado não muda.
        let n = Nova { versao: "9.9.9".into(), resumo: vec![], url: format!("{ORIGEM}v0.2.0/prisma.exe"), sha: "0".repeat(64), tamanho: 5552640 };
        assert!(baixar(&n, &exe).is_err());
        assert_eq!(std::fs::read(&exe).unwrap(), b"velho");
        let n = Nova { sha: "010efa87be1e972fe099b26324ddf4e46aabbe19e18b2d1d3aaefa5c6e523a0b".into(), ..n };
        assert_eq!(baixar(&n, &exe), Ok(()));
        assert_eq!(std::fs::read(&exe).unwrap().len(), 5552640);
        assert_eq!(std::fs::read(exe.with_extension("antigo")).unwrap(), b"velho");
        let _ = std::fs::remove_dir_all(d);
    }
    #[test]
    fn troca_com_estorvo() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = std::env::temp_dir().join(format!("prisma-estorvo-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (exe, sobra) = (d.join("prisma.exe"), d.join("prisma.antigo"));
        // A sobra da atualização anterior está presa por outro programa.
        for a in [&exe, &sobra] { std::fs::write(a, "velho").unwrap(); }
        let presa = std::fs::OpenOptions::new().read(true).share_mode(1).open(&sobra).unwrap();
        trocar(b"um", &exe).unwrap();
        assert!(std::fs::read(&exe).unwrap() == b"um" && d.join("prisma.antigo2").exists());
        drop(presa);
        // Um antivírus lê o programa por um instante.
        let lendo = std::fs::OpenOptions::new().read(true).share_mode(1).open(&exe).unwrap();
        let solta = std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(600)); drop(lendo); });
        trocar(b"dois", &exe).unwrap();
        solta.join().unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"dois");
        // O programa sumiu da pasta.
        std::fs::remove_file(&exe).unwrap();
        trocar(b"tres", &exe).unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"tres");
        // Preso de vez: avisa, e o programa de antes continua inteiro.
        let lendo = std::fs::OpenOptions::new().read(true).share_mode(1).open(&exe).unwrap();
        assert!(trocar(b"quatro", &exe).is_err() && !d.join("prisma.novo").exists());
        drop(lendo);
        assert_eq!(std::fs::read(&exe).unwrap(), b"tres");
        let _ = std::fs::remove_dir_all(d);
    }
}
