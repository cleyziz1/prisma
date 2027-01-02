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
pub const NADA: Cor = cor(0, 0.0);
pub const LEVE: Cor = cor(0xFFFFFF, 0.10);
pub const SECOES: [(&str, &str); 15] = [("\u{E90E}", "Barra de tarefas"), ("\u{E790}", "Tema"), ("\u{E8FC}", "Menu Iniciar"), ("\u{E768}", "Animações"), ("\u{E7C4}", "Janelas"), ("\u{E771}", "Painéis"), ("\u{E713}", "Geral"), ("\u{E945}", "Recursos"), ("\u{E70F}", "Formato da barra"), ("\u{EA8F}", "Avisos"), ("\u{E76E}", "Pets"), ("\u{F246}", "Widgets"), ("\u{E80F}", "Início"), ("\u{E8D6}", "Dynamic Island"), ("\u{E962}", "Ponteiro")];

pub struct Lancador {
    pub sup: Superficie, pub aberto: bool, mexia: bool, inicio: Instant, pub fechando: Option<Instant>, vidro: Option<Vidro>,
    /// 0 aplicativos, 1 central de personalização, 3 espaços e 4 a pesquisa. A 1 e a 4 têm janela própria.
    pub aba: usize, pub secao: usize, pub busca: String, pub sel: usize, confirmar: Option<(u8, Instant)>, achados: Option<(String, Rc<Lista>)>,
    /// Rolagem: aonde vai, onde está e a velocidade.
    pub rol: f32, rol_x: f32, rol_v: f32, pega: Option<Pega>,
    /// Aplicativos que você usa, do mais para o menos, e se a lista completa foi pedida.
    pub usados: Vec<apps::AppInst>, todos: bool,
    /// O que a pesquisa mostra e onde o mouse estava quando escolheu uma linha.
    pub itens: Vec<Achado>, pub rato: Option<(f32, f32)>,
    /// Central: trocas de página, de aba e de grupo; quando a página entrou, seu desvio e a linha atual.
    pub passa: [central::Passagem; 3], pub velha: [Option<ID2D1Bitmap>; 3], pub entrou: Option<Instant>, pub base: (f32, f32), pub n_linha: usize, pub grupo_antes: usize, pub grupo_tema: Option<usize>, pub ponteiros: Option<(ponteiro::Estilo, usize, Vec<ID2D1Bitmap>)>, pub dir_grupo: f32, pub fim: f32,
    /// Central: onde você a deixou, por onde o mouse a segura, se volta depois do launcher (e minimizada) e se abre sem foco.
    pub lugar: Option<(f32, f32)>, pub leva: Option<(i32, i32)>, pub volta: Option<bool>, pub quieta: bool,
    /// Onde o mouse estava ao abrir, e a cópia da janela usada enquanto ela cresce.
    ponto: (f32, f32), quadro: Option<ID2D1Bitmap>,
    /// Prévias: as que se movem, a página sem elas e os painéis em miniatura. `cheia` pede a página toda.
    pub cenas: Vec<amostras::Cena>, pub fixo: Option<ID2D1Bitmap>, pub folha: Option<amostras::Folha>, pub cheia: bool,
    pub achou: Vec<central::Resultado>, pub destaque: Option<(&'static str, Instant)>,
}
/// Lista segurada com o mouse (ou o dedo), pela grade ou pela barrinha.
#[derive(Clone, Copy)]
struct Pega { y: f32, rol: f32, barra: bool, anda: bool, antes: (f32, Instant), vel: f32 }
impl Lancador {
    pub fn novo(sup: Superficie) -> Lancador {
        Lancador { sup, velha: Default::default(), ponto: (0.0, 0.0), quadro: None, cenas: vec![], fixo: None, folha: None, cheia: true, grupo_tema: None, ponteiros: None, aberto: false, lugar: None, leva: None, volta: None, quieta: false, mexia: false, inicio: Instant::now(), fechando: None, vidro: None, aba: 0, secao: central::INICIO, busca: String::new(), sel: 0, confirmar: None, achados: None, rol: 0.0, rol_x: 0.0, rol_v: 0.0, pega: None, usados: vec![], todos: false, itens: vec![], rato: None, passa: Default::default(), entrou: None, base: (0.0, 0.0), n_linha: 0, grupo_antes: 0, dir_grupo: 1.0, fim: 0.0, achou: vec![], destaque: None }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Que { Pedido, App, Conta, Fechar, Ajuste, Arquivo, Web }
pub struct Achado { pub que: Que, pub nome: String, pub caminho: String, pub chave: Option<String> }
/// O que a busca achou e onde cada item e cada título fica, sem a rolagem.
struct Lista { v: Vec<Achado>, lugar: Vec<R>, titulos: Vec<(&'static str, f32)>, fim: f32 }

impl App {
    fn lanc_tam(&self) -> (f32, f32) { match self.lanc.aba { 1 => central::TAM, 4 => pesquisa::TAM, _ => (W, H) } }
    fn lanc_lugar(&self) -> (f32, f32) {
        let (w, h) = self.lanc_tam();
        let (lw, lh) = (self.sw as f32 / self.esc, self.sh as f32 / self.esc);
        let (esq, dir) = self.lados();
        // A central é grande: fica no meio do espaço que a barra deixa.
        if self.lanc.aba == 1 {
            if let Some(l) = self.lanc.lugar { return l; }
            let b = self.altura_barra() + 6.0;
            return ((lw - w + esq - dir) / 2.0 - SOMBRA, (if self.no_topo() { b + (lh - b - h) / 2.0 } else { (lh - b - h) / 2.0 }).max(4.0) - SOMBRA);
        }
        let b = self.altura_barra() + 6.0;
        // O espaço livre: sem a barra e sem os menus do topo.
        let (x0, x1) = (esq + 8.0, (lw - dir - 8.0 - w).max(esq + 8.0));
        let y0 = (if self.no_topo() { b } else { 0.0 }).max(self.alto_menus() + 4.0);
        let y1 = if self.no_topo() { lh - 6.0 - h } else { lh - b - h }.max(y0);
        let junto = if self.no_topo() { y0 } else { y1 };
        let (x, y) = match self.cfg.op(Op::LancLugar) {
            1 => ((lw - w) / 2.0, ((lh - h) / 2.0).max(y0)),
            2 => (x0, junto),
            3 => (x1, junto),
            4 => ((x0 + x1) / 2.0, y0),
            // Perto do mouse: acima dele na metade de baixo da tela, abaixo na de cima.
            5 => { let (mx, my) = self.lanc.ponto; ((mx - w / 2.0).clamp(x0, x1), if my > lh / 2.0 { my - h - 10.0 } else { my + 14.0 }.clamp(y0, y1)) }
            // Com a barra em pé, abre encostado nela.
            _ if self.lateral() > 0 => (if dir > 0.0 { lw - dir - 6.0 - w } else { esq + 6.0 }, junto),
            _ => (if self.cfg.op(Op::Lado) == 1 { 8.0 } else { (lw - w) / 2.0 }, junto),
        };
        (x - SOMBRA, y - SOMBRA)
    }
    /// De que ponto da janela o launcher nasce (0 a 1 em cada direção): o lado da barra, do canto ou do mouse.
    fn lanc_origem(&self) -> (f32, f32) {
        let chao = if self.no_topo() { 0.0 } else { 1.0 };
        match self.cfg.op(Op::LancLugar) {
            1 => (0.5, 0.5),
            2 => (0.0, chao),
            3 => (1.0, chao),
            4 => (0.5, 0.0),
            5 => { let ((x, y), (w, h), (mx, my)) = (self.lanc_lugar(), self.lanc_tam(), self.lanc.ponto); (((mx - x - SOMBRA) / w).clamp(0.0, 1.0), if my > y + SOMBRA + h / 2.0 { 1.0 } else { 0.0 }) }
            _ => match self.lateral() { 1 => (0.0, 0.5), 2 => (1.0, 0.5), _ => (if self.cfg.op(Op::Lado) == 1 { 0.0 } else { 0.5 }, chao) },
        }
    }
    /// A abertura escolhida; a central é uma janela comum e sempre sobe.
    fn lanc_anima(&self) -> u8 { if self.lanc.aba == 1 { 0 } else { self.cfg.op(Op::LancAnima) } }
    fn lanc_dura(&self) -> (f32, f32) { [(0.32, 0.13), (0.30, 0.15), (0.34, 0.20), (0.34, 0.16), (0.24, 0.16), (0.0, 0.0)][self.lanc_anima() as usize % 6] }
    fn lanc_mexe(&self) -> bool { self.lanc.fechando.is_some() || self.lanc.inicio.elapsed().as_secs_f32() < self.lanc_dura().0 }
    /// Termina o desenho; se a janela está crescendo, guarda uma cópia para esticar nos próximos quadros.
    fn lanc_pronto(&mut self, t: &Tela) {
        self.lanc.quadro = if self.lanc_anima() == 1 && self.lanc_mexe() { t.guardar(&self.lanc.sup) } else { None };
        t.terminar();
    }

    pub fn abrir_lancador(&mut self, aba: usize) {
        if self.lanc.aberto && self.lanc.fechando.is_none() {
            if aba == 1 && self.lanc.aba == 1 { return sistema::ativar(self.lanc.sup.hwnd); }
            if self.lanc.aba == aba { return self.fechar_lancador(); }
            if self.lanc.aba == 1 { self.lanc.volta = Some(self.minimizada()); }
            // A pesquisa e a central têm outro tamanho: aí a janela é refeita.
            if ![1, 4].contains(&aba) && ![1, 4].contains(&self.lanc.aba) { self.ir_para_aba(aba); return self.fechar_painel(); }
            self.esp.renomeando = false;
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
        self.lanc.leva = None;
        let mut p = POINT::default();
        unsafe { let _ = GetCursorPos(&mut p); }
        self.lanc.ponto = (p.x as f32 / e, p.y as f32 / e);
        // A central é uma janela como as outras: fica na barra e no Alt+Tab, e pode ficar atrás.
        unsafe {
            let h = self.lanc.sup.hwnd;
            if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_SHOWNOACTIVATE); let _ = ShowWindow(h, SW_HIDE); }
            let ex = WS_EX_LAYERED | if aba == 1 { WS_EX_APPWINDOW } else { WS_EX_TOOLWINDOW };
            SetWindowLongPtrW(h, GWL_EXSTYLE, ex.0 as isize);
            let _ = SetWindowTextW(h, &windows::core::HSTRING::from(if aba == 1 { tr("Personalizar o Prisma") } else { "Prisma" }));
        }
        if aba == 1 { self.lanc.volta = None; }
        let ((x, y), (w, h)) = (self.lanc_lugar(), self.lanc_tam());
        let _ = self.lanc.sup.redimensionar(px(w), px(h));
        let vidro = vidro::capturar((x * e) as i32, (y * e) as i32, px(w), px(h)).and_then(|f| Vidro::novo(&self.tela, &f, e, self.cfg.raio()));
        let l = &mut self.lanc;
        (l.aberto, l.inicio, l.fechando, l.vidro) = (true, Instant::now(), None, vidro);
        (l.sel, l.rol, l.confirmar, l.todos, l.rato) = (0, 0.0, None, false, None);
        (l.rol_x, l.rol_v, l.pega) = (0.0, 0.0, None);
        l.busca.clear();
        (l.passa, l.destaque) = (Default::default(), None);
        if aba == 1 { unsafe { SetTimer(Some(self.barra.hwnd), T_CENA, 40, None); } }
        self.anim.retain(|k, _| !(k.starts_with("h3") || k.starts_with("p3")));
        // A ordem dos mais usados é a lida na abertura passada; a de agora fica pronta para a próxima.
        if let Some(v) = uso::relidos() { self.lanc.usados = v; self.lanc.achados = None; }
        self.lanc_chegou();
        uso::reler(self.apps.lista.lock().unwrap().clone());
        self.apps.atualizar();
        self.fundos[3] = None;
        self.desenhar_lancador();
        // O movimento começa a contar com a janela pronta: senão o começo dele se perde e ela dá um salto.
        self.lanc.inicio = Instant::now();
        self.mover_lancador(true);
        unsafe { 
            let (h, f) = (self.lanc.sup.hwnd, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
            if self.lanc.quieta {
                // Volta logo atrás da janela em uso.
                let na_frente = GetForegroundWindow();
                let _ = SetWindowPos(h, Some(HWND_NOTOPMOST), 0, 0, 0, 0, f | SWP_NOACTIVATE);
                if GetWindowLongPtrW(na_frente, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 == 0 { let _ = SetWindowPos(h, Some(na_frente), 0, 0, 0, 0, f | SWP_NOACTIVATE); }
                return self.pedir(3);
            }
            let _ = SetWindowPos(h, Some(if aba == 1 { HWND_NOTOPMOST } else { HWND_TOPMOST }), 0, 0, 0, 0, f);
        }
        sistema::frente(self.lanc.sup.hwnd);
        self.pedir(3);
    }
    /// Fecha o launcher ou a pesquisa. A central só fecha no X dela, com Esc ou Alt+F4.
    pub fn fechar_lancador(&mut self) { if self.lanc.aba != 1 { self.fechar_mesmo(); } }
    pub fn fechar_mesmo(&mut self) {
        if self.lanc.aberto && self.lanc.fechando.is_none() { self.lanc.fechando = Some(Instant::now()); if self.lanc_anima() == 1 { self.pedir(3); } self.pedir_quadro(); }
    }

    // ---------- Aplicativos ----------

    /// Mostrando só os aplicativos usados? Sem anotações do Windows, vale a lista inteira.
    fn so_usados(&self) -> bool { !self.lanc.todos && self.cfg.op(Op::Aplicativos) == 0 && !self.lanc.usados.is_empty() }
    pub fn lanc_todos(&mut self) { self.lanc.todos = !self.lanc.todos; (self.lanc.sel, self.lanc.rol, self.lanc.rol_x, self.lanc.rol_v) = (0, 0.0, 0.0, 0.0); }
    /// A lista de aplicativos chegou, ou o launcher abriu.
    pub fn lanc_chegou(&mut self) {
        if self.lanc.usados.is_empty() {
            let lista = self.apps.lista.lock().unwrap();
            self.lanc.usados = uso::em_ordem(&lista);
            self.lanc.achados = None;
        }
        if self.lanc.aba == 4 { self.pesquisar(); }
    }
    /// Guarda o resultado: só refaz quando o texto ou as listas mudam.
    fn achados(&mut self) -> Rc<Lista> {
        let marca = format!("{}|{}|{}|{}|{}", self.lanc.busca, self.apps.lista.lock().unwrap().len(), self.apps.arquivos.lock().unwrap().len(), self.cfg.op(Op::Arquivos), self.so_usados());
        if let Some((m, l)) = &self.lanc.achados && *m == marca { return l.clone(); }
        let (v, fixos) = self.procurar();
        let mut l = Lista { v, lugar: vec![], titulos: vec![], fim: 0.0 };
        if self.lanc.busca.trim().is_empty() {
            l.lugar = (0..l.v.len()).map(|i| { let (x, y) = Self::celula(i, fixos); R::new(x, y, CEL.0, CEL.1) }).collect();
            if fixos > 0 { l.titulos = vec![("Fixados", 0.0), (if self.so_usados() { "Mais usados" } else { "Todos os aplicativos" }, Self::celula(fixos, fixos).1 - 26.0)]; }
            l.fim = l.lugar.last().map_or(0.0, |r| r.y + r.h);
        } else {
            let (mut y, mut col, mut antes) = (0.0, 0, None);
            for a in &l.v {
                if antes != Some(a.que) {
                    if col > 0 { y += CEL.1; col = 0; }
                    if let Some(n) = match a.que { Que::Ajuste => Some("Configurações do Windows"), Que::Arquivo => Some("Arquivos"), _ => None } { l.titulos.push((n, y)); y += 28.0; }
                    antes = Some(a.que);
                }
                match a.que {
                    Que::App => { l.lugar.push(R::new(CEL.0 * col as f32, y, CEL.0, CEL.1)); col += 1; if col == COL { col = 0; y += CEL.1; } }
                    Que::Conta => { l.lugar.push(R::new(0.0, y, CEL.0 * COL as f32, 64.0)); y += 70.0; }
                    _ => { l.lugar.push(R::new(0.0, y, CEL.0 * COL as f32, 42.0)); y += 42.0; }
                }
            }
            l.fim = if col > 0 { y + CEL.1 } else { y };
        }
        let l = Rc::new(l);
        self.lanc.achados = Some((marca, l.clone()));
        l
    }
    pub fn procurar(&self) -> (Vec<Achado>, usize) {
        let lista = self.apps.lista.lock().unwrap();
        let q = simples(self.lanc.busca.trim());
        let novo = |a: &apps::AppInst| Achado { que: Que::App, nome: a.nome.clone(), caminho: a.caminho.clone(), chave: None };
        if q.is_empty() {
            let mut v: Vec<_> = self.fixados.iter().map(|f| Achado { que: Que::App, nome: f.nome.clone(), caminho: f.alvo.clone(), chave: Some(f.chave.clone()) }).collect();
            let n = v.len();
            if self.so_usados() {
                // Duas ou três fileiras, sem repetir o que já está fixado.
                let nomes: Vec<_> = v.iter().map(|a| simples(&a.nome)).collect();
                v.extend(self.lanc.usados.iter().filter(|a| !nomes.contains(&a.busca)).take(if n > 0 { 2 * COL } else { 3 * COL }).map(novo));
            } else { v.extend(lista.iter().map(novo)); }
            return (v, n);
        }
        let mut r = vec![];
        if let Some((nome, _)) = comandos::entender(&self.lanc.busca) { r.push(Achado { que: Que::Pedido, nome, caminho: self.lanc.busca.clone(), chave: None }); }
        if let Some(x) = calc::conta(&self.lanc.busca) { let s = calc::escrever(x); r.push(Achado { que: Que::Conta, nome: s.clone(), caminho: s, chave: None }); }
        else if let Some((v, m)) = unidades::converter(&self.lanc.busca) { r.push(Achado { que: Que::Conta, nome: format!("{v} {m}"), caminho: v, chave: None }); }
        // "fechar brave" pede às janelas dele que se fechem, como o X de cada uma.
        if let Some(n) = ["fechar ", "encerrar ", "kill ", "close ", "quit "].iter().find_map(|p| q.strip_prefix(p)).map(str::trim).filter(|n| n.len() > 1) {
            r.extend(self.grupos.iter().filter(|g| !g.janelas.is_empty() && simples(&g.nome).contains(n)).map(|g| Achado { que: Que::Fechar, nome: f!("Fechar {}", "Close {}", g.nome), caminho: g.chave.clone(), chave: None }));
        }
        // Primeiro o que começa com o texto, depois início de palavra, depois qualquer lugar.
        let mut v: Vec<_> = lista.iter().filter_map(|a| {
            let nota = if a.busca.starts_with(&q) { 0 } else if a.busca.contains(&format!(" {q}")) { 1 } else if a.busca.contains(&q) { 2 } else { return None };
            Some((nota, novo(a)))
        }).collect();
        v.sort_by_key(|x| x.0);
        r.extend(v.into_iter().map(|x| x.1));
        // Ferramenta do Windows que já apareceu como aplicativo não se repete.
        let nomes: Vec<_> = r.iter().filter(|a| a.que == Que::App).map(|a| simples(&a.nome)).collect();
        r.extend(busca::ajustes(&q).into_iter().filter(|x| !nomes.contains(&simples(tr(x.0)))).map(|(n, u)| Achado { que: Que::Ajuste, nome: tr(n).into(), caminho: u.into(), chave: None }));
        if self.cfg.op(Op::Arquivos) == 1 {
            let arqs = self.apps.arquivos.lock().unwrap();
            r.extend(busca::arquivos(&arqs, &q, 21).into_iter().map(|a| Achado { que: Que::Arquivo, nome: a.nome.clone(), caminho: a.caminho.clone(), chave: Some(a.caminho.clone()) }));
        }
        (r, 0)
    }
    /// Posição do item na grade, sem a rolagem.
    fn celula(i: usize, fixos: usize) -> (f32, f32) {
        let bloco = if fixos > 0 { 26.0 } else { 0.0 };
        let (k, y0) = if i < fixos { (i, bloco) } else { (i - fixos, if fixos > 0 { 2.0 * bloco + CEL.1 * fixos.div_ceil(COL) as f32 } else { 0.0 }) };
        (CEL.0 * (k % COL) as f32, y0 + CEL.1 * (k / COL) as f32)
    }
    /// Até onde a lista rola.
    fn rol_max(&mut self) -> f32 { (self.achados().fim - GRADE).max(0.0) }
    fn rolar(&mut self, d: f32) {
        let max = if self.lanc.aba == 4 { self.pesquisa_max() } else { self.rol_max() };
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
        let max = self.rol_max();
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
            let max = self.rol_max();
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
        if !matches!(self.lanc.aba, 0 | 1 | 3 | 4) { return; }
        match c {
            '\u{16}' => if let Some(s) = widgets::colado() { self.lanc.busca.extend(s.trim().chars().filter(|c| !c.is_control()).take(300)); },
            // Sem nada escrito, voltar leva ao início da central.
            '\u{8}' => if self.lanc.busca.pop().is_none() && self.lanc.aba == 1 { self.lanc.secao = central::INICIO; },
            '\u{7f}' => self.lanc.busca.clear(), // Ctrl+Backspace
            c if !c.is_control() && self.lanc.busca.chars().count() < 60 => self.lanc.busca.push(c),
            _ => return,
        }
        (self.lanc.sel, self.lanc.rol) = (0, 0.0);
        (self.lanc.rol_x, self.lanc.rol_v) = (0.0, 0.0);
        if self.lanc.aba == 4 { self.pesquisar(); }
        if self.lanc.aba == 1 { self.procurar_ajuste(); }
        self.pedir_quadro();
    }
    pub fn lanc_tecla(&mut self, k: VIRTUAL_KEY) {
        if k == VK_ESCAPE {
            if self.lanc.aba == 4 && !self.lanc.busca.is_empty() { return self.lanc_letra('\u{7f}'); }
            if matches!(self.lanc.aba, 0 | 1 | 3) && !self.lanc.busca.is_empty() { self.lanc.busca.clear(); self.lanc.sel = 0; return self.pedir_quadro(); }
            return self.fechar_mesmo();
        }
        if k == VK_F1 { return self.mostrar_atalhos(); }
        if self.lanc.aba == 4 { return self.pesquisa_tecla(k); }
        if self.lanc.aba == 1 { return self.central_tecla(k); }
        if k == VK_TAB { self.ir_para_aba(3 - self.lanc.aba); return self.pedir_quadro(); }
        if self.lanc.aba == 3 {
            let n = self.esp.v.len() + (self.esp.v.len() < 9) as usize;
            match k { VK_RETURN => self.espaco_enter(), VK_DOWN => self.esp.sel = (self.esp.sel + 1) % n, VK_UP => self.esp.sel = (self.esp.sel + n - 1) % n, _ => {} }
            return self.pedir_quadro();
        }
        let l = self.achados();
        if l.v.is_empty() { return; }
        let s = self.lanc.sel.min(l.v.len() - 1);
        // Para cima e para baixo: a linha vizinha, no item mais perto da mesma coluna.
        let vizinha = |desce: bool| {
            let r = l.lugar[s];
            let ys = l.lugar.iter().map(|q| q.y).filter(|y| if desce { *y > r.y + 1.0 } else { *y < r.y - 1.0 });
            let y = if desce { ys.fold(f32::MAX, f32::min) } else { ys.fold(f32::MIN, f32::max) };
            (0..l.v.len()).filter(|i| (l.lugar[*i].y - y).abs() < 1.0).min_by(|a, b| (l.lugar[*a].x - r.x).abs().total_cmp(&(l.lugar[*b].x - r.x).abs())).unwrap_or(s)
        };
        let novo = match k {
            VK_RETURN => { let a = self.como_admin(&l.v[s]).unwrap_or_else(|| self.ao_abrir(&l.v[s])); return self.executar(a); }
            VK_RIGHT => s + 1,
            VK_LEFT => s.saturating_sub(1),
            VK_DOWN => vizinha(true),
            VK_UP => vizinha(false),
            _ => return,
        }.min(l.v.len() - 1);
        self.lanc.sel = novo;
        let r = l.lugar[novo];
        if r.y < self.lanc.rol + 26.0 { self.lanc.rol = (r.y - 26.0).max(0.0); }
        if r.y + r.h > self.lanc.rol + GRADE { self.lanc.rol = r.y + r.h - GRADE; }
        self.pedir_quadro();
    }
    pub fn ao_abrir(&self, a: &Achado) -> Acao { if a.que == Que::Pedido { comandos::entender(&a.caminho).map_or(Acao::FecharLauncher, |x| Acao::Pedir(x.1)) } else if a.que == Que::Conta { Acao::Copiar(self.lanc.busca.trim().into(), a.caminho.clone()) } else if a.que == Que::Fechar { Acao::FecharJanelas(a.caminho.clone()) } else if a.que == Que::Arquivo && busca::executa(&a.caminho) { Acao::Mostrar(a.caminho.clone()) } else { Acao::Abrir(a.caminho.clone()) } }
    /// Com Ctrl + Shift o aplicativo abre como administrador; o Windows ainda pergunta.
    pub fn como_admin(&self, a: &Achado) -> Option<Acao> {
        let aperta = |k: VIRTUAL_KEY| unsafe { GetKeyState(k.0 as i32) } < 0;
        (a.que == Que::App && aperta(VK_CONTROL) && aperta(VK_SHIFT)).then(|| Acao::Admin(a.caminho.clone()))
    }
    pub fn mostrar_atalhos(&mut self) {
        self.abrir_painel(Tipo::Cartao(cartoes::Cartao::Atalhos), self.meio_barra());
    }
    pub fn esconder_lancador(&mut self) {
        if !self.lanc_por_cima() { return; }
        self.lanc.aberto = false;
        self.alvos[3].clear();
        unsafe { let _ = KillTimer(Some(self.barra.hwnd), T_CENA); let _ = ShowWindow(self.lanc.sup.hwnd, SW_HIDE); let _ = DwmFlush(); }
    }
    pub fn lanc_roda(&mut self, passos: f32) {
        match self.lanc.aba {
            0 => self.rolar(-passos * CEL.1),
            4 => self.rolar(-passos * 84.0),
            1 if self.lanc.secao == central::WIDGETS && self.lanc.busca.is_empty() => { self.wd.grupo = (self.wd.grupo as i32 - passos.signum() as i32).clamp(0, widgets::GRUPOS.len() as i32 - 1) as usize; self.pedir_quadro(); }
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
        t.texto(if q.is_empty() { "Busque aplicativos, arquivos e ajustes, ou digite uma conta" } else { &q }, area, Fonte::Normal, 14.0, Lado::Esq, if q.is_empty() { SUAVE } else { BRANCO });
        let lq = if q.is_empty() { -3.0 } else { t.medir(&q, Fonte::Normal, 14.0, area.w).0 };
        t.caixa(R::new(area.x + lq + 1.0, b.y + 13.0, 1.5, 16.0), 0.0, REALCE);

        let l = self.achados();
        let v = &l.v;
        let g = R::new(c.x + 19.0, c.y + TOPO, c.w - 38.0, GRADE);
        let rol = self.deslizar();
        let max = (l.fim - GRADE).max(0.0);
        t.recortar(g, 0.0);
        if v.is_empty() {
            let aviso = if self.apps.lista.lock().unwrap().is_empty() { "Lendo os aplicativos..." } else { "Nada encontrado" };
            t.texto(aviso, g, Fonte::Forte, 14.0, Lado::Centro, SUAVE);
        }
        for (nome, y) in &l.titulos { t.texto(nome, R::new(g.x + 6.0, g.y + y - rol, 300.0, 26.0), Fonte::Forte, 12.5, Lado::Esq, SUAVE); }
        for (i, a) in v.iter().enumerate() {
            let q0 = l.lugar[i];
            let r = R::new(g.x + q0.x + 2.0, g.y + q0.y - rol + 2.0, q0.w - 4.0, q0.h - 4.0);
            if r.y + r.h < g.y || r.y > g.y + g.h { continue; }
            let base = if i == self.lanc.sel && !(q.is_empty() && i == 0) { cor(0xFFFFFF, 0.13) } else if a.que == Que::Conta { com_alfa(REALCE, 0.14) } else { NADA };
            let a_fazer = self.ao_abrir(a);
            let e = self.botao(3, r, 14.0, base, LEVE, a_fazer);
            // O clique não vale na parte escondida pela rolagem.
            if let Some((z, _)) = self.alvos[3].last_mut() {
                let (y0, y1) = (z.y.max(g.y), (z.y + z.h).min(g.y + g.h));
                (z.y, z.h) = (y0, y1 - y0);
            }
            match a.que {
                Que::App => {}
                Que::Conta => {
                    t.icone("\u{E8EF}", R::new(r.x + 12.0, r.y, 34.0, r.h), 19.0, REALCE);
                    t.texto(&a.nome, R::new(r.x + 58.0, r.y, r.w - 240.0, r.h), Fonte::Forte, 24.0, Lado::Esq, BRANCO);
                    t.texto("Enter copia", R::new(r.x, r.y, r.w - 18.0, r.h), Fonte::Normal, 12.0, Lado::Dir, SUAVE);
                    continue;
                }
                Que::Ajuste | Que::Arquivo | Que::Web | Que::Fechar | Que::Pedido => {
                    let p = std::path::Path::new(&a.caminho);
                    let ext = p.extension().unwrap_or_default().to_string_lossy().to_lowercase();
                    let g = if a.que == Que::Ajuste { "\u{E713}" } else if a.que == Que::Fechar { "\u{E711}" } else if a.que == Que::Pedido { "\u{E945}" } else { match ext.as_str() {
                        "" => "\u{E8B7}", "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "heic" => "\u{EB9F}", "mp4" | "mkv" | "mov" | "avi" | "webm" => "\u{E714}", "mp3" | "wav" | "flac" | "ogg" | "m4a" => "\u{E8D6}",
                        "pdf" => "\u{EA90}", "zip" | "rar" | "7z" => "\u{F012}", "exe" | "msi" => "\u{ECAA}", _ => "\u{E8A5}" } };
                    t.icone(g, R::new(r.x + 12.0, r.y, 26.0, r.h), 15.0, if a.que == Que::Ajuste { REALCE } else { SUAVE });
                    t.texto(&a.nome, R::new(r.x + 50.0, r.y, r.w - 270.0, r.h), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
                    let onde = if matches!(a.que, Que::Ajuste | Que::Fechar | Que::Pedido) { String::new() } else { p.parent().and_then(|d| d.file_name()).map(|d| d.to_string_lossy().into_owned()).unwrap_or_default() };
                    t.texto(&onde, R::new(r.x + r.w - 214.0, r.y, 200.0, r.h), Fonte::Normal, 11.5, Lado::Dir, SUAVE);
                    continue;
                }
            }
            let l = 36.0 * e;
            let q = R::new(r.x + (r.w - l) / 2.0, r.y + 28.0 - l / 2.0, l, l);
            // O ícone não muda de tamanho com o clique: redimensionar a cada quadro o faria tremer.
            let fixo = R::new(r.x + (r.w - 36.0) / 2.0, r.y + 10.0, 36.0, 36.0);
            match self.icone_app(a) { Some(b) => t.icone_app(&b, fixo), None => t.icone("\u{ECAA}", q, 26.0, SUAVE) }
            t.texto(&a.nome, R::new(r.x + 5.0, r.y + 54.0, r.w - 10.0, 22.0), Fonte::Normal, 11.5, Lado::Centro, BRANCO);
        }
        t.soltar();
        if max > 0.0 {
            let (y, h) = Self::barrinha(rol, max);
            let perto = self.lanc.pega.is_some_and(|p| p.barra) || self.mouse.is_some_and(|(j, x, y)| j == 3 && x >= c.x + W - 22.0 && (g.y..g.y + g.h).contains(&y));
            let l = self.suave("l_barrinha".into(), if perto { 7.0 } else { 4.0 });
            t.caixa(R::new(c.x + W - 10.0 - l / 2.0, g.y + y, l, h), l / 2.0, cor(0xFFFFFF, if perto { 0.45 } else { 0.24 }));
        }

        // Rodapé
        let y = c.y + c.h - 50.0;
        t.caixa(R::new(c.x + 20.0, y, c.w - 40.0, 1.0), 0.0, LINHA);
        let n = if q.is_empty() { self.apps.lista.lock().unwrap().len() } else { v.len() };
        if q.is_empty() && !self.lanc.usados.is_empty() && self.cfg.op(Op::Aplicativos) == 0 {
            let s = if self.lanc.todos { tr("Só os mais usados").to_string() } else { f!("Ver todos os {n}", "See all {n}") };
            let r = R::new(c.x + 20.0, y + 9.0, t.medir(&s, Fonte::Forte, 12.5, 240.0).0 + 32.0, 32.0);
            self.botao(3, r, 16.0, CARTAO, LEVE, Acao::TodosApps);
            t.texto(&s, r, Fonte::Forte, 12.5, Lado::Centro, BRANCO);
        } else { t.texto(&if q.is_empty() { f!("{n} aplicativos", "{n} apps") } else { format!("{n} {}", tr(if n == 1 { "resultado" } else { "resultados" })) }, R::new(c.x + 26.0, y + 2.0, 220.0, 46.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE); }
        if self.cfg.op(Op::Energia) == 1 {
            if self.lanc.confirmar.is_some_and(|x| x.1.elapsed() > Duration::from_secs(4)) { self.lanc.confirmar = None; }
            let mut x = c.x + c.w - 20.0;
            for (k, g, nome, fundo, letra) in [(3u8, "\u{E7E8}", "Desligar?", 0xD93A40, 0xFFFFFF), (2, "\u{E777}", "Reiniciar?", 0x1C8547, 0xFFFFFF), (1, "\u{E708}", "Suspender?", 0xF5C02E, 0x1B1C20), (0, "\u{E72E}", "", 0, 0xFFFFFF)] {
                let conf = self.lanc.confirmar.is_some_and(|x| x.0 == k);
                let w = if conf { 130.0 } else { 38.0 };
                x -= w;
                let r = R::new(x, y + 7.0, w, 36.0);
                let e = self.botao(3, r, 18.0, if conf { cor(fundo, 1.0) } else { NADA }, LEVE, Acao::Energia(k));
                if conf { t.cru(true); t.texto(nome, r, Fonte::Forte, 12.5, Lado::Centro, cor(letra, 1.0)); t.cru(false); } else { t.icone(g, r, 15.0 * e, BRANCO); }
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
        let r = R::new(x, *y, self.lanc.fim - x, LINHA_CFG);
        *y += LINHA_CFG;
        self.lanc.n_linha += 1;
        self.cascata(t, self.lanc.n_linha);
        self.acender(t, R::new(r.x + 4.0, r.y + 4.0, r.w - 8.0, r.h - 8.0), 14.0, nome);
        if desc.is_empty() {
            t.texto(nome, R::new(r.x + 16.0, r.y, 340.0, r.h), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
        } else {
            t.texto(nome, R::new(r.x + 16.0, r.y + 8.0, 340.0, 20.0), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
            t.texto(desc, R::new(r.x + 16.0, r.y + 27.0, 340.0, 17.0), Fonte::Normal, 11.5, Lado::Esq, SUAVE);
        }
        r
    }
    /// Fundo de `n` linhas de ajuste, com um risco entre elas.
    pub fn cfg_cartao(&mut self, t: &Tela, x: f32, y: f32, n: usize) {
        let w = self.lanc.fim - x;
        t.caixa(R::new(x, y, w, LINHA_CFG * n as f32), 18.0, CARTAO);
        for i in 1..n { t.caixa(R::new(x + 16.0, y + LINHA_CFG * i as f32, w - 32.0, 1.0), 0.0, cor(0xFFFFFF, 0.06)); }
    }
    fn cfg_seg(&mut self, t: &Tela, y: &mut f32, x: f32, nome: &str, desc: &str, ops: &[&str], atual: u8, acao: impl Fn(u8) -> Acao) {
        let r = self.cfg_linha(t, y, x, nome, desc);
        let l = if ops.iter().any(|o| tr(o).chars().count() > 12) { 128.0 } else { 84.0 };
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
    pub fn cfg_op(&mut self, t: &Tela, y: &mut f32, x: f32, nome: &str, desc: &str, op: Op, ops: &[&str]) {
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
        // A bolinha contrasta com a cor de destaque: escura nas claras, branca nas outras.
        let r = t.tema_atual().realce;
        let clara = 0.299 * r[0] + 0.587 * r[1] + 0.114 * r[2] > 0.62;
        let bola = R::new(b.x + 3.0 + 18.0 * p, b.y + 3.0, 16.0, 16.0);
        t.cru(true);
        t.caixa(bola, 8.0, cor(0xFFFFFF, 1.0));
        if clara { t.caixa(bola, 8.0, cor(0x17181C, p)); }
        t.cru(false);
    }
    pub fn cfg_mostra(&mut self, t: &Tela, y: &mut f32, x: f32, nome: &str, desc: &str, op: Op) {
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

    /// Páginas de ajustes da central.
    pub fn pagina_ajustes(&mut self, t: &Tela, s: usize, x: f32, y: f32, w: f32) {
        let mut y = y;
        if s == 1 { return self.secao_tema(t, x, y, w); }
        if s == central::FORMATO { return self.secao_formato(t, x, y, w); }
        if s == central::ILHA { return self.secao_ilha(t, x, y, w); }
        if s == central::PONTEIRO { return self.secao_ponteiro(t, x, y, w); }
        if s == 4 { return self.secao_alttab(t, x, y, w); }
        if s == 3 { return self.secao_animacoes(t, x, y); }
        // Os dois painéis vêm antes, com o desenho de cada escolha.
        if s == 5 {
            self.fundo_previas(t, x, y, 2, amostras::LINHA_ALTA);
            let y = &mut y;
            self.cfg_previas(t, y, x, "Painel rápido", Op::Rapido, &["Lista", "Blocos", "Medidores"]);
            self.cfg_previas(t, y, x, "Painel de música", Op::PainelMusica, &["Capa", "Disco", "Faixa"]);
            *y += 8.0;
            t.deslocar(self.lanc.base);
        }
        let linhas = match s { 0 => if self.cfg.op(Op::Barra) == 2 { 9 } else { 10 }, 2 => 5, 5 => 5, 6 => if loja::empacotado() { 5 } else { 7 }, 9 => 7, 7 => 10, _ => 5 };
        self.cfg_cartao(t, x, y, linhas);
        let y = &mut y;
        let nota = match s {
            0 => {
                self.cfg_op(t, y, x, "Exibição", ["Sempre na tela", "Aparece no rodapé da tela", "Some por completo", "A barra original volta"][self.cfg.op(Op::Barra) as usize & 3], Op::Barra, &["Visível", "Auto", "Oculta", "Windows"]);
                self.cfg_op(t, y, x, "Lugar na tela", "", Op::BarraLugar, &["Embaixo", "Em cima", "Esquerda", "Direita"]);
                self.cfg_mostra(t, y, x, "Menus no topo", if self.no_topo() { "Pede a barra em outro lugar" } else { "Os menus do programa em uso, como no Mac" }, Op::Menus);
                self.cfg_op(t, y, x, "Alinhamento", "", Op::Lado, &["Centro", if self.lateral() > 0 { "Topo" } else { "Esquerda" }]);
                self.cfg_botao(t, y, x, "Formato e tamanho", ["Cápsulas soltas", "Uma peça só", "Compacta, só os ícones", "De ponta a ponta"][self.cfg.op(Op::Formato) as usize & 3], "Escolher", Acao::Secao(8));
                self.cfg_mostra(t, y, x, "Pesquisa e tarefas", "Botões ao lado do Iniciar", Op::MostraBusca);
                self.cfg_mostra(t, y, x, "Música", "Cápsula com o que está tocando", Op::MostraMusica);
                self.cfg_mostra(t, y, x, "Estado do PC", "Rede, volume e bateria", Op::MostraEstado);
                self.cfg_mostra(t, y, x, "Relógio", "", Op::MostraRelogio);
                if self.cfg.op(Op::Barra) != 2 {
                    self.cfg_mostra(t, y, x, "Barra firme", "Fundo mais fechado quando uma janela encosta nela", Op::BarraCheia);
                }
                if self.cfg.op(Op::Barra) == 2 { "Para voltar aqui com a barra oculta, use Ctrl + Alt + Espaço." } else { "" }
            }

            2 => {
                self.cfg_op(t, y, x, "Botão Iniciar", "O que ele abre", Op::Iniciar, &["Launcher", "Windows"]);
                self.cfg_op(t, y, x, "Tecla Windows", "O que ela abre", Op::TeclaWin, &["Windows", "Launcher"]);
                self.cfg_op(t, y, x, "Pesquisa", "A lupa da barra e Win + S", Op::Pesquisa, &["Prisma", "Windows"]);
                self.cfg_op(t, y, x, "Aplicativos no launcher", "A busca encontra todos sempre", Op::Aplicativos, &["Usados", "Todos"]);
                self.cfg_mostra(t, y, x, "Botões de energia", "Bloquear, suspender, reiniciar e desligar", Op::Energia);
                *y += 8.0;
                t.deslocar(self.lanc.base);
                self.cfg_fundo(t, x, *y, 2);
                self.cfg_previas(t, y, x, "Lugar do launcher", Op::LancLugar, &["Na barra", "Centro", "À esquerda", "À direita", "No topo", "No mouse"]);
                self.cfg_previas(t, y, x, "Abertura do launcher", Op::LancAnima, &["Subir", "Crescer", "Gaveta", "Deslizar", "Suave", "Nenhuma"]);
                "Ctrl + Alt + Espaço abre o launcher em qualquer caso. O lugar e a abertura valem também para a pesquisa."
            }

            7 => {
                self.cfg_mostra(t, y, x, "Atalhos com Win + Alt", "Notas, agenda, espaços e outros", Op::Atalhos);
                self.cfg_mostra(t, y, x, "Volume por aplicativo", "Roda do mouse sobre o ícone dele", Op::VolumeApp);
                self.cfg_mostra(t, y, x, "Arrastar partes da barra", "Mudam de ordem ao segurar e mover", Op::Arrastar);
                self.cfg_mostra(t, y, x, "Downloads na barra", "Aparecem enquanto algo baixa", Op::Downloads);
                self.cfg_mostra(t, y, x, "Continuar de onde parou", "Pergunta depois de reiniciar o PC", Op::Retomar);
                self.cfg_mostra(t, y, x, "Arquivos na busca", "Só os nomes, e só neste PC", Op::Arquivos);
                self.cfg_mostra(t, y, x, "Letra das músicas", "Envia título e artista ao lrclib.net", Op::Letras);
                self.cfg_mostra(t, y, x, "Soltar arquivos na barra", "Vão para a prateleira ou abrem no programa", Op::Soltar);
                self.cfg_mostra(t, y, x, "Olhada com a tecla espaço", "Mostra o arquivo selecionado no Explorador", Op::Olhada);
                self.cfg_botao(t, y, x, "Atalhos do teclado", "", "Ver a lista", Acao::VerAtalhos);
                ""
            }
            5 => {

                self.cfg_mostra(t, y, x, "Abrir a música com o mouse", "Basta passar por cima dela na barra", Op::MusicaMouse);
                self.cfg_op(t, y, x, "Fundo dos painéis", "Também vale para o launcher", Op::FundoPainel, &["Vidro", "Papel", "Música"]);
                self.cfg_op(t, y, x, "Acabamento", "Luz por cima do fundo", Op::Acabamento, &["Liso", if ingles() { "Shine" } else { "Brilho" }, "Aurora", "Brasa", "Líquido"]);
                self.cfg_op(t, y, x, "Contorno", "Linha em volta", Op::Contorno, &["Nenhum", "Fino", "Destaque"]);
                self.cfg_op(t, y, x, "Cantos", "", Op::Cantos, &["Redondos", "Discretos", "Retos"]);
                if self.cfg.op(Op::Acabamento) == 4 { "Vale para os painéis, o launcher e o Alt + Tab. O líquido vale também para a barra e a ilha." } else { "Vale para os painéis, o launcher e o Alt + Tab." }
            }
            9 => {
                self.cfg_op(t, y, x, "Notificações", "E o calendário do relógio", Op::Avisos, &[if self.cfg.ilha { "Na ilha" } else { "No cartão" }, "Só no painel", "Windows"]);
                self.cfg_mostra(t, y, x, "Ícones das notificações", "De quem são e quantas, na barra", Op::Pilha);
                self.cfg_op(t, y, x, "Selos nos ícones", "Quantas notificações cada programa tem", Op::Selos, &["Nenhum", "Número", "Ponto"]);
                self.cfg_mostra(t, y, x, "Aviso do Caps Lock", "E do Num Lock, ao ligar e desligar", Op::TravaAviso);
                self.cfg_mostra(t, y, x, "Códigos de verificação", "Lê as notificações para achar o código", Op::Codigos);
                self.cfg_mostra(t, y, x, "Prévias das janelas", "Ao clicar em um app com várias", Op::Previas);
                self.cfg_mostra(t, y, x, "Histórico do que copiou", "40 textos, só na memória. Win + Alt + V", Op::Copias);
                ""
            }
            _ => {
                self.cfg_op(t, y, x, "Idioma", "Do Prisma e do instalador", Op::Idioma, &["Automático", "Português", "English"]);
                let inicia = self.inicia;
                self.cfg_chave(t, y, x, "Abrir com o Windows", "", inicia, Acao::LigarInicio);
                if loja::empacotado() {
                    self.cfg_botao(t, y, x, &f!("Versão {}", "Version {}", env!("CARGO_PKG_VERSION")), "Quem atualiza é a loja da Microsoft", "Abrir a loja", Acao::Atualizar);
                } else {
                    self.cfg_op(t, y, x, "Quando sair versão nova", "Procura no GitHub a cada 10 minutos", Op::Atualizar, &["Avisar", "Instalar", "Nada"]);
                    self.cfg_botao(t, y, x, &f!("Versão {}", "Version {}", env!("CARGO_PKG_VERSION")), "Mostra o que mudou e instala daqui", "Procurar", Acao::Atualizar);
                }
                self.cfg_botao(t, y, x, "Voltar ao padrão", "Desfaz os ajustes do Prisma", "Restaurar", Acao::Padroes);
                self.cfg_botao(t, y, x, "Fechar o Prisma", "A barra original volta", "Sair", Acao::Sair);
                if !loja::empacotado() {
                    self.cfg_botao(t, y, x, "Remover do PC", "Pergunta antes e pode guardar os ajustes", "Desinstalar", Acao::Desinstalar);
                }
                ""
            }
        };
        self.cascata(t, linhas + 1);
        t.texto(nota, R::new(x + 16.0, *y + 4.0, 660.0, 26.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
    }

    /// Cada animação com a prévia de todas as escolhas.
    fn secao_animacoes(&mut self, t: &Tela, x: f32, mut y: f32) {
        let prisma = self.cfg.op(Op::Animacao) == 1;
        self.cfg_fundo(t, x, y, if prisma { 7 } else { 3 });
        let y = &mut y;
        self.cfg_previas(t, y, x, "Animações de janelas", Op::Animacao, &["Windows", "Prisma", "Nenhuma"]);
        self.cfg_previas(t, y, x, "Barra ao sumir e voltar", Op::BarraAnima, &["Centro", "Deslizar", "Cascata", "Suave"]);
        self.cfg_previas(t, y, x, "Painéis e ilha", Op::Movimento, &["Soltos", "Calmos", "Parados"]);
        if prisma {
            self.cfg_previas(t, y, x, "Minimizar e restaurar", Op::Minimizar, &["Voar", "Encolher", "Sumir", "Gênio"]);
            self.cfg_previas(t, y, x, "Maximizar", Op::Maximizar, &["Crescer", "Nenhuma"]);
            self.cfg_previas(t, y, x, "Fechar", Op::Fechar, &["Encolher", "Cair", "Sumir", "Nenhuma"]);
            self.cfg_previas(t, y, x, "Velocidade", Op::Velocidade, &["Rápida", "Normal", "Lenta"]);
        }
        t.texto("Cada opção mostra como ela se move. Clique em uma para usar.", R::new(x + 16.0, *y + 4.0, 560.0, 26.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
    }

    /// Os lados da ilha, cada um em uma tela em miniatura, e o jeito dela.
    fn secao_ilha(&mut self, t: &Tela, x: f32, y0: f32, w: f32) {
        let atual = self.cfg.op(Op::IlhaLugar);
        let l = (w - 24.0) / 4.0;
        for (i, (nome, lugar)) in [("Em cima", 0), ("Embaixo", 5), ("Lado esquerdo", 3), ("Lado direito", 4)].into_iter().enumerate() {
            let r = R::new(x + (l + 8.0) * i as f32, y0, l, 100.0);
            self.cascata(t, i);
            let sel = lugar == atual;
            self.botao(3, r, 16.0, if sel { com_alfa(REALCE, 0.20) } else { CARTAO }, LEVE, Acao::Opcao(Op::IlhaLugar, lugar));
            t.texto(nome, R::new(r.x, r.y + 70.0, r.w, 22.0), Fonte::Forte, 12.0, Lado::Centro, BRANCO);
            let q = R::new(r.x + r.w / 2.0 - 45.0, r.y + 14.0, 90.0, 52.0);
            t.caixa(q, 8.0, cor(0xFFFFFF, 0.13));
            // Na miniatura ela está no ponto da borda em que você a deixou.
            let p = self.cfg.ponto_ilha[Config::lado_ilha(lugar)];
            let (px, py) = (q.x + 5.0 + p * (q.w - 40.0), q.y + 5.0 + p * (q.h - 34.0));
            let p = match lugar { 0 => R::new(px, q.y + 5.0, 30.0, 8.0), 5 => R::new(px, q.y + q.h - 13.0, 30.0, 8.0), 3 => R::new(q.x + 5.0, py, 8.0, 24.0), _ => R::new(q.x + q.w - 13.0, py, 8.0, 24.0) };
            t.caixa(p, 4.0, if sel { REALCE } else { BRANCO });
        }
        let mut y = y0 + 112.0;
        t.deslocar(self.lanc.base);
        self.cfg_cartao(t, x, y, 4);
        let y = &mut y;
        let (ilha, tam) = (self.cfg.ilha, self.cfg.tamanho_ilha);
        self.cfg_chave(t, y, x, "Dynamic Island", if ilha { "Música e avisos na borda da tela" } else { "Desligada: tudo fica no cartão de mídia" }, ilha, Acao::LigarIlha);
        self.cfg_op(t, y, x, "Estilo da ilha", "", Op::IlhaEstilo, &["Vidro", "Preta", "Colorida", "Neon"]);
        self.cfg_op(t, y, x, "Forma da ilha", "", Op::IlhaForma, &["Flutuante", "Entalhe", "Cartão"]);
        self.cfg_desl(t, y, x, "Tamanho da ilha", 2, tam);
        *y += 8.0;
        t.deslocar(self.lanc.base);
        self.cfg_fundo(t, x, *y, 1);
        self.cfg_previas(t, y, x, "Em repouso", Op::IlhaRepouso, &["Fio", "Cápsula", "Escondida"]);
        t.texto(if ilha { "Arraste a ilha para deslizar pela borda. Clique de novo no lado escolhido para voltar ao meio." } else { "O cartão de mídia abre na música da barra, com avisos, tarefas e agenda." }, R::new(x + 16.0, *y + 4.0, 500.0, 26.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
    }

    /// Os formatos da barra, cada um com um desenho em miniatura, e os ajustes de tamanho.
    fn secao_formato(&mut self, t: &Tela, x: f32, y0: f32, w: f32) {
        let atual = self.cfg.op(Op::Formato);
        let l = (w - 24.0) / 4.0;
        for (i, nome) in ["Cápsulas", "Unida", "Compacta", "Inteira"].into_iter().enumerate() {
            let r = R::new(x + (l + 8.0) * i as f32, y0, l, 94.0);
            self.cascata(t, i);
            let sel = i as u8 == atual;
            self.botao(3, r, 16.0, if sel { com_alfa(REALCE, 0.20) } else { CARTAO }, LEVE, Acao::Opcao(Op::Formato, i as u8));
            t.texto(nome, R::new(r.x, r.y + 64.0, r.w, 22.0), Fonte::Forte, 12.5, Lado::Centro, BRANCO);
            let (cx, cy, f, c) = (r.x + r.w / 2.0, r.y + 38.0, if sel { REALCE } else { BRANCO }, cor(0xFFFFFF, 0.28));
            let p = |dx: f32, w: f32| t.caixa(R::new(cx + dx - w / 2.0, cy - 8.0, w, 16.0), 8.0, c);
            let o = |dx: f32| t.caixa(R::new(cx + dx - 3.0, cy - 3.0, 6.0, 6.0), 2.0, f);
            match i {
                0 => { p(-26.0, 42.0); p(12.0, 26.0); p(38.0, 18.0); for d in [-38.0, -26.0, -14.0, 12.0, 38.0] { o(d); } }
                1 => { p(0.0, 94.0); for d in [-38.0, -26.0, -14.0, 12.0, 38.0] { o(d); } }
                2 => { p(0.0, 62.0); for k in 0..5 { o(-22.0 + 11.0 * k as f32); } }
                _ => { t.caixa(R::new(r.x + 6.0, cy - 8.0, r.w - 12.0, 16.0), 1.0, c); for d in [-26.0, -13.0, 0.0, 13.0, 26.0] { o(d); } }
            }
        }
        let mut y = y0 + 106.0;
        t.deslocar(self.lanc.base);
        self.cfg_cartao(t, x, y, if atual == 2 { 6 } else { 5 });
        let y = &mut y;
        if atual == 2 {
            self.cfg_op(t, y, x, "Widgets na barra compacta", "Curtos: o ícone e o valor", Op::WidCompacta, &["Sem", "Curtos", "Completos"]);
        }
        self.cfg_op(t, y, x, "Tamanho", "", Op::Tamanho, &["Mini", "Pequena", "Média", "Grande", "Enorme"]);
        self.cfg_op(t, y, x, "Espaço entre os ícones", "", Op::Espaco, &["Juntos", "Normal", "Soltos"]);
        self.cfg_op(t, y, x, "Cantos da barra", "", Op::BarraCantos, &["Redondos", "Suaves", "Retos"]);
        self.cfg_mostra(t, y, x, "Imagem do vídeo", "Quando o site não envia uma capa", Op::Video);
        self.cfg_mostra(t, y, x, "Capa em HD", "Envia o título do vídeo ao YouTube", Op::CapaHd);
        *y += 8.0;
        t.deslocar(self.lanc.base);
        self.cfg_fundo(t, x, *y, 1);
        self.cfg_previas(t, y, x, "Onda dos ícones", Op::Onda, &["Nenhuma", "Leve", "Média", "Forte"]);
        t.texto("A imagem do vídeo é lida da janela dele e fica só na memória.", R::new(x + 16.0, *y + 4.0, 500.0, 26.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
    }

    /// Os estilos do Alt+Tab, cada um com um desenho em miniatura.
    fn secao_alttab(&mut self, t: &Tela, x: f32, y0: f32, w: f32) {
        let atual = self.cfg.op(Op::AltTab);
        let l = (w - 32.0) / 5.0;
        for (i, nome) in trocador::ESTILOS.into_iter().enumerate() {
            let r = R::new(x + (l + 8.0) * (i % 5) as f32, y0 + 102.0 * (i / 5) as f32, l, 94.0);
            self.cascata(t, i % 5 + i / 5);
            let sel = i as u8 == atual;
            self.botao(3, r, 16.0, if sel { com_alfa(REALCE, 0.20) } else { CARTAO }, LEVE, Acao::Opcao(Op::AltTab, i as u8));
            t.texto(nome, R::new(r.x, r.y + 68.0, r.w, 22.0), Fonte::Forte, 12.5, Lado::Centro, BRANCO);
            let (cx, cy) = (r.x + r.w / 2.0, r.y + 38.0);
            let (f, c) = (if sel { REALCE } else { BRANCO }, cor(0xFFFFFF, 0.28));
            let p = |dx: f32, dy: f32, w: f32, h: f32, forte: bool| t.caixa(R::new(cx + dx - w / 2.0, cy + dy - h / 2.0, w, h), 3.0, if forte { f } else { c });
            match i {
                0 => for (dx, dy) in [(-8.0, -8.0), (8.0, -8.0), (-8.0, 8.0), (8.0, 8.0)] { p(dx, dy, 13.0, 13.0, true) },
                1 => for k in 0..6 { p(-28.0 + 28.0 * (k % 3) as f32, -11.0 + 22.0 * (k / 3) as f32, 24.0, 18.0, k == 1) },
                2 => for k in 0..5 { p(-36.0 + 18.0 * k as f32, 0.0, 14.0, 14.0, k == 1) },
                3 => for k in 0..4 { p(0.0, -16.0 + 10.5 * k as f32, 60.0, 7.5, k == 1) },
                4 => { p(0.0, -6.0, 56.0, 32.0, true); for k in 0..4 { p(-21.0 + 14.0 * k as f32, 18.0, 10.0, 10.0, k == 1) } }
                5 => { for k in 0..4 { p(-24.0, -15.0 + 10.0 * k as f32, 32.0, 7.0, k == 1) } p(20.0, 0.0, 44.0, 36.0, false); }
                6 => { p(-38.0, 0.0, 22.0, 18.0, false); p(38.0, 0.0, 22.0, 18.0, false); p(0.0, 0.0, 46.0, 34.0, true); }
                7 => for k in 0..3 { p(-32.0 + 32.0 * k as f32, 0.0, 28.0, 24.0, k == 1) },
                _ => { p(-14.0, -4.0, 42.0, 28.0, false); p(22.0, -8.0, 26.0, 20.0, false); p(12.0, 8.0, 38.0, 20.0, true); }
            }
        }
        let mut y = y0 + 208.0;
        t.deslocar(self.lanc.base);
        self.cfg_cartao(t, x, y, 3);
        self.cfg_mostra(t, &mut y, x, "Janelas minimizadas", "Mostrar também no Alt + Tab", Op::TabMinimizadas);
        let auto = self.auto.ligado;
        self.cfg_chave(t, &mut y, x, "Janelas automáticas", "Arruma sozinho ao abrir e fechar", auto, Acao::Auto);
        self.cfg_op(t, &mut y, x, "Disposição das janelas", "Repetir Ctrl + Alt + T também troca", Op::Disposicao, &["Pilha", "Colunas", "Grade", "Em cima"]);
        if atual > 0 { t.texto("Com o Alt apertado: escreva para filtrar, 1 a 9 vai direto, Delete fecha a janela e Esc cancela.", R::new(x + 16.0, y + 4.0, 660.0, 26.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE); }
    }

    /// Galeria de temas, com uma barrinha de exemplo em cada um, e os ajustes de aparência.
    fn secao_tema(&mut self, t: &Tela, x: f32, y0: f32, w: f32) {
        let (atual, claro) = (self.cfg.op(Op::Tema), sistema::windows_claro());
        // As abas abrem na do tema em uso, até você escolher outra.
        let g = self.lanc.grupo_tema.unwrap_or_else(|| temas::GRUPOS.iter().position(|g| g.1.contains(&atual)).unwrap_or(0));
        for (i, (nome, _)) in temas::GRUPOS.into_iter().enumerate() {
            let r = R::new(x + 112.0 * i as f32, y0, 106.0, 32.0);
            let sel = i == g;
            self.botao(3, r, 16.0, if sel { REALCE } else { CARTAO }, LEVE, Acao::Faz("tema_grupo", i as i32));
            t.texto(nome, r, Fonte::Forte, 12.5, Lado::Centro, if sel { ESCURO } else { BRANCO });
        }
        let y0 = y0 + 42.0;
        let l = (w - 4.0 * 6.0) / 5.0;
        for (i, id) in temas::GRUPOS[g].1.iter().copied().enumerate() {
            let nome = temas::NOMES[id as usize];
            let p = temas::paleta(id, self.tom, claro);
            let r = R::new(x + (l + 6.0) * (i % 5) as f32, y0 + 47.0 * (i / 5) as f32, l, 42.0);
            self.cascata(t, i % 5 + i / 5);
            if id == atual { t.caixa(r.folga(2.0), 13.0, REALCE); }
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
            self.botao(3, r, 11.0, NADA, cor(0xFFFFFF, 0.05), Acao::EscolherTema(id));
        }
        // Sempre o espaço de três fileiras, para os ajustes não pularem de uma aba para outra.
        let mut y = y0 + 47.0 * 3.0 + 6.0;
        t.deslocar(self.lanc.base);
        self.cfg_cartao(t, x, y, 5);
        let y = &mut y;
        let r = self.cfg_linha(t, y, x, "Cor de destaque", "A primeira é a do tema");
        let propria = temas::paleta(atual, self.tom, claro).realce;
        let cores: Vec<(u8, Cor)> = [(8, propria)].into_iter().chain(temas::CORES.map(|(i, h)| (i, cor(h, 1.0)))).collect();
        let n = cores.len();
        for (k, (i, c)) in cores.into_iter().enumerate() {
            let b = R::new(r.x + r.w - 12.0 - 31.0 * (n - k) as f32, r.y + 12.0, 30.0, 30.0);
            self.bolinha(t, b, c, self.cfg.op(Op::Realce) == i, Acao::Opcao(Op::Realce, i));
        }
        let r = self.cfg_linha(t, y, x, "Cor livre", "Deslize até a que quiser");
        let livre = self.cfg.op(Op::Realce) == 18;
        let tr = R::new(r.x + r.w - 330.0, r.y + 24.0, 300.0, 6.0);
        let v = self.deslizante(3, t, tr, self.cfg.matiz, NADA, Acao::Ajuste(3));
        t.cru(true);
        for i in 0..50 { t.caixa(R::new(tr.x + 6.0 * i as f32, tr.y - 2.0, 6.5, 10.0), 0.0, temas::hsl((i as f32 + 0.5) / 50.0, 0.85, 0.66)); }
        t.caixa(R::new(tr.x + tr.w * v - 10.0, tr.y - 7.0, 20.0, 20.0), 10.0, cor(0xFFFFFF, 1.0));
        t.caixa(R::new(tr.x + tr.w * v - 7.0, tr.y - 4.0, 14.0, 14.0), 7.0, temas::hsl(v, 0.85, if livre { 0.66 } else { 0.80 }));
        t.cru(false);
        if let Some(c) = temas::cor_do_windows() {
            let b = R::new(tr.x - 176.0, r.y + 12.0, 30.0, 30.0);
            self.bolinha(t, b, c, self.cfg.op(Op::Realce) == 17, Acao::Opcao(Op::Realce, 17));
            t.texto("A do Windows", R::new(b.x + 34.0, r.y, 110.0, r.h), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
        }
        self.cfg_seg(t, y, x, "Tema do Windows", "Muda o Windows e os aplicativos", &["Escuro", "Claro"], claro as u8, |i| Acao::TemaWindows(i == 1));
        let (a, b) = (self.cfg.transparencia, self.cfg.desfoque);
        self.cfg_desl(t, y, x, "Transparência", 0, a);
        self.cfg_desl(t, y, x, "Desfoque", 1, b);
        // Compartilhar o visual inteiro em um texto curto.
        for (i, (nome, cmd)) in [("Copiar o código do meu visual", "visual_copia"), ("Usar um código copiado", "visual_usa")].into_iter().enumerate() {
            let r = R::new(x + 250.0 * i as f32, *y + 10.0, 240.0, 34.0);
            self.botao(3, r, 17.0, cor(0xFFFFFF, 0.12), LEVE, Acao::Faz(cmd, 0));
            t.texto(nome, r, Fonte::Forte, 12.5, Lado::Centro, BRANCO);
        }
    }

    fn bolinha(&mut self, t: &Tela, b: R, c: Cor, sel: bool, acao: Acao) {
        let e = self.botao(3, b, b.w / 2.0, NADA, LEVE, acao);
        if sel { t.caixa(b.folga(-1.0), b.w / 2.0 - 1.0, BRANCO); }
        // Desenho cru: a amostra não pode virar a cor de destaque atual.
        t.cru(true);
        let d = b.folga(-4.0 - 10.0 * (1.0 - e));
        t.caixa(d, d.w / 2.0, c);
        t.cru(false);
    }

    /// A família de ponteiros na cor e na forma escolhidas, e os ajustes deles.
    fn secao_ponteiro(&mut self, t: &Tela, x: f32, y0: f32, w: f32) {
        let (qual, forma) = (self.cfg.op(Op::Ponteiro), self.cfg.op(Op::PonteiroForma));
        let realce = t.tema_atual().realce;
        let n = (44.0 * t.escala_atual()).round() as usize;
        let chave = ponteiro::Estilo::novo(qual, forma, 0, realce);
        if self.lanc.ponteiros.as_ref().is_none_or(|p| p.0 != chave || p.1 != n) {
            let mut v: Vec<ID2D1Bitmap> = ponteiro::TODOS[..12].iter().filter_map(|(q, _)| t.bitmap(&ponteiro::amostra(*q, &chave, n))).collect();
            v.extend((0..4).filter_map(|f| t.bitmap(&ponteiro::amostra(ponteiro::Qual::Seta, &ponteiro::Estilo::novo(qual, f, 0, realce), n))));
            self.lanc.ponteiros = Some((chave, n, v));
        }
        let v = self.lanc.ponteiros.as_ref().map(|p| p.2.clone()).unwrap_or_default();
        self.cascata(t, 0);
        // Fundo sempre escuro: os claros sumiriam em um tema claro, e os escuros têm borda branca.
        t.cru(true);
        t.caixa(R::new(x, y0, w, 172.0), 18.0, cor(if qual == 2 { 0xD9DAE0 } else { 0x1B1626 }, 1.0));
        for (i, b) in v.iter().take(12).enumerate() {
            let (cx, cy) = (x + w * ((i % 6) as f32 + 0.5) / 6.0, y0 + 48.0 + 76.0 * (i / 6) as f32);
            t.imagem(b, R::new(cx - 22.0, cy - 22.0, 44.0, 44.0));
        }
        t.cru(false);
        let y = y0 + 184.0;
        let l = (w - 24.0) / 4.0;
        for (i, nome) in ponteiro::FORMAS.into_iter().enumerate() {
            let r = R::new(x + (l + 8.0) * i as f32, y, l, 84.0);
            self.cascata(t, 1 + i);
            let sel = i as u8 == forma;
            self.botao(3, r, 16.0, if sel { com_alfa(REALCE, 0.20) } else { CARTAO }, LEVE, Acao::Opcao(Op::PonteiroForma, i as u8));
            if let Some(b) = v.get(12 + i) { t.imagem(b, R::new(r.x + r.w / 2.0 - 14.0, r.y + 10.0, 44.0, 44.0)); }
            t.texto(nome, R::new(r.x, r.y + 56.0, r.w, 22.0), Fonte::Forte, 12.5, Lado::Centro, BRANCO);
        }
        let mut y = y + 96.0;
        t.deslocar(self.lanc.base);
        self.cfg_cartao(t, x, y, 3);
        let y = &mut y;
        // O número salvo é o da opção; a do Windows deixa tudo como está.
        self.cfg_seg(t, y, x, "Ponteiro do mouse", "O do Windows volta ao sair", &["Windows", "Claro", "Escuro", "Destaque", "Colorido"], qual.min(4), |i| Acao::Opcao(Op::Ponteiro, i));
        let r = self.cfg_linha(t, y, x, "Cor do ponteiro", "Com a borda branca");
        for (i, h) in ponteiro::CORES.into_iter().enumerate() {
            let b = R::new(r.x + r.w - 14.0 - 34.0 * (8 - i) as f32, r.y + 11.0, 32.0, 32.0);
            self.bolinha(t, b, cor(h, 1.0), qual == 4 + i as u8, Acao::Opcao(Op::Ponteiro, 4 + i as u8));
        }
        self.cfg_op(t, y, x, "Tamanho do ponteiro", "Sobre o escolhido na acessibilidade", Op::PonteiroTam, &["Normal", "Médio", "Grande", "Enorme"]);
        t.texto(if qual == 0 { "Os do Windows estão em uso. Escolha uma cor para trocar por estes." } else { "Vale em todos os programas que usam os ponteiros do Windows." }, R::new(x + 16.0, *y + 4.0, 560.0, 26.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
    }

    // ---------- Widgets ----------

    pub fn aba_widgets(&mut self, t: &Tela, c: R) {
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
        t.deslocar(self.lanc.base);
        let antes = std::mem::replace(&mut self.lanc.grupo_antes, g);
        if antes != g { self.lanc.dir_grupo = if g > antes { 1.0 } else { -1.0 }; }
        let (base, dir, area) = (self.lanc.base, (self.lanc.dir_grupo, 0.0), R::new(c.x + 14.0, c.y + 106.0, c.w - 28.0, c.h - 160.0));
        let entrou = self.lanc.entrou;
        self.passar(t, 1, area, g, dir, &mut |a, g| a.grade_widgets(t, c, g));
        (self.lanc.base, self.lanc.entrou) = (base, entrou);
        t.deslocar(base);
        let y = c.y + c.h - 50.0;
        t.caixa(R::new(c.x + 20.0, y, c.w - 40.0, 1.0), 0.0, LINHA);
        let (n, cabem) = (self.pilhas().len(), self.wd.cabem);
        let s = if self.cfg.op(Op::Barra) >= 2 { tr("A barra do Prisma está oculta; os widgets ficam nela.").to_string() }
            else if !self.mostra_widgets() { tr("Escondidos no formato compacto. Escolha ao lado como mostrar.").into() }
            else if n == 0 { tr("Clique em um widget para pôr na barra.").into() }
            else if cabem < n { f!("{n} escolhidos, {cabem} cabem na barra agora. Tire algum ou diminua a barra.", "{n} chosen, {cabem} fit on the bar now. Remove one or make the bar smaller.") }
            else { f!("{n} na barra. Botão direito em um deles para mover ou tirar.", "{n} on the bar. Right-click one to move or remove it.") };
        let compacta = self.cfg.op(Op::Formato) == 2;
        let l = 96.0;
        t.texto(&s, R::new(c.x + 26.0, y + 2.0, if compacta { c.w - 46.0 - 3.0 * l - 26.0 } else { 520.0 }, 46.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
        // Na barra compacta, o jeito de mostrar fica à mão, junto dos widgets.
        if compacta {
            let b = R::new(c.x + c.w - 20.0 - 3.0 * l - 6.0, y + 9.0, 3.0 * l + 6.0, 34.0);
            t.caixa(b, 17.0, CARTAO);
            let atual = self.cfg.op(Op::WidCompacta);
            for (i, nome) in ["Sem", "Curtos", "Completos"].into_iter().enumerate() {
                let (i, r) = (i as u8, R::new(b.x + 3.0 + l * i as f32, b.y + 3.0, l, 28.0));
                self.botao(3, r, 14.0, if i == atual { REALCE } else { NADA }, LEVE, Acao::Opcao(Op::WidCompacta, i));
                t.texto(nome, r, Fonte::Forte, 12.0, Lado::Centro, if i == atual { ESCURO } else { BRANCO });
            }
        }
    }

    fn grade_widgets(&mut self, t: &Tela, c: R, g: usize) {
        let l = (c.w - 40.0 - 16.0) / 3.0;
        for (k, w) in widgets::TODOS.iter().filter(|w| w.grupo == g).enumerate() {
            let r = R::new(c.x + 20.0 + (l + 8.0) * (k % 3) as f32, c.y + 112.0 + 62.0 * (k / 3) as f32, l, 56.0);
            self.cascata(t, k % 3 + k / 3);
            let ligado = self.cfg.widgets.contains(&w.id);
            let m = self.matiz(w.id);
            self.botao(3, r, 14.0, if ligado { com_alfa(m, 0.24) } else { CARTAO }, cor(0xFFFFFF, 0.07), Acao::LigarWidget(w.id));
            self.acender(t, r, 14.0, w.nome);
            let q = R::new(r.x + 10.0, r.y + 10.0, 36.0, 36.0);
            t.caixa(q, 11.0, com_alfa(m, 0.20));
            t.icone(w.glifo, q, 16.0, m);
            t.texto(w.nome, R::new(r.x + 56.0, r.y + 9.0, r.w - 82.0, 19.0), Fonte::Forte, 12.5, Lado::Esq, BRANCO);
            t.texto(w.desc, R::new(r.x + 56.0, r.y + 28.0, r.w - 64.0, 17.0), Fonte::Normal, 11.0, Lado::Esq, SUAVE);
            if ligado { t.icone("\u{E73E}", R::new(r.x + r.w - 28.0, r.y + 8.0, 20.0, 20.0), 12.0, m); }
        }
    }

    pub fn desenhar_lancador(&mut self) {
        if !self.lanc.aberto { return; }
        let t = self.tela.clone();
        if !self.lanc.cheia && self.lanc.aba == 1 && let Some(b) = self.lanc.fixo.clone() { return self.so_cenas(&t, &b); }
        let _m = medir("desenho launcher");
        self.alvos[3].clear();
        self.lanc.cenas.clear();
        self.lanc.fixo = None;
        self.fotografar_troca(&t); // antes das miniaturas, que usam a mesma janela de rascunho
        if self.lanc.aba == 1 { self.fazer_folha(&t); }
        let (w, h) = self.lanc_tam();
        let c = R::new(SOMBRA, SOMBRA, w, h);
        let v = self.lanc.vidro.clone();
        t.comecar(&self.lanc.sup, self.esc);
        // A central usa o papel de parede desfocado, no ponto da tela em que ela está.
        let v = if self.lanc.aba == 1 && let Some(m) = &self.mica { let (x, y) = self.lanc_lugar(); Some(Vidro { origem: (-x, -y), ..m.clone() }) } else { v };
        self.fundo_vidro(3, &t, c, 28.0, v.as_ref());
        if self.lanc.aba == 4 { self.desenhar_pesquisa(&t, c); return self.lanc_pronto(&t); }
        if self.lanc.aba == 1 { self.desenhar_central(&t, c); self.fechar_pagina(&t); return t.terminar(); }
        // Abas
        let base = R::new(c.x + 20.0, c.y + 14.0, 289.0, 38.0);
        t.caixa(base, 19.0, CARTAO);
        let p = self.suave("l_aba".into(), if self.lanc.aba == 3 { 1.0 } else { 0.0 });
        t.caixa(R::new(base.x + 3.0 + 143.0 * p, base.y + 3.0, 140.0, 32.0), 16.0, cor(0xFFFFFF, 0.16));
        let topo = [(0, "\u{E71D}", "Aplicativos"), (3, "\u{E8A9}", "Espaços"), (1, "\u{E771}", "Personalizar")];
        for (i, (aba, g, nome)) in topo.into_iter().enumerate() {
            // Personalizar abre a central, em outra janela: fica fora das abas.
            let r = R::new(base.x + 3.0 + 143.0 * i as f32 + if aba == 1 { 9.0 } else { 0.0 }, base.y + 3.0, 140.0, 32.0);
            self.botao(3, r, 16.0, if aba == 1 { com_alfa(REALCE, 0.22) } else { NADA }, cor(0xFFFFFF, 0.05), Acao::Aba(aba));
            t.icone(g, R::new(r.x + 10.0, r.y, 22.0, r.h), 13.0, if aba == 1 { REALCE } else { BRANCO });
            t.texto(nome, R::new(r.x + 36.0, r.y, r.w - 40.0, r.h), Fonte::Forte, 12.5, Lado::Esq, BRANCO);
        }
        let f = R::new(c.x + c.w - 54.0, c.y + 16.0, 34.0, 34.0);
        let e = self.botao(3, f, 17.0, NADA, LEVE, Acao::FecharLauncher);
        t.icone("\u{E8BB}", f, 11.0 * e, SUAVE);
        let (aba, area) = (self.lanc.aba, R::new(c.x + 8.0, c.y + 56.0, c.w - 16.0, c.h - 62.0));
        self.passar(&t, 2, area, aba, (if aba == 3 { 1.0 } else { -1.0 }, 0.0), &mut |a, i| if i == 3 { a.aba_espacos(&t, c) } else { a.aba_apps(&t, c) });
        self.lanc_pronto(&t);
    }
    /// Entrada e saída só movem a janela pronta, sem redesenhar; devolve se ainda está em movimento.
    pub fn mover_lancador(&mut self, desenhou: bool) -> bool {
        if !self.lanc.aberto { return false; }
        let ((abre, fecha), anima, (fx, fy)) = (self.lanc_dura(), self.lanc_anima(), self.lanc_origem());
        let saindo = self.lanc.fechando.is_some();
        // `k` vai de 0 a 1 no tempo; `v` é quanto da janela já chegou.
        let k = match self.lanc.fechando { Some(i) => i.elapsed().as_secs_f32() / fecha.max(0.001), None => if abre > 0.0 { self.lanc.inicio.elapsed().as_secs_f32() / abre } else { 1.0 } }.min(1.0);
        let calma = 1.0 - (1.0 - k).powi(3);
        let v = if saindo { 1.0 - k * k } else if anima == 0 { self.entrada(k) } else if anima == 1 && self.cfg.op(Op::Movimento) == 0 { mola(k) } else { calma };
        let alfa = match (anima, saindo) { (5, _) => 1.0, (2, _) => if saindo { ((1.0 - k) * 3.0).min(1.0) } else { (k * 6.0).min(1.0) }, (4, false) => calma, (_, true) => 1.0 - k, _ => (k * 2.6).min(1.0) };
        let falta = 1.0 - v;
        let (dx, dy) = match anima {
            0 => { let d = if saindo { 24.0 } else { 46.0 } * falta; (0.0, if self.no_topo() { -d } else { d }) }
            3 => (if fx > 0.5 { 90.0 } else { -90.0 } * falta, 0.0),
            _ => (0.0, 0.0),
        };
        if saindo && k >= 1.0 {
            (self.lanc.aberto, self.lanc.vidro, self.fundos[3], self.lanc.quadro) = (false, None, None, None);
            (self.lanc.fixo, self.lanc.folha) = (None, None);
            self.alvos[3].clear();
            unsafe { let _ = KillTimer(Some(self.barra.hwnd), T_CENA); let _ = ShowWindow(self.lanc.sup.hwnd, SW_HIDE); }
            return false;
        }
        let mexe = self.lanc_mexe();
        if (mexe || self.lanc.mexia || desenhou) && self.lanc.leva.is_none() && !(self.lanc.aba == 1 && self.minimizada()) {
            let (x, y) = self.lanc_lugar();
            let (px, py) = (((x + dx) * self.esc) as i32, ((y + dy) * self.esc) as i32);
            if let Some(q) = self.lanc.quadro.clone() {
                // Crescer: a cópia da janela é esticada a partir do ponto de onde ela nasce.
                let (w, h) = (self.lanc.sup.w as f32, self.lanc.sup.h as f32);
                let e = if mexe { 1.0 - if saindo { 0.10 } else { 0.22 } * falta } else { 1.0 };
                self.tela.comecar(&self.lanc.sup, 1.0);
                if mexe { self.tela.imagem(&q, R::new(w * fx * (1.0 - e), h * fy * (1.0 - e), w * e, h * e)); } else { self.tela.colar(&q); self.lanc.quadro = None; }
                self.tela.terminar();
            }
            if anima == 2 && mexe { self.lanc.sup.mostrar_parte(px, py, alfa, v, (fx, fy)); } else { self.lanc.sup.mostrar(px, py, alfa); }
        }
        self.lanc.mexia = mexe;
        mexe
    }
    pub fn ir_para_aba(&mut self, i: usize) { if i != self.lanc.aba { self.lanc.busca.clear(); self.esp.renomeando = false; } self.lanc.aba = i; self.lanc.confirmar = None; }

    /// Aplica na hora o que mudou nas configurações.
    pub fn aplicar_opcoes(&mut self) {
        self.cfg.salvar();
        // Trocar o idioma refaz também o que já estava escrito na tela.
        let antes = ingles();
        idioma::usar(self.cfg.op(Op::Idioma));
        if ingles() != antes {
            self.menu_de = (0, String::new(), vec![]);
            self.menu_hora = Default::default();
            self.lanc.achados = None;
            for i in 0..6 { self.pedir(i); }
            if self.lanc.aberto && self.lanc.aba == 1 { unsafe { let _ = SetWindowTextW(self.lanc.sup.hwnd, &windows::core::HSTRING::from(tr("Personalizar o Prisma"))); } }
        }
        self.aplicar_tema();
        crate::teclado::BARRA_NATIVA.store(self.cfg.op(Op::Barra) == 3, std::sync::atomic::Ordering::Relaxed);
        self.aceitar_soltos();
        crate::teclado::OLHADA.store(self.cfg.op(Op::Olhada) == 1, std::sync::atomic::Ordering::Relaxed);
        crate::teclado::TRAVAS.store(self.cfg.op(Op::TravaAviso) == 1, std::sync::atomic::Ordering::Relaxed);
        avisos::MODO.store(self.cfg.op(Op::Avisos), Ordering::Relaxed);
        self.ligar_teclado();
        if self.cfg.op(Op::Letras) == 0 && !self.letra.is_empty() { self.ver_letra = false; self.buscar_letra(); }
        self.pedir_letra();
        if self.cfg.op(Op::Copias) == 0 { self.wd.x.copias.clear(); }
        self.fundos = Default::default();
        animacao::configurar(&self.cfg, self.anim_windows);
        avisos::CODIGOS.store(self.cfg.op(Op::Codigos) == 1, Ordering::Relaxed);
        avisos::ler();
        self.resumo.clear();
        self.ler_sistema();
        self.atualizar_ilha();
    }
    pub fn aplicar_tema(&mut self) {
        let mut p = temas::paleta(self.cfg.op(Op::Tema), self.tom, sistema::windows_claro());
        if let Some((r, s)) = self.cfg.realce(p.painel) { (p.realce, p.sobre) = (r, s); }
        if self.tela.tema(p) { self.resumo.clear(); self.pedir_quadro(); }
        let o = |o| self.cfg.op(o);
        // Enquanto a cor livre desliza, os ponteiros esperam: refazer todos a cada passo travaria.
        if !matches!(self.apertado, Some((_, Acao::Ajuste(3)))) { ponteiro::aplicar(ponteiro::Estilo::novo(o(Op::Ponteiro), o(Op::PonteiroForma), o(Op::PonteiroTam), self.tela.tema_atual().realce)); }
    }
}
