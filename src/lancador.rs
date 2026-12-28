//! Launcher: aplicativos usados, com busca, e a aba de configurações do Prisma.
use super::*;
use apps::simples;

const W: f32 = 760.0;
const H: f32 = 548.0;
const COL: usize = 7;
const CEL: (f32, f32) = (103.0, 88.0);
const TOPO: f32 = 116.0; // onde começa a grade
const GRADE: f32 = 372.0; // altura visível dela
const LINHA_CFG: f32 = 54.0;
const NADA: Cor = cor(0, 0.0);
const LEVE: Cor = cor(0xFFFFFF, 0.10);
pub const CORES: [u32; 8] = [0x4CC2FF, 0x3B82F6, 0x8B7CF6, 0xF472B6, 0xF87171, 0xFB923C, 0xFACC15, 0x34D399];
pub const SECOES: [(&str, &str); 7] = [("\u{E90E}", "Barra de tarefas"), ("\u{E790}", "Tema"), ("\u{E8FC}", "Menu Iniciar"), ("\u{E768}", "Animações"), ("\u{E7C4}", "Alt + Tab"), ("\u{E771}", "Painéis"), ("\u{E713}", "Geral")];

pub struct Lancador {
    pub sup: Superficie, pub aberto: bool, mexia: bool, inicio: Instant, pub fechando: Option<Instant>, vidro: Option<Vidro>,
    /// 0 aplicativos, 1 configurações, 2 widgets e 3 a pesquisa, que tem janela própria.
    pub aba: usize, pub secao: usize, pub busca: String, pub sel: usize, confirmar: Option<(u8, Instant)>,
    /// Rolagem: aonde vai, onde está e a velocidade.
    pub rol: f32, rol_x: f32, rol_v: f32, pega: Option<Pega>,
    /// Aplicativos que você usa, do mais para o menos, e se a lista completa foi pedida.
    pub usados: Vec<apps::AppInst>, todos: bool,
    /// O que a pesquisa mostra e onde o mouse estava quando escolheu uma linha.
    pub itens: Vec<Achado>, pub rato: Option<(f32, f32)>,
}
/// Lista segurada com o mouse (ou o dedo), pela grade ou pela barrinha.
#[derive(Clone, Copy)]
struct Pega { y: f32, rol: f32, barra: bool, anda: bool, antes: (f32, Instant), vel: f32 }
impl Lancador {
    pub fn novo(sup: Superficie) -> Lancador {
        Lancador { sup, aberto: false, mexia: false, inicio: Instant::now(), fechando: None, vidro: None, aba: 0, secao: 0, busca: String::new(), sel: 0, confirmar: None, rol: 0.0, rol_x: 0.0, rol_v: 0.0, pega: None, usados: vec![], todos: false, itens: vec![], rato: None }
    }
}

#[derive(Clone)]
pub struct Achado { pub nome: String, pub caminho: String, pub chave: Option<String>, pub glifo: Option<&'static str>, pub tipo: &'static str }

/// Páginas das Configurações do Windows que a busca encontra: nome, outras palavras e endereço.
pub const AJUSTES: [(&str, &str, &str, &str); 24] = [
    ("Tela", "monitor resolucao hz brilho", "display", "\u{E7F4}"), ("Som", "audio volume microfone", "sound", "\u{E767}"), ("Notificações", "avisos", "notifications", "\u{EA8F}"),
    ("Energia e bateria", "suspender", "powersleep", "\u{E83F}"), ("Armazenamento", "disco espaco", "storagesense", "\u{EDA2}"), ("Bluetooth", "dispositivos fone", "bluetooth", "\u{E702}"),
    ("Mouse", "ponteiro", "mousetouchpad", "\u{E962}"), ("Teclado", "digitacao", "typing", "\u{E765}"), ("Wi-Fi", "rede internet", "network-wifi", "\u{E701}"), ("Rede e internet", "ethernet", "network-status", "\u{E774}"),
    ("VPN", "rede", "network-vpn", "\u{E705}"), ("Tela de fundo", "papel de parede", "personalization-background", "\u{E91B}"), ("Cores", "tema escuro claro", "colors", "\u{E790}"), ("Tela de bloqueio", "", "lockscreen", "\u{E72E}"),
    ("Aplicativos instalados", "desinstalar programas", "appsfeatures", "\u{E71D}"), ("Aplicativos padrão", "navegador", "defaultapps", "\u{E7AC}"), ("Inicialização", "abrir com o windows", "startupapps", "\u{E7E8}"),
    ("Data e hora", "relogio fuso", "dateandtime", "\u{E823}"), ("Idioma e região", "lingua", "regionlanguage", "\u{F2B7}"), ("Contas", "usuario senha pin", "signinoptions", "\u{E77B}"),
    ("Modo de jogo", "jogos", "gaming-gamemode", "\u{E7FC}"), ("Windows Update", "atualizacao", "windowsupdate", "\u{E895}"), ("Privacidade", "permissoes camera", "privacy", "\u{EA18}"), ("Sobre o PC", "sistema versao especificacoes", "about", "\u{E946}"),
];

impl App {
    fn lanc_tam(&self) -> (f32, f32) { if self.lanc.aba == 3 { busca::TAM } else { (W, H) } }
    fn lanc_lugar(&self) -> (f32, f32) {
        let (lw, lh) = (self.sw as f32 / self.esc, self.sh as f32 / self.esc);
        let (w, h) = self.lanc_tam();
        let x = if self.cfg.op(Op::Lado) == 1 && self.cfg.op(Op::LancLugar) == 0 { 8.0 } else { (lw - w) / 2.0 };
        let y = if self.cfg.op(Op::LancLugar) == 1 { (lh - h) / 2.0 } else { lh - self.altura_barra() - 6.0 - h };
        (x - SOMBRA, y.max(4.0) - SOMBRA)
    }

    pub fn abrir_lancador(&mut self, aba: usize) {
        if self.lanc.aberto && self.lanc.fechando.is_none() {
            if self.lanc.aba == aba { return self.fechar_lancador(); }
            // A pesquisa tem outro tamanho: aí a janela é refeita.
            if (self.lanc.aba == 3) == (aba == 3) { self.lanc.aba = aba; return self.pedir_quadro(); }
        }
        // Só espera a tela atualizar se havia algo do Prisma para sumir da foto do fundo.
        let limpar = self.painel.is_some() || self.lanc.aberto;
        if self.painel.is_some() {
            self.painel = None;
            unsafe { let _ = ShowWindow(self.sup.hwnd, SW_HIDE); }
        }
        let _m = medir("abrir launcher");
        if limpar { unsafe { let _ = ShowWindow(self.lanc.sup.hwnd, SW_HIDE); let _ = DwmFlush(); } }
        let e = self.esc;
        let px = |v: f32| ((v + 2.0 * SOMBRA) * e).ceil() as i32;
        self.lanc.aba = aba;
        let ((x, y), (w, h)) = (self.lanc_lugar(), self.lanc_tam());
        let _ = self.lanc.sup.redimensionar(px(w), px(h));
        let vidro = vidro::capturar((x * e) as i32, (y * e) as i32, px(w), px(h)).and_then(|f| Vidro::novo(&self.tela, &f, e, self.cfg.raio()));
        let l = &mut self.lanc;
        (l.aberto, l.inicio, l.fechando, l.vidro) = (true, Instant::now(), None, vidro);
        (l.sel, l.rol, l.confirmar, l.todos, l.rato) = (0, 0.0, None, false, None);
        (l.rol_x, l.rol_v, l.pega) = (0.0, 0.0, None);
        l.busca.clear();
        self.anim.retain(|k, _| !(k.starts_with("h3") || k.starts_with("p3")));
        self.lanc.usados.clear();
        self.lanc_chegou();
        self.apps.atualizar();
        self.fundos[3] = None;
        self.desenhar_lancador();
        self.mover_lancador(true);
        unsafe { let _ = SetWindowPos(self.lanc.sup.hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW); }
        sistema::frente(self.lanc.sup.hwnd);
        self.pedir(3);
    }
    pub fn fechar_lancador(&mut self) {
        if self.lanc.aberto && self.lanc.fechando.is_none() { self.lanc.fechando = Some(Instant::now()); self.pedir_quadro(); }
    }

    // ---------- Aplicativos ----------

    /// Mostrando só os aplicativos usados? Sem anotações do Windows, vale a lista inteira.
    fn so_usados(&self) -> bool { !self.lanc.todos && self.cfg.op(Op::Aplicativos) == 0 && !self.lanc.usados.is_empty() }
    pub fn lanc_todos(&mut self) { self.lanc.todos = !self.lanc.todos; (self.lanc.sel, self.lanc.rol, self.lanc.rol_x, self.lanc.rol_v) = (0, 0.0, 0.0, 0.0); }
    /// A lista de aplicativos chegou, ou o launcher abriu.
    pub fn lanc_chegou(&mut self) {
        if self.lanc.usados.is_empty() {
            let lista = self.apps.lista.lock().unwrap();
            self.lanc.usados = uso::usados(&lista).iter().filter_map(|c| lista.iter().find(|a| a.caminho == *c)).cloned().collect();
        }
        if self.lanc.aba == 3 { self.pesquisar(); }
    }
    pub fn achados(&self) -> (Vec<Achado>, usize) {
        let lista = self.apps.lista.lock().unwrap();
        let q = simples(self.lanc.busca.trim());
        let novo = |a: &apps::AppInst| Achado { nome: a.nome.clone(), caminho: a.caminho.clone(), chave: None, glifo: None, tipo: "Aplicativo" };
        if q.is_empty() {
            let mut v: Vec<_> = self.fixados.iter().map(|f| Achado { nome: f.nome.clone(), caminho: f.alvo.clone(), chave: Some(f.chave.clone()), glifo: None, tipo: "Aplicativo" }).collect();
            let n = v.len();
            if self.so_usados() {
                // Duas ou três fileiras, sem repetir o que já está fixado.
                let nomes: Vec<_> = v.iter().map(|a| simples(&a.nome)).collect();
                v.extend(self.lanc.usados.iter().filter(|a| !nomes.contains(&a.busca)).take(if n > 0 { 2 * COL } else { 3 * COL }).map(novo));
            } else { v.extend(lista.iter().map(novo)); }
            return (v, n);
        }
        // Primeiro o que começa com o texto, depois início de palavra, depois qualquer lugar.
        let mut v: Vec<_> = lista.iter().filter_map(|a| {
            let nota = if a.busca.starts_with(&q) { 0 } else if a.busca.contains(&format!(" {q}")) { 1 } else if a.busca.contains(&q) { 2 } else { return None };
            Some((nota, novo(a)))
        }).collect();
        v.sort_by_key(|x| x.0);
        let mut v: Vec<_> = v.into_iter().map(|x| x.1).collect();
        if q.chars().count() >= 2 {
            v.extend(AJUSTES.iter().filter(|a| { let n = simples(a.0); n.starts_with(&q) || n.contains(&format!(" {q}")) || a.1.split(' ').any(|p| p.starts_with(&q)) })
                .map(|a| Achado { nome: a.0.into(), caminho: format!("ms-settings:{}", a.2), chave: None, glifo: Some(a.3), tipo: "Ajuste do Windows" }));
        }
        if q.chars().count() >= 3 {
            let arquivos = self.apps.arquivos.lock().unwrap();
            let mut f: Vec<_> = arquivos.iter().filter(|a| a.busca.contains(&q)).map(|a| (!a.busca.starts_with(&q), a.busca.len(), a)).collect();
            f.sort_by_key(|x| (x.0, x.1));
            v.extend(f.into_iter().take(21).map(|(_, _, a)| Achado { chave: Some(a.caminho.clone()), tipo: "Arquivo", ..novo(a) }));
        }
        (v, 0)
    }
    /// Posição do item na grade, sem a rolagem.
    fn celula(i: usize, fixos: usize) -> (f32, f32) {
        let bloco = if fixos > 0 { 26.0 } else { 0.0 };
        let (k, y0) = if i < fixos { (i, bloco) } else { (i - fixos, if fixos > 0 { 2.0 * bloco + CEL.1 * fixos.div_ceil(COL) as f32 } else { 0.0 }) };
        (CEL.0 * (k % COL) as f32, y0 + CEL.1 * (k / COL) as f32)
    }
    /// Até onde a lista rola.
    fn rol_max(v: &[Achado], fixos: usize) -> f32 { if v.is_empty() { 0.0 } else { (Self::celula(v.len() - 1, fixos).1 + CEL.1 - GRADE).max(0.0) } }
    fn rolar(&mut self, d: f32) {
        let max = if self.lanc.aba == 3 { self.busca_max() } else { let (v, n) = self.achados(); Self::rol_max(&v, n) };
        self.lanc.rol = (self.lanc.rol + d).clamp(0.0, max);
        self.pedir(3);
    }
    /// Leva a lista até o alvo como uma mola sem balanço: sai e chega devagar, em qualquer taxa de quadros.
    pub fn deslizar(&mut self) -> f32 {
        const FORCA: f32 = 17.0;
        let (dt, l) = (self.dt, &mut self.lanc);
        let d = l.rol_x - l.rol;
        if l.pega.is_some_and(|p| p.anda) || (d.abs() < 0.3 && l.rol_v.abs() < 6.0) { (l.rol_x, l.rol_v) = (l.rol, 0.0); } else {
            let (k, e) = ((l.rol_v + FORCA * d) * dt, (-FORCA * dt).exp());
            l.rol_x = l.rol + (d + k) * e;
            l.rol_v = (l.rol_v - FORCA * k) * e;
            self.animando = true;
        }
        // Em pixels inteiros o texto não treme enquanto anda.
        (self.lanc.rol_x * self.esc).round() / self.esc
    }
    /// Começo e altura da barrinha, a partir do topo da grade.
    fn barrinha(rol: f32, max: f32) -> (f32, f32) { let h = (GRADE * GRADE / (GRADE + max)).max(36.0); ((GRADE - h) * (rol / max).clamp(0.0, 1.0), h) }

    pub fn lanc_pegar(&mut self, x: f32, y: f32) {
        self.lanc.pega = None;
        let (gy, dx) = (y - SOMBRA - TOPO, x - SOMBRA);
        if self.lanc.aba != 0 || !(0.0..GRADE).contains(&gy) { return; }
        let (v, n) = self.achados();
        let max = Self::rol_max(&v, n);
        if max <= 0.0 { return; }
        let barra = dx >= W - 22.0;
        if barra {
            self.apertado = None;
            let (b, h) = Self::barrinha(self.lanc.rol_x, max);
            // Fora da barrinha, ela vem até o mouse.
            if !(b..b + h).contains(&gy) { self.lanc.rol = ((gy - h / 2.0) / (GRADE - h)).clamp(0.0, 1.0) * max; } else { self.lanc.rol = self.lanc.rol_x; }
        }
        let rol = if barra { self.lanc.rol } else { self.lanc.rol_x };
        self.lanc.pega = Some(Pega { y, rol, barra, anda: barra, antes: (y, Instant::now()), vel: 0.0 });
    }
    /// Devolve `true` quando o movimento é da lista, e não de um clique.
    pub fn lanc_arrastar(&mut self, y: f32) -> bool {
        let Some(mut p) = self.lanc.pega else { return false };
        // O botão foi solto fora da janela.
        if unsafe { GetKeyState(VK_LBUTTON.0 as i32) } >= 0 { self.lanc.pega = None; return false; }
        if !p.anda && (y - p.y).abs() > 6.0 { p.anda = true; p.y = y; }
        if p.anda {
            let (v, n) = self.achados();
            let max = Self::rol_max(&v, n);
            let k = if p.barra { max / (GRADE - Self::barrinha(0.0, max.max(1.0)).1) } else { -1.0 };
            self.lanc.rol = (p.rol + (y - p.y) * k).clamp(0.0, max);
            let s = p.antes.1.elapsed().as_secs_f32();
            if s > 0.008 { p.vel = 0.5 * p.vel + 0.5 * (y - p.antes.0) * k / s; p.antes = (y, Instant::now()); }
            self.pedir(3);
        }
        self.lanc.pega = Some(p);
        p.anda
    }
    pub fn lanc_soltar(&mut self) {
        let Some(p) = self.lanc.pega.take() else { return };
        // Solta em movimento, a lista continua um pouco; parada antes de soltar, fica onde está.
        if p.anda && !p.barra && p.antes.1.elapsed() < Duration::from_millis(60) { self.lanc.rol_v = p.vel; self.rolar(p.vel * 0.22); }
    }

    pub fn lanc_letra(&mut self, c: char) {
        if !matches!(self.lanc.aba, 0 | 3) { return; }
        match c {
            '\u{8}' => { self.lanc.busca.pop(); }
            '\u{7f}' => self.lanc.busca.clear(), // Ctrl+Backspace
            c if !c.is_control() && self.lanc.busca.chars().count() < 60 => self.lanc.busca.push(c),
            _ => return,
        }
        (self.lanc.sel, self.lanc.rol) = (0, 0.0);
        (self.lanc.rol_x, self.lanc.rol_v) = (0.0, 0.0);
        if self.lanc.aba == 3 { self.pesquisar(); }
        self.pedir_quadro();
    }
    pub fn lanc_tecla(&mut self, k: VIRTUAL_KEY) {
        if k == VK_ESCAPE {
            if matches!(self.lanc.aba, 0 | 3) && !self.lanc.busca.is_empty() { return self.lanc_letra('\u{7f}'); }
            return self.fechar_lancador();
        }
        if self.lanc.aba == 3 { return self.busca_tecla(k); }
        if k == VK_TAB { self.lanc.aba = (self.lanc.aba + 1) % 3; return self.pedir_quadro(); }
        if self.lanc.aba == 2 {
            let n = widgets::GRUPOS.len();
            match k { VK_RIGHT => self.wd.grupo = (self.wd.grupo + 1) % n, VK_LEFT => self.wd.grupo = (self.wd.grupo + n - 1) % n, _ => {} }
            return self.pedir_quadro();
        }
        if self.lanc.aba == 1 {
            let n = SECOES.len();
            match k { VK_DOWN => self.lanc.secao = (self.lanc.secao + 1) % n, VK_UP => self.lanc.secao = (self.lanc.secao + n - 1) % n, _ => {} }
            return self.pedir_quadro();
        }
        if k == VK_RETURN && let Some(v) = calc::conta(&self.lanc.busca) { let c = self.lanc.busca.trim().to_string(); return self.executar(Acao::Copiar(c, calc::escrever(v))); }
        let (v, fixos) = self.achados();
        if v.is_empty() { return; }
        let s = self.lanc.sel.min(v.len() - 1);
        let novo = match k {
            VK_RETURN => { let c = v[s].caminho.clone(); return self.executar(Acao::Abrir(c)); }
            VK_RIGHT => s + 1,
            VK_LEFT => s.saturating_sub(1),
            // Dos fixados para a lista (e de volta), mantém a coluna.
            VK_DOWN if s < fixos && s + COL >= fixos.div_ceil(COL) * COL => fixos + s % COL,
            VK_DOWN if s < fixos => (s + COL).min(fixos - 1),
            VK_DOWN => s + COL,
            VK_UP if s >= fixos && s < fixos + COL && fixos > 0 => ((fixos - 1) / COL * COL + (s - fixos)).min(fixos - 1),
            VK_UP if s >= COL => s - COL,
            _ => return,
        }.min(v.len() - 1);
        self.lanc.sel = novo;
        let y = Self::celula(novo, fixos).1;
        if y < self.lanc.rol + 26.0 { self.lanc.rol = (y - 26.0).max(0.0); }
        if y + CEL.1 > self.lanc.rol + GRADE { self.lanc.rol = y + CEL.1 - GRADE; }
        self.pedir_quadro();
    }
    pub fn lanc_roda(&mut self, passos: f32) {
        match self.lanc.aba {
            0 => self.rolar(-passos * CEL.1),
            3 => self.rolar(-passos * 84.0),
            2 => { self.wd.grupo = (self.wd.grupo as i32 - passos.signum() as i32).clamp(0, widgets::GRUPOS.len() as i32 - 1) as usize; self.pedir_quadro(); }
            _ => {}
        }
    }

    pub fn icone_app(&mut self, a: &Achado) -> Option<Icone> {
        if let Some(k) = &a.chave { return self.icone(k, &a.caminho); }
        if let Some(i) = self.icones.get(&a.caminho) { return i.clone(); }
        let i = self.apps.icones.lock().unwrap().remove(&a.caminho)?;
        let b = i.map(Icone::novo);
        self.icones.insert(a.caminho.clone(), b.clone());
        b
    }

    fn aba_apps(&mut self, t: &Tela, c: R) {
        let b = R::new(c.x + 20.0, c.y + 62.0, c.w - 40.0, 42.0);
        t.caixa(b, 21.0, CARTAO);
        t.icone("\u{E721}", R::new(b.x + 8.0, b.y, 32.0, b.h), 15.0, SUAVE);
        let area = R::new(b.x + 46.0, b.y, b.w - 66.0, b.h);
        let q = self.lanc.busca.clone();
        t.texto(if q.is_empty() { "Busque aplicativos, arquivos, ajustes ou faça uma conta" } else { &q }, area, Fonte::Normal, 14.0, Lado::Esq, if q.is_empty() { SUAVE } else { BRANCO });
        let lq = if q.is_empty() { -3.0 } else { t.medir(&q, Fonte::Normal, 14.0, area.w).0 };
        t.caixa(R::new(area.x + lq + 1.0, b.y + 13.0, 1.5, 16.0), 0.0, REALCE);

        let (v, fixos) = self.achados();
        let g = R::new(c.x + 19.0, c.y + TOPO, c.w - 38.0, GRADE);
        let rol = self.deslizar();
        let max = Self::rol_max(&v, fixos);
        let conta = calc::conta(&q).map(calc::escrever);
        t.recortar(g, 0.0);
        if let Some(x) = &conta {
            let r = R::new(g.x + 2.0, g.y + 6.0, g.w - 4.0, 96.0);
            self.botao(3, r, 18.0, CARTAO, LEVE, Acao::Copiar(q.trim().into(), x.clone()));
            t.texto(&format!("{} =", q.trim()), R::new(r.x + 22.0, r.y + 14.0, r.w - 44.0, 20.0), Fonte::Normal, 13.0, Lado::Esq, SUAVE);
            t.texto(x, R::new(r.x + 22.0, r.y + 36.0, r.w - 200.0, 44.0), Fonte::Forte, 32.0, Lado::Esq, BRANCO);
            t.texto("Enter copia", R::new(r.x + 22.0, r.y + 36.0, r.w - 44.0, 44.0), Fonte::Normal, 12.5, Lado::Dir, SUAVE);
        } else if v.is_empty() {
            let aviso = if self.apps.lista.lock().unwrap().is_empty() { "Lendo os aplicativos..." } else { "Nada encontrado" };
            t.texto(aviso, g, Fonte::Forte, 14.0, Lado::Centro, SUAVE);
        }
        if fixos > 0 {
            t.texto("Fixados", R::new(g.x + 6.0, g.y - rol, 200.0, 26.0), Fonte::Forte, 12.5, Lado::Esq, SUAVE);
            let y = Self::celula(fixos, fixos).1 - 26.0;
            t.texto(if self.so_usados() { "Mais usados" } else { "Todos os aplicativos" }, R::new(g.x + 6.0, g.y + y - rol, 300.0, 26.0), Fonte::Forte, 12.5, Lado::Esq, SUAVE);
        }
        for (i, a) in v.iter().enumerate().filter(|_| conta.is_none()) {
            let (x, y) = Self::celula(i, fixos);
            let r = R::new(g.x + x + 2.0, g.y + y - rol + 2.0, CEL.0 - 4.0, CEL.1 - 4.0);
            if r.y + r.h < g.y || r.y > g.y + g.h { continue; }
            let e = self.botao(3, r, 14.0, if i == self.lanc.sel && !(q.is_empty() && i == 0) { cor(0xFFFFFF, 0.13) } else { NADA }, LEVE, Acao::Abrir(a.caminho.clone()));
            // O clique não vale na parte escondida pela rolagem.
            if let Some((z, _)) = self.alvos[3].last_mut() {
                let (y0, y1) = (z.y.max(g.y), (z.y + z.h).min(g.y + g.h));
                (z.y, z.h) = (y0, y1 - y0);
            }
            let l = 36.0 * e;
            let q = R::new(r.x + (r.w - l) / 2.0, r.y + 28.0 - l / 2.0, l, l);
            // O ícone não muda de tamanho com o clique: redimensionar a cada quadro o faria tremer.
            let fixo = R::new(r.x + (r.w - 36.0) / 2.0, r.y + 10.0, 36.0, 36.0);
            if let Some(gl) = a.glifo { t.caixa(q, 10.0, cor(0xFFFFFF, 0.12)); t.icone(gl, q, 18.0 * e, REALCE); } else { match self.icone_app(a) { Some(b) => t.icone_app(&b, fixo), None => t.icone("\u{ECAA}", q, 26.0, SUAVE) } }
            t.texto(&a.nome, R::new(r.x + 5.0, r.y + 54.0, r.w - 10.0, 22.0), Fonte::Normal, 11.5, Lado::Centro, BRANCO);
        }
        t.soltar();
        if max > 0.0 && conta.is_none() {
            let (y, h) = Self::barrinha(rol, max);
            let perto = self.lanc.pega.is_some_and(|p| p.barra) || self.mouse.is_some_and(|(j, x, y)| j == 3 && x >= c.x + W - 22.0 && (g.y..g.y + g.h).contains(&y));
            let l = self.suave("l_barrinha".into(), if perto { 7.0 } else { 4.0 });
            t.caixa(R::new(c.x + W - 10.0 - l / 2.0, g.y + y, l, h), l / 2.0, cor(0xFFFFFF, if perto { 0.45 } else { 0.24 }));
        }

        // Rodapé
        let y = c.y + c.h - 50.0;
        t.caixa(R::new(c.x + 20.0, y, c.w - 40.0, 1.0), 0.0, LINHA);
        let n = v.len() - fixos;
        let total = self.apps.lista.lock().unwrap().len();
        if q.is_empty() && !self.lanc.usados.is_empty() && self.cfg.op(Op::Aplicativos) == 0 {
            let s = if self.lanc.todos { "Só os mais usados".to_string() } else { format!("Ver todos os {total}") };
            let r = R::new(c.x + 20.0, y + 9.0, t.medir(&s, Fonte::Forte, 12.5, 240.0).0 + 32.0, 32.0);
            self.botao(3, r, 16.0, CARTAO, LEVE, Acao::TodosApps);
            t.texto(&s, r, Fonte::Forte, 12.5, Lado::Centro, BRANCO);
        } else if conta.is_none() { t.texto(&format!("{n} {}", if !q.is_empty() { if n == 1 { "resultado" } else { "resultados" } } else if n == 1 { "aplicativo" } else { "aplicativos" }), R::new(c.x + 26.0, y + 2.0, 220.0, 46.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE); }
        if self.cfg.op(Op::Energia) == 1 {
            if self.lanc.confirmar.is_some_and(|x| x.1.elapsed() > Duration::from_secs(4)) { self.lanc.confirmar = None; }
            let mut x = c.x + c.w - 20.0;
            for (k, g, nome) in [(3u8, "\u{E7E8}", "Desligar"), (2, "\u{E777}", "Reiniciar"), (1, "\u{E708}", "Suspender"), (0, "\u{E72E}", "Bloquear")] {
                let conf = self.lanc.confirmar.is_some_and(|x| x.0 == k);
                let w = if conf { 130.0 } else { 38.0 };
                x -= w;
                let r = R::new(x, y + 7.0, w, 36.0);
                let e = self.botao(3, r, 18.0, if conf { cor(0xE5484D, 0.9) } else { NADA }, LEVE, Acao::Energia(k));
                if conf { t.texto(&format!("{nome}?"), r, Fonte::Forte, 12.5, Lado::Centro, BRANCO); } else { t.icone(g, r, 15.0 * e, BRANCO); }
                x -= 4.0;
            }
        }
    }
    /// Suspender, reiniciar e desligar só valem no segundo clique.
    pub fn energia(&mut self, k: u8) {
        if k > 0 && self.lanc.confirmar.is_none_or(|x| x.0 != k) { self.lanc.confirmar = Some((k, Instant::now())); return; }
        self.lanc.confirmar = None;
        self.fechar_lancador();
        sistema::energia(k);
    }

    // ---------- Configurações ----------

    fn cfg_linha(&mut self, t: &Tela, y: &mut f32, x: f32, nome: &str, desc: &str) -> R {
        let r = R::new(x, *y, SOMBRA + W - 20.0 - x, LINHA_CFG);
        *y += LINHA_CFG;
        if desc.is_empty() {
            t.texto(nome, R::new(r.x + 16.0, r.y, 250.0, r.h), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
        } else {
            t.texto(nome, R::new(r.x + 16.0, r.y + 8.0, 250.0, 20.0), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
            t.texto(desc, R::new(r.x + 16.0, r.y + 27.0, 250.0, 17.0), Fonte::Normal, 11.5, Lado::Esq, SUAVE);
        }
        r
    }
    fn cfg_seg(&mut self, t: &Tela, y: &mut f32, x: f32, nome: &str, desc: &str, ops: &[&str], atual: u8, acao: impl Fn(u8) -> Acao) {
        let r = self.cfg_linha(t, y, x, nome, desc);
        let l = if ops.len() > 3 { 72.0 } else { 80.0 };
        let c = R::new(r.x + r.w - 14.0 - l * ops.len() as f32, r.y + 11.0, l * ops.len() as f32, 32.0);
        t.caixa(c, 16.0, cor(0xFFFFFF, 0.09));
        let p = self.suave(format!("seg{nome}"), atual as f32);
        t.caixa(R::new(c.x + l * p + 2.0, c.y + 2.0, l - 4.0, 28.0), 14.0, REALCE);
        for (i, o) in ops.iter().enumerate() {
            let q = R::new(c.x + l * i as f32, c.y, l, 32.0);
            let sel = i as u8 == atual;
            self.botao(3, q, 16.0, NADA, if sel { NADA } else { LEVE }, acao(i as u8));
            t.texto(o, q, Fonte::Forte, 12.0, Lado::Centro, if sel { ESCURO } else { BRANCO });
        }
    }
    fn cfg_op(&mut self, t: &Tela, y: &mut f32, x: f32, nome: &str, desc: &str, op: Op, ops: &[&str]) {
        let v = self.cfg.op(op);
        self.cfg_seg(t, y, x, nome, desc, ops, v, |i| Acao::Opcao(op, i));
    }
    fn cfg_chave(&mut self, t: &Tela, y: &mut f32, x: f32, nome: &str, desc: &str, ligado: bool, acao: Acao) {
        let r = self.cfg_linha(t, y, x, nome, desc);
        self.botao(3, r.folga(-4.0), 14.0, NADA, cor(0xFFFFFF, 0.05), acao);
        let p = self.suave(format!("chave{nome}"), if ligado { 1.0 } else { 0.0 });
        let b = R::new(r.x + r.w - 56.0, r.y + 16.0, 40.0, 22.0);
        t.caixa(b, 11.0, cor(0xFFFFFF, 0.20));
        t.caixa(b, 11.0, com_alfa(REALCE, p));
        t.caixa(R::new(b.x + 3.0 + 18.0 * p, b.y + 3.0, 16.0, 16.0), 8.0, BRANCO);
    }
    fn cfg_mostra(&mut self, t: &Tela, y: &mut f32, x: f32, nome: &str, desc: &str, op: Op) {
        let v = self.cfg.op(op);
        self.cfg_chave(t, y, x, nome, desc, v == 1, Acao::Opcao(op, 1 - v));
    }
    fn cfg_desl(&mut self, t: &Tela, y: &mut f32, x: f32, nome: &str, k: usize, v: f32) {
        let r = self.cfg_linha(t, y, x, nome, "");
        let n = self.deslizante(3, t, R::new(r.x + r.w - 270.0, r.y + 24.0, 200.0, 6.0), v, REALCE, Acao::Ajuste(k));
        t.texto(&format!("{}", (n * 100.0).round()), R::new(r.x + r.w - 56.0, r.y, 40.0, r.h), Fonte::Forte, 12.5, Lado::Dir, SUAVE);
    }
    fn cfg_botao(&mut self, t: &Tela, y: &mut f32, x: f32, nome: &str, desc: &str, rotulo: &str, acao: Acao) {
        let r = self.cfg_linha(t, y, x, nome, desc);
        let b = R::new(r.x + r.w - 134.0, r.y + 11.0, 120.0, 32.0);
        self.botao(3, b, 16.0, cor(0xFFFFFF, 0.12), LEVE, acao);
        t.texto(rotulo, b, Fonte::Forte, 12.5, Lado::Centro, BRANCO);
    }

    fn aba_config(&mut self, t: &Tela, c: R) {
        let s = self.lanc.secao;
        let py = self.suave("l_sec".into(), s as f32);
        t.caixa(R::new(c.x + 20.0, c.y + 64.0 + 44.0 * py, 172.0, 40.0), 14.0, cor(0xFFFFFF, 0.12));
        t.caixa(R::new(c.x + 23.0, c.y + 76.0 + 44.0 * py, 3.0, 16.0), 1.5, REALCE);
        for (i, (g, nome)) in SECOES.into_iter().enumerate() {
            let r = R::new(c.x + 20.0, c.y + 64.0 + 44.0 * i as f32, 172.0, 40.0);
            self.botao(3, r, 14.0, NADA, cor(0xFFFFFF, 0.06), Acao::Secao(i));
            t.icone(g, R::new(r.x + 10.0, r.y, 28.0, r.h), 15.0, if i == s { REALCE } else { BRANCO });
            t.texto(nome, R::new(r.x + 44.0, r.y, r.w - 50.0, r.h), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
        }
        let x = c.x + 206.0;
        let mut y = c.y + 64.0;
        if s == 1 { return self.secao_tema(t, x, y, c.x + c.w - 20.0 - x); }
        let prisma = self.cfg.op(Op::Animacao) == 1;
        let linhas = match s { 0 => 7, 2 => 6, 3 => if prisma { 5 } else { 1 }, 4 => 2, 5 => 4, _ => 6 };
        t.caixa(R::new(x, y, c.x + c.w - 20.0 - x, LINHA_CFG * linhas as f32), 18.0, CARTAO);
        for i in 1..linhas { t.caixa(R::new(x + 16.0, y + LINHA_CFG * i as f32, c.x + c.w - 52.0 - x, 1.0), 0.0, cor(0xFFFFFF, 0.06)); }
        let y = &mut y;
        let nota = match s {
            0 => {
                self.cfg_op(t, y, x, "Exibição", ["Sempre na tela", "Aparece no rodapé da tela", "Some por completo", "A barra original volta"][self.cfg.op(Op::Barra) as usize & 3], Op::Barra, &["Visível", "Auto", "Oculta", "Windows"]);
                self.cfg_op(t, y, x, "Posição", "", Op::Lado, &["Centro", "Esquerda"]);
                self.cfg_op(t, y, x, "Tamanho", "", Op::Tamanho, &["Pequena", "Média", "Grande"]);
                self.cfg_mostra(t, y, x, "Pesquisa e tarefas", "Botões ao lado do Iniciar", Op::MostraBusca);
                self.cfg_mostra(t, y, x, "Música", "Cápsula com o que está tocando", Op::MostraMusica);
                self.cfg_mostra(t, y, x, "Estado do PC", "Rede, volume e bateria", Op::MostraEstado);
                self.cfg_mostra(t, y, x, "Relógio", "", Op::MostraRelogio);
                if self.cfg.op(Op::Barra) == 2 { "Para voltar aqui com a barra oculta, use Ctrl + Alt + Espaço." } else { "" }
            }

            2 => {
                self.cfg_op(t, y, x, "Botão Iniciar", "O que ele abre", Op::Iniciar, &["Launcher", "Windows"]);
                self.cfg_op(t, y, x, "Tecla Windows", "O que ela abre", Op::TeclaWin, &["Windows", "Launcher"]);
                self.cfg_op(t, y, x, "Pesquisa", "A lupa da barra e Win + S", Op::Pesquisa, &["Prisma", "Windows"]);
                self.cfg_op(t, y, x, "Aplicativos no launcher", "A busca encontra todos sempre", Op::Aplicativos, &["Usados", "Todos"]);
                self.cfg_op(t, y, x, "Lugar do launcher", "", Op::LancLugar, &["Embaixo", "Centro"]);
                self.cfg_mostra(t, y, x, "Botões de energia", "Bloquear, suspender, reiniciar e desligar", Op::Energia);
                "Ctrl + Alt + Espaço abre o launcher em qualquer caso."
            }
            3 => {
                self.cfg_op(t, y, x, "Animações de janelas", "", Op::Animacao, &["Windows", "Prisma", "Nenhuma"]);
                if prisma {
                    self.cfg_op(t, y, x, "Minimizar e restaurar", "", Op::Minimizar, &["Voar", "Encolher", "Sumir"]);
                    self.cfg_op(t, y, x, "Maximizar", "", Op::Maximizar, &["Crescer", "Nenhuma"]);
                    self.cfg_op(t, y, x, "Fechar", "", Op::Fechar, &["Encolher", "Cair", "Sumir", "Nenhuma"]);
                    self.cfg_op(t, y, x, "Velocidade", "", Op::Velocidade, &["Rápida", "Normal", "Lenta"]);
                }
                "As animações do Windows voltam ao normal quando o Prisma fecha."
            }
            4 => {
                self.cfg_op(t, y, x, "Estilo", "", Op::AltTab, &["Windows", "Miniaturas", "Ícones", "Lista", "Palco", "Painel"]);
                self.cfg_mostra(t, y, x, "Janelas minimizadas", "Mostrar também na lista", Op::TabMinimizadas);
                if self.cfg.op(Op::AltTab) == 0 { "" } else { "Alt + Tab avança, com Shift volta, Esc cancela." }
            }
            5 => {
                self.cfg_op(t, y, x, "Acabamento", "Luz por cima do fundo", Op::Acabamento, &["Liso", "Brilho", "Aurora", "Brasa"]);
                self.cfg_op(t, y, x, "Contorno", "Linha em volta", Op::Contorno, &["Nenhum", "Fino", "Destaque"]);
                self.cfg_op(t, y, x, "Cantos", "", Op::Cantos, &["Redondos", "Discretos", "Retos"]);
                self.cfg_op(t, y, x, "Ponteiro do mouse", "", Op::Ponteiro, &["Windows", "Claro", "Escuro", "Destaque"]);
                "Vale para os painéis, o launcher e o Alt + Tab. O ponteiro do Windows volta ao sair."
            }
            _ => {
                let (ilha, inicia, tam) = (self.cfg.ilha, self.inicia, self.cfg.tamanho_ilha);
                self.cfg_chave(t, y, x, "Dynamic Island", "Música e avisos no topo da tela", ilha, Acao::LigarIlha);
                self.cfg_desl(t, y, x, "Tamanho da ilha", 2, tam);
                self.cfg_chave(t, y, x, "Abrir com o Windows", "", inicia, Acao::LigarInicio);
                self.cfg_mostra(t, y, x, "Códigos de verificação", "Lê as notificações para achar o código", Op::Codigos);
                self.cfg_botao(t, y, x, "Voltar ao padrão", "Desfaz os ajustes do Prisma", "Restaurar", Acao::Padroes);
                self.cfg_botao(t, y, x, "Fechar o Prisma", "A barra original volta", "Sair", Acao::Sair);
                ""
            }
        };
        t.texto(nota, R::new(x + 16.0, *y + 4.0, 500.0, 26.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
    }

    /// Galeria de temas, com uma barrinha de exemplo em cada um, e os ajustes de aparência.
    fn secao_tema(&mut self, t: &Tela, x: f32, y0: f32, w: f32) {
        let (atual, claro) = (self.cfg.op(Op::Tema), sistema::windows_claro());
        let l = (w - 4.0 * 6.0) / 5.0;
        for (i, nome) in temas::NOMES.into_iter().enumerate() {
            let p = temas::paleta(i as u8, self.tom, claro);
            let r = R::new(x + (l + 6.0) * (i % 5) as f32, y0 + 47.0 * (i / 5) as f32, l, 42.0);
            if i as u8 == atual { t.caixa(r.folga(2.0), 13.0, REALCE); }
            t.cru(true);
            t.caixa(r, 11.0, p.base);
            if p.corpo == temas::Corpo::Vidro { t.recortar(r, 11.0); t.fundir(r, if p.claro { cor(0xFFFFFF, 0.9) } else { cor(0xFFFFFF, 0.30) }, com_alfa(p.base, 0.0)); t.soltar(); }
            let letra = if p.claro { cor(0x1A1B20, 1.0) } else { cor(0xF2F3F7, 1.0) };
            t.texto(nome, R::new(r.x + 9.0, r.y + 4.0, r.w - 12.0, 18.0), Fonte::Forte, 11.0, Lado::Esq, letra);
            let b = R::new(r.x + 8.0, r.y + 24.0, r.w - 16.0, 12.0);
            t.caixa(b, 6.0, p.painel);
            t.caixa(R::new(b.x + 3.0, b.y + 3.0, 16.0, 6.0), 3.0, p.realce);
            for k in 0..3 { t.caixa(R::new(b.x + 28.0 + 9.0 * k as f32, b.y + 3.0, 6.0, 6.0), 2.0, com_alfa(letra, 0.4)); }
            t.caixa(R::new(b.x + b.w - 19.0, b.y + 3.0, 16.0, 6.0), 3.0, com_alfa(letra, 0.65));
            t.cru(false);
            self.botao(3, r, 11.0, NADA, cor(0xFFFFFF, 0.05), Acao::EscolherTema(i as u8));
        }
        let mut y = y0 + 47.0 * 5.0 + 6.0;
        t.caixa(R::new(x, y, w, LINHA_CFG * 4.0), 18.0, CARTAO);
        for i in 1..4 { t.caixa(R::new(x + 16.0, y + LINHA_CFG * i as f32, w - 32.0, 1.0), 0.0, cor(0xFFFFFF, 0.06)); }
        let y = &mut y;
        let r = self.cfg_linha(t, y, x, "Cor de destaque", "A primeira é a do tema");
        let propria = temas::paleta(atual, self.tom, claro).realce;
        // A cor 8 é a do próprio tema e aparece primeiro.
        for (k, i) in [8u8, 0, 1, 2, 3, 4, 5, 6, 7].into_iter().enumerate() {
            let b = R::new(r.x + r.w - 14.0 - 34.0 * (9 - k) as f32, r.y + 11.0, 32.0, 32.0);
            let e = self.botao(3, b, 16.0, NADA, LEVE, Acao::Opcao(Op::Realce, i));
            if self.cfg.op(Op::Realce) == i { t.caixa(b.folga(-1.0), 15.0, BRANCO); }
            // Desenho cru: a amostra não pode virar a cor de destaque atual.
            t.cru(true);
            t.caixa(b.folga(-4.0 - 10.0 * (1.0 - e)), 12.0, CORES.get(i as usize).map_or(propria, |h| cor(*h, 1.0)));
            t.cru(false);
        }
        self.cfg_seg(t, y, x, "Tema do Windows", "Muda o Windows e os aplicativos", &["Escuro", "Claro"], claro as u8, |i| Acao::TemaWindows(i == 1));
        let (a, b) = (self.cfg.transparencia, self.cfg.desfoque);
        self.cfg_desl(t, y, x, "Transparência", 0, a);
        self.cfg_desl(t, y, x, "Desfoque", 1, b);
    }

    // ---------- Widgets ----------

    fn aba_widgets(&mut self, t: &Tela, c: R) {
        let g = self.wd.grupo;
        let mut x = c.x + 20.0;
        for (i, (glifo, nome)) in widgets::GRUPOS.into_iter().enumerate() {
            let sel = i == g;
            let alvo = if sel { 46.0 + t.medir(nome, Fonte::Forte, 12.5, 140.0).0 } else { 38.0 };
            let w = self.suave(format!("l_g{i}"), alvo);
            let r = R::new(x, c.y + 64.0, w, 36.0);
            self.botao(3, r, 18.0, if sel { REALCE } else { CARTAO }, LEVE, Acao::Grupo(i));
            t.icone(glifo, R::new(r.x + 6.0, r.y, 26.0, r.h), 15.0, if sel { ESCURO } else { BRANCO });
            if sel { t.recortar(r, 0.0); t.texto(nome, R::new(r.x + 34.0, r.y, 140.0, r.h), Fonte::Forte, 12.5, Lado::Esq, ESCURO); t.soltar(); }
            x += w + 6.0;
        }
        let l = (c.w - 40.0 - 16.0) / 3.0;
        for (k, w) in widgets::TODOS.iter().filter(|w| w.grupo == g).enumerate() {
            let r = R::new(c.x + 20.0 + (l + 8.0) * (k % 3) as f32, c.y + 112.0 + 62.0 * (k / 3) as f32, l, 56.0);
            let ligado = self.cfg.widgets.contains(&w.id);
            let m = self.matiz(w.id);
            self.botao(3, r, 14.0, if ligado { com_alfa(m, 0.24) } else { CARTAO }, cor(0xFFFFFF, 0.07), Acao::LigarWidget(w.id));
            let q = R::new(r.x + 10.0, r.y + 10.0, 36.0, 36.0);
            t.caixa(q, 11.0, com_alfa(m, 0.20));
            t.icone(w.glifo, q, 16.0, m);
            t.texto(w.nome, R::new(r.x + 56.0, r.y + 9.0, r.w - 82.0, 19.0), Fonte::Forte, 12.5, Lado::Esq, BRANCO);
            t.texto(w.desc, R::new(r.x + 56.0, r.y + 28.0, r.w - 64.0, 17.0), Fonte::Normal, 11.0, Lado::Esq, SUAVE);
            if ligado { t.icone("\u{E73E}", R::new(r.x + r.w - 28.0, r.y + 8.0, 20.0, 20.0), 12.0, m); }
        }
        let y = c.y + c.h - 50.0;
        t.caixa(R::new(c.x + 20.0, y, c.w - 40.0, 1.0), 0.0, LINHA);
        let (n, cabem) = (self.cfg.widgets.len(), self.wd.cabem);
        let s = if self.cfg.op(Op::Barra) >= 2 { "A barra do Prisma está oculta; os widgets ficam nela.".to_string() }
            else if n == 0 { "Clique em um widget para pôr na barra.".into() }
            else if cabem < n { format!("{n} escolhidos, {cabem} cabem na barra agora. Tire algum ou diminua a barra.") }
            else { format!("{n} na barra. Botão direito em um deles para mover ou tirar.") };
        t.texto(&s, R::new(c.x + 26.0, y + 2.0, 520.0, 46.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
    }

    pub fn desenhar_lancador(&mut self) {
        if !self.lanc.aberto { return; }
        let _m = medir("desenho launcher");
        self.alvos[3].clear();
        let t = self.tela.clone();
        let (w, h) = self.lanc_tam();
        let c = R::new(SOMBRA, SOMBRA, w, h);
        let v = self.lanc.vidro.clone();
        t.comecar(&self.lanc.sup, self.esc);
        self.fundo_vidro(3, &t, c, 28.0, v.as_ref());
        if self.lanc.aba == 3 { self.desenhar_busca(&t, c); return t.terminar(); }
        // Abas
        let base = R::new(c.x + 20.0, c.y + 14.0, 433.0, 38.0);
        t.caixa(base, 19.0, CARTAO);
        let alvo = self.lanc.aba as f32;
        let p = self.suave("l_aba".into(), alvo);
        t.caixa(R::new(base.x + 3.0 + 143.0 * p, base.y + 3.0, 141.0, 32.0), 16.0, cor(0xFFFFFF, 0.16));
        for (i, (g, nome)) in [("\u{E71D}", "Aplicativos"), ("\u{E713}", "Configurações"), ("\u{F246}", "Widgets")].into_iter().enumerate() {
            let r = R::new(base.x + 3.0 + 143.0 * i as f32, base.y + 3.0, 141.0, 32.0);
            self.botao(3, r, 16.0, NADA, cor(0xFFFFFF, 0.05), Acao::Aba(i));
            t.icone(g, R::new(r.x + 10.0, r.y, 22.0, r.h), 13.0, BRANCO);
            t.texto(nome, R::new(r.x + 36.0, r.y, r.w - 40.0, r.h), Fonte::Forte, 12.5, Lado::Esq, BRANCO);
        }
        let f = R::new(c.x + c.w - 54.0, c.y + 16.0, 34.0, 34.0);
        let e = self.botao(3, f, 17.0, NADA, LEVE, Acao::FecharLauncher);
        t.icone("\u{E8BB}", f, 11.0 * e, SUAVE);
        match self.lanc.aba { 0 => self.aba_apps(&t, c), 1 => self.aba_config(&t, c), _ => self.aba_widgets(&t, c) }
        t.terminar();
    }
    /// Entrada e saída só movem a janela pronta, sem redesenhar; devolve se ainda está em movimento.
    pub fn mover_lancador(&mut self, desenhou: bool) -> bool {
        if !self.lanc.aberto { return false; }
        let (alfa, dy) = match self.lanc.fechando {
            Some(i) => { let k = (i.elapsed().as_secs_f32() / 0.13).min(1.0); (1.0 - k, 24.0 * k * k) }
            None => { let k = (self.lanc.inicio.elapsed().as_secs_f32() / 0.32).min(1.0); ((k * 2.6).min(1.0), 46.0 * (1.0 - mola(k))) }
        };
        if self.lanc.fechando.is_some() && alfa <= 0.0 {
            (self.lanc.aberto, self.lanc.vidro, self.fundos[3]) = (false, None, None);
            self.alvos[3].clear();
            unsafe { let _ = ShowWindow(self.lanc.sup.hwnd, SW_HIDE); }
            return false;
        }
        let mexe = self.lanc.fechando.is_some() || self.lanc.inicio.elapsed() < Duration::from_millis(320);
        if mexe || self.lanc.mexia || desenhou {
            let (x, y) = self.lanc_lugar();
            self.lanc.sup.mostrar((x * self.esc) as i32, ((y + dy) * self.esc) as i32, alfa);
        }
        self.lanc.mexia = mexe;
        mexe
    }
    pub fn ir_para_aba(&mut self, i: usize) { self.lanc.aba = i; self.lanc.confirmar = None; }

    /// Aplica na hora o que mudou nas configurações.
    pub fn aplicar_opcoes(&mut self) {
        self.cfg.salvar();
        self.aplicar_tema();
        crate::teclado::BARRA_NATIVA.store(self.cfg.op(Op::Barra) == 3, std::sync::atomic::Ordering::Relaxed);
        self.ligar_teclado();
        animacao::configurar(&self.cfg, self.anim_windows);
        avisos::LIGADO.store(self.cfg.op(Op::Codigos) == 1, Ordering::Relaxed);
        self.resumo.clear();
        self.ler_sistema();
        self.atualizar_ilha();
    }
    pub fn aplicar_tema(&mut self) {
        let mut p = temas::paleta(self.cfg.op(Op::Tema), self.tom, sistema::windows_claro());
        if let Some(h) = CORES.get(self.cfg.op(Op::Realce) as usize) { (p.realce, p.sobre) = (cor(*h, 1.0), temas::TINTA); }
        if self.tela.tema(p) { self.resumo.clear(); self.pedir_quadro(); }
        ponteiro::aplicar(self.cfg.op(Op::Ponteiro), self.tela.tema_atual().realce);
    }
}
