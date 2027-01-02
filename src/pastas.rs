//! Grupos de aplicativos: vários programas em um ícone só da barra. Os programas continuam na lista de
//! sempre, só que escondidos atrás do grupo.
use super::*;
use cartoes::Cartao;

pub const MAX: usize = 12;
#[derive(Clone, PartialEq, Debug)]
pub struct Membro { pub chave: String, pub abrir: String, pub nome: String }
#[derive(Clone, PartialEq, Debug)]
pub struct Pasta { pub nome: String, pub v: Vec<Membro> }

/// Uma linha por grupo: nome e, para cada programa, chave > caminho > nome. Os sinais não existem em nomes de arquivo.
fn ler(s: &str) -> Vec<Pasta> {
    s.lines().filter_map(|l| {
        let mut p = l.split('|');
        let nome = p.next().filter(|n| !n.is_empty())?.to_string();
        let v: Vec<_> = p.filter_map(|m| { let mut c = m.splitn(3, '>'); Some(Membro { chave: c.next()?.into(), abrir: c.next()?.into(), nome: c.next()?.into() }) }).take(MAX).collect();
        (!v.is_empty()).then_some(Pasta { nome, v })
    }).collect()
}
fn gravar(v: &[Pasta]) -> String {
    let limpo = |s: &str| s.replace(['|', '>', '\n'], " ");
    v.iter().filter(|p| !p.v.is_empty()).map(|p| format!("{}{}", limpo(&p.nome), p.v.iter().map(|m| format!("|{}>{}>{}", m.chave, m.abrir, limpo(&m.nome))).collect::<String>())).collect::<Vec<_>>().join("\n")
}
/// Um nome que nenhum outro grupo usa.
fn livre(v: &[Pasta], nome: &str) -> String { (1..).map(|n| if n == 1 { nome.to_string() } else { format!("{nome} {n}") }).find(|n| !v.iter().any(|p| p.nome == *n)).unwrap_or_default() }

/// Põe cada grupo no lugar do primeiro programa dele e esconde os que estão dentro.
fn montar(grupos: &mut Vec<Grupo>, pastas: &[Pasta]) {
    for p in pastas {
        for m in &p.v { if !grupos.iter().any(|g| g.chave == m.chave) { grupos.push(Grupo { chave: m.chave.clone(), abrir: m.abrir.clone(), nome: m.nome.clone(), ..Default::default() }); } }
        let dentro = |g: &Grupo| p.v.iter().any(|m| m.chave == g.chave);
        for g in grupos.iter_mut() { if dentro(g) { g.oculto = true; } }
        let i = grupos.iter().position(dentro).unwrap_or(grupos.len());
        grupos.insert(i, Grupo { chave: format!("grupo:{}", p.nome), nome: p.nome.clone(), membros: p.v.iter().map(|m| m.chave.clone()).collect(), ..Default::default() });
    }
}

impl App {
    fn pastas(&self) -> Vec<Pasta> { ler(&self.wd.p.s("grupos_barra")) }
    fn por_pastas(&mut self, v: &[Pasta]) { self.wd.p.por("grupos_barra", gravar(v)); self.ler_sistema(); self.pedir_quadro(); }
    pub fn montar_pastas(&mut self) { let v = self.pastas(); montar(&mut self.grupos, &v); }
    /// Os que aparecem na barra, pelos índices de `grupos`, na ordem em que você os deixou.
    pub fn a_vista(&self) -> Vec<usize> { let mut v: Vec<usize> = (0..self.grupos.len()).filter(|i| !self.grupos[*i].oculto).collect(); self.ordenar(&mut v); v }
    /// Todas as janelas de um ícone da barra; em um grupo, as de todos os programas dele.
    pub fn janelas_de(&self, i: usize) -> Vec<HWND> {
        let g = &self.grupos[i];
        if g.membros.is_empty() { g.janelas.clone() } else { self.grupos.iter().filter(|x| g.membros.contains(&x.chave)).flat_map(|x| x.janelas.clone()).collect() }
    }
    /// O ícone de um programa ou, em um grupo, os quatro primeiros em miniatura.
    pub fn icone_do_grupo(&mut self, t: &Tela, i: usize, c: R, vivo: bool) {
        let membros = self.grupos[i].membros.clone();
        if membros.is_empty() {
            let (k, a) = (self.grupos[i].chave.clone(), self.grupos[i].abrir.clone());
            return match self.icone(&k, &a) { Some(b) => if vivo { t.icone_vivo(&b, c) } else { t.icone_app(&b, c) }, None => t.icone("\u{ECAA}", c, c.w * 0.82, SUAVE) };
        }
        t.caixa(c.folga(1.0), c.w * 0.3, cor(0xFFFFFF, 0.16));
        let l = c.w * 0.4;
        for (n, k) in membros.iter().take(4).enumerate() {
            let q = R::new(c.x + c.w * 0.07 + (n % 2) as f32 * c.w * 0.46, c.y + c.h * 0.07 + (n / 2) as f32 * c.h * 0.46, l, l);
            let abrir = self.grupos.iter().find(|g| g.chave == *k).map(|g| g.abrir.clone()).unwrap_or_default();
            match self.icone(k, &abrir) { Some(b) => t.icone_vivo(&b, q), None => t.caixa(q, l * 0.3, cor(0xFFFFFF, 0.3)) }
        }
    }
    pub fn abrir_pasta(&mut self, i: usize) {
        let igual = self.wd.x.pasta == self.grupos[i].nome;
        self.wd.x.pasta = self.grupos[i].nome.clone();
        // Outro grupo aberto: troca em vez de fechar.
        if !igual && self.cartao_aberto() == Some(Cartao::Pasta) { self.painel = None; unsafe { let _ = ShowWindow(self.sup.hwnd, SW_HIDE); let _ = DwmFlush(); } }
        let c = self.centro(&Acao::App(i));
        self.abrir_painel(Tipo::Cartao(Cartao::Pasta), c);
    }
    pub fn menu_da_pasta(&mut self, i: usize) {
        self.wd.x.pasta = self.grupos[i].nome.clone();
        let c = self.centro(&Acao::App(i));
        let it = |icone, nome: &str, cmd| Item { icone, nome: tr(nome).into(), atalho: "".into(), acao: Acao::Faz(cmd, 0) };
        self.abrir_painel(Tipo::Menu(vec![it("\u{E8A7}", "Abrir todos", "pasta_todos"), it("\u{E8AC}", "Renomear e organizar", "pasta_edita"), it("\u{E711}", "Desfazer o grupo", "pasta_desfaz")]), c);
    }
    pub fn fazer_pasta(&mut self, cmd: &'static str, n: i32) {
        let mut v = self.pastas();
        let atual = v.iter().position(|p| p.nome == self.wd.x.pasta);
        match cmd {
            // Escolhe para qual grupo vai o programa.
            "pasta_escolhe" => {
                let Some(g) = self.grupos.get(n as usize) else { return };
                self.wd.x.pasta_de = Some(Membro { chave: g.chave.clone(), abrir: g.abrir.clone(), nome: g.nome.clone() });
                let mut m: Vec<Item> = v.iter().enumerate().filter(|(_, p)| p.v.len() < MAX).map(|(k, p)| Item { icone: "\u{F168}", nome: p.nome.clone(), atalho: format!("{}", p.v.len()).into(), acao: Acao::Faz("pasta_por", k as i32) }).collect();
                m.push(Item { icone: "\u{E710}", nome: tr("Novo grupo").into(), atalho: "".into(), acao: Acao::Faz("pasta_por", -1) });
                let c = self.centro(&Acao::App(n as usize));
                self.abrir_painel(Tipo::Menu(m), c);
            }
            "pasta_por" => {
                let Some(m) = self.wd.x.pasta_de.take() else { return };
                for p in &mut v { p.v.retain(|x| x.chave != m.chave); }
                let k = if n < 0 { let nome = livre(&v, tr("Grupo")); v.push(Pasta { nome, v: vec![] }); v.len() - 1 } else { n as usize };
                let Some(p) = v.get_mut(k) else { return };
                p.v.push(m);
                self.wd.x.pasta = p.nome.clone();
                self.por_pastas(&v);
                self.fechar_painel();
                if n < 0 { self.fazer_pasta("pasta_edita", 0); }
            }
            "pasta_edita" => {
                if self.cartao_aberto() == Some(Cartao::Pasta) {
                    // Terminar de editar guarda o nome escrito.
                    if self.wd.x.pasta_edita { return self.nomear_pasta(); }
                } else {
                    let nome = format!("grupo:{}", self.wd.x.pasta);
                    let c = self.grupos.iter().position(|g| g.chave == nome).map_or(self.meio_barra(), |i| self.centro(&Acao::App(i)));
                    self.abrir_painel(Tipo::Cartao(Cartao::Pasta), c);
                    sistema::frente(self.sup.hwnd);
                }
                (self.wd.x.pasta_edita, self.wd.campo) = (true, self.wd.x.pasta.clone());
            }
            "pasta_desfaz" => { if let Some(i) = atual { v.remove(i); self.por_pastas(&v); } self.fechar_painel(); }
            "pasta_todos" => { self.fechar_painel(); if let Some(i) = atual { for m in &v[i].v { if !self.grupos.iter().any(|g| g.chave == m.chave && !g.janelas.is_empty()) { sistema::abrir(&m.abrir); } } } }
            "pasta_tira" => if let Some(i) = atual && (n as usize) < v[i].v.len() {
                v[i].v.remove(n as usize);
                let vazia = v[i].v.is_empty();
                self.por_pastas(&v);
                if vazia { self.fechar_painel(); }
            },
            _ => if let Some(m) = atual.and_then(|i| v[i].v.get(n as usize)) && let Some(i) = self.grupos.iter().position(|g| g.chave == m.chave) { self.fechar_painel(); self.clicar_app(i); },
        }
        self.pedir_quadro();
    }
    pub fn nomear_pasta(&mut self) {
        let mut v = self.pastas();
        let nome = self.wd.campo.replace(['|', '>'], " ").trim().to_string();
        self.wd.x.pasta_edita = false;
        if let Some(i) = v.iter().position(|p| p.nome == self.wd.x.pasta) && !nome.is_empty() && nome != v[i].nome {
            v[i].nome = livre(&v, &nome);
            self.wd.x.pasta = v[i].nome.clone();
            self.por_pastas(&v);
        }
        self.pedir_quadro();
    }
    pub fn c_pasta(&mut self, t: &Tela, r: R) {
        let Some(p) = self.pastas().into_iter().find(|p| p.nome == self.wd.x.pasta) else { return self.aviso(t, r, "Este grupo não existe mais") };
        let edita = self.wd.x.pasta_edita;
        if edita { self.campo(t, R::new(r.x, r.y - 4.0, r.w, 34.0), "Nome do grupo"); } else { self.titulo(t, r, &p.nome); }
        let l = r.w / 4.0;
        for (i, m) in p.v.iter().enumerate() {
            let q = R::new(r.x + l * (i % 4) as f32, r.y + 38.0 + 78.0 * (i / 4) as f32, l, 74.0);
            let e = self.botao(1, q.folga(-2.0), 14.0, VAZIA, cor(0xFFFFFF, 0.10), Acao::Faz(if edita { "pasta_tira" } else { "pasta_abre" }, i as i32));
            let c = R::new(q.x + l / 2.0 - 17.0 * e, q.y + 26.0 - 17.0 * e, 34.0 * e, 34.0 * e);
            match self.icone(&m.chave, &m.abrir) { Some(b) => t.icone_vivo(&b, c), None => t.icone("\u{ECAA}", c, 26.0, SUAVE) }
            t.texto(&m.nome, R::new(q.x + 5.0, q.y + 50.0, l - 10.0, 18.0), Fonte::Normal, 11.0, Lado::Centro, BRANCO);
            if self.grupos.iter().any(|g| g.chave == m.chave && !g.janelas.is_empty()) { t.caixa(R::new(q.x + l / 2.0 - 2.0, q.y + 45.0, 4.0, 2.5), 1.25, REALCE); }
            if edita { let x = R::new(c.x + 24.0, c.y - 6.0, 18.0, 18.0); t.caixa(x, 9.0, cor(0xE5484D, 1.0)); t.icone("\u{E711}", x, 8.0, BRANCO); }
        }
        let b = R::new(r.x, r.y + r.h - 36.0, (r.w - 8.0) / 2.0, 36.0);
        if edita { self.faz(t, b, "Desfazer o grupo", false, "pasta_desfaz", 0); } else { self.faz(t, b, "Abrir todos", false, "pasta_todos", 0); }
        self.faz(t, R::new(b.x + b.w + 8.0, b.y, b.w, b.h), if edita { "Pronto" } else { "Editar" }, edita, "pasta_edita", 0);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn grupos_da_barra() {
        let m = |c: &str| Membro { chave: c.into(), abrir: format!(r"C:\{c}.exe"), nome: c.to_uppercase() };
        let v = vec![Pasta { nome: "Jogos".into(), v: vec![m("b"), m("x")] }, Pasta { nome: "Vazio".into(), v: vec![] }];
        let lido = ler(&gravar(&v));
        assert_eq!(lido, v[..1]);
        let mut g: Vec<Grupo> = ["a", "b", "c"].map(|c| Grupo { chave: c.into(), ..Default::default() }).into();
        montar(&mut g, &lido);
        assert_eq!(g.iter().map(|g| (g.chave.as_str(), g.oculto)).collect::<Vec<_>>(), [("a", false), ("grupo:Jogos", false), ("b", true), ("c", false), ("x", true)]);
        assert_eq!((livre(&lido, "Jogos"), livre(&lido, "Grupo")), ("Jogos 2".into(), "Grupo".into()));
        assert!(ler("|a>b>c\nnome\nn|a>b\n").is_empty());
    }
}
