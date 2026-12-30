//! O ícone de um programa, mesmo quando ele não está dentro do .exe: aí o Windows só tem um desenho
//! genérico para dar, e o certo está no atalho, em um .ico ao lado do programa ou na própria janela.
use crate::desenho::Imagem;
use crate::{nitidez, sistema};
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, Interface, PCWSTR};

/// O ícone e se ele é mesmo o do programa; `false` pede outra tentativa mais tarde.
pub fn achar(caminho: &str) -> (Option<Imagem>, bool) {
    let loja = caminho.strip_prefix(r"shell:AppsFolder\");
    if !eh_exe(caminho) || tem_icone(caminho) {
        let i = sistema::icone(caminho);
        // Um app da loja sem ícone na lista ainda pode ter o do arquivo ou o da janela.
        if i.is_some() || loja.is_none() { let certo = i.is_some(); return (i, certo); }
    } else if let Some(i) = do_atalho(caminho).or_else(|| da_pasta(caminho)) { return (Some(nitidez::aparar(i)), true); }
    let janelas: Vec<_> = sistema::Janelas::default().listar().into_iter().filter(|(_, p)| loja.map_or_else(|| p.exe.eq_ignore_ascii_case(caminho), |l| p.chave == l)).collect();
    if let Some(i) = janelas.iter().find_map(|(h, _)| da_janela(*h)) { return (Some(nitidez::aparar(i)), true); }
    if loja.is_some() && let Some((_, p)) = janelas.first() && tem_icone(&p.exe) { let i = sistema::icone(&p.exe); let certo = i.is_some(); return (i, certo); }
    (sistema::icone(caminho), false)
}

fn eh_exe(c: &str) -> bool { !c.starts_with("shell:") && Path::new(c).extension().is_some_and(|x| x.eq_ignore_ascii_case("exe")) }
fn tem_icone(exe: &str) -> bool { unsafe { ExtractIconExW(&HSTRING::from(exe), -1, None, None, 0) > 0 } }

/// Lê um ícone de um .ico, .exe ou .dll, no tamanho mais perto do que a barra usa.
fn extrair(arquivo: &str, qual: i32) -> Option<Imagem> {
    unsafe {
        let mut h = HICON::default();
        if SHDefExtractIconW(&HSTRING::from(arquivo), qual, 0, Some(&mut h), None, 64) != S_OK || h.is_invalid() { return None; }
        let i = crate::bandeja::imagem_do_icone(h.0 as isize);
        let _ = DestroyIcon(h);
        i.filter(visivel)
    }
}
fn visivel(i: &Imagem) -> bool { i.px.iter().skip(3).step_by(4).any(|a| *a > 24) }

/// O atalho do Menu Iniciar ou da Área de Trabalho que abre este programa diz qual é o ícone.
fn do_atalho(exe: &str) -> Option<Imagem> {
    let v = |k| std::env::var(k).unwrap_or_default();
    let (eu, todos, casa, publico) = (v("APPDATA"), v("ProgramData"), v("USERPROFILE"), v("PUBLIC"));
    let mut fila: Vec<(PathBuf, u8)> = vec![
        (format!(r"{eu}\Microsoft\Windows\Start Menu").into(), 0), (format!(r"{todos}\Microsoft\Windows\Start Menu").into(), 0),
        (format!(r"{eu}\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar").into(), 4), (format!(r"{casa}\Desktop").into(), 4), (format!(r"{publico}\Desktop").into(), 4),
    ];
    while let Some((pasta, fundo)) = fila.pop() {
        for e in std::fs::read_dir(pasta).into_iter().flatten().flatten() {
            let p = e.path();
            if e.file_type().is_ok_and(|t| t.is_dir()) { if fundo < 4 { fila.push((p, fundo + 1)); } continue; }
            if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")) && let Some((arq, n)) = icone_do_atalho(&p, exe) && let Some(i) = extrair(&arq, n) { return Some(i); }
        }
    }
    None
}
fn icone_do_atalho(lnk: &Path, exe: &str) -> Option<(String, i32)> {
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(lnk.as_os_str()), STGM_READ).ok()?;
        let mut b = [0u16; 1024];
        l.GetPath(&mut b, std::ptr::null_mut(), 0).ok()?;
        if !sistema::texto(&b).eq_ignore_ascii_case(exe) { return None; }
        let (mut b, mut n) = ([0u16; 1024], 0);
        l.GetIconLocation(&mut b, &mut n).ok()?;
        let mut s = [0u16; 1024];
        let k = windows::Win32::System::Environment::ExpandEnvironmentStringsW(PCWSTR(b.as_ptr()), Some(&mut s));
        let arq = if k > 0 { sistema::texto(&s) } else { sistema::texto(&b) };
        (!arq.is_empty() && !arq.eq_ignore_ascii_case(exe)).then_some((arq, n))
    }
}

/// Um .ico ao lado do programa. Só vale o que tem nome de ícone de programa, ou o único que houver.
fn da_pasta(exe: &str) -> Option<Imagem> {
    let p = Path::new(exe);
    let nome = p.file_stem()?.to_string_lossy().to_lowercase();
    let raiz = p.parent()?;
    ["", "assets", "resources", "icons"].iter().find_map(|s| {
        let v: Vec<(String, PathBuf)> = std::fs::read_dir(raiz.join(s)).into_iter().flatten().flatten().map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("ico"))).map(|p| (p.file_stem().unwrap_or_default().to_string_lossy().to_lowercase(), p)).collect();
        extrair(&v.get(escolher(&nome, &v.iter().map(|x| x.0.as_str()).collect::<Vec<_>>())?)?.1.to_string_lossy(), 0)
    })
}
fn escolher(programa: &str, nomes: &[&str]) -> Option<usize> {
    [programa, "appicon", "app", "icon", "logo", "icone"].iter().find_map(|q| nomes.iter().position(|n| n == q)).or((nomes.len() == 1 && !nomes[0].contains("unins")).then_some(0))
}

/// O ícone que a janela mostra na barra do Windows, do maior para o menor.
fn da_janela(h: HWND) -> Option<Imagem> {
    unsafe {
        let pede = |k: u32| { let mut r = 0usize; SendMessageTimeoutW(h, WM_GETICON, WPARAM(k as usize), LPARAM(0), SMTO_ABORTIFHUNG, 200, Some(&mut r)); r as isize };
        let da_classe = |k| GetClassLongPtrW(h, k) as isize;
        [pede(ICON_BIG), da_classe(GCLP_HICON), pede(ICON_SMALL2), pede(ICON_SMALL), da_classe(GCLP_HICONSM)].into_iter().filter(|i| *i != 0).find_map(|i| crate::bandeja::imagem_do_icone(i).filter(visivel))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn escolhe_o_ico_da_pasta() {
        assert_eq!(escolher("versailles", &["outro", "appicon"]), Some(1));
        assert_eq!(escolher("lume", &["appicon", "lume"]), Some(1));
        assert_eq!(escolher("x", &["qualquer"]), Some(0));
        assert_eq!(escolher("x", &["a", "b"]), None);
        assert_eq!(escolher("x", &["unins000"]), None);
    }
    /// Um programa sem ícone no arquivo e com um .ico ao lado: vale o .ico, e não o desenho genérico.
    #[test]
    fn programa_sem_icone_no_arquivo() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
        let d = std::env::temp_dir().join(format!("prisma-icone-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let exe = d.join("sem-icone.exe");
        std::fs::write(&exe, b"MZ").unwrap();
        let exe = exe.to_string_lossy().into_owned();
        assert!(!achar(&exe).1);
        // Um .ico de 32 pontos todo vermelho.
        let mut b: Vec<u8> = [0u16, 1, 1].iter().flat_map(|x| x.to_le_bytes()).collect();
        let n = 40 + 32 * 32 * 4 + 32 * 4;
        b.extend([32, 32, 0, 0, 1, 0, 32, 0]);
        for x in [n as u32, 22, 40, 32, 64, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { b.extend(x.to_le_bytes()); }
        b.extend([0, 0, 255, 255].repeat(32 * 32));
        b.extend([0; 32 * 4]);
        std::fs::write(d.join("sem-icone.ico"), b).unwrap();
        let (i, certo) = achar(&exe);
        let i = i.unwrap();
        let m = ((i.h / 2 * i.w + i.w / 2) * 4) as usize;
        assert!(certo && i.px[m] < 5 && i.px[m + 1] < 5 && i.px[m + 2] > 250 && i.px[m + 3] > 250, "{:?}", &i.px[m..m + 4]);
        let _ = std::fs::remove_dir_all(d);
    }
    /// Só mostra, neste computador, de onde vem o ícone de cada programa: PRISMA_ICONES=lista.txt e a pasta de saída.
    #[test]
    #[ignore]
    fn os_daqui() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
        let sai = std::env::var("PRISMA_SAIDA").unwrap();
        for (k, c) in std::fs::read_to_string(std::env::var("PRISMA_ICONES").unwrap()).unwrap().lines().enumerate() {
            let t = std::time::Instant::now();
            let (i, certo) = achar(c);
            println!("ICONE {k} certo={certo} {:?} {} ms {c}", i.as_ref().map(|i| (i.w, i.h)), t.elapsed().as_millis());
            if let Some(i) = i { std::fs::write(format!("{sai}/{k}.bin"), [&i.w.to_le_bytes()[..], &i.h.to_le_bytes(), &i.px].concat()).unwrap(); }
        }
    }
}
