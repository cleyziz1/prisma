//! Preferências salvas em `prisma.cfg`, ao lado do programa, e o início com o Windows.
use crate::desenho::{Cor, cor};
use crate::pets::{self, QUANTOS};
use crate::temas::{Corpo, NOMES, corpo};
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
}
const OPS: [(&str, u8, u8); 62] = [
    ("barra", 0, 4), ("lado", 0, 2), ("tamanho_barra", 2, 5), ("mostra_busca", 1, 2), ("mostra_musica", 1, 2), ("mostra_estado", 1, 2), ("mostra_relogio", 1, 2),
    ("tema", 0, NOMES.len() as u8), ("realce", 0, 9), ("iniciar", 0, 2), ("tecla_windows", 1, 2), ("launcher_lugar", 0, 2), ("energia", 1, 2),
    ("animacao", 0, 3), ("minimizar", 0, 3), ("maximizar", 0, 2), ("fechar", 0, 4), ("velocidade", 1, 3), ("alt_tab", 0, 9), ("tab_minimizadas", 1, 2),
    ("barra_lugar", 0, 2), ("atalhos", 1, 2), ("retomar", 1, 2), ("mostra_downloads", 1, 2), ("volume_app", 1, 2), ("codigos", 1, 2), ("letras", 0, 2), ("ponteiro", 0, 4),
    ("painel_rapido", 0, 3), ("painel_musica", 0, 3), ("fundo_painel", 0, 3), ("disposicao", 0, 4), ("busca_arquivos", 1, 2), ("movimento", 0, 3), ("arrastar", 1, 2),
    ("contorno", 0, 3), ("cantos", 0, 3), ("acabamento", 0, 4), ("atualizar", 0, 3), ("notificacoes", 0, 3), ("pesquisa", 0, 2), ("aplicativos", 0, 2),
    ("formato", 0, 4), ("espaco_icones", 1, 3), ("cantos_barra", 0, 3), ("video", 1, 2),
    ("previas", 1, 2), ("pilha_avisos", 1, 2), ("forma_ilha", 0, 3), ("copias", 0, 2),
    ("mostra_pets", 1, 2), ("tamanho_pets", 1, 4), ("passeio_pets", 2, 4), ("gestos_pets", 1, 3), ("lugar_pets", 0, 2), ("mouse_pets", 1, 2), ("onda", 2, 4),
    ("anima_barra", 0, 4), ("musica_mouse", 1, 2), ("lugar_ilha", 0, 5), ("estilo_ilha", 0, 4), ("repouso_ilha", 0, 3),
];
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
    pub ilha: bool,
    /// Widgets na barra, na ordem em que aparecem.
    pub widgets: Vec<&'static str>,
    /// Ordem das partes da barra, pelos índices de `PARTES`.
    pub ordem: [usize; PARTES.len()],
    /// Quantos de cada pet passeiam na barra.
    pub pets: [u8; QUANTOS],
    ops: [u8; OPS.len()],
}
impl Default for Config {
    fn default() -> Self { Config { transparencia: 0.5, desfoque: 0.35, tamanho_ilha: 0.4, ilha: true, widgets: crate::widgets::PADRAO.to_vec(), ordem: ORDEM, pets: [1, 0, 0, 0, 0], ops: OPS.map(|o| o.1) } }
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

fn arquivo() -> Option<PathBuf> { Some(std::env::current_exe().ok()?.with_extension("cfg")) }

impl Config {
    pub fn ler() -> Config {
        let mut c = Config::default();
        let texto = arquivo().and_then(|a| std::fs::read_to_string(a).ok()).unwrap_or_default();
        for (k, v) in texto.lines().filter_map(|l| l.split_once('=')) {
            let v = v.trim();
            let n = v.parse::<f32>().ok().filter(|n| n.is_finite()).map(|n| n.clamp(0.0, 1.0));
            match (k.trim(), n) {
                ("transparencia", Some(n)) => c.transparencia = n,
                ("desfoque", Some(n)) => c.desfoque = n,
                ("tamanho_ilha", Some(n)) => c.tamanho_ilha = n,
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
                ("pets", _) => c.pets = ler_pets(v),
                // Até a 0.5.1 eram três tamanhos, sem o menor e o maior de hoje.
                ("tamanho", _) => if let Ok(n) = v.parse::<u8>() { c.mudar(Op::Tamanho, n.min(2) + 1); },
                (k, _) => if let (Some(i), Ok(n)) = (OPS.iter().position(|o| o.0 == k), v.parse::<u8>()) && n < OPS[i].2 { c.ops[i] = n; },
            }
        }
        c
    }
    pub fn salvar(&self) {
        let mut s = format!("transparencia={:.3}\ndesfoque={:.3}\ntamanho_ilha={:.3}\nilha={}\nwidgets={}\nordem={}\npets={}\n",
            self.transparencia, self.desfoque, self.tamanho_ilha, if self.ilha { "sim" } else { "nao" }, self.widgets.join(","), self.ordem.map(|i| PARTES[i]).join(","), gravar_pets(&self.pets));
        for (o, v) in OPS.iter().zip(self.ops) { s += &format!("{}={v}\n", o.0); }
        if let Some(a) = arquivo() { let _ = std::fs::write(a, s); }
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
    pub fn escala_ilha(&self) -> f32 { 0.8 + 0.5 * self.tamanho_ilha }
}

// ---------- Abrir com o Windows: um atalho na pasta Inicializar ----------

fn atalho() -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join(r"Microsoft\Windows\Start Menu\Programs\Startup\Prisma.lnk")
}
pub fn inicia_com_windows() -> bool { atalho().exists() }

pub fn alternar_inicio() -> Result<()> {
    let a = atalho();
    if a.exists() {
        let _ = std::fs::remove_file(a);
        return Ok(());
    }
    let Ok(exe) = std::env::current_exe() else { return Ok(()) };
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(&HSTRING::from(exe.as_os_str()))?;
        if let Some(p) = exe.parent() { l.SetWorkingDirectory(&HSTRING::from(p.as_os_str()))?; }
        l.cast::<IPersistFile>()?.Save(&HSTRING::from(a.as_os_str()), true)
    }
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
