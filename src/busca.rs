//! Pesquisa do Prisma, no lugar da do Windows (lupa da barra e Win+S): um campo só para aplicativos,
//! ajustes, arquivos e contas, com o item escolhido ao lado. A internet só entra se você escolher a
//! última linha, que abre o navegador.
use super::*;
use lancador::{AJUSTES, Achado};

pub const TAM: (f32, f32) = (700.0, 480.0);
const LINHA_B: f32 = 42.0;
const TITULO: f32 = 28.0;
const TOPO: f32 = 80.0;
const ALTO: f32 = 350.0; // altura visível da lista
const LARGO: f32 = 416.0;
const NADA: Cor = cor(0, 0.0);
const LEVE: Cor = cor(0xFFFFFF, 0.10);

/// Texto pronto para ir dentro de um endereço.
fn endereco(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
fn grupo(a: &Achado, vazia: bool) -> &'static str {
    match a.tipo { "Aplicativo" if vazia => "Mais usados", "Aplicativo" => "Aplicativos", "Ajuste do Windows" => "Ajustes do Windows", "Conta" => "Conta", "Web" => "Internet", _ => "Arquivos e pastas" }
}
/// Topo de cada linha (contando os títulos dos grupos) e a altura de tudo.
fn lugares(v: &[Achado]) -> (Vec<f32>, f32) {
    let (mut y, mut antes) = (0.0, "");
    let l = v.iter().map(|a| {
        let g = grupo(a, false);
        if g != antes { y += TITULO; antes = g; }
        y += LINHA_B;
        y - LINHA_B
    }).collect();
    (l, y)
}

impl App {
    pub fn busca_max(&self) -> f32 { (lugares(&self.lanc.itens).1 - ALTO).max(0.0) }

    /// Refaz a lista; só quando o texto muda, porque passa por todos os seus arquivos.
    pub fn pesquisar(&mut self) {
        let q = self.lanc.busca.trim().to_string();
        let app = |a: &apps::AppInst| Achado { nome: a.nome.clone(), caminho: a.caminho.clone(), chave: None, glifo: None, tipo: "Aplicativo" };
        if q.is_empty() {
            self.lanc.itens = if self.lanc.usados.is_empty() { self.apps.lista.lock().unwrap().iter().take(20).map(app).collect() } else { self.lanc.usados.iter().take(12).map(app).collect() };
            return;
        }
        let mut v = vec![];
        if let Some(x) = calc::conta(&q) { v.push(Achado { nome: calc::escrever(x), caminho: q.clone(), chave: None, glifo: Some("\u{E8EF}"), tipo: "Conta" }); }
        let (mut n_app, mut n_aj) = (0, 0);
        for mut a in self.achados().0 {
            match a.tipo {
                "Aplicativo" => { n_app += 1; if n_app > 8 { continue; } }
                "Ajuste do Windows" => { n_aj += 1; if n_aj > 6 { continue; } }
                _ => if std::path::Path::new(&a.caminho).is_dir() { a.tipo = "Pasta"; },
            }
            v.push(a);
        }
        v.push(Achado { nome: format!("Pesquisar \"{q}\" na internet"), caminho: format!("https://www.google.com/search?q={}", endereco(&q)), chave: None, glifo: Some("\u{E774}"), tipo: "Web" });
        self.lanc.itens = v;
    }

    pub fn abrir_escolhido(&mut self) {
        let Some(a) = self.lanc.itens.get(self.lanc.sel).cloned() else { return };
        self.executar(if a.tipo == "Conta" { Acao::Copiar(a.caminho, a.nome) } else { Acao::Abrir(a.caminho) })
    }

    pub fn busca_tecla(&mut self, k: VIRTUAL_KEY) {
        let n = self.lanc.itens.len();
        if n == 0 { return; }
        let s = self.lanc.sel.min(n - 1);
        self.lanc.sel = match k {
            VK_RETURN => return self.executar(Acao::AbrirSel),
            VK_DOWN | VK_TAB => (s + 1) % n,
            VK_UP => (s + n - 1) % n,
            _ => return,
        };
        let y = lugares(&self.lanc.itens).0[self.lanc.sel];
        if y - TITULO < self.lanc.rol { self.lanc.rol = (y - TITULO).max(0.0); }
        if y + LINHA_B > self.lanc.rol + ALTO { self.lanc.rol = y + LINHA_B - ALTO; }
        self.pedir_quadro();
    }

    fn icone_achado(&mut self, t: &Tela, a: &Achado, r: R) {
        if let Some(g) = a.glifo { t.caixa(r, r.w * 0.28, cor(0xFFFFFF, 0.12)); return t.icone(g, r, r.w * 0.5, REALCE); }
        match self.icone_app(a) { Some(b) => t.icone_app(&b, r), None => t.icone("\u{ECAA}", r, r.w * 0.7, SUAVE) }
    }

    pub fn desenhar_busca(&mut self, t: &Tela, c: R) {
        let q = self.lanc.busca.clone();
        let vazia = q.trim().is_empty();
        // Campo
        let b = R::new(c.x + 18.0, c.y + 18.0, c.w - 36.0, 48.0);
        t.caixa(b, 24.0, CARTAO);
        t.icone("\u{E721}", R::new(b.x + 12.0, b.y, 32.0, b.h), 17.0, REALCE);
        let area = R::new(b.x + 54.0, b.y, b.w - 120.0, b.h);
        t.texto(if q.is_empty() { "Pesquise aplicativos, arquivos, ajustes ou faça uma conta" } else { &q }, area, Fonte::Normal, 15.5, Lado::Esq, if q.is_empty() { SUAVE } else { BRANCO });
        let lq = if q.is_empty() { -3.0 } else { t.medir(&q, Fonte::Normal, 15.5, area.w).0 };
        t.caixa(R::new(area.x + lq + 1.0, b.y + 15.0, 1.5, 18.0), 0.0, REALCE);
        let f = R::new(b.x + b.w - 52.0, b.y + 11.0, 40.0, 26.0);
        self.botao(3, f, 9.0, cor(0xFFFFFF, 0.10), LEVE, Acao::FecharLauncher);
        t.texto("Esc", f, Fonte::Forte, 11.5, Lado::Centro, SUAVE);

        // Lista
        let v = std::mem::take(&mut self.lanc.itens);
        let g = R::new(c.x + 18.0, c.y + TOPO, LARGO, ALTO);
        let (ys, tudo) = lugares(&v);
        let max = (tudo - ALTO).max(0.0);
        self.lanc.rol = self.lanc.rol.min(max);
        let rol = self.deslizar();
        self.lanc.sel = self.lanc.sel.min(v.len().saturating_sub(1));
        // O mouse só escolhe quando se mexe, para não brigar com as setas do teclado.
        let rato = self.mouse.filter(|m| m.0 == 3).map(|m| (m.1, m.2));
        if rato.is_some() && rato != self.lanc.rato {
            let primeira = self.lanc.rato.is_none();
            self.lanc.rato = rato;
            if !primeira && let Some((_, y)) = rato.filter(|p| g.contem(*p)) && let Some(i) = ys.iter().position(|o| (*o..o + LINHA_B).contains(&(y - g.y + rol))) { self.lanc.sel = i; }
        }
        t.recortar(g, 0.0);
        if v.is_empty() { t.texto("Lendo os aplicativos...", g, Fonte::Forte, 14.0, Lado::Centro, SUAVE); }
        let mut antes = "";
        for (i, a) in v.iter().enumerate() {
            let y = g.y + ys[i] - rol;
            let nome = grupo(a, vazia);
            if nome != antes { antes = nome; t.texto(nome, R::new(g.x + 10.0, y - TITULO, 300.0, TITULO), Fonte::Forte, 12.0, Lado::Esq, SUAVE); }
            if y + LINHA_B < g.y || y > g.y + g.h { continue; }
            let r = R::new(g.x, y + 1.0, g.w - 12.0, LINHA_B - 2.0);
            let acao = if a.tipo == "Conta" { Acao::Copiar(a.caminho.clone(), a.nome.clone()) } else { Acao::Abrir(a.caminho.clone()) };
            self.botao(3, r, 13.0, if i == self.lanc.sel { cor(0xFFFFFF, 0.13) } else { NADA }, cor(0xFFFFFF, 0.05), acao);
            // O clique não vale na parte escondida pela rolagem.
            if let Some((z, _)) = self.alvos[3].last_mut() {
                let (y0, y1) = (z.y.max(g.y), (z.y + z.h).min(g.y + g.h));
                (z.y, z.h) = (y0, (y1 - y0).max(0.0));
            }
            self.icone_achado(t, a, R::new(r.x + 10.0, r.y + 8.0, 24.0, 24.0));
            // A pasta separa os arquivos de mesmo nome.
            let onde = matches!(a.tipo, "Arquivo" | "Pasta").then(|| std::path::Path::new(&a.caminho).parent()?.file_name()).flatten().map(|n| n.to_string_lossy());
            let lado = if onde.is_some() { 120.0 } else { 0.0 };
            t.texto(&a.nome, R::new(r.x + 46.0, r.y, r.w - 58.0 - lado, r.h), Fonte::Normal, 13.5, Lado::Esq, BRANCO);
            if let Some(n) = onde { t.texto(&n, R::new(r.x + r.w - 122.0, r.y, 110.0, r.h), Fonte::Normal, 12.0, Lado::Dir, SUAVE); }
        }
        t.soltar();
        if max > 0.0 {
            let h = (ALTO * ALTO / tudo).max(36.0);
            t.caixa(R::new(g.x + g.w - 6.0, g.y + (ALTO - h) * (rol / max).clamp(0.0, 1.0), 4.0, h), 2.0, cor(0xFFFFFF, 0.24));
        }

        // Ao lado: atalhos enquanto nada foi escrito, depois o item escolhido
        let d = R::new(g.x + g.w + 8.0, g.y, c.w - 36.0 - g.w - 8.0, ALTO);
        t.caixa(d, 20.0, CARTAO);
        if vazia {
            t.texto("Ajustes rápidos", R::new(d.x + 18.0, d.y + 8.0, d.w - 36.0, 30.0), Fonte::Forte, 12.0, Lado::Esq, SUAVE);
            for (k, a) in ["Som", "Tela", "Bluetooth", "Rede e internet", "Cores", "Windows Update"].iter().filter_map(|n| AJUSTES.iter().find(|a| a.0 == *n)).enumerate() {
                let r = R::new(d.x + 8.0, d.y + 42.0 + 49.0 * k as f32, d.w - 16.0, 45.0);
                self.botao(3, r, 14.0, NADA, LEVE, Acao::Abrir(format!("ms-settings:{}", a.2)));
                t.icone(a.3, R::new(r.x + 8.0, r.y, 30.0, r.h), 16.0, REALCE);
                t.texto(a.0, R::new(r.x + 48.0, r.y, r.w - 56.0, r.h), Fonte::Normal, 13.0, Lado::Esq, BRANCO);
            }
        } else if let Some(a) = v.get(self.lanc.sel) {
            self.icone_achado(t, a, R::new(d.x + (d.w - 56.0) / 2.0, d.y + 42.0, 56.0, 56.0));
            let conta = a.tipo == "Conta";
            t.texto(if a.tipo == "Web" { q.trim() } else { &a.nome }, R::new(d.x + 14.0, d.y + 114.0, d.w - 28.0, 34.0), Fonte::Forte, if conta { 24.0 } else { 15.0 }, Lado::Centro, BRANCO);
            let pasta = matches!(a.tipo, "Arquivo" | "Pasta").then(|| std::path::Path::new(&a.caminho).parent()).flatten();
            t.texto(match a.tipo { "Web" => "Abre no seu navegador", x => x }, R::new(d.x + 14.0, d.y + 148.0, d.w - 28.0, 20.0), Fonte::Normal, 12.0, Lado::Centro, SUAVE);
            if let Some(n) = pasta.and_then(|p| p.file_name()) { t.texto(&format!("em {}", n.to_string_lossy()), R::new(d.x + 14.0, d.y + 168.0, d.w - 28.0, 20.0), Fonte::Normal, 12.0, Lado::Centro, SUAVE); }
            let r = R::new(d.x + 14.0, d.y + d.h - 54.0, d.w - 28.0, 40.0);
            self.botao(3, r, 20.0, REALCE, LEVE, Acao::AbrirSel);
            t.texto(match a.tipo { "Conta" => "Copiar o resultado", "Web" => "Pesquisar", _ => "Abrir" }, r, Fonte::Forte, 13.0, Lado::Centro, ESCURO);
            if let Some(p) = pasta {
                let r = R::new(r.x, r.y - 48.0, r.w, 40.0);
                self.botao(3, r, 20.0, cor(0xFFFFFF, 0.10), LEVE, Acao::Abrir(p.to_string_lossy().into_owned()));
                t.texto("Abrir onde ele está", r, Fonte::Forte, 13.0, Lado::Centro, BRANCO);
            }
        }
        self.lanc.itens = v;
        t.texto("↑ ↓ escolhem   ·   Enter abre   ·   Esc limpa e fecha", R::new(c.x + 28.0, c.y + c.h - 44.0, c.w - 56.0, 38.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn pesquisa() {
        assert_eq!(endereco("pão & água"), "p%C3%A3o%20%26%20%C3%A1gua");
        let a = |tipo| Achado { nome: String::new(), caminho: String::new(), chave: None, glifo: None, tipo };
        // Pastas e arquivos dividem o mesmo título.
        assert_eq!(lugares(&[a("Aplicativo"), a("Aplicativo"), a("Pasta"), a("Arquivo")]), (vec![28.0, 70.0, 140.0, 182.0], 224.0));
    }
}
