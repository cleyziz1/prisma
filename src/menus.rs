//! Barra de menus no topo, no estilo do Mac: o programa em uso, os menus dele e o relógio. Programas
//! com menu clássico do Windows mostram o próprio; os outros recebem comandos que valem para todos.
use super::*;

pub const ALTO: f32 = 28.0;
const MF_SEP: u32 = 0x800;
const GERAIS: [&str; 3] = ["Editar", "Exibir", "Janela"];

/// "&Abrir...\tCtrl+O" em nome e atalho.
fn partes(s: &str) -> (String, String) {
    let (n, a) = s.split_once('\t').unwrap_or((s, ""));
    (n.replace("&&", "\u{1}").replace('&', "").replace('\u{1}', "&").trim().into(), a.trim().into())
}
fn nome_em(m: HMENU, i: u32) -> String { let mut b = [0u16; 160]; let n = unsafe { GetMenuStringW(m, i, Some(&mut b), MF_BYPOSITION) }; String::from_utf16_lossy(&b[..n.max(0) as usize]) }

impl App {
    pub fn menus_ligados(&self) -> bool { self.cfg.op(Op::Menus) == 1 && !self.no_topo() && self.cfg.op(Op::Barra) != 3 }
    /// Quanto a barra de menus ocupa no topo.
    pub fn alto_menus(&self) -> f32 { if self.menus_ligados() { ALTO } else { 0.0 } }

    /// Troca os menus quando outro programa vem para a frente, e mostra ou esconde a barra.
    pub fn conferir_menus(&mut self) {
        let quer = self.menus_ligados() && self.livre;
        if quer != self.menus_na_tela {
            self.menus_na_tela = quer;
            unsafe { let _ = ShowWindow(self.menus.hwnd, if quer { SW_SHOWNA } else { SW_HIDE }); }
            if quer { self.menu_de = (0, String::new(), vec![]); }
        }
        if !quer { return; }
        let _ = self.menus.redimensionar(self.sw, (ALTO * self.esc).round() as i32);
        let h = self.foco;
        if self.menu_de.0 != h.0 as isize || self.menu_de.1.is_empty() {
            let nome = self.grupos.iter().find(|g| g.janelas.contains(&h)).map_or(tr("Área de trabalho").into(), |g| g.nome.clone());
            let m = unsafe { GetMenu(h) };
            let n = if m.is_invalid() { 0 } else { unsafe { GetMenuItemCount(Some(m)) } };
            let mut v: Vec<(String, isize)> = (0..n.clamp(0, 12)).filter_map(|i| { let s = unsafe { GetSubMenu(m, i) }; let nome = partes(&nome_em(m, i as u32)).0; (!s.is_invalid() && !nome.is_empty()).then_some((nome, s.0 as isize)) }).collect();
            if v.is_empty() { v = GERAIS.map(|n| (n.to_string(), 0)).to_vec(); }
            self.menu_de = (h.0 as isize, nome, v);
            self.pedir(5);
        }
        let hora = relogio();
        if self.menu_hora != hora { self.menu_hora = hora; self.pedir(5); }
    }
    pub fn desenhar_menus(&mut self) {
        let t = self.tela.clone();
        self.alvos[5].clear();
        let w = self.sw as f32 / self.esc;
        t.comecar(&self.menus, self.esc);
        let v = self.mica.clone();
        t.vidro(R::new(0.0, 0.0, w, ALTO), 0.0, v.as_ref(), self.cfg.fundo());
        let aberto = self.painel.as_ref().filter(|p| p.onde == Onde::Topo && p.fechando.is_none()).map(|p| p.centro);
        let hover = cor(0xFFFFFF, 0.13);
        let r = R::new(6.0, 2.0, 32.0, ALTO - 4.0);
        let e = self.botao(5, r, 8.0, VAZIA, hover, Acao::Launcher(0));
        for (dx, dy) in [(-5.5, -5.5), (0.5, -5.5), (-5.5, 0.5), (0.5, 0.5)] { t.caixa(R::new(r.x + r.w / 2.0 + dx * e, ALTO / 2.0 + dy * e, 5.0 * e, 5.0 * e), 1.4, REALCE); }
        // A ilha mora no meio do topo: os menus param antes dela.
        let fim = if self.cfg.ilha && self.cfg.op(Op::IlhaLugar) == 0 && self.cfg.ponto_ilha[0] == 0.5 { w / 2.0 - 110.0 } else { w - 260.0 };
        let mut x = 42.0;
        let (nome, menus) = (self.menu_de.1.clone(), self.menu_de.2.clone());
        for (i, (s, f)) in std::iter::once((nome, Fonte::Forte)).chain(menus.into_iter().map(|m| (if m.1 == 0 && ingles() { idioma::em_ingles(&m.0).into() } else { m.0 }, Fonte::Normal))).enumerate() {
            let l = t.medir(&s, f, 12.5, 220.0).0.ceil() + 20.0;
            if x + l > fim { break; }
            let r = R::new(x, 2.0, l, ALTO - 4.0);
            let marcado = aberto.is_some_and(|c| (c - (x + 134.0)).abs() < 1.0);
            self.botao(5, r, 8.0, if marcado { hover } else { VAZIA }, hover, Acao::MenuTopo(i, x as i32));
            t.texto(&s, R::new(x + 10.0, 0.0, l - 18.0, ALTO), f, 12.5, Lado::Esq, BRANCO);
            x += l;
        }
        let (hora, data) = relogio();
        let (a, b) = (t.medir(&data, Fonte::Normal, 12.5, 120.0).0.ceil(), t.medir(&hora, Fonte::Forte, 12.5, 90.0).0.ceil());
        let r = R::new(w - a - b - 34.0, 2.0, a + b + 26.0, ALTO - 4.0);
        self.botao(5, r, 8.0, VAZIA, hover, Acao::MenuTopo(99, (r.x + r.w / 2.0) as i32));
        t.texto(&data, R::new(r.x + 10.0, 0.0, a + 2.0, ALTO), Fonte::Normal, 12.5, Lado::Esq, SUAVE);
        t.texto(&hora, R::new(r.x + 16.0 + a, 0.0, b + 2.0, ALTO), Fonte::Forte, 12.5, Lado::Esq, BRANCO);
        t.terminar();
        self.menus.mostrar(0, 0, 1.0);
    }

    pub fn abrir_menu_topo(&mut self, i: usize, x: i32) {
        // A lista começa na mesma margem do nome clicado.
        let centro = x as f32 + 134.0;
        if self.painel.as_ref().is_some_and(|p| p.onde == Onde::Topo && p.centro == centro && p.fechando.is_none()) { return self.fechar_painel(); }
        if i == 99 { self.onde = Onde::Topo; return self.abrir_painel(Tipo::Cartao(cartoes::Cartao::Dia), x as f32); }
        let it = |icone, nome: &str, atalho: &'static str, acao| Item { icone, nome: tr(nome).into(), atalho: atalho.into(), acao };
        let h = self.foco.0 as isize;
        let k = self.grupos.iter().position(|g| g.janelas.contains(&self.foco));
        let menu = i.checked_sub(1).and_then(|n| self.menu_de.2.get(n)).cloned();
        let v = match (&menu, i) {
            (Some((_, m)), _) if *m != 0 => self.itens_do_menu(*m, i as i32 - 1),
            (_, 0) => {
                let mut v = vec![];
                if let Some(g) = k.map(|k| &self.grupos[k]) {
                    v.push(it("\u{E8A7}", "Nova janela", "", Acao::Abrir(g.abrir.clone())));
                    if std::path::Path::new(&g.abrir).is_file() { v.push(it("\u{E838}", "Abrir o local do arquivo", "", Acao::Mostrar(g.abrir.clone()))); }
                    v.push(it("\u{E921}", "Minimizar tudo dele", "", Acao::MinimizarJanelas(g.chave.clone())));
                    v.push(it("\u{E711}", "Fechar todas as janelas", "", Acao::FecharJanelas(g.chave.clone())));
                }
                v.extend([it("\u{E771}", "Personalizar o Prisma", "", Acao::Launcher(1)), it("\u{E713}", "Configurações do Windows", "", Acao::Abrir("ms-settings:".into()))]);
                v
            }
            (Some((n, _)), _) if n == GERAIS[0] => vec![it("\u{E7A7}", "Desfazer", "Ctrl+Z", Acao::Tecla("desfazer")), it("\u{E7A6}", "Refazer", "Ctrl+Y", Acao::Tecla("refazer")), it("\u{E8C6}", "Recortar", "Ctrl+X", Acao::Tecla("recortar")), it("\u{E8C8}", "Copiar", "Ctrl+C", Acao::Tecla("copiar")),
                it("\u{E77F}", "Colar", "Ctrl+V", Acao::Tecla("colar")), it("\u{E8B3}", "Selecionar tudo", "Ctrl+A", Acao::Tecla("tudo")), it("\u{E721}", "Localizar", "Ctrl+F", Acao::Tecla("achar"))],
            (Some((n, _)), _) if n == GERAIS[1] => vec![it("\u{E8A3}", "Aumentar", "Ctrl +", Acao::Tecla("mais")), it("\u{E71F}", "Diminuir", "Ctrl -", Acao::Tecla("menos")), it("\u{E9A6}", "Tamanho normal", "Ctrl+0", Acao::Tecla("normal")), it("\u{E740}", "Tela cheia", "F11", Acao::Tecla("cheia"))],
            (Some(_), _) if h != 0 => vec![it("\u{E921}", "Minimizar", "", Acao::JanelaPara(h, 0)), it("\u{E922}", "Maximizar ou restaurar", "", Acao::JanelaPara(h, 1)), it("\u{E90C}", "Metade esquerda", "", Acao::JanelaPara(h, 2)), it("\u{E90D}", "Metade direita", "", Acao::JanelaPara(h, 3)),
                it("\u{F5EF}", "Organizar todas", "Ctrl+Alt+T", Acao::Organizar), it("\u{E711}", "Fechar", "Alt+F4", Acao::JanelaPara(h, 4))],
            _ => return,
        };
        if v.is_empty() { return; }
        self.onde = Onde::Topo;
        self.abrir_painel(Tipo::Menu(v), centro);
    }
    /// Lê um menu do programa da frente. Antes ele é avisado, como no clique comum, para pôr os itens em dia.
    fn itens_do_menu(&self, m: isize, pos: i32) -> Vec<Item> {
        let (h, m) = (self.foco, HMENU(m as *mut _));
        let mut v = vec![];
        unsafe {
            SendMessageTimeoutW(h, WM_INITMENUPOPUP, WPARAM(m.0 as usize), LPARAM(pos.max(0) as isize), SMTO_ABORTIFHUNG, 120, None);
            for i in 0..GetMenuItemCount(Some(m)).clamp(0, 60) {
                let e = GetMenuState(m, i as u32, MF_BYPOSITION);
                let (nome, atalho) = partes(&nome_em(m, i as u32));
                if e == u32::MAX || nome.is_empty() { continue; }
                let sub = GetSubMenu(m, i);
                let (icone, acao) = if !sub.is_invalid() { ("\u{E76C}", Acao::MenuDentro(sub.0 as isize)) }
                    else if e & (MF_SEP | (MF_GRAYED | MF_DISABLED).0) != 0 { continue }
                    else { (if e & MF_CHECKED.0 != 0 { "\u{E73E}" } else { "" }, Acao::MenuItem(h.0 as isize, GetMenuItemID(m, i))) };
                v.push(Item { icone, nome, atalho: atalho.into(), acao });
            }
        }
        v.truncate(((self.sh as f32 / self.esc - self.altura_barra() - 60.0) / 34.0) as usize);
        v
    }
    pub fn abrir_menu_dentro(&mut self, m: isize) {
        let v = self.itens_do_menu(m, 0);
        let c = self.painel.as_ref().map_or(200.0, |p| p.centro);
        if v.is_empty() { return self.fechar_painel(); }
        self.onde = Onde::Topo;
        self.abrir_painel(Tipo::Menu(v), c);
    }
    pub fn item_do_menu(&mut self, h: isize, id: u32) {
        self.fechar_painel();
        let h = HWND(h as *mut _);
        sistema::frente(h);
        unsafe { let _ = PostMessageW(Some(h), WM_COMMAND, WPARAM(id as usize), LPARAM(0)); }
    }
    /// Aperta um atalho no programa em uso, só se ele tiver mesmo voltado à frente.
    pub fn apertar(&mut self, qual: &'static str) {
        self.fechar_painel();
        let h = self.foco.0 as isize;
        let k = match qual { "desfazer" => VK_Z, "refazer" => VK_Y, "recortar" => VK_X, "copiar" => VK_C, "colar" => VK_V, "tudo" => VK_A, "achar" => VK_F, "mais" => VK_ADD, "menos" => VK_SUBTRACT, "normal" => VK_0, _ => VK_F11 };
        sistema::frente(self.foco);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(160));
            if h == 0 || unsafe { GetAncestor(GetForegroundWindow(), GA_ROOTOWNER) }.0 as isize != h { return; }
            if k == VK_F11 { teclado::enviar(&[(k, false), (k, true)]); } else { teclado::enviar(&[(VK_CONTROL, false), (k, false), (k, true), (VK_CONTROL, true)]); }
        });
    }
    pub fn janela_para(&mut self, h: isize, n: u8) {
        self.fechar_painel();
        let h = HWND(h as *mut _);
        let a = self.area_livre();
        let meio = (a.right - a.left) / 2;
        unsafe {
            let _ = match n {
                0 => ShowWindowAsync(h, SW_MINIMIZE).ok(),
                1 => ShowWindowAsync(h, if IsZoomed(h).as_bool() { SW_RESTORE } else { SW_MAXIMIZE }).ok(),
                4 => PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)),
                _ => { let _ = ShowWindow(h, SW_RESTORE); SetWindowPos(h, None, if n == 2 { a.left } else { a.left + meio }, a.top, meio, a.bottom - a.top, SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS) }
            };
        }
    }
}

#[cfg(test)]
mod testes {
    #[test]
    fn nomes_dos_menus() {
        let p = |s| { let (a, b) = super::partes(s); format!("{a}|{b}") };
        assert_eq!([p("&Abrir...\tCtrl+O"), p("Pesquisar && trocar"), p("")], ["Abrir...|Ctrl+O", "Pesquisar & trocar|", "|"]);
    }
}
