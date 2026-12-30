//! O que o instalador faz no PC: copia o programa para a pasta dos aplicativos da pessoa, sem pedir
//! administrador, cria os atalhos e se registra em Aplicativos instalados. O desinstalador desfaz tudo.
use super::*;
use std::path::{Path, PathBuf};
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Shell::{IShellLinkW, SLGP_RAWPATH, ShellLink};
use windows::core::{HSTRING, Interface};

/// Tudo o que o Prisma grava ao lado do programa. O desinstalador não apaga nada fora desta lista.
const PESSOAIS: [&str; 5] = ["prisma.cfg", "prisma-dados.txt", "prisma-espacos.txt", "prisma-sessao.txt", "prisma-ontem.txt"];
const NOTAS: &str = "prisma-notas";
const REMOVIDO: &str = "prisma-removido-";

pub struct Lugares { pub pasta: PathBuf, menu: PathBuf, inicio: PathBuf, chave: String, teste: bool }

fn ler_texto(chave: &str, nome: &str) -> Option<String> {
    let (mut b, mut n) = ([0u16; 1024], 2048u32);
    unsafe { RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(chave), &HSTRING::from(nome), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)) }.ok().ok()?;
    Some(String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)]))
}
fn gravar_texto(chave: &str, nome: &str, v: &str) -> bool {
    let u: Vec<u16> = v.encode_utf16().chain([0]).collect();
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(chave), &HSTRING::from(nome), REG_SZ.0, Some(u.as_ptr() as _), u.len() as u32 * 2) }.is_ok()
}
fn gravar_numero(chave: &str, nome: &str, v: u32) { unsafe { let _ = RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(chave), &HSTRING::from(nome), REG_DWORD.0, Some(&v as *const _ as _), 4); } }

impl Lugares {
    pub fn achar() -> Lugares {
        const CHAVE: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Prisma";
        // Só para testes: instala tudo dentro de uma pasta, sem tocar no Prisma de verdade.
        if let Some(d) = std::env::var_os("PRISMA_TESTE_INSTALAR") {
            let d = PathBuf::from(d);
            return Lugares { pasta: d.join("Prisma"), menu: d.join("menu.lnk"), inicio: d.join("inicio.lnk"), chave: format!("{CHAVE}-teste"), teste: true };
        }
        let var = |n: &str| PathBuf::from(std::env::var_os(n).unwrap_or_default());
        let pasta = ler_texto(CHAVE, "InstallLocation").map(PathBuf::from).filter(|p| p.join("prisma.exe").is_file()).unwrap_or_else(|| var("LOCALAPPDATA").join(r"Programs\Prisma"));
        Lugares { pasta, menu: var("APPDATA").join(r"Microsoft\Windows\Start Menu\Programs\Prisma.lnk"), inicio: config::atalho(), chave: CHAVE.into(), teste: false }
    }
    pub fn exe(&self) -> PathBuf { self.pasta.join("prisma.exe") }
    /// A versão instalada, se houver.
    pub fn instalada(&self) -> Option<String> { self.exe().is_file().then(|| ler_texto(&self.chave, "DisplayVersion").unwrap_or_default()) }
    pub fn inicia(&self) -> bool { self.inicio.exists() }
}

fn tem_dados(p: &Path) -> bool { PESSOAIS.iter().any(|n| p.join(n).exists()) || p.join(NOTAS).is_dir() }
/// Nenhum ajuste ao lado do programa e nenhum atalho antigo: esta é a primeira vez.
pub fn novo_aqui() -> bool {
    if loja::empacotado() { return loja::dado("prisma.cfg").is_some_and(|a| !a.exists()); }
    let Ok(exe) = std::env::current_exe() else { return false };
    !exe.with_extension("cfg").exists() && !exe.parent().is_some_and(tem_dados) && alvo(&config::atalho()).is_none_or(|a| !igual(&a, &exe))
}

fn igual(a: &Path, b: &Path) -> bool { a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy()) }
/// Para onde um atalho aponta.
pub fn alvo(lnk: &Path) -> Option<PathBuf> {
    if !lnk.exists() { return None; }
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(lnk.as_os_str()), STGM_READ).ok()?;
        let mut b = [0u16; 1024];
        l.GetPath(&mut b, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32).ok()?;
        Some(PathBuf::from(String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0)?])))
    }
}

/// Onde está o Prisma que está aberto agora.
pub fn aberto_em() -> Option<PathBuf> {
    let h = unsafe { FindWindowW(w!("PrismaBarra"), None) }.ok().filter(|h| !h.is_invalid())?;
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(h, Some(&mut pid)); }
    Some(PathBuf::from(sistema::identificar(pid).exe)).filter(|p| p.is_file())
}
/// Pede para o Prisma aberto sair, como o botão Sair, e espera ele devolver a barra e guardar tudo.
fn fechar_aberto() -> std::result::Result<(), &'static str> {
    const NAO: &str = "O Prisma está aberto e não fechou. Feche em Personalizar, Geral, Sair";
    unsafe {
        let Some(h) = FindWindowW(w!("PrismaBarra"), None).ok().filter(|h| !h.is_invalid()) else { return Ok(()) };
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let p = OpenProcess(PROCESS_SYNCHRONIZE, false, pid).map_err(|_| NAO)?;
        let sair = COMANDOS.iter().position(|c| *c == "sair").unwrap_or(0);
        let _ = PostMessageW(Some(h), WM_COMANDO, WPARAM(sair), LPARAM(0));
        let foi = WaitForSingleObject(p, 12_000) == WAIT_OBJECT_0;
        let _ = CloseHandle(p);
        if foi { Ok(()) } else { Err(NAO) }
    }
}

/// O que a pessoa escolheu.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Escolha { pub formato: u8, pub tema: u8, pub inicia: bool, pub menu: bool, pub guardar: bool, /// Como em `Op::Idioma`.
    pub idioma: u8 }

/// O andamento, lido pela janela a cada quadro.
#[derive(Default)]
pub struct Andamento { pub parte: f32, pub passos: Vec<(f32, &'static str)>, pub fim: Option<std::result::Result<(), String>> }
type Vista = Arc<Mutex<Andamento>>;
fn passo(v: &Vista, parte: f32, s: &'static str) { let mut a = v.lock().unwrap(); a.parte = parte; a.passos.push((parte, s)); }

pub fn em_outra_linha(f: impl FnOnce(&Vista) -> std::result::Result<(), String> + Send + 'static) -> Vista {
    let v = Vista::default();
    let w = v.clone();
    std::thread::spawn(move || {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
        let r = f(&w);
        let mut a = w.lock().unwrap();
        if r.is_ok() { a.parte = 1.0; }
        a.fim = Some(r);
    });
    v
}

fn copiar_pasta(de: &Path, para: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(para)?;
    for e in std::fs::read_dir(de)? {
        let e = e?;
        let (a, b, t) = (e.path(), para.join(e.file_name()), e.file_type()?);
        if t.is_dir() { copiar_pasta(&a, &b)?; } else if t.is_file() { std::fs::copy(a, b)?; }
    }
    Ok(())
}

pub fn instalar(l: &Lugares, e: Escolha, v: &Vista) -> std::result::Result<(), String> {
    let eu = std::env::current_exe().map_err(|_| "Não achei o arquivo do instalador")?;
    let exe = l.exe();
    let antes = if l.teste { None } else { aberto_em() };
    if antes.is_some() { passo(v, 0.04, "Fechando o Prisma que está aberto"); fechar_aberto()?; }
    passo(v, 0.08, "Preparando a pasta");
    std::fs::create_dir_all(&l.pasta).map_err(|x| f!("Não deu para criar a pasta: {x}", "Couldn't create the folder: {x}"))?;
    if !igual(&eu, &exe) {
        passo(v, 0.12, "Copiando o programa");
        let b = std::fs::read(&eu).map_err(|x| f!("Não deu para ler o instalador: {x}", "Couldn't read the installer: {x}"))?;
        let novo = exe.with_extension("novo");
        let gravar = || -> std::io::Result<()> {
            let mut f = std::fs::File::create(&novo)?;
            for (i, p) in b.chunks(256 << 10).enumerate() {
                std::io::Write::write_all(&mut f, p)?;
                v.lock().unwrap().parte = 0.12 + 0.5 * ((i + 1) * (256 << 10)).min(b.len()) as f32 / b.len() as f32;
            }
            f.sync_all()
        };
        gravar().map_err(|x| f!("Não deu para gravar o programa: {x}", "Couldn't write the program: {x}"))?;
        passo(v, 0.66, "Conferindo a cópia");
        let certo = atualizar::sha256(&b);
        if certo.is_empty() || std::fs::read(&novo).map(|n| atualizar::sha256(&n)).ok() != Some(certo) { let _ = std::fs::remove_file(&novo); return Err(tr("A cópia do programa saiu com defeito").into()); }
        // O vigia do Prisma anterior ainda pode estar saindo, e um programa aberto só pode mudar de nome.
        let antigo = exe.with_extension("antigo");
        let _ = std::fs::remove_file(&antigo);
        if exe.exists() { std::fs::rename(&exe, &antigo).map_err(|x| f!("Não deu para trocar o programa: {x}", "Couldn't replace the program: {x}"))?; }
        if let Err(x) = std::fs::rename(&novo, &exe) { let _ = std::fs::rename(&antigo, &exe); return Err(f!("Não deu para trocar o programa: {x}", "Couldn't replace the program: {x}")); }
        for _ in 0..10 { if !antigo.exists() || std::fs::remove_file(&antigo).is_ok() { break; } std::thread::sleep(Duration::from_millis(100)); }
    }
    passo(v, 0.74, "Guardando as suas escolhas");
    // Quem já usava de outra pasta continua com os mesmos ajustes, notas e tarefas; os originais ficam lá.
    if let Some(de) = antes.as_deref().and_then(Path::parent).filter(|d| !igual(d, &l.pasta)) && !tem_dados(&l.pasta) { trazer(de, &l.pasta).map_err(|x| f!("Não deu para trazer os seus ajustes: {x}", "Couldn't bring your settings: {x}"))?; }
    let cfg = l.pasta.join("prisma.cfg");
    let mut c = Config::ler_de(&cfg);
    c.mudar(Op::Formato, e.formato);
    c.mudar(Op::Tema, e.tema);
    c.mudar(Op::Idioma, e.idioma);
    c.salvar_em(&cfg).map_err(|x| f!("Não deu para guardar os ajustes: {x}", "Couldn't save the settings: {x}"))?;
    passo(v, 0.84, "Criando os atalhos");
    for (sim, onde) in [(e.menu, &l.menu), (e.inicia, &l.inicio)] {
        if sim { (if onde == &l.inicio && !l.teste { inicio::ligar(&exe) } else { config::criar_atalho(&exe, onde, "") }).map_err(|x| f!("Não deu para criar o atalho: {}", "Couldn't create the shortcut: {}", x.message()))?; } else { let _ = std::fs::remove_file(onde); }
    }
    passo(v, 0.93, "Registrando no Windows");
    if !e.inicia && !l.teste { inicio::tirar_tarefa(None); }
    let k = &l.chave;
    let tirar = format!("\"{}\" --desinstalar", exe.display());
    let ok = [("DisplayName", "Prisma"), ("DisplayVersion", atualizar::ATUAL), ("Publisher", "cleyziz1"), ("InstallLocation", &l.pasta.to_string_lossy()), ("DisplayIcon", &exe.to_string_lossy()),
        ("UninstallString", &tirar), ("URLInfoAbout", "https://github.com/cleyziz1/prisma")].iter().all(|(n, t)| gravar_texto(k, n, t));
    if !ok { return Err(tr("Não deu para registrar o Prisma no Windows").into()); }
    gravar_numero(k, "NoModify", 1);
    gravar_numero(k, "NoRepair", 1);
    gravar_numero(k, "EstimatedSize", std::fs::metadata(&exe).map_or(0, |m| (m.len() / 1024) as u32));
    passo(v, 0.985, "Tudo no lugar");
    Ok(())
}
fn trazer(de: &Path, para: &Path) -> std::io::Result<()> {
    for n in PESSOAIS { if de.join(n).is_file() { std::fs::copy(de.join(n), para.join(n))?; } }
    if de.join(NOTAS).is_dir() { copiar_pasta(&de.join(NOTAS), &para.join(NOTAS))?; }
    Ok(())
}

/// Depois de se atualizar sozinho, a versão mostrada em Aplicativos instalados acompanha.
pub fn anotar_versao(exe: &Path) {
    let l = Lugares::achar();
    if igual(&l.exe(), exe) && ler_texto(&l.chave, "DisplayVersion").is_some_and(|v| v != atualizar::ATUAL) { gravar_texto(&l.chave, "DisplayVersion", atualizar::ATUAL); }
}

/// Fecha o Prisma aberto a partir deste mesmo arquivo. Se ele não responder, é encerrado: o vigia devolve a barra.
fn fechar_este(eu: &Path) -> std::result::Result<(), &'static str> {
    if fechar_aberto().is_ok() { return Ok(()); }
    const NAO: &str = "O Prisma está aberto e não fechou. Reinicie o PC e tente de novo";
    unsafe {
        let Some(h) = FindWindowW(w!("PrismaBarra"), None).ok().filter(|h| !h.is_invalid()) else { return Ok(()) };
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let p = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, false, pid).map_err(|_| NAO)?;
        // Outro Prisma pode ter aberto nesse meio-tempo.
        let foi = igual(Path::new(&sistema::identificar(pid).exe), eu) && TerminateProcess(p, 0).is_ok() && WaitForSingleObject(p, 5_000) == WAIT_OBJECT_0;
        let _ = CloseHandle(p);
        if foi { Ok(()) } else { Err(NAO) }
    }
}
/// Um programa aberto não se apaga, mas pode mudar de lugar, só que sem trocar de disco.
fn tirar_programa(eu: &Path, destinos: &[PathBuf]) -> std::io::Result<()> {
    let mut r = Err(std::io::ErrorKind::NotFound.into());
    for d in destinos { r = std::fs::rename(eu, d.join(format!("{REMOVIDO}{}.exe", std::process::id()))); if r.is_ok() { break; } }
    r
}

/// Remove o Prisma que está em `eu`: o instalado ou o que é usado sem instalar, em qualquer pasta.
pub fn remover(l: &Lugares, eu: &Path, guardar: bool, v: &Vista) -> std::result::Result<(), String> {
    let instalado = igual(eu, &l.exe());
    let pasta = eu.parent().ok_or("Não achei o programa")?;
    if !l.teste && aberto_em().is_some_and(|a| igual(&a, eu)) { passo(v, 0.1, "Devolvendo a barra do Windows"); fechar_este(eu)?; }
    if !l.teste && std::fs::read_to_string(pasta.join("prisma-dados.txt")).is_ok_and(|t| t.lines().any(|x| x == "nativa_recolhida=1")) { sistema::recolher_nativa(false); }
    passo(v, 0.35, "Tirando os atalhos");
    for a in [&l.menu, &l.inicio] { if alvo(a).is_some_and(|x| igual(&x, eu)) { let _ = std::fs::remove_file(a); } }
    if !l.teste { inicio::tirar_tarefa(Some(eu)); }
    passo(v, 0.55, if guardar { "Guardando os seus ajustes e notas" } else { "Apagando os ajustes e as notas" });
    if !guardar {
        for n in PESSOAIS { let _ = std::fs::remove_file(pasta.join(n)); }
        // Com o arquivo renomeado, como "prisma (1).exe", os ajustes acompanham o nome dele.
        let _ = std::fs::remove_file(eu.with_extension("cfg"));
        if pasta.join(NOTAS).is_dir() { std::fs::remove_dir_all(pasta.join(NOTAS)).map_err(|x| f!("Não deu para apagar as notas: {x}", "Couldn't delete the notes: {x}"))?; }
    }
    for x in atualizar::antigos(eu).into_iter().chain([eu.with_extension("novo")]) { let _ = std::fs::remove_file(x); }
    passo(v, 0.8, "Tirando o programa");
    limpar_removidos();
    // A pasta temporária pode estar em outro disco; as seguintes ficam no mesmo do programa.
    let mut destinos = vec![std::env::temp_dir(), PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Temp")];
    destinos.extend(pasta.parent().map(Path::to_path_buf));
    tirar_programa(eu, &destinos).map_err(|x| f!("Não deu para tirar o programa: {x}", "Couldn't remove the program: {x}"))?;
    if instalado {
        // Só apaga a pasta se ela ficou vazia. Sem instalar, a pasta é da pessoa e fica.
        let _ = std::fs::remove_dir(pasta);
        unsafe { let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(l.chave.as_str())); }
    }
    passo(v, 0.985, "Pronto");
    Ok(())
}
fn limpar_removidos() {
    for e in std::fs::read_dir(std::env::temp_dir()).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        if n.strip_prefix(REMOVIDO).and_then(|r| r.strip_suffix(".exe")).is_some_and(|r| r.parse::<u32>().is_ok()) { let _ = std::fs::remove_file(e.path()); }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn instala_na_pasta_pedida() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
        let d = std::env::temp_dir().join(format!("prisma-inst-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let l = Lugares { pasta: d.join("Prisma"), menu: d.join("menu.lnk"), inicio: d.join("inicio.lnk"), chave: format!(r"Software\Prisma-teste-{}", std::process::id()), teste: true };
        assert!(l.instalada().is_none());
        // Ajustes que já estavam na pasta continuam.
        std::fs::create_dir_all(&l.pasta).unwrap();
        std::fs::write(l.pasta.join("prisma.cfg"), "onda=3\ntema=5\n").unwrap();
        let v = Vista::default();
        instalar(&l, Escolha { formato: 2, tema: 10, inicia: false, menu: true, guardar: true, idioma: 0 }, &v).unwrap();
        let eu = std::fs::read(std::env::current_exe().unwrap()).unwrap();
        assert!(std::fs::read(l.exe()).unwrap() == eu);
        assert!(!l.exe().with_extension("novo").exists() && !l.exe().with_extension("antigo").exists());
        let c = Config::ler_de(&l.pasta.join("prisma.cfg"));
        assert_eq!((c.op(Op::Formato), c.op(Op::Tema), c.op(Op::Onda)), (2, 10, 3));
        assert!(igual(&alvo(&l.menu).unwrap(), &l.exe()) && !l.inicio.exists());
        assert_eq!(l.instalada().as_deref(), Some(atualizar::ATUAL));
        // Instalar de novo troca o programa e respeita a escolha nova.
        instalar(&l, Escolha { formato: 1, tema: 0, inicia: true, menu: false, guardar: true, idioma: 0 }, &v).unwrap();
        assert!(l.inicio.exists() && !l.menu.exists());
        // Um Prisma usado sem instalar sai sozinho: o instalado, o registro e os arquivos da pessoa ficam.
        let solto = d.join("Downloads");
        std::fs::create_dir_all(solto.join(NOTAS)).unwrap();
        for n in ["prisma (1).exe", "prisma (1).cfg", "prisma-dados.txt", "foto.jpg"] { std::fs::write(solto.join(n), "x").unwrap(); }
        remover(&l, &solto.join("prisma (1).exe"), false, &v).unwrap();
        assert_eq!(std::fs::read_dir(&solto).unwrap().map(|e| e.unwrap().file_name()).collect::<Vec<_>>(), ["foto.jpg"]);
        assert!(l.exe().exists() && l.inicio.exists() && l.instalada().as_deref() == Some(atualizar::ATUAL));
        // Se a primeira pasta não serve, o programa vai para a seguinte.
        std::fs::write(d.join("a.exe"), "x").unwrap();
        tirar_programa(&d.join("a.exe"), &[d.join("nao-existe"), solto.clone()]).unwrap();
        assert!(!d.join("a.exe").exists() && std::fs::read_dir(&solto).unwrap().count() == 2);
        // O instalado sai por inteiro, com atalho e registro; guardando, só os ajustes ficam.
        remover(&l, &l.exe(), true, &v).unwrap();
        assert!(!l.inicio.exists() && l.instalada().is_none() && l.pasta.join("prisma.cfg").exists() && ler_texto(&l.chave, "DisplayName").is_none());
        unsafe { let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(l.chave.as_str())); }
        std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn traz_os_dados() {
        let d = std::env::temp_dir().join(format!("prisma-traz-{}", std::process::id()));
        let (a, b) = (d.join("a"), d.join("b"));
        std::fs::create_dir_all(a.join(NOTAS).join("Ideias")).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(a.join("prisma-dados.txt"), "x=1").unwrap();
        std::fs::write(a.join("outro.txt"), "não é do Prisma").unwrap();
        std::fs::write(a.join(NOTAS).join("Ideias").join("n.txt"), "oi").unwrap();
        assert!(tem_dados(&a) && !tem_dados(&b));
        trazer(&a, &b).unwrap();
        assert!(tem_dados(&b) && !b.join("outro.txt").exists());
        assert_eq!(std::fs::read_to_string(b.join(NOTAS).join("Ideias").join("n.txt")).unwrap(), "oi");
        std::fs::remove_dir_all(d).unwrap();
    }
}
