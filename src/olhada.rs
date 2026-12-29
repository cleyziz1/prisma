//! Uma olhada no arquivo selecionado no Explorador ou na área de trabalho, com a tecla espaço.
use super::*;
use std::path::Path;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::*;
use windows::core::Interface;

pub struct Olhada { pub caminho: String, pub nome: String, pub info: String, pub imagem: Option<Imagem>, pub icone: bool, pub texto: Vec<String> }

/// O item selecionado na janela da frente, se o teclado está mesmo na lista de arquivos.
fn escolhido(h: HWND) -> Option<String> {
    unsafe {
        let mut g = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        GetGUIThreadInfo(GetWindowThreadProcessId(h, None), &mut g).ok()?;
        // Renomear, a busca e o endereço usam outras janelas: ali o espaço é só um espaço.
        if !matches!(sistema::classe(g.hwndFocus).as_str(), "DirectUIHWND" | "SysListView32") { return None; }
        selecionado(h)
    }
}
fn selecionado(h: HWND) -> Option<String> {
    unsafe {
        let todas: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL).ok()?;
        let vista = |d: &IDispatch| -> Option<(HWND, IFolderView2)> {
            let b: IShellBrowser = d.cast::<windows::Win32::System::Com::IServiceProvider>().ok()?.QueryService(&SID_STopLevelBrowser).ok()?;
            Some((b.GetWindow().ok()?, b.QueryActiveShellView().ok()?.cast().ok()?))
        };
        let v = if matches!(sistema::classe(h).as_str(), "Progman" | "WorkerW") {
            let mut n = 0;
            let d = todas.FindWindowSW(&VARIANT::from(0i32), &VARIANT::default(), SWC_DESKTOP, &mut n, SWFO_NEEDDISPATCH).ok()?;
            vista(&d)?.1
        } else {
            // Cada aba é uma vista; a de cima é a que está aberta.
            let aba = FindWindowExW(Some(h), None, w!("ShellTabWindowClass"), None).unwrap_or(h);
            (0..todas.Count().ok()?).filter_map(|i| vista(&todas.Item(&VARIANT::from(i)).ok()?)).find(|x| x.0 == aba || x.0 == h)?.1
        };
        let sel = v.GetSelection(false).ok()?;
        if sel.GetCount().ok()? == 0 { return None; }
        let p = sel.GetItemAt(0).ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        s
    }
}
/// As primeiras linhas, se o arquivo for mesmo de texto.
fn linhas(p: &Path) -> Vec<String> {
    use std::io::Read;
    let mut b = vec![];
    if std::fs::File::open(p).and_then(|f| f.take(24_000).read_to_end(&mut b)).is_err() || b.is_empty() || b.contains(&0) { return vec![]; }
    let b = b.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&b);
    let s = match std::str::from_utf8(b) {
        Ok(s) => s.to_string(),
        // A leitura pode ter parado no meio de uma letra.
        Err(e) if e.error_len().is_none() && b.len() > 23_000 => String::from_utf8_lossy(&b[..e.valid_up_to()]).into_owned(),
        // Texto antigo do Windows; muitos bytes de controle dizem que não é texto.
        Err(_) if b.iter().filter(|c| **c < 32 && !matches!(c, 9 | 10 | 13)).count() * 100 < b.len() => b.iter().map(|c| *c as char).collect(),
        Err(_) => return vec![],
    };
    s.lines().take(60).map(|l| l.replace('\t', "    ").chars().filter(|c| !c.is_control()).take(180).collect()).collect()
}
pub fn olhar(caminho: String) -> Option<Olhada> {
    let p = Path::new(&caminho);
    let m = std::fs::metadata(p).ok()?;
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let quando = m.modified().ok().and_then(|t| t.elapsed().ok()).map(|d| match d.as_secs() / 86_400 { 0 => tr(" · mudou hoje").into(), 1 => tr(" · mudou ontem").into(), n if n < 60 => f!(" · mudou há {n} dias", " · changed {n} days ago"), n if n < 730 => f!(" · mudou há {} meses", " · changed {} months ago", n / 30), n => f!(" · mudou há {} anos", " · changed {} years ago", n / 365) }).unwrap_or_default();
    let info = if m.is_dir() { let n = std::fs::read_dir(p).map_or(0, |d| d.take(10_000).count()); f!("Pasta com {n} ite{}{quando}", "Folder with {n} item{}{quando}", match (ingles(), n == 1) { (true, true) => "", (true, false) => "s", (false, true) => "m", _ => "ns" }) } else { format!("{}{}{quando}", if ext.is_empty() { String::new() } else { format!("{} · ", ext.to_uppercase()) }, widgets::tamanho(m.len() as f64)) };
    // Só na nuvem: ler o conteúdo baixaria o arquivo.
    use std::os::windows::fs::MetadataExt;
    let longe = m.file_attributes() & 0x0040_0000 != 0;
    let figura = matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "heic" | "avif" | "ico" | "tif" | "tiff" | "mp4" | "mkv" | "mov" | "avi" | "webm" | "wmv" | "pdf" | "psd");
    let texto = if m.is_dir() || longe || figura { vec![] } else { linhas(p) };
    let imagem = if texto.is_empty() && !m.is_dir() { sistema::miniatura(&caminho, 900) } else { None };
    let icone = imagem.is_none() && texto.is_empty();
    let imagem = imagem.or_else(|| if icone { sistema::icone(&caminho) } else { None });
    Some(Olhada { nome: p.file_name().map_or(caminho.clone(), |n| n.to_string_lossy().into_owned()), info, imagem, icone, texto, caminho })
}
/// Chamada pelo espaço. Tudo fora da linha de execução da barra: o Explorador pode demorar.
pub fn pedir() {
    std::thread::spawn(|| unsafe {
        let h = GetForegroundWindow();
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let c = std::env::var("PRISMA_TESTE_OLHADA").ok().or_else(|| escolhido(h));
        if let Some(o) = c.and_then(olhar) && GetForegroundWindow() == h { correio::enviar(correio::Carta::Olhada(Box::new(o))); }
        CoUninitialize();
    });
}

impl App {
    pub fn chegou_olhada(&mut self, o: Olhada) {
        self.olhada_img = o.imagem.as_ref().and_then(|i| self.tela.bitmap(i).map(|b| (b, i.w as f32, i.h as f32)));
        self.olhada = Some(o);
        self.onde = Onde::Centro;
        self.abrir_painel(Tipo::Cartao(cartoes::Cartao::Olhada), self.sw as f32 / self.esc / 2.0);
        sistema::frente(self.sup.hwnd);
    }
    pub fn abrir_olhada(&mut self) { if let Some(o) = &self.olhada { let c = o.caminho.clone(); self.fechar_painel(); sistema::abrir(&c); } }
    pub fn c_olhada(&mut self, t: &Tela, r: R) {
        let Some(o) = &self.olhada else { return };
        t.texto(&o.nome, R::new(r.x, r.y - 4.0, r.w - 110.0, 24.0), Fonte::Forte, 15.0, Lado::Esq, BRANCO);
        t.texto(&o.info, R::new(r.x, r.y + 18.0, r.w - 110.0, 18.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
        let a = R::new(r.x, r.y + 46.0, r.w, r.h - 46.0);
        t.recortar(a, 14.0);
        t.caixa(a, 0.0, cor(0, 0.22));
        if !o.texto.is_empty() {
            for (i, l) in o.texto.iter().take(((a.h - 20.0) / 17.0) as usize).enumerate() { t.texto(l, R::new(a.x + 14.0, a.y + 10.0 + 17.0 * i as f32, a.w - 28.0, 17.0), Fonte::Normal, 12.0, Lado::Esq, BRANCO); }
        } else if let Some((b, w, h)) = &self.olhada_img {
            let k = if o.icone { 96.0 / w.max(*h) } else { ((a.w - 16.0) / w).min((a.h - 16.0) / h).min(1.0 / t.escala_atual()) };
            t.imagem(b, R::new(a.x + (a.w - w * k) / 2.0, a.y + (a.h - h * k) / 2.0, w * k, h * k));
        }
        t.soltar();
        self.faz(t, R::new(r.x + r.w - 98.0, r.y, 98.0, 32.0), "Abrir", true, "olhada_abre", 0);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    /// Abre uma janela do Explorador por um instante, então só roda quando chamado pelo nome.
    #[test]
    #[ignore]
    fn acha_o_selecionado() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let abertas = || { let (mut v, mut h) = (vec![], None); while let Ok(x) = FindWindowExW(None, h, w!("CabinetWClass"), None) { v.push(x); h = Some(x); } v };
            let antes = abertas();
            use std::os::windows::process::CommandExt;
            std::process::Command::new("explorer.exe").raw_arg(r#"/select,"C:\Windows\System32\drivers\etc\hosts""#).spawn().unwrap();
            let (mut achou, mut nossa) = (None, None);
            for _ in 0..40 {
                std::thread::sleep(Duration::from_millis(200));
                nossa = abertas().into_iter().find(|h| !antes.contains(h));
                if let Some(h) = nossa && let Some(s) = selecionado(h) { achou = Some((s, escolhido(h))); break; }
            }
            if let Some(h) = nossa { let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)); }
            println!("{achou:?}");
            let (s, foco) = achou.expect("nada selecionado");
            assert!(s.ends_with(r"etc\hosts") && foco.is_none_or(|f| f == s));
        }
    }
    #[test]
    fn le_o_comeco() {
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
        let p = std::env::temp_dir().join("prisma-teste-olhada.txt");
        let v = |b: &[u8]| { std::fs::write(&p, b).unwrap(); linhas(&p) };
        assert_eq!(v("\u{FEFF}olá\n\tfim".as_bytes()), ["olá", "    fim"]);
        assert_eq!(v(b"ol\xE1"), ["olá"]);
        assert!(v(b"MZ\0\0").is_empty() && v(b"").is_empty());
        assert_eq!(v("é".repeat(12_001).as_bytes()).len(), 1);
        let o = olhar(p.to_string_lossy().into_owned()).unwrap();
        assert!(o.info.starts_with("TXT · ") && o.info.ends_with("mudou hoje") && o.texto.len() == 1);
        let d = olhar(r"C:\Windows".into()).unwrap();
        assert!(d.info.starts_with("Pasta com ") && d.icone && d.imagem.is_some());
        assert!(olhar(r"C:\nao existe".into()).is_none());
        let _ = std::fs::remove_file(p);
    }
}
