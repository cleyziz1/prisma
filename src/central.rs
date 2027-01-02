//! Central de personalização: todas as configurações do Prisma em uma janela só, com um resumo animado
//! na entrada e páginas que deslizam. O desenho de cada página fica em `lancador.rs`.
use super::*;
use lancador::{LEVE, NADA, SECOES};

pub const TAM: (f32, f32) = (980.0, 640.0);
pub const FORMATO: usize = 8;
pub const PETS: usize = 10;
pub const WIDGETS: usize = 11;
pub const INICIO: usize = 12;
pub const ILHA: usize = 13;
pub const PONTEIRO: usize = 14;
const BUSCA: usize = 15;
/// Ordem das páginas no menu do lado.
const MENU: [usize; 15] = [INICIO, 0, FORMATO, ILHA, PETS, WIDGETS, 1, PONTEIRO, 5, 9, 2, 4, 3, 7, 6];
pub const CHAVE: &str = "prisma-central";
const PASSO_MENU: f32 = 37.0;
const DESCRICOES: [&str; 15] = ["O que aparece nela e onde ela fica", "Cores, transparência e desfoque", "O que os botões e a tecla Windows abrem", "Como janelas e painéis se movem", "Alt + Tab e janelas lado a lado",
    "Música, painel rápido, fundo e contorno", "Idioma, início, versão e padrões", "Atalhos, volume, busca e outras ajudas", "Desenho, tamanho e cantos", "Notificações, códigos, prévias e o que você copiou",
    "Escolha quais passeiam na barra, e quantos", "Clique em um para pôr na barra ou tirar", "Assim está a sua barra agora", "Onde ela fica, o estilo e a forma", "Cor, forma e tamanho dos ponteiros do mouse"];

/// O que a busca encontra: nome do ajuste, outras palavras para ele e a página.
const AJUSTES: &[(&str, &str, usize)] = &[
    ("Exibição", "ocultar esconder automatico barra visivel", 0), ("Lugar na tela", "topo cima embaixo lateral esquerda direita", 0), ("Alinhamento", "centro esquerda", 0), ("Formato e tamanho", "", 0), ("Pesquisa e tarefas", "lupa botoes", 0),
    ("Barra firme", "solida fundo opaco janela", 0), ("Música", "musica tocando capsula", 0), ("Estado do PC", "rede volume bateria", 0), ("Relógio", "hora data", 0),
    ("Cor de destaque", "cores realce", 1), ("Tema do Windows", "escuro claro modo", 1), ("Transparência", "vidro", 1), ("Desfoque", "blur vidro", 1), ("Cor livre", "arco iris matiz destaque windows", 1),
    ("Ponteiro do mouse", "cursor seta mao cor", PONTEIRO), ("Cor do ponteiro", "cursor colorido", PONTEIRO), ("Tamanho do ponteiro", "cursor grande", PONTEIRO),
    ("Soltar arquivos na barra", "prateleira arrastar", 7), ("Olhada com a tecla espaço", "quick look previa explorador", 7), ("Menus no topo", "mac barra de menus", 0),
    ("Botão Iniciar", "launcher menu", 2), ("Tecla Windows", "win launcher", 2), ("Pesquisa", "lupa busca win s", 2), ("Aplicativos no launcher", "programas usados todos", 2), ("Lugar do launcher", "menu iniciar onde abre centro canto topo esquerda direita mouse", 2), ("Abertura do launcher", "menu iniciar animacao abrir crescer gaveta deslizar", 2), ("Botões de energia", "desligar reiniciar suspender bloquear", 2),
    ("Animações de janelas", "efeitos", 3), ("Painéis e ilha", "movimento efeitos", 3), ("Minimizar e restaurar", "animacao", 3), ("Maximizar", "animacao", 3), ("Fechar", "animacao", 3), ("Velocidade", "animacao rapida lenta", 3),
    ("Janelas minimizadas", "alt tab", 4), ("Janelas automáticas", "organizar mosaico tiling", 4), ("Disposição das janelas", "organizar colunas grade", 4),
    ("Painel rápido", "volume rede", 5), ("Painel de música", "disco capa", 5), ("Fundo dos painéis", "vidro papel de parede", 5), ("Acabamento", "brilho aurora liquido liquid glass", 5), ("Contorno", "borda linha", 5), ("Cantos", "redondos retos", 5),
    ("Idioma", "idioma ingles portugues language english", 6), ("Abrir com o Windows", "iniciar junto inicializar", 6), ("Quando sair versão nova", "atualizar update", 6), ("Voltar ao padrão", "restaurar redefinir", 6), ("Fechar o Prisma", "sair", 6), ("Remover do PC", "desinstalar remover apagar uninstall", 6),
    ("Atalhos com Win + Alt", "teclado", 7), ("Volume por aplicativo", "roda som", 7), ("Arrastar partes da barra", "ordem mover", 7), ("Downloads na barra", "baixar", 7), ("Continuar de onde parou", "sessao reiniciar", 7), ("Arquivos na busca", "pesquisa", 7), ("Letra das músicas", "lyrics", 7), ("Atalhos do teclado", "lista teclas", 7),
    ("Tamanho", "barra grande pequena", FORMATO), ("Espaço entre os ícones", "", FORMATO), ("Cantos da barra", "redondos retos", FORMATO), ("Onda dos ícones", "macos dock mouse crescer zoom animacao", FORMATO), ("Imagem do vídeo", "capa youtube", FORMATO), ("Capa em HD", "imagem musica nitida qualidade borrada youtube", FORMATO), ("Widgets na barra compacta", "mostrar icones valor", FORMATO),
    ("Dynamic Island", "ilha dinamica lugar lado esquerda direita topo embaixo arrastar mover posicao", ILHA), ("Estilo da ilha", "neon preta colorida vidro", ILHA), ("Forma da ilha", "entalhe notch cartao", ILHA), ("Em repouso", "ilha fio capsula", ILHA), ("Tamanho da ilha", "", ILHA), ("Abrir a música com o mouse", "passar cima hover", 5), ("Barra ao sumir e voltar", "animacao ocultar centro", 3), ("Notificações", "avisos calendario", 9), ("Ícones das notificações", "avisos pilha", 9), ("Selos nos ícones", "numero contador bolinha badge", 9), ("Aviso do Caps Lock", "maiusculas num lock teclado", 9), ("Códigos de verificação", "sms otp", 9), ("Prévias das janelas", "miniaturas", 9), ("Histórico do que copiou", "area de transferencia copiar colar", 9),
    ("Mostrar os pets", "bichinhos mascotes", PETS), ("Tamanho dos pets", "bichinhos", PETS), ("Passeio", "pets andar velocidade", PETS), ("Gestos", "pets brincar", PETS), ("Onde ficam", "pets lugar dentro barra", PETS), ("Mexer com o mouse", "pets clicar arrastar", PETS),
];

#[derive(Clone, PartialEq)]
pub struct Resultado { glifo: &'static str, nome: String, onde: String, acao: Acao }

/// Troca de uma página por outra: a que sai termina rápido, de onde estiver, e a nova entra deslizando.
#[derive(Clone)]
pub struct Passagem { id: usize, de: Option<usize>, pub inicio: Instant, dir: (f32, f32) }
impl Default for Passagem { fn default() -> Self { Passagem { id: usize::MAX, de: None, inicio: Instant::now(), dir: (0.0, 0.0) } } }
const ENTRA: f32 = 0.36;
const SAI: f32 = 0.15;
const ANDA: f32 = 54.0;
fn chega(k: f32) -> f32 { 1.0 - (1.0 - k.clamp(0.0, 1.0)).powi(4) }
impl Passagem {
    /// Desvio e opacidade da página nova `s` segundos depois da troca.
    fn nova(&self, s: f32) -> ((f32, f32), f32) {
        let f = ANDA * (1.0 - chega(s / ENTRA));
        ((self.dir.0 * f, self.dir.1 * f), (s / 0.20).clamp(0.0, 1.0))
    }
    fn velha(&self, s: f32) -> ((f32, f32), f32) {
        let k = (s / SAI).clamp(0.0, 1.0);
        ((-self.dir.0 * 26.0 * k, -self.dir.1 * 26.0 * k), 1.0 - k)
    }
    /// Passa para outra página. No meio de uma troca, a atual sai de onde está, sem pulo.
    fn ir(&mut self, id: usize, dir: (f32, f32), parado: bool) {
        if id == self.id { return; }
        let de = (self.id != usize::MAX && !parado).then_some(self.id);
        *self = Passagem { id, de, inicio: Instant::now(), dir };
    }
}

impl App {
    pub fn minimizada(&self) -> bool { unsafe { IsIconic(self.lanc.sup.hwnd).as_bool() } }
    /// O launcher ou a pesquisa estão abertos? A central é uma janela comum e não conta.
    pub fn lanc_por_cima(&self) -> bool { self.lanc.aberto && self.lanc.aba != 1 }
    /// A central aparece na barra e no Alt+Tab como qualquer programa.
    pub fn janela_central(&self) -> Option<(HWND, sistema::Programa)> {
        (self.lanc.aberto && self.lanc.aba == 1 && self.lanc.fechando.is_none()).then(|| (self.lanc.sup.hwnd, sistema::Programa { chave: CHAVE.into(), exe: std::env::current_exe().map(|e| e.to_string_lossy().into()).unwrap_or_default(), pacote: false }))
    }
    /// Segurar um espaço vazio da central move a janela.
    pub fn levar_central(&mut self) -> bool {
        let Some((dx, dy)) = self.lanc.leva else { return false };
        if unsafe { GetKeyState(VK_LBUTTON.0 as i32) } >= 0 { self.soltar_central(); return false; }
        let mut p = POINT::default();
        unsafe { let _ = GetCursorPos(&mut p); }
        let (s, e) = (&self.lanc.sup, self.esc);
        // Sempre sobra um pedaço para pegar de volta.
        let (x, y) = ((p.x - dx).clamp(160 - s.w, self.sw - 160), (p.y - dy).clamp(-(SOMBRA * e) as i32, self.sh - 160));
        s.mostrar(x, y, 1.0);
        self.lanc.lugar = Some((x as f32 / e, y as f32 / e));
        true
    }
    pub fn soltar_central(&mut self) { if self.lanc.leva.take().is_some() { self.fundos[3] = None; self.pedir(3); } }
    /// O launcher tomou o lugar da central: quando ele fecha, ela volta, sem tirar o foco de ninguém.
    pub fn voltar_central(&mut self) {
        if self.lanc.aberto || self.painel.is_some() || !self.livre { return; }
        let Some(min) = self.lanc.volta.take() else { return };
        self.lanc.quieta = true;
        self.abrir_lancador(1);
        self.lanc.quieta = false;
        if min { unsafe { let _ = ShowWindow(self.lanc.sup.hwnd, SW_SHOWMINNOACTIVE); } }
    }
    fn parados(&self) -> bool { self.cfg.op(Op::Movimento) == 2 }
    /// Se a página, o grupo ou a aba vai mudar neste desenho, guarda como a janela está agora.
    pub fn fotografar_troca(&mut self, t: &Tela) {
        if self.parados() { return; }
        let (l, central) = (&self.lanc, self.lanc.aba == 1);
        let pg = self.pagina();
        let muda = [central.then_some(pg), (central && pg == WIDGETS).then_some(self.wd.grupo), matches!(l.aba, 0 | 3).then_some(l.aba)];
        let foto: Vec<bool> = (0..3).map(|k| muda[k].is_some_and(|id| id != l.passa[k].id && l.passa[k].id != usize::MAX)).collect();
        if !foto.contains(&true) { return; }
        let b = t.bitmap(&l.sup.imagem());
        for k in 0..3 { if foto[k] { self.lanc.velha[k] = b.clone(); } }
    }
    /// Desenha a página `id` dentro de `area`, com a passagem da anterior para ela.
    pub fn passar(&mut self, t: &Tela, k: usize, area: R, id: usize, dir: (f32, f32), desenha: &mut dyn FnMut(&mut App, usize)) {
        let parado = self.parados();
        self.lanc.passa[k].ir(id, dir, parado);
        let p = self.lanc.passa[k].clone();
        let s = p.inicio.elapsed().as_secs_f32();
        let base = t.desvio();
        let e = t.escala_atual();
        // Em pixels inteiros o texto não treme enquanto anda.
        let mover = |(x, y): (f32, f32)| t.deslocar((base.0 + (x * e).round() / e, base.1 + (y * e).round() / e));
        if p.de.is_some() && s < SAI {
            // A que sai é uma foto dela: redesenhar as duas a cada quadro custaria o dobro.
            let (d, a) = p.velha(s);
            if let Some(b) = &self.lanc.velha[k] {
                // Os botões de fechar e minimizar ficam parados.
                let topo = if k == 0 { 48.0 } else { 0.0 };
                t.sobrepor(b, R::new(area.x, area.y + topo, area.w, area.h - topo), d, a);
                if k == 0 { t.sobrepor(b, R::new(area.x, area.y, area.w - 90.0, topo), d, a); }
            }
        } else { self.lanc.velha[k] = None; }
        let anda = p.de.is_some() && s < ENTRA;
        if anda {
            let (d, a) = p.nova(s);
            t.recortar_suave(area, 0.0, a);
            mover(d);
            self.animando = true;
        }
        self.lanc.entrou = (!parado).then_some(p.inicio);
        self.lanc.base = t.desvio();
        desenha(self, id);
        t.deslocar(base);
        if anda { t.soltar(); }
    }
    /// Cada linha ou cartão chega um pouco depois do anterior. Vale para o que for desenhado em seguida.
    pub fn cascata(&mut self, t: &Tela, n: usize) {
        let b = self.lanc.base;
        let s = self.lanc.entrou.map_or(9.0, |i| i.elapsed().as_secs_f32()) - 0.022 * n as f32;
        if s >= 0.34 { t.deslocar(b); return; }
        self.animando = true;
        let e = t.escala_atual();
        t.deslocar((b.0, b.1 + (22.0 * (1.0 - chega(s / 0.34)) * e).round() / e));
    }

    pub fn abrir_secao(&mut self, s: usize) {
        self.lanc.secao = s;
        self.lanc.busca.clear();
        if self.lanc.aberto && self.lanc.aba == 1 && self.lanc.fechando.is_none() { self.fechar_painel(); self.pedir(3); if unsafe { GetForegroundWindow() } != self.lanc.sup.hwnd { sistema::ativar(self.lanc.sup.hwnd); } } else { self.abrir_lancador(1); }
    }
    pub fn pagina(&self) -> usize { if self.lanc.busca.trim().is_empty() { self.lanc.secao } else { BUSCA } }
    /// Há algo vivo na página aberta: a prévia da barra ou os pets.
    pub fn central_viva(&self) -> bool {
        let tem = self.cfg.op(Op::Pets) == 1 && self.cfg.pets.iter().any(|n| *n > 0);
        // Menu Iniciar, animações, painéis, formato e ilha têm prévias que se movem.
        let p = self.pagina();
        self.lanc.aberto && self.lanc.aba == 1 && !self.minimizada() && (p == PETS || (p == INICIO && tem) || self.livre && matches!(p, 2 | 3 | 5 | FORMATO | ILHA))
    }

    pub fn procurar_ajuste(&mut self) {
        let q = apps::simples(self.lanc.busca.trim());
        if q.is_empty() { return; }
        let palavras: Vec<&str> = q.split_whitespace().collect();
        // 0 é o melhor: o nome começa com o que foi escrito.
        let nota = |nome: &str, mais: &str| {
            let (n, mais) = (apps::simples(tr(nome)), tr(mais));
            if n.starts_with(&q) { Some(0) } else if palavras.iter().all(|p| n.contains(p)) { Some(1) } else { let m = format!("{n} {mais}"); palavras.iter().all(|p| m.contains(p)).then_some(2) }
        };
        let mut v: Vec<(i32, Resultado)> = vec![];
        for (i, (g, nome)) in SECOES.into_iter().enumerate() { if let Some(n) = nota(nome, "") { v.push((n, Resultado { glifo: g, nome: tr(nome).into(), onde: tr(DESCRICOES[i]).into(), acao: Acao::Secao(i) })); } }
        for (nome, mais, s) in AJUSTES { if let Some(n) = nota(nome, mais) { v.push((n, Resultado { glifo: SECOES[*s].0, nome: tr(nome).to_string(), onde: tr(SECOES[*s].1).into(), acao: Acao::VerAjuste(*s, nome) })); } }
        for p in pets::todos() { if let Some(n) = nota(p.nome, &apps::simples(tr(p.tipo))) { v.push((n, Resultado { glifo: SECOES[PETS].0, nome: p.nome.into(), onde: tr(p.tipo).into(), acao: Acao::Secao(PETS) })); } }
        for (i, nome) in temas::NOMES.into_iter().enumerate() { if let Some(n) = nota(nome, "tema") { v.push((n + 1, Resultado { glifo: SECOES[1].0, nome: tr(nome).into(), onde: tr("Usar este tema").into(), acao: Acao::EscolherTema(i as u8) })); } }
        for w in widgets::TODOS { if let Some(n) = nota(w.nome, "") { v.push((n + 1, Resultado { glifo: w.glifo, nome: tr(w.nome).into(), onde: format!("Widget: {}", tr(w.desc)), acao: Acao::VerAjuste(WIDGETS, w.nome) })); } }
        v.sort_by_key(|x| x.0);
        self.lanc.achou = v.into_iter().map(|x| x.1).take(9).collect();
        self.lanc.sel = 0;
    }
    /// Leva até o ajuste e o acende por um instante.
    pub fn ver_ajuste(&mut self, s: usize, nome: &'static str) {
        if s == WIDGETS && let Some(w) = widgets::TODOS.iter().find(|w| w.nome == nome) { self.wd.grupo = w.grupo; }
        self.abrir_secao(s);
        self.lanc.destaque = Some((nome, Instant::now()));
    }
    pub fn acender(&mut self, t: &Tela, r: R, raio: f32, nome: &str) {
        let Some((n, i)) = self.lanc.destaque else { return };
        let s = i.elapsed().as_secs_f32();
        if s > 1.9 { self.lanc.destaque = None; return; }
        self.animando = true;
        if n == nome { t.caixa(r, raio, com_alfa(REALCE, 0.32 * (s / 0.25).min(1.0) * ((1.9 - s) / 0.8).min(1.0))); }
    }

    pub fn central_tecla(&mut self, k: VIRTUAL_KEY) {
        if self.pagina() == BUSCA {
            let n = self.lanc.achou.len().max(1);
            match k {
                VK_DOWN => self.lanc.sel = (self.lanc.sel + 1) % n,
                VK_UP => self.lanc.sel = (self.lanc.sel + n - 1) % n,
                VK_RETURN => if let Some(r) = self.lanc.achou.get(self.lanc.sel) { let a = r.acao.clone(); self.executar(a); },
                _ => {}
            }
            return self.pedir_quadro();
        }
        let (i, n) = (MENU.iter().position(|s| *s == self.lanc.secao).unwrap_or(0), MENU.len());
        let g = widgets::GRUPOS.len();
        match k {
            VK_DOWN | VK_TAB => self.lanc.secao = MENU[(i + 1) % n],
            VK_UP => self.lanc.secao = MENU[(i + n - 1) % n],
            VK_HOME => self.lanc.secao = INICIO,
            VK_RIGHT if self.lanc.secao == WIDGETS => self.wd.grupo = (self.wd.grupo + 1) % g,
            VK_LEFT if self.lanc.secao == WIDGETS => self.wd.grupo = (self.wd.grupo + g - 1) % g,
            _ => {}
        }
        self.pedir_quadro();
    }

    pub fn desenhar_central(&mut self, t: &Tela, c: R) {
        // Menu do lado
        let b = R::new(c.x + 18.0, c.y + 18.0, 196.0, 38.0);
        t.caixa(b, 19.0, CARTAO);
        t.icone("\u{E721}", R::new(b.x + 6.0, b.y, 30.0, b.h), 14.0, SUAVE);
        let q = self.lanc.busca.clone();
        let area = R::new(b.x + 38.0, b.y, b.w - 50.0, b.h);
        t.texto(if q.is_empty() { "Procurar um ajuste" } else { &q }, area, Fonte::Normal, 13.0, Lado::Esq, if q.is_empty() { SUAVE } else { BRANCO });
        let lq = if q.is_empty() { -3.0 } else { t.medir(&q, Fonte::Normal, 13.0, area.w).0 };
        t.caixa(R::new(area.x + lq + 1.0, b.y + 11.0, 1.5, 16.0), 0.0, REALCE);

        let pg = self.pagina();
        let ordem = |s: usize| MENU.iter().position(|m| *m == s).unwrap_or(0);
        let topo = c.y + 72.0;
        // O destaque estica até a página nova e depois encolhe: a ponta de trás persegue a da frente.
        let a = self.suave("c_a".into(), ordem(self.lanc.secao) as f32);
        let z = self.suave("c_z".into(), a);
        let (y0, y1) = (a.min(z), a.max(z));
        let some = self.suave("c_some".into(), if pg == BUSCA { 0.0 } else { 1.0 });
        t.caixa(R::new(b.x, topo + PASSO_MENU * y0, b.w, 36.0 + PASSO_MENU * (y1 - y0)), 13.0, cor(0xFFFFFF, 0.12 * some));
        t.caixa(R::new(b.x + 3.0, topo + PASSO_MENU * y0 + 10.0, 3.0, 16.0 + PASSO_MENU * (y1 - y0)), 1.5, com_alfa(REALCE, some));
        for (i, s) in MENU.into_iter().enumerate() {
            let r = R::new(b.x, topo + PASSO_MENU * i as f32, b.w, 36.0);
            let e = self.botao(3, r, 13.0, NADA, cor(0xFFFFFF, 0.06), Acao::Secao(s));
            let h = self.suave(format!("c_i{s}"), if s == pg { 1.0 } else { 0.0 });
            t.icone(SECOES[s].0, R::new(r.x + 10.0 + 3.0 * h, r.y, 26.0, r.h), 15.0 * e, if s == pg { REALCE } else { BRANCO });
            t.texto(SECOES[s].1, R::new(r.x + 44.0 + 3.0 * h, r.y, r.w - 50.0, r.h), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
        }
        t.caixa(R::new(c.x + 226.0, c.y + 20.0, 1.0, c.h - 40.0), 0.0, cor(0xFFFFFF, 0.07));

        // Do início para uma página ela vem da direita; entre páginas, segue o sentido do menu.
        let antes = self.lanc.passa[0].id;
        let dir = if pg == BUSCA || antes == INICIO { (1.0, 0.0) } else if antes == BUSCA || pg == INICIO { (-1.0, 0.0) } else if ordem(pg) > ordem(antes) { (0.0, 1.0) } else { (0.0, -1.0) };
        let area = R::new(c.x + 228.0, c.y + 8.0, c.w - 236.0, c.h - 16.0);
        let tela = t;
        self.passar(t, 0, area, pg, dir, &mut |a, s| a.desenhar_pagina(tela, c, s));

        let f = R::new(c.x + c.w - 52.0, c.y + 18.0, 34.0, 34.0);
        let m = R::new(f.x - 38.0, f.y, f.w, f.h);
        let e = self.botao(3, m, 17.0, NADA, LEVE, Acao::MinimizarCentral);
        t.icone("\u{E921}", m, 11.0 * e, SUAVE);
        let e = self.botao(3, f, 17.0, NADA, LEVE, Acao::FecharLauncher);
        t.icone("\u{E8BB}", f, 11.0 * e, SUAVE);
    }

    fn desenhar_pagina(&mut self, t: &Tela, c: R, s: usize) {
        let (x, w) = (c.x + 244.0, c.w - 264.0);
        let (titulo, desc) = if s == BUSCA { ("Resultados", if self.lanc.achou.is_empty() { "Nenhum ajuste com esse nome" } else { "Enter abre o escolhido" }) } else { (if s == INICIO { "Personalizar" } else { SECOES[s].1 }, DESCRICOES[s]) };
        t.texto(titulo, R::new(x + 2.0, c.y + 14.0, w - 100.0, 30.0), Fonte::Titulo, 23.0, Lado::Esq, BRANCO);
        t.texto(desc, R::new(x + 2.0, c.y + 44.0, w - 100.0, 18.0), Fonte::Normal, 12.5, Lado::Esq, SUAVE);
        let y = c.y + 76.0;
        self.lanc.fim = x + w;
        self.lanc.n_linha = 0;
        match s {
            INICIO => self.pagina_inicio(t, x, y, w),
            BUSCA => self.pagina_busca(t, x, y, w),
            PETS => self.pagina_pets(t, x, y, w),
            WIDGETS => self.aba_widgets(t, R::new(x - 20.0, y - 64.0, w + 40.0, c.y + c.h - 4.0 - (y - 64.0))),
            _ => self.pagina_ajustes(t, s, x, y, w),
        }
        t.deslocar(self.lanc.base);
    }

    fn pagina_busca(&mut self, t: &Tela, x: f32, y: f32, w: f32) {
        for (i, r) in self.lanc.achou.clone().into_iter().enumerate() {
            let q = R::new(x, y + 58.0 * i as f32, w, 52.0);
            let sel = i == self.lanc.sel;
            self.botao(3, q, 15.0, if sel { com_alfa(REALCE, 0.20) } else { CARTAO }, LEVE, r.acao);
            let g = R::new(q.x + 9.0, q.y + 9.0, 34.0, 34.0);
            t.caixa(g, 11.0, com_alfa(REALCE, 0.18));
            t.icone(r.glifo, g, 15.0, REALCE);
            t.texto(&r.nome, R::new(q.x + 54.0, q.y + 8.0, w - 80.0, 19.0), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
            t.texto(&r.onde, R::new(q.x + 54.0, q.y + 27.0, w - 80.0, 17.0), Fonte::Normal, 11.5, Lado::Esq, SUAVE);
        }
    }

    // ---------- Início ----------

    /// O que está valendo em cada página, em poucas palavras.
    fn resumo_da(&self, s: usize) -> String {
        let o = |op: Op, v: &[&str]| tr(v[self.cfg.op(op) as usize % v.len()]).to_string();
        match s {
            0 => o(Op::Barra, &["Sempre visível", "Aparece sozinha", "Oculta", "A do Windows"]),
            1 => tr(temas::NOMES[self.cfg.op(Op::Tema) as usize % temas::NOMES.len()]).into(),
            2 => f!("Tecla Windows: {}", "Win key: {}", o(Op::TeclaWin, &["Windows", "launcher"])),
            3 => o(Op::Movimento, &["Soltas", "Calmas", "Paradas"]),
            4 => format!("Alt + Tab: {}", tr(trocador::ESTILOS[self.cfg.op(Op::AltTab) as usize % trocador::ESTILOS.len()])),
            5 => f!("Cantos {}", "Corners: {}", o(Op::Cantos, &["redondos", "discretos", "retos"])),
            6 => if self.inicia { tr("Abre com o Windows").into() } else { tr("Não abre com o Windows").into() },
            7 => o(Op::Atalhos, &["Atalhos desligados", "Atalhos ligados"]),
            FORMATO => format!("{}, {}", o(Op::Formato, &["Cápsulas", "Unida", "Compacta", "Inteira"]), o(Op::Tamanho, &["mini", "pequena", "média", "grande", "enorme"])),
            9 => o(Op::Avisos, &[if self.cfg.ilha { "Na ilha" } else { "No cartão" }, "Só no painel", "Do Windows"]),
            PONTEIRO => match self.cfg.op(Op::Ponteiro) { 0 => tr("Do Windows").into(), 1 => tr("Claro").into(), 2 => tr("Escuro").into(), 3 => tr("Cor de destaque").into(), _ => tr("Colorido").into() },
            ILHA => if self.cfg.ilha { o(Op::IlhaLugar, &["Em cima", "Em cima", "Em cima", "Lado esquerdo", "Lado direito", "Embaixo"]) } else { tr("Desligada").into() },
            PETS => match (self.cfg.op(Op::Pets), self.cfg.pets.iter().map(|n| *n as u32).sum::<u32>()) { (0, _) => tr("Escondidos").into(), (_, 0) => tr("Nenhum na barra").into(), (_, 1) => tr("1 na barra").into(), (_, n) => f!("{n} na barra", "{n} on the bar") },
            _ => match self.cfg.widgets.len() { 0 => tr("Nenhum na barra").into(), 1 => tr("1 na barra").into(), n => f!("{n} na barra", "{n} on the bar") },
        }
    }
    fn pagina_inicio(&mut self, t: &Tela, x: f32, y: f32, w: f32) {
        self.cascata(t, 0);
        self.previa(t, R::new(x, y, w, 204.0));
        // Cinco cartões em cada uma das duas primeiras fileiras e quatro na última.
        for (i, s) in MENU[1..].iter().copied().enumerate() {
            let (n, col, lin) = if i < 10 { (5, i % 5, i / 5) } else { (4, i - 10, 2) };
            let l = (w - 8.0 * (n - 1) as f32) / n as f32;
            let r = R::new(x + (l + 8.0) * col as f32, y + 216.0 + 108.0 * lin as f32, l, 100.0);
            self.cascata(t, 1 + i);
            let e = self.botao(3, r, 18.0, CARTAO, LEVE, Acao::Secao(s));
            let h = self.suave(format!("c_h{s}"), if self.sobre(3, r) { 1.0 } else { 0.0 });
            let g = R::new(r.x + 13.0, r.y + 13.0 - 2.0 * h, 34.0, 34.0);
            t.caixa(g, 11.0, com_alfa(REALCE, 0.16 + 0.12 * h));
            t.icone(SECOES[s].0, g, 16.0 * e, REALCE);
            t.icone("\u{E76C}", R::new(r.x + r.w - 32.0 + 4.0 * h, r.y + 18.0, 20.0, 20.0), 10.0, com_alfa(SUAVE, 0.35 + 0.65 * h));
            t.texto(SECOES[s].1, R::new(r.x + 14.0, r.y + 54.0, r.w - 24.0, 19.0), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
            t.texto(&self.resumo_da(s), R::new(r.x + 14.0, r.y + 73.0, r.w - 24.0, 17.0), Fonte::Normal, 11.5, Lado::Esq, SUAVE);
        }
    }

    /// Uma tela em miniatura com a barra como ela está: formato, tamanho, cantos, tema e pets.
    fn previa(&mut self, t: &Tela, r: R) {
        t.recortar(r, 20.0);
        t.cru(true);
        match self.papel_img.clone() { Some(b) => t.imagem_redonda(&b, r, 0.0), None => t.fundir(r, cor(0x2B3A67, 1.0), cor(0x141826, 1.0)) }
        t.cru(false);
        let e = self.suave("c_tam".into(), self.cfg.escala_barra() * 1.06);
        let formato = self.cfg.op(Op::Formato);
        let (alto, fina) = (PILULA * e, formato == 3);
        let cima = self.suave("c_topo".into(), if self.no_topo() { 1.0 } else { 0.0 });
        let y = r.y + (r.h - alto - 12.0) * (1.0 - cima) + 12.0 * cima + if fina { 12.0 * (1.0 - 2.0 * cima) } else { 0.0 };
        let canto = self.suave("c_canto".into(), if fina { 0.0 } else { alto / 2.0 * [1.0, 0.5, 0.16][self.cfg.op(Op::BarraCantos) as usize % 3] });
        let passo = [31.0, 34.0, 41.0][self.cfg.op(Op::Espaco) as usize % 3] * e;
        let grupos: Vec<_> = self.grupos.iter().filter(|g| !g.oculto && g.membros.is_empty()).take(5).map(|g| (g.chave.clone(), g.abrir.clone())).collect();
        let (hora, data) = relogio();
        let compacta = formato == 2;
        let l_hora = t.medir(&hora, Fonte::Forte, 13.0 * e, 90.0).0;
        let l_data = if compacta { 0.0 } else { t.medir(&data, Fonte::Normal, 12.0 * e, 90.0).0 + 8.0 * e };
        let cfg = self.cfg.clone();
        let mostra = |o: Op| cfg.op(o) == 1;
        let larguras = [passo * (grupos.len() + 1) as f32 + 10.0 * e, if mostra(Op::MostraMusica) { if compacta { alto } else { 128.0 * e } } else { 0.0 }, if mostra(Op::MostraEstado) { 74.0 * e } else { 0.0 }, if mostra(Op::MostraRelogio) { l_hora + l_data + 26.0 * e } else { 0.0 }];
        let mut v = [0.0; 4];
        for (i, l) in larguras.into_iter().enumerate() { v[i] = self.suave(format!("c_l{i}"), l); }
        let vao = VAO * e;
        let total = v.iter().filter(|l| **l > 2.0).map(|l| l + vao).sum::<f32>() - vao;
        let x0 = self.suave("c_x".into(), if self.cfg.op(Op::Lado) == 1 { 12.0 } else { (r.w - total) / 2.0 }) + r.x;
        let p = t.tema_atual();
        let fundo = com_alfa(p.painel, self.cfg.fundo()[3].max(0.42));
        let peca = |q: R, c: f32| { t.cru(true); t.caixa(q, c, fundo); t.cru(false); };
        let some = self.suave("c_oculta".into(), if self.cfg.op(Op::Barra) >= 2 { 1.0 } else { 0.0 });
        if self.lateral() > 0 && some < 1.0 {
            // Em pé: os aplicativos, o estado e o relógio, um embaixo do outro.
            let partes = [passo * (grupos.len() + 1) as f32 + 8.0 * e, if mostra(Op::MostraEstado) { 56.0 * e } else { 0.0 }, if mostra(Op::MostraRelogio) { 40.0 * e } else { 0.0 }];
            // A tela em miniatura é baixa: a barra encolhe para caber inteira.
            let k = ((r.h - 16.0) / (partes.iter().sum::<f32>() + vao * 2.0)).min(1.0);
            let (larg, total) = (alto * k, partes.iter().filter(|p| **p > 0.0).map(|p| (p + vao) * k).sum::<f32>() - vao * k);
            let x = if self.lateral() == 1 { r.x + if fina { 0.0 } else { 10.0 } } else { r.x + r.w - larg - if fina { 0.0 } else { 10.0 } };
            let mut y = if self.cfg.op(Op::Lado) == 1 { r.y + 8.0 } else { r.y + (r.h - total) / 2.0 };
            let (cx, f) = (x + larg / 2.0, e * k);
            if fina { peca(R::new(x, r.y, larg, r.h), 0.0); } else if formato != 0 { peca(R::new(x, y, larg, total), canto * k); }
            for (i, h) in partes.into_iter().enumerate().filter(|p| p.1 > 0.0) {
                let h = h * k;
                if formato == 0 { peca(R::new(x, y, larg, h), canto * k); }
                match i {
                    0 => {
                        let m = y + 4.0 * f + passo * k / 2.0;
                        for (dx, dy) in [(-1.0, -1.0), (0.12, -1.0), (-1.0, 0.12), (0.12, 0.12)] { t.caixa(R::new(cx + dx * 8.0 * f, m + dy * 8.0 * f, 7.0 * f, 7.0 * f), 1.2, REALCE); }
                        for (n, (chave, abrir)) in grupos.iter().enumerate() {
                            let l = 21.0 * f;
                            let c = R::new(cx - l / 2.0, m + passo * k * (n + 1) as f32 - l / 2.0, l, l);
                            match self.icone(chave, abrir) { Some(b) => t.icone_app(&b, c), None => t.caixa(c, 6.0, cor(0xFFFFFF, 0.25)) }
                        }
                    }
                    1 => for (n, g) in ["\u{E701}", "\u{E995}"].into_iter().enumerate() { t.icone(g, R::new(x, y + h * n as f32 / 2.0, larg, h / 2.0), 14.0 * f, BRANCO); },
                    _ => for (n, s) in hora.split(':').take(2).enumerate() { t.texto(s, R::new(x, y + h * (0.06 + 0.42 * n as f32), larg, h * 0.46), Fonte::Forte, 13.0 * f, Lado::Centro, BRANCO); },
                }
                y += h + vao * k;
            }
        } else if some < 1.0 {
            if fina { peca(R::new(r.x, y, r.w, alto), 0.0); } else if formato != 0 { peca(R::new(x0, y, total, alto), canto); }
            let (mut x, cy) = (x0, y + alto / 2.0);
            for (i, l) in v.into_iter().enumerate() {
                if l <= 2.0 { continue; }
                let q = R::new(x, y, l, alto);
                if formato == 0 { peca(q, canto); }
                t.recortar(q, 0.0);
                match i {
                    0 => {
                        let m = x + 5.0 * e + passo / 2.0;
                        for (dx, dy) in [(-1.0, -1.0), (0.12, -1.0), (-1.0, 0.12), (0.12, 0.12)] { t.caixa(R::new(m + dx * 8.0 * e, cy + dy * 8.0 * e, 7.0 * e, 7.0 * e), 1.5, REALCE); }
                        for (k, (chave, abrir)) in grupos.iter().enumerate() {
                            let l = 21.0 * e;
                            let c = R::new(m + passo * (k + 1) as f32 - l / 2.0, cy - l / 2.0, l, l);
                            match self.icone(chave, abrir) { Some(b) => t.icone_app(&b, c), None => t.caixa(c, 6.0, cor(0xFFFFFF, 0.25)) }
                        }
                    }
                    1 => {
                        let c = R::new(x + 6.0 * e, cy - 13.0 * e, 26.0 * e, 26.0 * e);
                        t.caixa(c, c.w / 2.0, self.m.cor);
                        t.icone("\u{E8D6}", c, 12.0 * e, cor(0x0B0B0C, 0.75));
                        if !compacta { t.texto(if self.m.ativa { &self.m.titulo } else { "Música" }, R::new(x + 40.0 * e, y, l - 50.0 * e, alto), Fonte::Forte, 12.0 * e, Lado::Esq, BRANCO); }
                    }
                    2 => for (k, g) in ["\u{E701}", "\u{E995}"].into_iter().enumerate() { t.icone(g, R::new(x + (9.0 + 28.0 * k as f32) * e, y, 28.0 * e, alto), 14.0 * e, BRANCO); },
                    _ => {
                        t.texto(&hora, R::new(x + 13.0 * e, y, l_hora + 2.0, alto), Fonte::Forte, 13.0 * e, Lado::Esq, BRANCO);
                        if !compacta { t.texto(&data, R::new(x + 21.0 * e + l_hora, y, l_data + 2.0, alto), Fonte::Normal, 12.0 * e, Lado::Esq, SUAVE); }
                    }
                }
                t.soltar();
                x += l + vao;
            }
        }
        if some > 0.0 { t.icone("\u{ED1A}", R::new(r.x, r.y, r.w, r.h), 26.0, com_alfa(BRANCO, 0.8 * some)); }
        // Os pets escolhidos passeiam em cima da barra em miniatura.
        if self.cfg.op(Op::Pets) == 1 {
            let dentro = self.cfg.op(Op::PetLugar) == 1;
            let chao = if dentro { y + alto } else if cima > 0.5 || some > 0.5 { r.y + r.h - 4.0 } else { y };
            let lado = [36.0, 48.0, 60.0, 72.0][self.cfg.op(Op::PetTam) as usize & 3];
            let s = self.inicio.elapsed().as_secs_f32();
            let (a, b) = if cima > 0.5 || some > 0.5 { (r.x + 40.0, r.x + r.w - 40.0) } else { (x0 + 24.0, x0 + total - 24.0) };
            let vivos: Vec<usize> = (0..pets::QUANTOS).flat_map(|e| std::iter::repeat_n(e, self.cfg.pets[e] as usize)).collect();
            let anda = self.cfg.op(Op::PetVel) > 0;
            for (k, e) in vivos.iter().enumerate() {
                // Vai e volta, cada um começando de um ponto.
                let largo = (b - a).max(1.0);
                let onde = (k as f32 + 0.5) / vivos.len() as f32 * largo + if anda { s * (14.0 + 5.0 * (*e as f32)) } else { 0.0 };
                let v = onde % (2.0 * largo);
                let (px, direita) = if v < largo { (a + v, true) } else { (a + 2.0 * largo - v, false) };
                self.desenhar_pet(t, *e, anda as usize, px, chao, lado, direita);
            }
        }
        t.soltar();
        t.contorno(r, 20.0, 1.0, cor(0xFFFFFF, 0.12));
    }

    // ---------- Pets ----------

    fn pagina_pets(&mut self, t: &Tela, x: f32, y: f32, w: f32) {
        let l = (w - 32.0) / pets::QUANTOS as f32;
        for (e, p) in pets::todos().iter().enumerate() {
            let r = R::new(x + (l + 8.0) * e as f32, y, l, 178.0);
            self.cascata(t, e);
            let n = self.cfg.pets[e];
            let v = self.suave(format!("c_pet{e}"), if n > 0 { 1.0 } else { 0.0 });
            // O cartão pede o gesto; os botões de quantidade ficam por cima dele.
            self.botao(3, r, 18.0, CARTAO, NADA, Acao::PetGesto(e));
            t.caixa(r, 18.0, com_alfa(REALCE, 0.18 * v));
            let sobre = self.sobre(3, r);
            t.caixa(R::new(r.x + r.w / 2.0 - 26.0, r.y + 87.0, 52.0, 6.0), 3.0, cor(0, 0.22));
            self.desenhar_pet(t, e, if sobre { 2 } else { 0 }, r.x + r.w / 2.0, r.y + 91.0, 72.0, true);
            t.texto(p.nome, R::new(r.x, r.y + 99.0, r.w, 18.0), Fonte::Forte, 13.0, Lado::Centro, BRANCO);
            t.texto(p.tipo, R::new(r.x + 4.0, r.y + 117.0, r.w - 8.0, 16.0), Fonte::Normal, 10.5, Lado::Centro, SUAVE);
            let q = R::new(r.x + r.w / 2.0 - 48.0, r.y + 140.0, 96.0, 28.0);
            t.caixa(q, 14.0, cor(0xFFFFFF, 0.09));
            for (d, g, bx) in [(-1, "\u{E738}", q.x), (1, "\u{E710}", q.x + q.w - 28.0)] {
                let b = R::new(bx, q.y, 28.0, 28.0);
                let pode = if d < 0 { n > 0 } else { true };
                let e2 = self.botao(3, b, 14.0, if d > 0 { REALCE } else { NADA }, LEVE, Acao::PetMuda(e, d));
                t.icone(g, b, 11.0 * e2, if d > 0 { ESCURO } else { com_alfa(BRANCO, if pode { 1.0 } else { 0.3 }) });
            }
            t.texto(&n.to_string(), q, Fonte::Forte, 13.5, Lado::Centro, BRANCO);
        }
        t.deslocar(self.lanc.base);
        let mut y = y + 188.0;
        self.cfg_cartao(t, x, y, 6);
        let y = &mut y;
        let total: u32 = self.cfg.pets.iter().map(|n| *n as u32).sum();
        let s = f!("{total} de {} na barra", "{total} of {} on the bar", pets::MAX);
        self.cfg_mostra(t, y, x, "Mostrar os pets", &s, Op::Pets);
        self.cfg_op(t, y, x, "Tamanho dos pets", "", Op::PetTam, &["Pequenos", "Médios", "Grandes", "Enormes"]);
        self.cfg_op(t, y, x, "Passeio", "Parados, eles só brincam no lugar", Op::PetVel, &["Parados", "Calmo", "Normal", "Agitado"]);
        self.cfg_op(t, y, x, "Gestos", "De quanto em quanto tempo brincam", Op::PetGesto, &["Raros", "Normais", "Muitos"]);
        self.cfg_op(t, y, x, "Onde ficam", "", Op::PetLugar, &["Em cima da barra", "Dentro da barra"]);
        self.cfg_mostra(t, y, x, "Mexer com o mouse", "Clique, arraste ou use o botão direito", Op::PetMouse);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    /// Todo ajuste desenhado está na busca, e a busca não aponta para o que não existe.
    #[test]
    fn busca_conhece_todos_os_ajustes() {
        let fonte = concat!(include_str!("lancador.rs"), include_str!("central.rs"));
        let mut nomes = vec![];
        for l in fonte.lines().map(str::trim).filter(|l| l.starts_with("self.cfg_") || l.starts_with("let r = self.cfg_linha(")) {
            if let Some(n) = l.split_once('"').and_then(|(_, r)| r.split_once('"')) { if !n.0.starts_with("Versão") && !n.0.is_empty() { nomes.push(n.0); } }
        }
        assert!(nomes.len() > 50, "{}", nomes.len());
        for n in &nomes { assert!(AJUSTES.iter().any(|a| a.0 == *n), "falta na busca: {n}"); }
        for a in AJUSTES { assert!(nomes.contains(&a.0), "não existe: {}", a.0); assert_eq!(a.1, crate::apps::simples(a.1), "{}", a.0); }
    }
    #[test]
    fn paginas_e_passagem() {
        assert_eq!(MENU.len(), SECOES.len());
        assert!((0..SECOES.len()).all(|s| MENU.contains(&s)));
        let mut p = Passagem::default();
        p.ir(3, (0.0, 1.0), false);
        assert!(p.de.is_none()); // ao abrir não há de onde vir
        p.ir(4, (0.0, 1.0), false);
        assert_eq!((p.de, p.nova(0.0), p.velha(0.0)), (Some(3), ((0.0, ANDA), 0.0), ((0.0, 0.0), 1.0)));
        assert_eq!((p.nova(ENTRA), p.velha(SAI).1), (((0.0, 0.0), 1.0), 0.0));
        p.ir(5, (0.0, -1.0), false);
        assert_eq!((p.de, p.velha(0.0)), (Some(4), ((0.0, 0.0), 1.0))); // no meio do caminho, a foto já mostra onde ela estava
        p.ir(6, (0.0, 1.0), true);
        assert!(p.de.is_none());
    }
}

/// O ícone da central na barra: um prisma claro sobre um degradê.
pub fn icone_central() -> Imagem {
    const N: usize = 64;
    let mut px = Vec::with_capacity(N * N * 4);
    for y in 0..N { for x in 0..N {
        let (mut cobre, mut luz) = (0.0f32, 0.0f32);
        for k in 0..4 {
            let (a, b) = (x as f32 + 0.25 + 0.5 * (k % 2) as f32, y as f32 + 0.25 + 0.5 * (k / 2) as f32);
            // Quadrado de cantos redondos.
            let (dx, dy) = (((a - 32.0).abs() - 14.0).max(0.0), ((b - 32.0).abs() - 14.0).max(0.0));
            if dx.hypot(dy) <= 15.0 { cobre += 0.25; }
            // Triângulo no meio, com um lado mais aceso que o outro.
            let meia = (b - 17.0) * 0.60;
            if (17.0..=45.0).contains(&b) && (a - 32.0).abs() <= meia { luz += if a < 32.0 { 0.25 } else { 0.17 }; }
        }
        let f = (x + y) as f32 / (2 * N) as f32;
        let base = [235.0 - 40.0 * f, 110.0 - 40.0 * f, 90.0 + 90.0 * f];
        for c in base { px.push(((c + (255.0 - c) * luz) * cobre) as u8); }
        px.push((255.0 * cobre) as u8);
    } }
    Imagem { w: N as u32, h: N as u32, px }
}
