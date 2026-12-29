//! Prateleira: arquivos soltos na barra ficam à mão até você arrastá-los para outro lugar. Só o caminho
//! é guardado; os arquivos não saem de onde estão, e o que se leva daqui é sempre uma cópia.
use super::*;
use windows::Win32::System::Ole::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::core::HSTRING;

pub const WM_LEVAR: u32 = WM_APP + 12;
const MAX: usize = 40;
const ITEM: f32 = 50.0;
static MAOS: Mutex<Vec<String>> = Mutex::new(vec![]);

/// Os repetidos sobem; os mais antigos saem quando passa do limite.
fn juntar(v: &mut Vec<String>, novos: Vec<String>) {
    v.retain(|x| !novos.iter().any(|n| n.eq_ignore_ascii_case(x)));
    for n in novos.into_iter().rev() { v.insert(0, n); }
    v.truncate(MAX);
}
fn plural(n: usize) -> String { if n == 1 { "1 item".into() } else { f!("{n} itens", "{n} items") } }

/// Leva os arquivos presos ao mouse. O Windows assume até você soltar: roda fora do estado da barra,
/// para ela continuar respondendo.
pub fn levar(h: HWND) {
    let v = std::mem::take(&mut *MAOS.lock().unwrap());
    if let Some(d) = pacote(&v) { unsafe { let _ = SHDoDragDrop(Some(h), &d, None, DROPEFFECT_COPY | DROPEFFECT_LINK); } }
}
/// Os arquivos do jeito que o Explorador os entrega a outros programas.
fn pacote(v: &[String]) -> Option<IDataObject> {
    unsafe {
        let ids: Vec<*mut ITEMIDLIST> = v.iter().map(|c| ILCreateFromPathW(&HSTRING::from(c.as_str()))).filter(|p| !p.is_null()).collect();
        if ids.is_empty() { return None; }
        let soltos: Vec<*const ITEMIDLIST> = ids.iter().map(|p| *p as _).collect();
        let d = SHCreateShellItemArrayFromIDLists(&soltos).and_then(|a| a.BindToHandler::<_, IDataObject>(None, &BHID_DataObject)).ok();
        for p in ids { ILFree(Some(p)); }
        d
    }
}

impl App {
    pub fn aceitar_soltos(&self) {
        let sim = self.cfg.op(Op::Soltar) == 1;
        for h in [self.barra.hwnd, self.sup.hwnd, self.ilha.sup.hwnd] { unsafe { DragAcceptFiles(h, sim); } }
    }
    fn na_prateleira(&self) -> Vec<String> { self.wd.p.s("prateleira").lines().map(|l| l.to_string()).collect() }
    fn por_prateleira(&mut self, v: &[String]) { self.wd.p.por("prateleira", v.join("\n")); self.ver_prateleira(); self.wd.resumo_limpo(); self.pedir_quadro(); }
    /// Relê a lista e anota quais arquivos ainda existem.
    pub fn ver_prateleira(&mut self) { self.wd.x.prat = self.na_prateleira().into_iter().map(|c| { let ha = std::path::Path::new(&c).exists(); (c, ha) }).collect(); }

    /// Arquivos soltos em uma janela do Prisma: sobre um programa, abre com ele; na lixeira, vai para ela.
    pub fn soltaram(&mut self, j: usize, d: HDROP) {
        let (mut p, mut v) = (POINT::default(), vec![]);
        unsafe {
            let _ = DragQueryPoint(d, &mut p);
            for i in 0..DragQueryFileW(d, u32::MAX, None).min(MAX as u32) {
                let mut b = vec![0u16; DragQueryFileW(d, i, None) as usize + 1];
                let n = DragQueryFileW(d, i, Some(&mut b)) as usize;
                if n > 0 { v.push(String::from_utf16_lossy(&b[..n])); }
            }
            DragFinish(d);
        }
        if v.is_empty() { return; }
        let e = self.esc_barra();
        let alvo = if j == 0 { self.alvo(0, (p.x - self.desvio_barra().0) as f32 / e, (p.y - self.desvio_barra().1) as f32 / e) } else { None };
        match alvo {
            Some(Acao::App(i)) if self.grupos.get(i).is_some_and(|g| std::path::Path::new(&g.abrir).is_file() && !g.chave.ends_with("\\explorer.exe")) => sistema::abrir_com(&self.grupos[i].abrir, &v),
            Some(Acao::Widget("lixeira")) => {
                std::thread::spawn(move || {
                    let n = v.iter().filter(|c| sistema::para_lixeira(std::path::Path::new(c))).count();
                    correio::enviar(correio::Carta::Recado("\u{E74D}", if n == 0 { tr("Nada foi para a Lixeira").into() } else { f!("{} na Lixeira", "{} to the Recycle Bin", plural(n)) }));
                });
            }
            _ => {
                let mut l = self.na_prateleira();
                juntar(&mut l, v);
                self.por_prateleira(&l);
                if self.cartao_aberto() != Some(cartoes::Cartao::Prateleira) {
                    let x = if self.cfg.widgets.contains(&"prateleira") { self.centro(&Acao::Widget("prateleira")) } else if j == 0 { (if self.lateral() > 0 { p.y } else { p.x }) as f32 / self.esc } else { self.meio_barra() };
                    self.abrir_painel(Tipo::Cartao(cartoes::Cartao::Prateleira), x);
                }
            }
        }
    }
    /// O mouse saiu do lugar com um item apertado: começa a levar. Devolve se começou.
    pub fn pegar_da_prateleira(&mut self, x: f32, y: f32) -> bool {
        let Some((1, Acao::Faz(cmd @ ("prat_abre" | "prat_tudo"), n))) = self.apertado else { return false };
        if (x - self.aperto.0).hypot(y - self.aperto.1) < 6.0 { return false; }
        let v = &self.wd.x.prat;
        let leva: Vec<String> = if cmd == "prat_tudo" { v.iter().filter(|c| c.1).map(|c| c.0.clone()).collect() } else { v.get(n as usize).filter(|c| c.1).map(|c| c.0.clone()).into_iter().collect() };
        self.apertado = None;
        if leva.is_empty() { return true; }
        *MAOS.lock().unwrap() = leva;
        unsafe { let _ = ReleaseCapture(); let _ = PostMessageW(Some(self.barra.hwnd), WM_LEVAR, WPARAM(0), LPARAM(0)); }
        true
    }
    pub fn fazer_prateleira(&mut self, cmd: &str, n: i32) {
        let mut l = self.na_prateleira();
        match cmd {
            "prat_abre" => if let Some((c, true)) = self.wd.x.prat.get(n as usize).cloned() { self.fechar_painel(); sistema::abrir(&c); },
            "prat_tira" => if (n as usize) < l.len() { l.remove(n as usize); self.por_prateleira(&l); },
            "prat_limpa" => self.por_prateleira(&[]),
            _ => self.recado_curto("\u{E7C2}", "Segure e arraste para onde quiser"),
        }
    }
    pub fn c_prateleira(&mut self, t: &Tela, r: R) {
        self.titulo(t, r, "Prateleira");
        let v = self.wd.x.prat.clone();
        if v.is_empty() {
            t.icone("\u{E8E5}", R::new(r.x, r.y + 96.0, r.w, 44.0), 32.0, REALCE);
            self.aviso(t, R::new(r.x, r.y + 152.0, r.w, 22.0), "Solte arquivos em cima da barra");
            self.aviso(t, R::new(r.x, r.y + 174.0, r.w, 22.0), "e arraste daqui para onde precisar.");
            return;
        }
        self.faz(t, R::new(r.x + r.w - 68.0, r.y - 1.0, 68.0, 26.0), "Limpar", false, "prat_limpa", 0);
        let area = R::new(r.x - 6.0, r.y + 36.0, r.w + 12.0, r.h - 84.0);
        self.wd.x.rola_prat = self.wd.x.rola_prat.clamp(0.0, (v.len() as f32 * ITEM - area.h).max(0.0));
        t.recortar(area, 14.0);
        for (i, (c, ha)) in v.iter().enumerate() {
            let q = R::new(area.x, area.y + ITEM * i as f32 - self.wd.x.rola_prat, area.w, ITEM - 4.0);
            if q.y + q.h < area.y || q.y > area.y + area.h { continue; }
            let (y0, y1) = (q.y.max(area.y), (q.y + q.h).min(area.y + area.h));
            self.botao(1, R::new(q.x, y0, q.w, (y1 - y0).max(0.0)), 13.0, CARTAO, cor(0xFFFFFF, 0.10), Acao::Faz("prat_abre", i as i32));
            let p = std::path::Path::new(c);
            let g = R::new(q.x + 10.0, q.y + 9.0, 28.0, 28.0);
            match if *ha { self.icone(&format!("arquivo {c}"), c) } else { None } { Some(ic) => t.icone_app(&ic, g), None => t.icone("\u{E8A5}", g, 18.0, SUAVE) }
            let nome = p.file_name().map_or(c.clone(), |n| n.to_string_lossy().into_owned());
            let onde = if *ha { p.parent().and_then(|p| p.file_name()).map_or(String::new(), |n| n.to_string_lossy().into_owned()) } else { tr("Não está mais lá").into() };
            t.texto(&nome, R::new(q.x + 48.0, q.y + 5.0, q.w - 90.0, 20.0), Fonte::Forte, 13.0, Lado::Esq, if *ha { BRANCO } else { SUAVE });
            t.texto(&onde, R::new(q.x + 48.0, q.y + 24.0, q.w - 90.0, 16.0), Fonte::Normal, 11.5, Lado::Esq, SUAVE);
            let b = R::new(q.x + q.w - 36.0, q.y + 9.0, 28.0, 28.0);
            if b.y >= area.y && b.y + b.h <= area.y + area.h { self.glifo(t, b, "\u{E711}", SUAVE, "prat_tira", i as i32); }
        }
        t.soltar();
        self.faz(t, R::new(r.x, r.y + r.h - 38.0, r.w, 38.0), &if v.len() == 1 { tr("Arraste daqui").into() } else { f!("Arraste daqui os {}", "Drag the {} from here", plural(v.len())) }, true, "prat_tudo", 0);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn leva_de_pastas_diferentes() {
        unsafe {
            let _ = OleInitialize(None);
            let v = [r"C:\Windows\win.ini", r"C:\Windows\System32\drivers\etc\hosts", r"C:\nao existe\x.txt"].map(String::from);
            let d = pacote(&v).unwrap();
            let f = FORMATETC { cfFormat: CF_HDROP.0, dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32, ..Default::default() };
            let mut m = d.GetData(&f).unwrap();
            assert_eq!(DragQueryFileW(HDROP(m.u.hGlobal.0), u32::MAX, None), 2);
            ReleaseStgMedium(&mut m);
        }
        assert!(pacote(&[]).is_none());
    }
    #[test]
    fn sem_repetir() {
        let mut v = vec!["C:\\a.txt".to_string(), "C:\\b.txt".into()];
        juntar(&mut v, vec!["C:\\c.txt".into(), "c:\\A.txt".into()]);
        assert_eq!(v, ["C:\\c.txt", "c:\\A.txt", "C:\\b.txt"]);
        juntar(&mut v, (0..60).map(|i| format!("{i}")).collect());
        assert_eq!((v.len(), v[0].as_str()), (MAX, "0"));
    }
}
