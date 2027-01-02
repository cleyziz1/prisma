//! Dynamic Island: cápsula no topo que cresce com música, volume, energia e rede.
//! Sem nada acontecendo ela some; com música tocando vira um fio fino (ou uma cápsula pequena).
//! Fica em qualquer borda da tela e desliza por ela com o mouse, com estilo e forma à escolha.
use super::*;

pub const LARG: f32 = 480.0; // área máxima da janela
pub const ALT: f32 = 200.0;
/// Distância que ela guarda das pontas da borda.
const PONTA: f32 = 12.0;
const DURACAO_AVISO: Duration = Duration::from_millis(3200);
const DURACAO_NOTIF: Duration = Duration::from_secs(5);
const DURACAO_VERSAO: Duration = Duration::from_secs(20);
const ESPERA_ABRIR: Duration = Duration::from_millis(250); // evita abrir só de passar o mouse
const ESPERA_BORDA: Duration = Duration::from_millis(90); // na divisa o mouse não para sozinho
const ESPERA_FECHAR: Duration = Duration::from_millis(700);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Aviso { Volume, Energia, Rede, Faixa, Chamada, Recado, Curto, Codigo, App, Notif }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Modo { Nada, Fio, Aviso(Aviso), Aberta, Pergunta, Versao }

/// Valor que chega ao alvo como uma mola, passando um pouco do ponto.
#[derive(Default)]
struct Mola { x: f32, v: f32 }
impl Mola {
    /// Anda exatamente o tempo do quadro: com passos de tamanho fixo, em telas rápidas alguns quadros ficariam parados.
    fn passo(&mut self, alvo: f32, dt: f32, movimento: u8) -> bool {
        if movimento == 2 { (self.x, self.v) = (alvo, 0.0); return false; }
        // No modo calmo a mola chega sem passar do ponto.
        let freio = if movimento == 1 { 35.0 } else { 24.0 };
        let vezes = (dt / 0.004).ceil().max(1.0);
        let s = dt / vezes;
        for _ in 0..vezes as u32 {
            self.v += ((alvo - self.x) * 300.0 - self.v * freio) * s;
            self.x += self.v * s;
        }
        let parou = (self.x - alvo).abs() < 0.2 && self.v.abs() < 2.0;
        if parou { (self.x, self.v) = (alvo, 0.0); }
        !parou
    }
}

pub struct Ilha {
    pub sup: Superficie, pub modo: Modo,
    aberta: bool, aviso: Option<(Aviso, Instant)>, dentro: Option<Instant>, fecha_em: Instant,
    w: Mola, h: Mola, y: Mola, vidro: Option<Vidro>, na_tela: bool,
    /// Notificações à espera da vez; a primeira é a que está à mostra.
    fila: std::collections::VecDeque<avisos::Notif>,
    /// Desde quando o mouse está encostado na borda onde a ilha repousa, na divisa com outro monitor.
    borda: Option<Instant>, olhando: bool,
    /// Versão nova à mostra: até quando, contando só depois que ela aparece.
    pub versao: Option<Option<Instant>>,
    /// Com a ilha desligada, onde o aviso está dentro do cartão de mídia aberto.
    pub vaga: Option<R>,
    /// Onde o mouse a pegou: o ponto da tela, a parte dela (0 a 1) e se já saiu do lugar.
    pega: Option<(i32, f32, bool)>,
    /// Onde a janela dela foi posta por último.
    pos: (i32, i32),
}

impl Ilha {
    pub fn nova(sup: Superficie) -> Ilha {
        Ilha { sup, modo: Modo::Nada, aberta: false, aviso: None, dentro: None, fecha_em: Instant::now(),
            w: Mola { x: 60.0, v: 0.0 }, h: Mola::default(), y: Mola::default(), vidro: None, na_tela: false, fila: Default::default(), borda: None, olhando: false, versao: None, vaga: None, pega: None, pos: (0, 0) }
    }
    pub fn mostrar_versao(&mut self) { self.versao = Some(None); self.aberta = false; }
    /// Tira da ilha a notificação que está à mostra.
    pub fn soltar_notif(&mut self) -> Option<avisos::Notif> { self.aviso = None; self.fila.pop_front() }
}

impl App {
    pub fn avisar(&mut self, a: Aviso) {
        // Nos primeiros segundos tudo é "novidade"; não avisa.
        if self.inicio.elapsed() < Duration::from_secs(2) { return; }
        // Um código à espera do clique não dá lugar a avisos menores.
        if a != Aviso::Codigo && self.wd.x.codigo.is_some() { return; }
        // Uma notificação só dá lugar ao que você está mudando agora, e volta depois.
        if matches!(self.ilha.aviso, Some((Aviso::Notif, _))) && matches!(a, Aviso::Faixa | Aviso::Energia | Aviso::Rede | Aviso::Chamada) { return; }
        self.ilha.aviso = Some((a, Instant::now() + match a { Aviso::Notif => DURACAO_NOTIF, Aviso::Recado => DURACAO_AVISO * 3, Aviso::Codigo => DURACAO_AVISO * 6, _ => DURACAO_AVISO }));
        self.atualizar_ilha();
        self.pedir_quadro();
    }
    pub fn notificar(&mut self, n: avisos::Notif) {
        if !self.livre { return; }
        // Muitas de uma vez: ficam as últimas, e todas estão no painel.
        while self.ilha.fila.len() >= 4 { self.ilha.fila.remove(1); }
        self.icone_do_aviso(&n);
        self.ilha.fila.push_back(n);
        self.atualizar_ilha();
    }
    pub fn abrir_ilha(&mut self, por: Duration) {
        self.ilha.aberta = true;
        self.ilha.fecha_em = Instant::now() + por;
        self.atualizar_ilha();
        self.pedir_quadro();
    }

    /// Decide o que mostrar. Chamado pelo relógio de ritmo e quando algo acontece.
    pub fn atualizar_ilha(&mut self) {
        let agora = Instant::now();
        // Desligada, os avisos ficam com o cartão de mídia: a ilha não repousa nem se abre.
        let (fora, no_cartao) = (self.sem_ilha(), self.cartao_midia_aberto());
        let dentro = self.mouse.is_some_and(|m| m.0 == 2 || no_cartao && m.0 == 1 && self.ilha.vaga.is_some_and(|r| r.contem((m.1, m.2)))) || self.ilha.borda.is_some();
        let (e, (x0, topo), repouso) = (self.esc_ilha(), self.ilha_canto(), self.cfg.op(Op::IlhaRepouso));
        let (levando, escolhendo) = (self.ilha.pega.is_some_and(|p| p.2), self.lanc.aberto && self.pagina() == central::ILHA);
        if self.ilha.na_tela && self.ilha.pos != (x0, topo) { self.pedir(2); }
        let i = &mut self.ilha;
        // Enquanto é levada, ou com o mouse nela na página dos lugares, não some.
        if (levando || dentro && escolhendo) && let Some((_, ate)) = &mut i.aviso { *ate = (*ate).max(agora + Duration::from_millis(1500)); }
        if dentro || levando {
            let desde = *i.dentro.get_or_insert(agora);
            if agora - desde >= ESPERA_ABRIR || i.borda.is_some_and(|b| agora - b >= ESPERA_BORDA) { i.aberta = true; }
            if i.aberta { i.fecha_em = agora + ESPERA_FECHAR; }
        } else {
            i.dentro = None;
            if agora >= i.fecha_em { i.aberta = false; }
        }
        if dentro && let Some((Aviso::Codigo, ate)) = &mut i.aviso { *ate = (*ate).max(agora + Duration::from_millis(1500)); }
        // Com o mouse em cima, a notificação espera.
        if dentro && let Some((Aviso::Notif, ate)) = &mut i.aviso { *ate = (*ate).max(agora + Duration::from_millis(1500)); i.aberta = false; }
        if let Some((a, ate)) = i.aviso && agora >= ate { i.aviso = None; if a == Aviso::Notif { i.fila.pop_front(); } }
        if !self.livre { i.fila.clear(); }
        if i.aviso.is_none() && !i.fila.is_empty() && !i.aberta { i.aviso = Some((Aviso::Notif, agora + DURACAO_NOTIF)); i.modo = Modo::Nada; }
        // O tempo de uma pergunta só começa a contar quando ela aparece.
        if self.livre && let Some(p) = &mut self.wd.pergunta { let ate = *p.ate.get_or_insert(agora + p.dura); if dentro { p.ate = Some(ate.max(agora + Duration::from_secs(3))); } else if agora >= ate { self.wd.pergunta = None; } }
        // A versão nova espera sem pressa, e durante o download fica até o fim.
        if self.livre && let Some(ate) = &mut i.versao {
            let baixando = atualizar::PARTE.load(Ordering::Relaxed) >= 0;
            let fim = *ate.get_or_insert(agora + DURACAO_VERSAO);
            if baixando { *ate = Some(agora + DURACAO_AVISO); } else if dentro { *ate = Some(fim.max(agora + Duration::from_secs(4))); } else if agora >= fim { i.versao = None; }
        }
        let versao = i.versao.is_some() && !matches!(i.aviso, Some((a, _)) if a != Aviso::Faixa);
        let codigo = matches!(i.aviso, Some((Aviso::Codigo, _)));
        if !codigo { self.wd.x.codigo = None; }
        // Alarmes, timers e respostas a algo que você fez aparecem mesmo com a ilha desligada.
        let recado = matches!(i.aviso, Some((Aviso::Recado | Aviso::Curto | Aviso::Codigo | Aviso::App | Aviso::Notif, _))) || self.wd.pergunta.is_some() || versao;
        self.ligar_borda();
        let i = &mut self.ilha;
        let modo = if !(self.cfg.ilha || recado || fora && i.aviso.is_some()) || !self.livre { Modo::Nada }
            else if self.wd.pergunta.is_some() { Modo::Pergunta }
            else if versao { Modo::Versao }
            else if i.aberta && self.m.ativa && !codigo && !fora { Modo::Aberta }
            else if let Some((a, _)) = i.aviso { Modo::Aviso(a) }
            else if self.m.tocando && repouso != 2 && !fora { Modo::Fio }
            else { Modo::Nada };
        if modo == i.modo { return; }
        // Saindo do repouso, fotografa o que está atrás para fazer o vidro.
        if !no_cartao && matches!(i.modo, Modo::Nada | Modo::Fio) && !matches!(modo, Modo::Nada | Modo::Fio) {
            i.vidro = vidro::capturar(x0, topo, i.sup.w, i.sup.h).and_then(|f| Vidro::novo(&self.tela, &f, e, self.cfg.raio()));
        }
        i.modo = modo;
        self.anim.insert("ilha".into(), 0.0);
        self.pedir_quadro();
    }

    /// Há outro monitor encostado neste lado? Ali o mouse passa direto e nunca para no fio.
    fn divisa(&self) -> Option<i32> {
        if !self.cfg.ilha { return None; }
        let (x, fora) = match self.cfg.op(Op::IlhaLugar) { 3 => (0, -1), 4 => (self.sw, self.sw), _ => return None };
        unsafe { !windows::Win32::Graphics::Gdi::MonitorFromPoint(POINT { x: fora, y: self.meio_do_fio() }, windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTONULL).is_invalid() }.then_some(x)
    }
    /// Só com a ilha em repouso, ou aberta, em uma divisa: olha onde o mouse está mais vezes.
    fn ligar_borda(&mut self) {
        let sim = self.livre && matches!(self.ilha.modo, Modo::Fio | Modo::Aberta) && self.divisa().is_some();
        if sim == self.ilha.olhando { return; }
        self.ilha.olhando = sim;
        self.ilha.borda = None;
        unsafe { if sim { SetTimer(Some(self.barra.hwnd), T_BORDA, 30, None); } else { let _ = KillTimer(Some(self.barra.hwnd), T_BORDA); } }
    }
    /// O mouse perto da divisa vale como se estivesse na ilha, dos dois lados dela. Nada é posto na tela, e os
    /// cliques continuam chegando ao programa que está ali; com um botão apertado, é um arraste e não conta.
    pub fn olhar_borda(&mut self) {
        let Some(x) = self.divisa() else { return self.ligar_borda() };
        let mut p = POINT::default();
        let livre = unsafe { GetCursorPos(&mut p).is_ok() && GetAsyncKeyState(VK_LBUTTON.0 as i32) >= 0 };
        let e = self.esc_ilha();
        let perto = livre && na_divisa((p.x, p.y), x, self.meio_do_fio(), e);
        if perto == self.ilha.borda.is_some() && !perto { return; }
        if !perto { self.ilha.borda = None; } else { self.ilha.borda.get_or_insert_with(Instant::now); }
        self.atualizar_ilha();
    }
    /// A altura do meio do fio, quando ela repousa em um dos lados.
    fn meio_do_fio(&self) -> i32 {
        let (e, (ini, tam)) = (self.esc_ilha(), self.trilho());
        ini + ((no_trilho(self.ponto(), tam as f32 / e, 96.0) + 48.0) * e) as i32
    }
    /// A borda por onde ela desliza: começo e tamanho, em pixels, sem a barra nem os menus do topo.
    fn trilho(&self) -> (i32, i32) {
        let barra = self.visivel && !self.recolhida;
        if matches!(self.lugar_ilha(), 3 | 4) {
            let topo = self.topo_ilha() + if self.menus_na_tela { (self.alto_menus() * self.esc) as i32 } else { 0 };
            return (topo, self.sh - topo - self.pe_ilha());
        }
        let (l, r) = if barra { self.lados() } else { (0.0, 0.0) };
        ((l * self.esc) as i32, self.sw - ((l + r) * self.esc) as i32)
    }
    /// Em que ponto da borda ela está, de 0 a 1.
    fn ponto(&self) -> f32 { if self.sem_ilha() { 0.5 } else { self.cfg.ponto_ilha[Config::lado_ilha(self.lugar_ilha())] } }
    /// Onde o mouse está ao longo da borda, em pixels da tela.
    fn mouse_no_trilho(&self, x: f32, y: f32) -> i32 {
        let mut p = POINT::default();
        // A janela anda junto com o mouse: a posição dentro dela chega atrasada.
        if std::env::var_os("PRISMA_TESTE_MOUSE").is_some() || unsafe { GetCursorPos(&mut p) }.is_err() {
            let e = self.esc_ilha();
            p = POINT { x: self.ilha.pos.0 + (x * e) as i32, y: self.ilha.pos.1 + (y * e) as i32 };
        }
        if matches!(self.lugar_ilha(), 3 | 4) { p.y } else { p.x }
    }
    /// Começo e tamanho dela ao longo da borda, em pixels, como está agora.
    fn na_borda(&self) -> (f32, f32) {
        let (e, (ini, tam)) = (self.esc_ilha(), self.trilho());
        let l = if matches!(self.lugar_ilha(), 3 | 4) { self.ilha.h.x } else { self.ilha.w.x };
        (ini as f32 + no_trilho(self.ponto(), tam as f32 / e, l) * e, l * e)
    }
    pub fn pegar_ilha(&mut self, x: f32, y: f32) {
        // Os controles que deslizam continuam sendo deles.
        if self.sem_ilha() || matches!(self.apertado, None | Some((_, Acao::Posicao | Acao::Ajuste(_)))) { return; }
        let (m, (c, l)) = (self.mouse_no_trilho(x, y), self.na_borda());
        self.ilha.pega = Some((m, ((m as f32 - c) / l.max(1.0)).clamp(0.0, 1.0), false));
    }
    /// Desliza só ao longo da borda em que ela está.
    pub fn levar_ilha(&mut self, x: f32, y: f32) {
        let Some((m0, parte, ativo)) = self.ilha.pega else { return };
        let m = self.mouse_no_trilho(x, y);
        if !ativo {
            if ((m - m0) as f32).abs() < 7.0 * self.esc { return; }
            self.ilha.pega = Some((m0, parte, true));
            // O vidro fotografado é o do lugar de onde ela saiu: daqui em diante vale o papel de parede.
            self.ilha.vidro = None;
        }
        let (e, (ini, tam), (_, l)) = (self.esc_ilha(), self.trilho(), self.na_borda());
        let k = Config::lado_ilha(self.lugar_ilha());
        self.cfg.ponto_ilha[k] = ponto_do_trilho((m as f32 - parte * l - ini as f32) / e, tam as f32 / e, l / e);
        self.pedir(2);
    }
    /// Verdadeiro se ela foi levada, e não só clicada.
    pub fn largar_ilha(&mut self) -> bool {
        let sim = self.ilha.pega.take().is_some_and(|p| p.2);
        if sim { self.cfg.salvar(); self.pedir(2); self.pedir(3); self.pedir(5); }
        sim
    }
    /// Onde ela fica: 0 em cima, 3 e 4 nos lados, 5 embaixo. Desligada, os avisos saem de junto da barra, como o cartão de mídia; 5 é embaixo.
    fn lugar_ilha(&self) -> u8 {
        if self.cfg.ilha { return self.cfg.op(Op::IlhaLugar); }
        match self.lateral() { 1 => 3, 2 => 4, _ if self.no_topo() => 0, _ => 5 }
    }
    /// Largura, altura e distância até a borda da tela.
    pub fn tamanho_modo(&self, modo: Modo) -> (f32, f32, f32) {
        let capsula = self.cfg.op(Op::IlhaRepouso) == 1;
        // Nos lados ela cresce a partir da borda, e o repouso fica em pé.
        let lado = matches!(self.lugar_ilha(), 3 | 4);
        match modo {
            Modo::Nada => if lado { (0.0, 60.0, 0.0) } else { (60.0, 0.0, 0.0) },
            Modo::Fio if capsula => if lado { (34.0, 96.0, 7.0) } else { (132.0, 32.0, 7.0) },
            Modo::Fio => if lado { (5.0, 96.0, 0.0) } else { (96.0, 5.0, 0.0) },
            Modo::Aviso(Aviso::Faixa) => (300.0, 46.0, 7.0),
            Modo::Aviso(Aviso::Recado | Aviso::Curto) => (280.0, 42.0, 7.0),
            Modo::Aviso(Aviso::Codigo) => (340.0, 176.0, 7.0),
            Modo::Aviso(Aviso::Notif) => (380.0, 66.0, 7.0),
            Modo::Aviso(_) => (236.0, 38.0, 7.0),
            Modo::Pergunta => (self.largura_pergunta(), 52.0, 7.0),
            Modo::Versao => (380.0, if atualizar::PARTE.load(Ordering::Relaxed) >= 0 { 84.0 } else { 118.0 + 20.0 * self.nova.as_ref().map_or(0, |n| n.0.resumo.len().min(2)) as f32 }, 7.0),
            // Lives não informam duração: sem a linha do tempo, a ilha fica mais baixa.
            Modo::Aberta => (360.0, if self.m.dur > 0.0 { 142.0 } else { 122.0 } + if self.wd.x.letra.is_empty() { 0.0 } else { 26.0 }, 7.0),
        }
    }

    pub fn desenhar_ilha(&mut self) {
        let modo = self.ilha.modo;
        let fora = self.sem_ilha();
        // Com o cartão de mídia aberto, é ele que mostra o aviso.
        if fora && self.cartao_midia_aberto() {
            if self.ilha.na_tela {
                self.ilha.na_tela = false;
                (self.ilha.w, self.ilha.h) = (Mola { x: 60.0, v: 0.0 }, Mola::default());
                self.alvos[2].clear();
                unsafe { let _ = ShowWindow(self.ilha.sup.hwnd, SW_HIDE); }
            }
            return;
        }
        let (lugar, capsula) = (self.lugar_ilha(), self.cfg.op(Op::IlhaRepouso) == 1);
        let lado = matches!(lugar, 3 | 4);
        let (w, h, y) = self.tamanho_modo(modo);
        // Entalhe: colada na borda, com os cantos só do outro lado. Os avisos do cartão usam o jeito dos painéis.
        let (entalhe, estilo) = if fora { (false, 0) } else { (self.cfg.op(Op::IlhaForma) == 1, self.cfg.op(Op::IlhaEstilo)) };
        let y = if entalhe { 0.0 } else { y };
        let (n, mv, canto, ponto) = (self.dt, self.cfg.op(Op::Movimento), self.ilha_canto(), self.ponto());
        let i = &mut self.ilha;
        if modo == Modo::Nada && !i.na_tela { return; }
        let _m = medir("desenho ilha");
        let mexe = i.w.passo(w, n, mv) | i.h.passo(h, n, mv) | i.y.passo(y, n, mv);
        let (w, h, y) = (i.w.x.max(0.0), i.h.x.max(0.0), i.y.x.max(0.0));
        let r = match lugar {
            3 => R::new(y, no_trilho(ponto, ALT, h), w, h),
            4 => R::new(LARG - y - w, no_trilho(ponto, ALT, h), w, h),
            5 => R::new(no_trilho(ponto, LARG, w), ALT - y - h, w, h),
            _ => R::new(no_trilho(ponto, LARG, w), y, w, h),
        };
        self.animando |= mexe;
        self.alvos[2].clear();
        if modo == Modo::Nada && r.h.min(r.w) < 1.0 {
            self.ilha.na_tela = false;
            unsafe { let _ = ShowWindow(self.ilha.sup.hwnd, SW_HIDE); }
            return;
        }
        let t = self.tela.clone();
        let mut v = self.ilha.vidro.clone();
        if v.is_none() && !fora && let Some(m) = &self.mica { v = Some(Vidro { origem: (-canto.0 as f32 / self.esc_ilha(), -canto.1 as f32 / self.esc_ilha()), k: m.k * self.cfg.escala_ilha(), ..m.clone() }); }
        // Preta, colorida e neon são sempre escuras, com qualquer tema.
        let tema = t.tema_atual();
        let tom = if self.m.ativa { self.m.cor } else { tema.realce };
        if estilo > 0 { t.tema(temas::Paleta { claro: false, painel: if estilo == 2 { [tom[0] * 0.34, tom[1] * 0.34, tom[2] * 0.34, 1.0] } else { cor(0, 1.0) }, ..tema }); }
        t.comecar(&self.ilha.sup, self.esc_ilha());
        let fina = r.h.min(r.w);
        let raio = (fina / 2.0).min(if self.cfg.op(Op::IlhaForma) == 2 { 11.0 } else { 32.0 });
        let area = match lugar { _ if !entalhe => r, 3 => R::new(r.x - 40.0, r.y, r.w + 40.0, r.h), 4 => R::new(r.x, r.y, r.w + 40.0, r.h), 5 => R::new(r.x, r.y, r.w, r.h + 40.0), _ => R::new(r.x, r.y - 40.0, r.w, r.h + 40.0) };
        if modo == Modo::Fio && !capsula && fina < 12.0 {
            t.caixa(r, raio, cor(0x222327, 0.9));
            t.caixa(r.folga(-1.5), raio, self.m.cor);
        } else {
            t.cru(true);
            // O brilho do neon fica por fora, bem suave.
            if estilo == 3 { for (d, a) in [(5.0, 0.07), (3.5, 0.11), (2.0, 0.17)] { t.caixa(area.folga(d), raio + d, com_alfa(tom, a)); } }
            if estilo == 1 { t.caixa(area, raio, cor(0, 1.0)); }
            t.cru(false);
            if estilo != 1 { t.vidro(area, raio, v.as_ref(), cor(0x050506, [0.80, 1.0, 0.74, 0.88][estilo as usize & 3])); }
            if estilo == 0 { self.liquido(&t, area, raio); }
            if estilo == 3 { t.cru(true); t.contorno(area, raio, 1.5, tom); t.cru(false); }
        }
        self.alvos[2].push((r, Acao::Ilha));
        let a = self.suave("ilha".into(), 1.0);
        if !matches!(modo, Modo::Nada | Modo::Fio) || modo == Modo::Fio && capsula {
            t.recortar_suave(area, raio, a);
            if modo == Modo::Fio { self.ilha_capsula(&t, r, lado); } else { self.conteudo_ilha(&t, r, modo); }
            t.soltar();
        }
        t.terminar();
        t.tema(tema);
        self.ilha.pos = canto;
        self.ilha.sup.mostrar(canto.0, canto.1, 1.0);
        if !self.ilha.na_tela {
            self.ilha.na_tela = true;
            unsafe { let _ = ShowWindow(self.ilha.sup.hwnd, SW_SHOWNA); }
        }
    }
    /// O que cada aviso mostra, na ilha ou no cartão de mídia.
    pub fn conteudo_ilha(&mut self, t: &Tela, r: R, modo: Modo) {
        match modo {
            Modo::Aviso(Aviso::Faixa) => self.ilha_faixa(t, r),
            Modo::Aviso(Aviso::Notif) => self.ilha_notif(t, r),
            Modo::Aviso(Aviso::Codigo) => self.ilha_codigo(t, r),
            Modo::Aviso(x) => self.ilha_aviso(t, r, x),
            Modo::Pergunta => self.ilha_pergunta(t, r),
            Modo::Versao => self.ilha_versao(t, r),
            Modo::Aberta => self.ilha_aberta(t, r),
            Modo::Nada | Modo::Fio => {}
        }
    }
    /// Em repouso: só a capa e as ondas, como no iPhone.
    fn ilha_capsula(&mut self, t: &Tela, r: R, em_pe: bool) {
        let l = (r.w.min(r.h) - 10.0).max(4.0);
        self.capa_em(t, R::new(r.x + 5.0, r.y + 5.0, l, l), l / 2.0);
        if em_pe { self.ondas(t, r.x + r.w / 2.0 - 8.0, r.y + r.h - 18.0); } else { self.ondas(t, r.x + r.w - 28.0, r.y + r.h / 2.0); }
    }
    /// Onde a janela da ilha começa, em pixels.
    fn ilha_canto(&self) -> (i32, i32) {
        let (w, h) = (self.ilha.sup.w, self.ilha.sup.h);
        if self.sem_ilha() {
            // No meio do cartão de mídia, que se abre em cima da música da barra.
            let largo = 188.0 * self.esc;
            let meio = |m: f32, tela: i32| (m * self.esc).clamp(largo, (tela as f32 - largo).max(largo)) as i32;
            let c = self.centro(&Acao::Musica);
            let barra = if self.visivel && !self.recolhida { (self.altura_barra() * self.esc) as i32 } else { 0 };
            let (l, r) = if self.visivel && !self.recolhida { self.lados() } else { (0.0, 0.0) };
            return match self.lugar_ilha() {
                3 => ((l * self.esc) as i32, meio(c, self.sh) - h / 2),
                4 => (self.sw - w - (r * self.esc) as i32, meio(c, self.sh) - h / 2),
                5 => (meio(c, self.sw) - w / 2, self.sh - barra - h),
                _ => (meio(c, self.sw) - w / 2, barra),
            };
        }
        // A barra em pé e os menus do topo ficam com a borda; no meio, a ilha divide o topo com os menus.
        let (l, r) = if self.visivel && !self.recolhida { self.lados() } else { (0.0, 0.0) };
        let (l, r) = ((l * self.esc) as i32, self.sw - w - (r * self.esc) as i32);
        let (p, (ini, tam)) = (self.ponto(), self.trilho());
        let em = |janela: i32| ini + (p * (tam - janela) as f32).round() as i32;
        match self.lugar_ilha() {
            3 => (l, em(h)),
            4 => (r, em(h)),
            5 => (em(w), self.sh - self.pe_ilha() - h),
            _ => (em(w), self.topo_ilha() + if self.menus_na_tela && p != 0.5 { (self.alto_menus() * self.esc) as i32 } else { 0 }),
        }
    }
    /// Mostra a ilha por alguns segundos, para ver como ficou.
    pub fn ver_ilha(&mut self) {
        self.ilha.vidro = None;
        if !self.cfg.ilha { return self.pedir(2); }
        self.ilha.modo = Modo::Nada;
        self.ilha.aviso = None;
        if self.m.ativa { self.abrir_ilha(Duration::from_secs(5)); } else {
            self.avisar(Aviso::Volume);
            // Um pouco mais de tempo, para dar para pegar e levar.
            if let Some((_, ate)) = &mut self.ilha.aviso { *ate += Duration::from_secs(3); }
        }
    }

    /// Com a barra em cima, a ilha fica logo abaixo dela.
    fn topo_ilha(&self) -> i32 { if self.no_topo() && self.visivel && !self.recolhida { (self.altura_barra() * self.esc) as i32 } else { 0 } }
    /// Com a barra embaixo, a ilha de baixo fica logo acima dela.
    fn pe_ilha(&self) -> i32 { if !self.no_topo() && self.visivel && !self.recolhida { (self.altura_barra() * self.esc) as i32 } else { 0 } }
    fn largura_pergunta(&self) -> f32 {
        let Some(p) = &self.wd.pergunta else { return 280.0 };
        let texto = self.tela.medir(&p.texto, Fonte::Forte, 13.0, 230.0).0;
        62.0 + texto + p.ops.iter().map(|(n, _)| self.tela.medir(n, Fonte::Forte, 12.0, 120.0).0 + 34.0).sum::<f32>()
    }
    fn ilha_pergunta(&mut self, t: &Tela, r: R) {
        let Some(p) = self.wd.pergunta.clone() else { return };
        t.icone(p.glifo, R::new(r.x + 12.0, r.y, 28.0, r.h), 17.0, REALCE);
        let mut x = r.x + r.w - 8.0;
        for (i, (nome, a)) in p.ops.iter().enumerate().rev() {
            let w = t.medir(nome, Fonte::Forte, 12.0, 120.0).0 + 28.0;
            x -= w;
            let q = R::new(x, r.y + r.h / 2.0 - 17.0, w, 34.0);
            self.botao(2, q, 17.0, if i == 0 { REALCE } else { cor(0xFFFFFF, 0.14) }, cor(0xFFFFFF, 0.14), a.clone());
            t.texto(nome, q, Fonte::Forte, 12.0, Lado::Centro, if i == 0 { ESCURO } else { BRANCO });
            x -= 6.0;
        }
        t.texto(&p.texto, R::new(r.x + 46.0, r.y, x - r.x - 46.0, r.h), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
    }

    fn ilha_aviso(&mut self, t: &Tela, r: R, a: Aviso) {
        let verde = cor(0x3DDC6A, 1.0);
        let i = R::new(r.x + 10.0, r.y, 26.0, r.h);
        let meio = R::new(r.x + 42.0, r.y, r.w - 58.0, r.h);
        match a {
            Aviso::Volume => {
                t.icone(self.icone_volume(), i, 16.0, BRANCO);
                let alvo = if self.vol.1 { 0.0 } else { self.vol.0 };
                let n = self.suave("ilha_vol".into(), alvo);
                let tr = R::new(meio.x, r.y + r.h / 2.0 - 3.0, meio.w - 34.0, 6.0);
                t.caixa(tr, 3.0, cor(0xFFFFFF, 0.22));
                if n > 0.01 { t.caixa(R::new(tr.x, tr.y, (tr.w * n).max(6.0), 6.0), 3.0, BRANCO); }
                t.texto(&format!("{}", (alvo * 100.0).round()), meio, Fonte::Forte, 12.5, Lado::Dir, BRANCO);
            }
            Aviso::Energia => {
                let (pct, tomada) = self.bat.unwrap_or((0, true));
                let c = if tomada { verde } else if pct <= 20 { cor(0xFF5A52, 1.0) } else { BRANCO };
                t.icone(if tomada { "\u{E945}" } else { "\u{E83F}" }, i, 15.0, c);
                t.texto(if tomada { "Na tomada" } else { "Usando a bateria" }, meio, Fonte::Forte, 13.0, Lado::Esq, BRANCO);
                t.texto(&format!("{pct}%"), meio, Fonte::Forte, 12.5, Lado::Dir, c);
            }
            Aviso::App => {
                let (chave, _, nivel) = self.vol_app.clone();
                let q = R::new(r.x + 13.0, r.y + r.h / 2.0 - 10.0, 20.0, 20.0);
                match self.icones.get(&chave).cloned().flatten() { Some(b) => t.icone_app(&b, q), None => t.icone("\u{E767}", q, 16.0, BRANCO) }
                let n = self.suave("ilha_app".into(), nivel);
                let tr = R::new(meio.x, r.y + r.h / 2.0 - 3.0, meio.w - 34.0, 6.0);
                t.caixa(tr, 3.0, cor(0xFFFFFF, 0.22));
                if n > 0.01 { t.caixa(R::new(tr.x, tr.y, (tr.w * n).max(6.0), 6.0), 3.0, REALCE); }
                t.texto(&format!("{}", (nivel * 100.0).round()), meio, Fonte::Forte, 12.5, Lado::Dir, BRANCO);
            }
            Aviso::Recado | Aviso::Curto => {
                t.icone(self.wd.recado.0, i, 16.0, REALCE);
                t.texto(&self.wd.recado.1.clone(), meio, Fonte::Forte, 13.0, Lado::Esq, BRANCO);
            }
            Aviso::Chamada => {
                let nome = self.som.chamada.as_ref().map(|c| c.nome.clone()).unwrap_or_default();
                t.icone("\u{E720}", i, 16.0, verde);
                t.texto(&nome, meio, Fonte::Forte, 13.0, Lado::Esq, BRANCO);
                t.texto("no microfone", meio, Fonte::Normal, 12.0, Lado::Dir, SUAVE);
            }
            _ => {
                let ok = self.rede.load(Ordering::Relaxed);
                t.icone(if ok { "\u{E701}" } else { "\u{EB55}" }, i, 16.0, if ok { verde } else { cor(0xFF5A52, 1.0) });
                t.texto(if ok { "Conectado à internet" } else { "Sem internet" }, meio, Fonte::Forte, 13.0, Lado::Esq, BRANCO);
            }
        }
    }

    /// Quem mandou, cada número no seu lugar e o botão de copiar.
    fn ilha_codigo(&mut self, t: &Tela, r: R) {
        let (cod, n) = (self.wd.x.codigo.clone().unwrap_or_default(), self.wd.x.codigo_de.clone());
        let i = R::new(r.x + 18.0, r.y + 14.0, 34.0, 34.0);
        match self.icone_do_aviso(&n) { Some(b) => t.icone_app(&b, i), None => { t.caixa(i, 11.0, cor(0xFFFFFF, 0.12)); t.icone("\u{E8D7}", i, 17.0, REALCE); } }
        let app = if n.app.is_empty() || n.app == n.titulo { "Código de verificação" } else { &n.app };
        t.texto(&n.titulo, R::new(r.x + 62.0, r.y + 13.0, r.w - 80.0, 20.0), Fonte::Forte, 14.0, Lado::Esq, BRANCO);
        t.texto(app, R::new(r.x + 62.0, r.y + 32.0, r.w - 80.0, 17.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
        let k = cod.chars().count().max(1);
        let (vao, meio) = (6.0, 12.0);
        let l = ((r.w - 36.0 - meio - vao * (k - 1) as f32) / k as f32).clamp(1.0, 42.0);
        let mut x = r.x + (r.w - l * k as f32 - vao * (k - 1) as f32 - meio) / 2.0;
        for (i, d) in cod.chars().enumerate() {
            if i == k / 2 { x += meio; }
            let q = R::new(x, r.y + 60.0, l, 54.0);
            t.caixa(q, (l / 2.0).min(17.0), cor(0xFFFFFF, 0.13));
            t.texto(&d.to_string(), q, Fonte::Forte, 25.0_f32.min((l * 0.72).round()), Lado::Centro, BRANCO);
            x += l + vao;
        }
        let b = R::new(r.x + 18.0, r.y + r.h - 50.0, r.w - 36.0, 36.0);
        self.botao(2, b, 18.0, cor(0x30C85E, 1.0), cor(0xFFFFFF, 0.18), Acao::CopiarCodigo);
        t.texto("Copiar", b, Fonte::Forte, 13.5, Lado::Centro, cor(0x06210F, 1.0));
    }

    /// Versão nova: o que mudou, em poucas palavras, e os botões; depois, o andamento do download.
    fn ilha_versao(&mut self, t: &Tela, r: R) {
        let Some((n, _)) = self.nova.clone() else { return };
        let i = R::new(r.x + 16.0, r.y + 14.0, 36.0, 36.0);
        t.caixa(i, 12.0, REALCE);
        t.icone("\u{E896}", i, 17.0, ESCURO);
        let (x, w) = (r.x + 64.0, r.w - 84.0);
        t.texto(&format!("Prisma {}", n.versao), R::new(x, r.y + 12.0, w, 21.0), Fonte::Forte, 14.0, Lado::Esq, BRANCO);
        let parte = atualizar::PARTE.load(Ordering::Relaxed);
        if parte >= 0 {
            t.texto(if parte > 100 { "Instalando; ele reabre sozinho" } else { "Baixando a versão nova" }, R::new(x, r.y + 32.0, w, 18.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
            t.texto(&format!("{}%", parte.min(100)), R::new(x, r.y + 12.0, w, 38.0), Fonte::Forte, 13.0, Lado::Dir, BRANCO);
            let k = self.suave("ilha_versao".into(), parte.min(100) as f32 / 100.0);
            let tr = R::new(r.x + 18.0, r.y + 62.0, r.w - 36.0, 6.0);
            t.caixa(tr, 3.0, cor(0xFFFFFF, 0.20));
            t.caixa(R::new(tr.x, tr.y, (tr.w * k).max(6.0), 6.0), 3.0, REALCE);
            return;
        }
        t.texto("Versão nova disponível", R::new(x, r.y + 32.0, w, 18.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
        for (k, (nome, _)) in n.resumo.iter().take(2).enumerate() {
            let y = r.y + 56.0 + 20.0 * k as f32;
            t.caixa(R::new(x, y + 8.0, 4.0, 4.0), 2.0, REALCE);
            t.texto(nome, R::new(x + 12.0, y, w - 12.0, 20.0), Fonte::Normal, 12.5, Lado::Esq, BRANCO);
        }
        let mut botoes = vec![("Atualizar", Acao::Atualizar), ("Novidades", Acao::VerNovidades), ("Depois", Acao::DepoisVersao)];
        // Sem as notas da versão, não há novidades para abrir.
        if n.resumo.is_empty() { botoes.remove(1); }
        let (y, l) = (r.y + r.h - 50.0, (r.w - 28.0) / botoes.len() as f32 - 8.0);
        for (k, (nome, a)) in botoes.into_iter().enumerate() {
            let q = R::new(r.x + 18.0 + (l + 8.0) * k as f32, y, l, 36.0);
            self.botao(2, q, 18.0, if k == 0 { REALCE } else { cor(0xFFFFFF, 0.13) }, cor(0xFFFFFF, 0.16), a);
            t.texto(nome, q, Fonte::Forte, 13.0, Lado::Centro, if k == 0 { ESCURO } else { BRANCO });
        }
    }

    fn ilha_notif(&mut self, t: &Tela, r: R) {
        let Some(n) = self.ilha.fila.front().cloned() else { return };
        let i = R::new(r.x + 16.0, r.y + r.h / 2.0 - 18.0, 36.0, 36.0);
        match self.icone_do_aviso(&n) { Some(b) => t.icone_app(&b, i), None => t.icone("\u{EA8F}", i, 20.0, REALCE) }
        let x = R::new(r.x + 64.0, r.y, r.w - 64.0 - 24.0, r.h);
        let app = if n.app == n.titulo { "" } else { &n.app };
        let la = if app.is_empty() { 0.0 } else { t.medir(app, Fonte::Normal, 11.0, 110.0).0 + 10.0 };
        t.texto(app, R::new(x.x + x.w - la, r.y + 13.0, la, 20.0), Fonte::Normal, 11.0, Lado::Dir, SUAVE);
        if n.texto.is_empty() { t.texto(&n.titulo, R::new(x.x, r.y, x.w - la, r.h), Fonte::Forte, 13.5, Lado::Esq, BRANCO); return; }
        t.texto(&n.titulo, R::new(x.x, r.y + 12.0, x.w - la, 21.0), Fonte::Forte, 13.5, Lado::Esq, BRANCO);
        t.texto(&n.texto, R::new(x.x, r.y + 33.0, x.w, 20.0), Fonte::Normal, 12.5, Lado::Esq, SUAVE);
    }

    fn ilha_faixa(&mut self, t: &Tela, r: R) {
        let c = R::new(r.x + 7.0, r.y + r.h / 2.0 - 16.0, 32.0, 32.0);
        self.capa_em(t, c, 16.0);
        let x = R::new(r.x + 48.0, r.y, r.w - 92.0, r.h);
        if self.m.artista.is_empty() {
            t.texto(&self.m.titulo, x, Fonte::Forte, 13.0, Lado::Esq, BRANCO);
        } else {
            t.texto(&self.m.titulo, R::new(x.x, r.y + 5.0, x.w, 19.0), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
            t.texto(&self.m.artista, R::new(x.x, r.y + 22.0, x.w, 17.0), Fonte::Normal, 11.5, Lado::Esq, SUAVE);
        }
        self.ondas(t, r.x + r.w - 34.0, r.y + r.h / 2.0);
    }

    fn ilha_aberta(&mut self, t: &Tela, r: R) {
        let m = self.m.clone();
        self.capa_em(t, R::new(r.x + 16.0, r.y + 16.0, 52.0, 52.0), 14.0);
        let x = R::new(r.x + 80.0, r.y, r.w - 80.0 - 60.0, r.h);
        t.texto(&m.titulo, R::new(x.x, r.y + 20.0, x.w, 22.0), Fonte::Forte, 14.5, Lado::Esq, BRANCO);
        t.texto(&m.artista, R::new(x.x, r.y + 42.0, x.w, 18.0), Fonte::Normal, 12.5, Lado::Esq, SUAVE);
        self.ondas(t, r.x + r.w - 42.0, r.y + 42.0);
        if m.dur > 0.0 {
            let tr = R::new(r.x + 60.0, r.y + 84.0, r.w - 120.0, 5.0);
            let f = if self.apertando(2, &Acao::Posicao) { self.arraste } else { (m.agora() / m.dur) as f32 };
            t.caixa(tr, 2.5, cor(0xFFFFFF, 0.22));
            if f > 0.0 { t.caixa(R::new(tr.x, tr.y, (tr.w * f).max(5.0), 5.0), 2.5, BRANCO); }
            self.alvos[2].push((R::new(tr.x, tr.y - 8.0, tr.w, 21.0), Acao::Posicao));
            let pos = f as f64 * m.dur;
            let l = R::new(r.x + 16.0, r.y + 77.0, r.w - 32.0, 18.0);
            t.texto(&tempo(pos), l, Fonte::Forte, 11.0, Lado::Esq, SUAVE);
            t.texto(&format!("-{}", tempo(m.dur - pos)), l, Fonte::Forte, 11.0, Lado::Dir, SUAVE);
        }
        if let Some(i) = self.linha_da_letra() {
            let s = self.wd.x.letra[i].1.clone();
            t.texto(if s.is_empty() { "♪" } else { &s }, R::new(r.x + 18.0, r.y + r.h - 72.0, r.w - 36.0, 22.0), Fonte::Forte, 13.0, Lado::Centro, m.cor);
        }
        let toca = if m.tocando { "\u{F8AE}" } else { "\u{F5B0}" };
        for (k, (a, g, tam)) in [(Acao::Anterior, "\u{F8AC}", 15.0), (Acao::PlayPause, toca, 21.0), (Acao::Proxima, "\u{F8AD}", 15.0)].into_iter().enumerate() {
            let b = R::new(r.x + r.w / 2.0 - 19.0 + 54.0 * (k as f32 - 1.0), r.y + r.h - 44.0, 38.0, 38.0);
            let e = self.botao(2, b, 19.0, cor(0, 0.0), cor(0xFFFFFF, 0.14), a);
            t.icone(g, b, tam * e, BRANCO);
        }
        // Som do computador: fica vermelho enquanto está desligado.
        let b = R::new(r.x + r.w - 54.0, r.y + r.h - 44.0, 38.0, 38.0);
        let e = self.botao(2, b, 19.0, cor(0, 0.0), cor(0xFFFFFF, 0.14), Acao::Mudo);
        t.icone(self.icone_volume(), b, 16.0 * e, if self.vol.1 { cor(0xFF5A52, 1.0) } else { BRANCO });
    }
}
/// Onde começa uma ilha de tamanho `l` no ponto `p` de um espaço: encostada nas pontas ela cresce para dentro,
/// e no meio, para os dois lados. Vale para a borda inteira e para dentro da janela dela.
fn no_trilho(p: f32, tudo: f32, l: f32) -> f32 { let m = PONTA.min((tudo - l) / 2.0); m + p * (tudo - 2.0 * m - l) }
/// O contrário: o ponto em que ela começa em `x`. Perto do meio, encaixa nele.
fn ponto_do_trilho(x: f32, tudo: f32, l: f32) -> f32 {
    if (x + l / 2.0 - tudo / 2.0).abs() < 12.0 { return 0.5; }
    ((x - PONTA) / (tudo - 2.0 * PONTA - l).max(1.0)).clamp(0.0, 1.0)
}
/// Dez pontos para cada lado da divisa, na altura do fio.
fn na_divisa(p: (i32, i32), x: i32, meio: i32, e: f32) -> bool { ((p.0 - x) as f32).abs() <= 10.0 * e && ((p.1 - meio) as f32).abs() <= 54.0 * e }

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn divisa_dos_monitores() {
        for x in [0, 1920] {
            assert!(na_divisa((x - 8, 540), x, 540, 1.0) && na_divisa((x + 8, 500), x, 540, 1.0));
            assert!(!na_divisa((x - 20, 540), x, 540, 1.0) && !na_divisa((x, 300), x, 540, 1.0));
        }
    }
    #[test]
    fn desliza_pela_borda() {
        for (tudo, l) in [(1366.0, 96.0), (1366.0, 360.0), (718.0, 176.0)] {
            // Nas pontas guarda a margem, no meio fica no meio, e nunca sai da tela.
            assert_eq!([0.0, 0.5, 1.0].map(|p| no_trilho(p, tudo, l)), [12.0, (tudo - l) / 2.0, tudo - 12.0 - l]);
            for x in (-200..1600).step_by(7) {
                let p = ponto_do_trilho(x as f32, tudo, l);
                let volta = no_trilho(p, tudo, l);
                assert!((11.9..=tudo - 11.9 - l).contains(&volta));
                if p != 0.5 && p > 0.0 && p < 1.0 { assert!((volta - x as f32).abs() < 0.1); }
                // O lugar da janela somado ao lugar dentro dela dá o mesmo ponto da tela.
                for janela in [LARG, ALT] { if janela >= l + 24.0 { assert!((p * (tudo - janela) + no_trilho(p, janela, l) - volta).abs() < 0.1); } }
            }
        }
    }
    #[test]
    fn mola_igual_em_qualquer_tela() {
        // Em 60, 144 e 180 Hz a ilha está quase no mesmo ponto na mesma hora, e nenhum quadro fica parado.
        let em = |hz: f32| { let mut m = Mola::default(); let mut antes = 0.0; for k in 0..(hz * 0.1) as u32 { m.passo(100.0, 1.0 / hz, 0); assert!(k > 0 && m.x > antes || k == 0); antes = m.x; } m.x };
        let v = [60.0, 144.0, 180.0].map(em);
        assert!(v.iter().all(|x| (x - v[0]).abs() < 4.0), "{v:?}");
    }
}
