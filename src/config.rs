//! Preferências salvas em `prisma.cfg`, ao lado do programa, e o início com o Windows.
use crate::desenho::{Cor, cor};
use crate::pets::{self, QUANTOS};
use crate::temas::{self, Corpo, NOMES, corpo};
use std::path::PathBuf;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows::core::{HSTRING, Interface, Result};

/// Opções de escolha: nome no arquivo, valor padrão e quantidade de escolhas.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op {
    Barra, Lado, Tamanho, MostraBusca, MostraMusica, MostraEstado, MostraRelogio, Tema, Realce,
    Iniciar, TeclaWin, LancLugar, Energia, Animacao, Minimizar, Maximizar, Fechar, Velocidade, AltTab, TabMinimizadas,
    BarraLugar, Atalhos, Retomar, Downloads, VolumeApp, Codigos, Letras, Ponteiro, Rapido, PainelMusica, FundoPainel, Disposicao, Arquivos, Movimento, Arrastar,
    Contorno, Cantos, Acabamento, Atualizar, Avisos, Pesquisa, Aplicativos,
    Formato, Espaco, BarraCantos, Video,
    Previas, Pilha, IlhaForma, Copias,
    Pets, PetTam, PetVel, PetGesto, PetLugar, PetMouse, Onda,
    BarraAnima, MusicaMouse, IlhaLugar, IlhaEstilo, IlhaRepouso,
    PonteiroForma, PonteiroTam, Soltar, Menus, Olhada, WidCompacta, LancAnima, Idioma, CapaHd,
    Selos, TravaAviso, BarraCheia, PilhaGira, Reflexo,
}
const OPS: [(&str, u8, u8); 76] = [
    ("barra", 0, 4), ("lado", 0, 2), ("tamanho_barra", 2, 5), ("mostra_busca", 1, 2), ("mostra_musica", 1, 2), ("mostra_estado", 1, 2), ("mostra_relogio", 1, 2),
    ("tema", 0, NOMES.len() as u8), ("realce", 0, 19), ("iniciar", 0, 2), ("tecla_windows", 1, 2), ("launcher_lugar", 0, 6), ("energia", 1, 2),
    ("animacao", 0, 3), ("minimizar", 0, 4), ("maximizar", 0, 2), ("fechar", 0, 4), ("velocidade", 1, 3), ("alt_tab", 0, 9), ("tab_minimizadas", 1, 2),
    ("barra_lugar", 0, 4), ("atalhos", 1, 2), ("retomar", 1, 2), ("mostra_downloads", 1, 2), ("volume_app", 1, 2), ("codigos", 1, 2), ("letras", 0, 2), ("ponteiro", 0, 12),
    ("painel_rapido", 0, 3), ("painel_musica", 0, 3), ("fundo_painel", 0, 3), ("disposicao", 0, 4), ("busca_arquivos", 1, 2), ("movimento", 0, 3), ("arrastar", 1, 2),
    ("contorno", 0, 3), ("cantos", 0, 3), ("acabamento", 0, 5), ("atualizar", 0, 3), ("notificacoes", 0, 3), ("pesquisa", 0, 2), ("aplicativos", 0, 2),
    ("formato", 0, 4), ("espaco_icones", 1, 3), ("cantos_barra", 0, 3), ("video", 1, 2),
    ("previas", 1, 2), ("pilha_avisos", 1, 2), ("forma_ilha", 0, 3), ("copias", 0, 2),
    ("mostra_pets", 1, 2), ("tamanho_pets", 1, 4), ("passeio_pets", 2, 4), ("gestos_pets", 1, 3), ("lugar_pets", 0, 2), ("mouse_pets", 1, 2), ("onda", 2, 4),
    ("anima_barra", 0, 4), ("musica_mouse", 1, 2), ("lugar_ilha", 0, 6), ("estilo_ilha", 0, 4), ("repouso_ilha", 0, 3),
    ("forma_ponteiro", 0, 4), ("tamanho_ponteiro", 0, 4), ("soltar_arquivos", 1, 2), ("menus_topo", 0, 2), ("olhada", 1, 2), ("widgets_compacta", 1, 3), ("abertura_launcher", 0, 6), ("idioma", 0, 3), ("capa_hd", 1, 2),
    ("selos", 1, 3), ("aviso_caps", 1, 2), ("barra_cheia", 0, 2), ("pilha_gira", 1, 2), ("reflexo", 1, 2),
];
/// O que vai no código para compartilhar: só a aparência, nada sobre você nem sobre o PC.
const VISUAL: [&str; 26] = ["reflexo", "selos", "barra_cheia", "widgets_compacta", "abertura_launcher", "tema", "realce", "ponteiro", "forma_ponteiro", "tamanho_ponteiro", "tamanho_barra", "formato", "espaco_icones", "cantos_barra", "anima_barra", "onda", "contorno", "cantos", "acabamento", "fundo_painel", "painel_rapido", "painel_musica", "movimento", "forma_ilha", "estilo_ilha", "repouso_ilha"];
const CODIGO: &str = "prisma-1:";
/// Partes da barra que mudam de lugar, com o nome no arquivo.
pub const PARTES: [&str; 8] = ["apps", "musica", "widgets", "downloads", "estado", "relogio", "versao", "avisos"];
/// As notificações ficam antes do estado do PC.
const ORDEM: [usize; PARTES.len()] = [0, 1, 2, 3, 7, 4, 5, 6];

#[derive(Clone, PartialEq, Debug)]
pub struct Config {
    /// Os três ajustes vão de 0 a 1.
    pub transparencia: f32,
    pub desfoque: f32,
    pub tamanho_ilha: f32,
    /// Em que ponto da borda a ilha fica, de 0 a 1: em cima, embaixo, na esquerda e na direita.
    pub ponto_ilha: [f32; 4],
    /// Cor de destaque livre: a posição no arco-íris.
    pub matiz: f32,
    pub ilha: bool,
    /// Widgets na barra, na ordem em que aparecem.
    pub widgets: Vec<&'static str>,
    /// Os que dividem o lugar com o widget anterior, em uma pilha.
    pub juntos: Vec<&'static str>,
    /// Ordem das partes da barra, pelos índices de `PARTES`.
    pub ordem: [usize; PARTES.len()],
    /// Quantos de cada pet passeiam na barra.
    pub pets: [u8; QUANTOS],
    ops: [u8; OPS.len()],
}
impl Default for Config {
    fn default() -> Self { Config { transparencia: 0.5, desfoque: 0.35, tamanho_ilha: 0.4, ponto_ilha: [0.5; 4], matiz: 0.72, ilha: true, widgets: crate::widgets::PADRAO.to_vec(), juntos: vec![], ordem: ORDEM, pets: [1, 0, 0, 0, 0], ops: OPS.map(|o| o.1) } }
}

/// "kiko:2,mochi:1"; o que passar do limite da barra fica de fora.
fn ler_pets(s: &str) -> [u8; QUANTOS] {
    let (mut v, mut resta) = ([0; QUANTOS], pets::MAX);
    for (id, n) in s.split(',').filter_map(|p| p.split_once(':')) {
        if let (Some(i), Ok(n)) = (pets::todos().iter().position(|p| p.id == id.trim()), n.trim().parse::<u8>()) { let n = n.min(resta); resta -= n; v[i] += n; }
    }
    v
}
fn gravar_pets(v: &[u8; QUANTOS]) -> String { pets::todos().iter().zip(v).filter(|(_, n)| **n > 0).map(|(p, n)| format!("{}:{n}", p.id)).collect::<Vec<_>>().join(",") }

fn arquivo() -> Option<PathBuf> {
    if crate::loja::empacotado() { return crate::loja::dado("prisma.cfg"); }
    Some(std::env::current_exe().ok()?.with_extension("cfg"))
}

impl Config {
    pub fn ler() -> Config { arquivo().map_or_else(Config::default, |a| Config::ler_de(&a)) }
    pub fn ler_de(a: &std::path::Path) -> Config {
        let mut c = Config::default();
        let texto = std::fs::read_to_string(a).unwrap_or_default();
        for (k, v) in texto.lines().filter_map(|l| l.split_once('=')) {
            let v = v.trim();
            let n = v.parse::<f32>().ok().filter(|n| n.is_finite()).map(|n| n.clamp(0.0, 1.0));
            match (k.trim(), n) {
                ("transparencia", Some(n)) => c.transparencia = n,
                ("desfoque", Some(n)) => c.desfoque = n,
                ("tamanho_ilha", Some(n)) => c.tamanho_ilha = n,
                ("ponto_ilha", _) => for (p, n) in c.ponto_ilha.iter_mut().zip(v.split(',')) { if let Some(n) = n.trim().parse::<f32>().ok().filter(|n| n.is_finite()) { *p = n.clamp(0.0, 1.0); } },
                ("matiz", Some(n)) => c.matiz = n,
                ("ilha", _) => c.ilha = v != "nao",
                ("ordem", _) => {
                    // Uma parte nova ou esquecida entra no fim.
                    let mut o: Vec<usize> = v.split(',').filter_map(|n| PARTES.iter().position(|p| *p == n.trim())).collect();
                    if !o.contains(&7) && let Some(i) = o.iter().position(|p| *p == 4) { o.insert(i, 7); }
                    o.extend(ORDEM);
                    let mut u: Vec<usize> = vec![];
                    for i in o { if !u.contains(&i) { u.push(i); } }
                    if let Ok(x) = u.try_into() { c.ordem = x; }
                }
                ("widgets", _) => {
                    c.widgets.clear();
                    for id in v.split(',').filter_map(crate::widgets::existe) { if !c.widgets.contains(&id) { c.widgets.push(id); } }
                }
                ("pilhas", _) => c.juntos = v.split(',').filter_map(crate::widgets::existe).collect(),
                ("pets", _) => c.pets = ler_pets(v),
                // Até a 0.5.1 eram três tamanhos, sem o menor e o maior de hoje.
                ("tamanho", _) => if let Ok(n) = v.parse::<u8>() { c.mudar(Op::Tamanho, n.min(2) + 1); },
                (k, _) => if let (Some(i), Ok(n)) = (OPS.iter().position(|o| o.0 == k), v.parse::<u8>()) && n < OPS[i].2 { c.ops[i] = n; },
            }
        }
        c.juntos.retain(|id| c.widgets.contains(id));
        c.cantos_da_ilha();
        c
    }
    /// Até a 0.10 os cantos do topo eram lugares à parte; hoje são pontos da borda de cima.
    fn cantos_da_ilha(&mut self) {
        if let l @ (1 | 2) = self.op(Op::IlhaLugar) { self.ponto_ilha[0] = (l - 1) as f32; self.mudar(Op::IlhaLugar, 0); }
    }
    /// Qual dos `ponto_ilha` vale para o lugar: 0 em cima, 3 na esquerda, 4 na direita e 5 embaixo.
    pub fn lado_ilha(lugar: u8) -> usize { match lugar { 5 => 1, 3 => 2, 4 => 3, _ => 0 } }
    pub fn salvar(&self) { if let Some(a) = arquivo() { let _ = std::fs::write(a, self.texto()); } }
    pub fn salvar_em(&self, a: &std::path::Path) -> std::io::Result<()> { std::fs::write(a, self.texto()) }
    fn texto(&self) -> String {
        let mut s = format!("transparencia={:.3}\ndesfoque={:.3}\ntamanho_ilha={:.3}\nponto_ilha={}\nmatiz={:.3}\nilha={}\nwidgets={}\npilhas={}\nordem={}\npets={}\n",
            self.transparencia, self.desfoque, self.tamanho_ilha, self.ponto_ilha.map(|p| format!("{p:.4}")).join(","), self.matiz, if self.ilha { "sim" } else { "nao" }, self.widgets.join(","), self.juntos.join(","), self.ordem.map(|i| PARTES[i]).join(","), gravar_pets(&self.pets));
        for (o, v) in OPS.iter().zip(self.ops) { s += &format!("{}={v}\n", o.0); }
        s
    }
    pub fn codigo(&self) -> String {
        let v: Vec<String> = OPS.iter().zip(self.ops).filter(|(o, _)| VISUAL.contains(&o.0)).map(|(o, v)| format!("{}={v}", o.0)).collect();
        format!("{CODIGO}{},transparencia={:.2},desfoque={:.2},matiz={:.2}", v.join(","), self.transparencia, self.desfoque, self.matiz)
    }
    /// Usa um código recebido. O que não for de aparência ou estiver fora do limite é ignorado; devolve se valeu algo.
    pub fn usar_codigo(&mut self, s: &str) -> bool {
        let Some(s) = s.trim().strip_prefix(CODIGO) else { return false };
        let mut valeu = false;
        for (k, v) in s.split(',').take(60).filter_map(|p| p.trim().split_once('=')) {
            let n = v.parse::<f32>().ok().filter(|n| n.is_finite()).map(|n| n.clamp(0.0, 1.0));
            valeu |= match (k, n) {
                ("transparencia", Some(n)) => { self.transparencia = n; true }
                ("desfoque", Some(n)) => { self.desfoque = n; true }
                ("matiz", Some(n)) => { self.matiz = n; true }
                _ if VISUAL.contains(&k) => if let (Some(i), Ok(n)) = (OPS.iter().position(|o| o.0 == k), v.parse::<u8>()) && n < OPS[i].2 { self.ops[i] = n; true } else { false },
                _ => false,
            };
        }
        self.cantos_da_ilha();
        valeu
    }
    pub fn op(&self, o: Op) -> u8 { self.ops[o as usize] }
    pub fn mudar(&mut self, o: Op, v: u8) { self.ops[o as usize] = v.min(OPS[o as usize].2 - 1); }
    pub fn escala_barra(&self) -> f32 { [0.74, 0.86, 1.0, 1.16, 1.34][self.op(Op::Tamanho) as usize % 5] }
    /// Película escura da barra; os painéis usam uma mais fechada, para leitura.
    pub fn fundo(&self) -> Cor {
        let t = self.transparencia;
        cor(0x0B0B0C, match corpo(self.op(Op::Tema)) { Corpo::Prisma => 0.72 * (1.0 - t), Corpo::Cheio => 0.97 - 0.5 * t, Corpo::Vidro => 0.34 - 0.2 * t })
    }
    pub fn pelicula(&self) -> Cor {
        let t = self.transparencia;
        cor(0x0B0B0C, match corpo(self.op(Op::Tema)) { Corpo::Prisma => 0.26 + 0.52 * (1.0 - t), Corpo::Cheio => 0.98 - 0.42 * t, Corpo::Vidro => 0.50 - 0.2 * t })
    }
    pub fn raio(&self) -> usize {
        let r = 1 + (self.desfoque * 6.0).round() as usize;
        // Os temas de vidro deixam ver muito do fundo: sem desfoque não daria para ler o texto.
        if corpo(self.op(Op::Tema)) == Corpo::Vidro { r.max(5) } else { r }
    }
    /// A cor de destaque escolhida e a do texto em cima dela; `None` quando vale a do tema.
    pub fn realce(&self, painel: Cor) -> Option<(Cor, Cor)> {
        let c = match self.op(Op::Realce) {
            17 => temas::legivel(temas::cor_do_windows()?, painel),
            18 => temas::legivel(temas::hsl(self.matiz, 0.85, 0.66), painel),
            // Um destaque quase da cor do fundo (branco no tema claro) sumiria.
            i => { let c = cor(*temas::CORES.iter().find(|c| c.0 == i).map(|c| &c.1)?, 1.0); if temas::contraste(c, painel) < 1.6 { temas::legivel(c, painel) } else { c } }
        };
        Some((c, temas::tinta_sobre(c)))
    }
    pub fn escala_ilha(&self) -> f32 { 0.8 + 0.5 * self.tamanho_ilha }
}

// ---------- Abrir com o Windows: um atalho na pasta Inicializar ----------

pub fn atalho() -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join(r"Microsoft\Windows\Start Menu\Programs\Startup\Prisma.lnk")
}
pub fn inicia_com_windows() -> bool { if crate::loja::empacotado() { crate::loja::inicia() } else { atalho().exists() } }
/// Cria um atalho para o programa.
pub fn criar_atalho(exe: &std::path::Path, em: &std::path::Path, args: &str) -> Result<()> {
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(&HSTRING::from(exe.as_os_str()))?;
        if !args.is_empty() { l.SetArguments(&HSTRING::from(args))?; }
        if let Some(p) = exe.parent() { l.SetWorkingDirectory(&HSTRING::from(p.as_os_str()))?; }
        l.cast::<IPersistFile>()?.Save(&HSTRING::from(em.as_os_str()), true)
    }
}

pub fn alternar_inicio() -> Result<()> {
    if crate::loja::empacotado() { crate::loja::iniciar_com_windows(!crate::loja::inicia()); return Ok(()); }
    let a = atalho();
    if a.exists() {
        let _ = std::fs::remove_file(a);
        crate::inicio::tirar_tarefa(None);
        return Ok(());
    }
    let Ok(exe) = std::env::current_exe() else { return Ok(()) };
    crate::inicio::ligar(&exe)
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn pets_no_arquivo() {
        assert_eq!(ler_pets("kiko:2, puff:1,lobo:3,byte:x"), [2, 0, 0, 0, 1]);
        assert_eq!(gravar_pets(&[2, 0, 0, 0, 1]), "kiko:2,puff:1");
        assert_eq!(ler_pets("mochi:200,kiko:4"), [0, 0, 0, pets::MAX, 0]);
        assert_eq!(ler_pets(&gravar_pets(&[0; QUANTOS])), [0; QUANTOS]);
    }
}

#[cfg(test)]
mod testes_pilhas {
    use super::*;
    #[test]
    fn ponto_da_ilha() {
        let a = std::env::temp_dir().join(format!("prisma-ponto-{}.cfg", std::process::id()));
        let mut c = Config::default();
        (c.ponto_ilha, c.ops[Op::IlhaLugar as usize]) = ([0.25, 0.5, 1.0, 0.0], 4);
        c.salvar_em(&a).unwrap();
        assert_eq!(Config::ler_de(&a), c);
        // Os cantos do topo de antes continuam onde estavam.
        for (velho, p) in [(0, 0.5), (1, 0.0), (2, 1.0)] {
            std::fs::write(&a, format!("lugar_ilha={velho}\n")).unwrap();
            let c = Config::ler_de(&a);
            assert_eq!((c.op(Op::IlhaLugar), c.ponto_ilha), (0, [p, 0.5, 0.5, 0.5]));
        }
        std::fs::write(&a, "ponto_ilha=NaN,7,-3\n").unwrap();
        assert_eq!(Config::ler_de(&a).ponto_ilha, [0.5, 1.0, 0.0, 0.5]);
        let _ = std::fs::remove_file(&a);
    }
    #[test]
    fn pilhas_no_arquivo() {
        let a = std::env::temp_dir().join(format!("prisma-pilhas-{}.cfg", std::process::id()));
        let mut c = Config::default();
        (c.widgets, c.juntos) = (vec!["central", "clima", "cpu", "ram"], vec!["cpu", "ram"]);
        c.salvar_em(&a).unwrap();
        assert_eq!(Config::ler_de(&a), c);
        // O que não está na barra não entra em pilha, e um arquivo antigo não tem nenhuma.
        std::fs::write(&a, "widgets=clima,cpu\npilhas=cpu,ouro,inventado\n").unwrap();
        assert_eq!(Config::ler_de(&a).juntos, ["cpu"]);
        std::fs::write(&a, "widgets=clima,cpu\n").unwrap();
        assert!(Config::ler_de(&a).juntos.is_empty());
        let _ = std::fs::remove_file(&a);
    }
}

#[cfg(test)]
mod testes_codigo {
    use super::*;
    #[test]
    fn codigo_do_visual() {
        let mut a = Config::default();
        for (o, v) in [(Op::Tema, 43), (Op::Realce, 18), (Op::Formato, 2), (Op::Menus, 1)] { a.mudar(o, v); }
        a.matiz = 0.25;
        let mut b = Config::default();
        assert!(b.usar_codigo(&format!(" {}\r\n", a.codigo())));
        assert_eq!((b.op(Op::Tema), b.op(Op::Realce), b.op(Op::Formato), b.op(Op::Menus), b.matiz), (43, 18, 2, 0, 0.25));
        let c = b.clone();
        for s in ["", "tema=3", "prisma-1:", "prisma-1:tema=250,realce=x", "prisma-1:barra=2,ilha=nao,tecla_windows=1", "prisma-1:matiz=NaN"] { assert!(!b.usar_codigo(s), "{s}"); }
        assert_eq!(b, c);
        for v in VISUAL { assert!(OPS.iter().any(|o| o.0 == v), "{v}"); }
    }
}
