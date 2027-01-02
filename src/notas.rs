//! Notas em cadernos: cada nota é um arquivo .txt comum em `prisma-notas`, ao lado do programa.
use super::*;
use std::path::PathBuf;
use windows::Win32::System::SystemInformation::GetTickCount64;

#[derive(Clone, PartialEq)]
pub struct Info { pub arq: PathBuf, pub titulo: String, pub trecho: String, pub feitas: (usize, usize), pub texto: String }
#[derive(Clone, Copy, PartialEq)]
pub enum Foco { Busca, Texto, Caderno }

pub struct Notas {
    pub cadernos: Vec<String>, pub cad: usize, pub lista: Vec<Info>, pub aberta: Option<PathBuf>, pub texto: Vec<u16>, pub pos: usize,
    pub busca: String, pub novo: String, pub foco: Foco, pub sujo: bool, pub apagar: Option<Instant>, pub area: R, pub rol: f32, pub rol_lista: usize, seguir: bool,
    /// Onde a seleção começou, o que o Ctrl + Z traz de volta e a caixa de buscar ou de dar nome ao caderno.
    anc: usize, voltas: Vec<(Vec<u16>, usize)>, seguida: bool, arrasta: bool, clique: (u64, f32, u32), pub caixa: campo::Campo,
}
pub const VAZIA: &str = "☐ ";
pub const FEITA: &str = "☑ ";

fn raiz() -> Option<PathBuf> { crate::loja::dado("prisma-notas") }
/// Nome de arquivo tirado do título, sem o que o Windows não aceita.
fn nome_de_arquivo(s: &str) -> String {
    let n: String = s.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { ' ' } else { c }).take(60).collect();
    let n = n.split_whitespace().collect::<Vec<_>>().join(" ").trim_matches(['.', ' ']).to_string();
    let base = n.split('.').next().unwrap_or("").to_uppercase();
    let proibido = matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL") || (base.len() == 4 && (base.starts_with("COM") || base.starts_with("LPT")));
    if n.is_empty() { tr("Nota").into() } else if proibido { format!("{n}_") } else { n }
}
fn livre(pasta: &std::path::Path, titulo: &str, atual: Option<&PathBuf>) -> PathBuf {
    let n = nome_de_arquivo(titulo);
    (1..).map(|i| pasta.join(if i == 1 { format!("{n}.txt") } else { format!("{n} ({i}).txt") })).find(|p| Some(p) == atual || !p.exists()).unwrap()
}
fn sem_marca(l: &str) -> &str { l.trim_start().trim_start_matches(VAZIA).trim_start_matches(FEITA) }
fn info(arq: PathBuf, texto: String) -> Info {
    let mut l = texto.lines().map(sem_marca).filter(|l| !l.trim().is_empty());
    let titulo = l.next().unwrap_or("Nota nova").trim().chars().take(60).collect();
    let trecho = l.next().unwrap_or("").trim().chars().take(60).collect();
    let feitas = texto.lines().filter(|l| l.starts_with(FEITA)).count();
    Info { titulo, trecho, feitas: (feitas, feitas + texto.lines().filter(|l| l.starts_with(VAZIA)).count()), arq, texto }
}

impl Notas {
    pub fn nova() -> Notas { Notas { cadernos: vec![], cad: 0, lista: vec![], aberta: None, texto: vec![], pos: 0, busca: String::new(), novo: String::new(), foco: Foco::Texto, sujo: false, apagar: None, area: R::new(0.0, 0.0, 0.0, 0.0), rol: 0.0, rol_lista: 0, seguir: true, anc: 0, voltas: vec![], seguida: false, arrasta: false, clique: (0, 0.0, 0), caixa: Default::default() } }
    fn pasta(&self) -> Option<PathBuf> { Some(raiz()?.join(self.cadernos.get(self.cad)?)) }
    /// Lê os cadernos. A nota única das versões antigas vira a primeira do caderno Geral.
    pub fn ler(&mut self, antiga: &str) {
        let Some(r) = raiz() else { return };
        if !r.exists() {
            if std::fs::create_dir_all(r.join("Geral")).is_err() { return; }
            if !antiga.trim().is_empty() { let t = antiga.lines().find(|l| !l.trim().is_empty()).unwrap_or("Nota"); let _ = std::fs::write(livre(&r.join("Geral"), t, None), antiga); }
        }
        let atual = self.cadernos.get(self.cad).cloned();
        self.cadernos = std::fs::read_dir(&r).into_iter().flatten().flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| !n.starts_with('.')).collect();
        self.cadernos.sort_by_key(|n| (n != "Geral", apps::simples(n)));
        self.cad = atual.and_then(|a| self.cadernos.iter().position(|c| *c == a)).unwrap_or(0);
        self.listar();
    }
    pub fn listar(&mut self) {
        let mut v: Vec<_> = self.pasta().and_then(|p| std::fs::read_dir(p).ok()).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "txt"))
            .filter_map(|e| { let m = e.metadata().ok()?; if m.len() > 1 << 20 { return None; } Some((m.modified().ok()?, e.path(), std::fs::read_to_string(e.path()).ok()?)) }).collect();
        v.sort_by(|a, b| b.0.cmp(&a.0));
        self.lista = v.into_iter().map(|(_, a, t)| info(a, t.replace('\r', ""))).collect();
        if self.aberta.as_ref().is_none_or(|a| !self.lista.iter().any(|i| i.arq == *a)) { self.aberta = None; self.texto.clear(); self.pos = 0; self.outra(); if let Some(i) = self.lista.first() { let a = i.arq.clone(); self.abrir(a); } }
    }
    pub fn abrir(&mut self, a: PathBuf) {
        self.guardar(true);
        if let Some(i) = self.lista.iter().find(|i| i.arq == a) { self.texto = i.texto.encode_utf16().collect(); self.pos = self.texto.len(); self.outra(); self.aberta = Some(a); self.rol = 0.0; self.seguir = true; }
        self.apagar = None;
    }
    pub fn string(&self) -> String { String::from_utf16_lossy(&self.texto) }
    /// Grava o que mudou. Ao sair da nota, o arquivo ganha o nome do título.
    pub fn guardar(&mut self, saindo: bool) {
        let Some(a) = self.aberta.clone() else { return };
        let mudou = std::mem::take(&mut self.sujo);
        if !mudou && !saindo { return; }
        let t = self.string();
        let n = info(a.clone(), t.clone());
        if mudou {
            // Primeiro grava ao lado e depois troca: uma queda no meio não perde a nota.
            let tmp = a.with_extension("novo");
            if std::fs::write(&tmp, &t).is_err() || std::fs::rename(&tmp, &a).is_err() { self.sujo = true; return; }
        }
        let mut arq = a.clone();
        if saindo && let Some(p) = a.parent() {
            let novo = livre(p, &n.titulo, Some(&a));
            if novo != a && !t.trim().is_empty() && std::fs::rename(&a, &novo).is_ok() { arq = novo; }
        }
        if let Some(i) = self.lista.iter_mut().find(|i| i.arq == a) { *i = Info { arq: arq.clone(), ..n }; }
        self.aberta = Some(arq);
    }
    fn criar(&mut self, texto: &str) {
        self.guardar(true);
        let Some(p) = self.pasta() else { return };
        let a = livre(&p, "Nota nova", None);
        if std::fs::write(&a, texto).is_err() { return; }
        self.lista.insert(0, info(a.clone(), texto.into()));
        self.abrir(a);
        self.foco = Foco::Texto;
    }
    fn inicio_da_linha(&self, p: usize) -> usize { self.texto[..p].iter().rposition(|c| *c == 10).map_or(0, |i| i + 1) }
    fn por(&mut self, s: &str) {
        let u: Vec<u16> = s.encode_utf16().collect();
        if self.texto.len() + u.len() > 60_000 { return; }
        let n = u.len();
        self.texto.splice(self.pos..self.pos, u);
        self.pos += n;
        self.sujo = true;
    }
    fn vizinho(&self, p: usize, d: i32) -> usize {
        let mut q = if d < 0 { p.saturating_sub(1) } else { (p + 1).min(self.texto.len()) };
        // Não parar no meio de um emoji.
        if q > 0 && q < self.texto.len() && (0xDC00..0xE000).contains(&self.texto[q]) { q = if d < 0 { q - 1 } else { q + 1 }; }
        q
    }
    /// Outra nota na tela: nada selecionado e nada para desfazer.
    fn outra(&mut self) { (self.anc, self.seguida, self.arrasta) = (self.pos, false, false); self.voltas.clear(); }
    fn faixa(&self) -> (usize, usize) { (self.pos.min(self.anc), self.pos.max(self.anc)) }
    fn lembrar(&mut self, digitando: bool) {
        if digitando && self.seguida && self.pos == self.anc { return; }
        self.voltas.push((self.texto.clone(), self.pos));
        if self.voltas.len() > 60 { self.voltas.remove(0); }
        self.seguida = digitando;
    }
    fn tirar(&mut self) { let (a, b) = self.faixa(); if a != b { self.texto.drain(a..b); self.sujo = true; } (self.pos, self.anc) = (a, a); }
    pub fn soltar(&mut self) { self.arrasta = false; }
    /// Do ponto `p`, a palavra de antes ou a de depois.
    fn palavra(&self, mut p: usize, frente: bool) -> usize {
        let (t, vazio) = (&self.texto, |c: u16| matches!(c, 32 | 10));
        if frente { while p < t.len() && vazio(t[p]) { p += 1; } while p < t.len() && !vazio(t[p]) { p += 1; } }
        else { while p > 0 && vazio(t[p - 1]) { p -= 1; } while p > 0 && !vazio(t[p - 1]) { p -= 1; } }
        p
    }
    fn fim_da_linha(&self, p: usize) -> usize { self.texto[p..].iter().position(|c| *c == 10).map_or(self.texto.len(), |x| p + x) }
    pub fn letra(&mut self, ch: char) {
        let campo = match self.foco { Foco::Busca => &mut self.busca, Foco::Caderno => &mut self.novo, Foco::Texto => { return self.letra_no_texto(ch); } };
        self.caixa.letra(campo, ch, (40, 40), &|c| !c.is_control());
        if ch == '\r' && self.foco == Foco::Caderno {
            let n = nome_de_arquivo(self.novo.trim());
            if !self.novo.trim().is_empty() && let Some(r) = raiz() && std::fs::create_dir_all(r.join(&n)).is_ok() { self.guardar(true); if !self.cadernos.contains(&n) { self.cadernos.push(n.clone()); } self.cad = self.cadernos.iter().position(|c| *c == n).unwrap_or(0); self.ler(""); }
            self.novo.clear();
            self.foco = Foco::Texto;
        }
        self.rol_lista = 0;
    }
    fn letra_no_texto(&mut self, ch: char) {
        self.seguir = true;
        if self.aberta.is_none() { if ch.is_control() { return; } self.criar(""); }
        let (a, b) = self.faixa();
        match ch {
            '\u{1}' => { (self.anc, self.pos, self.seguir) = (0, self.texto.len(), false); return; }
            '\u{1a}' => { if let Some((t, p)) = self.voltas.pop() { (self.texto, self.pos, self.anc, self.sujo) = (t, p, p, true); } self.seguida = false; return; }
            '\u{3}' | '\u{18}' => {
                if a != b && widgets::copiar(&String::from_utf16_lossy(&self.texto[a..b]).replace('\n', "\r\n")) && ch == '\u{18}' { self.lembrar(false); self.tirar(); }
                return;
            }
            '\u{8}' | '\u{7f}' | '\u{16}' | '\r' | '\t' => self.lembrar(false),
            c if !c.is_control() => self.lembrar(true),
            _ => return,
        }
        self.tirar();
        if a != b && matches!(ch, '\u{8}' | '\u{7f}') { return; }
        match ch {
            '\u{8}' if self.pos > 0 => {
                let i = self.inicio_da_linha(self.pos);
                // Apagar no começo de um item tira a caixinha inteira.
                let a = if self.pos == i + 2 && matches!(self.texto[i], 0x2610 | 0x2611) { i } else { self.vizinho(self.pos, -1) };
                self.texto.drain(a..self.pos);
                self.pos = a;
                self.sujo = true;
            }
            '\u{7f}' => {
                let mut a = self.pos;
                while a > 0 && matches!(self.texto[a - 1], 32 | 10) { a -= 1; }
                while a > 0 && !matches!(self.texto[a - 1], 32 | 10) { a -= 1; }
                self.texto.drain(a..self.pos);
                self.pos = a;
                self.sujo = true;
            }
            '\r' => {
                let i = self.inicio_da_linha(self.pos);
                let item = self.texto.get(i).is_some_and(|c| matches!(c, 0x2610 | 0x2611));
                // Enter em um item vazio sai da lista.
                if item && self.pos == i + 2 { self.texto.drain(i..self.pos); self.pos = i; self.sujo = true; } else { self.por("\n"); if item { self.por(VAZIA); } }
            }
            '\u{16}' => if let Some(s) = widgets::colado() { self.por(&s.replace('\r', "").replace('\t', "    ")); },
            '\t' => self.por("    "),
            c if !c.is_control() => self.por(c.encode_utf8(&mut [0; 4])),
            _ => {}
        }
        self.anc = self.pos;
        // Apagar no começo não muda nada, e não conta para desfazer.
        if self.voltas.last().is_some_and(|v| v.0 == self.texto) { self.voltas.pop(); self.seguida = false; }
    }
    /// Põe ou tira a caixinha da linha do cursor.
    fn item(&mut self) {
        self.lembrar(false);
        let i = self.inicio_da_linha(self.pos);
        if self.texto.get(i).is_some_and(|c| matches!(c, 0x2610 | 0x2611)) { let fim = (i + 2).min(self.texto.len()); self.texto.drain(i..fim); self.pos = self.pos.saturating_sub(2).max(i); }
        else { let n = self.pos; self.pos = i; self.por(VAZIA); self.pos = n + 2; }
        self.anc = self.pos;
        self.sujo = true;
    }
}

impl App {
    pub fn c_notas(&mut self, t: &Tela, r: R) {
        // Cadernos
        let (lc, ll) = (150.0, 214.0);
        self.titulo(t, r, "Notas");
        self.glifo(t, R::new(r.x + lc - 32.0, r.y - 3.0, 30.0, 30.0), "\u{E8F4}", if self.nt.foco == Foco::Caderno { REALCE } else { SUAVE }, "caderno_novo", 0);
        let mut y = r.y + 38.0;
        if self.nt.foco == Foco::Caderno { let n = self.nt.novo.clone(); self.linha_de_texto(t, R::new(r.x, y, lc, 32.0), &n, "Nome do caderno", true); y += 38.0; }
        for (i, n) in self.nt.cadernos.clone().into_iter().take(9).enumerate() {
            let q = R::new(r.x, y, lc, 34.0);
            let sel = i == self.nt.cad;
            self.botao(1, q, 11.0, if sel { cor(0xFFFFFF, 0.13) } else { cor(0, 0.0) }, cor(0xFFFFFF, 0.08), Acao::Faz("caderno", i as i32));
            t.icone("\u{E8D2}", R::new(q.x + 6.0, q.y, 24.0, q.h), 13.0, if sel { REALCE } else { SUAVE });
            t.texto(if n == "Geral" { tr("Geral") } else { &n }, R::new(q.x + 36.0, q.y, q.w - 42.0, q.h), Fonte::Forte, 12.5, Lado::Esq, BRANCO);
            y += 37.0;
        }
        t.caixa(R::new(r.x + lc + 10.0, r.y, 1.0, r.h), 0.0, LINHA);
        // Lista
        let x = r.x + lc + 21.0;
        let b = self.nt.busca.clone();
        let q = R::new(x, r.y - 2.0, ll - 38.0, 32.0);
        self.alvos[1].push((q, Acao::Faz("nota_busca", 0)));
        self.linha_de_texto(t, q, &b, "Buscar", self.nt.foco == Foco::Busca);
        self.glifo(t, R::new(x + ll - 32.0, r.y - 2.0, 32.0, 32.0), "\u{E710}", REALCE, "nota_nova", 0);
        let f = apps::simples(&b);
        let v: Vec<(usize, Info)> = self.nt.lista.iter().enumerate().filter(|(_, i)| f.is_empty() || apps::simples(&i.texto).contains(&f)).map(|(k, i)| (k, i.clone())).collect();
        let cabem = 6;
        self.nt.rol_lista = self.nt.rol_lista.min(v.len().saturating_sub(cabem));
        for (n, (k, i)) in v.iter().skip(self.nt.rol_lista).take(cabem).enumerate() {
            let q = R::new(x, r.y + 38.0 + 58.0 * n as f32, ll, 54.0);
            let sel = self.nt.aberta.as_ref() == Some(&i.arq);
            // A aberta aparece com o que está sendo escrito.
            let i = if sel { info(i.arq.clone(), self.nt.string()) } else { i.clone() };
            self.botao(1, q, 12.0, if sel { com_alfa(REALCE, 0.18) } else { cor(0xFFFFFF, 0.05) }, cor(0xFFFFFF, 0.08), Acao::Faz("nota_abre", *k as i32));
            t.texto(&i.titulo, R::new(q.x + 12.0, q.y + 7.0, q.w - 24.0, 20.0), Fonte::Forte, 12.5, Lado::Esq, BRANCO);
            if i.feitas.1 > 0 {
                let w = 60.0;
                t.caixa(R::new(q.x + 12.0, q.y + 36.0, w, 4.0), 2.0, cor(0xFFFFFF, 0.16));
                let p = i.feitas.0 as f32 / i.feitas.1 as f32;
                if p > 0.0 { t.caixa(R::new(q.x + 12.0, q.y + 36.0, (w * p).max(4.0), 4.0), 2.0, REALCE); }
                t.texto(&f!("{} de {}", "{} of {}", i.feitas.0, i.feitas.1), R::new(q.x + 80.0, q.y + 28.0, 120.0, 20.0), Fonte::Normal, 11.0, Lado::Esq, SUAVE);
            } else { t.texto(if i.trecho.is_empty() { "Sem mais texto" } else { &i.trecho }, R::new(q.x + 12.0, q.y + 28.0, q.w - 24.0, 18.0), Fonte::Normal, 11.5, Lado::Esq, SUAVE); }
        }
        if v.is_empty() { self.aviso(t, R::new(x, r.y + 120.0, ll, 24.0), if f.is_empty() { "Caderno vazio" } else { "Nada encontrado" }); }
        // Editor
        let d = R::new(x + ll + 12.0, r.y - 2.0, r.x + r.w - x - ll - 12.0, r.h + 2.0);
        t.caixa(d, 16.0, cor(0xFFFFFF, 0.06));
        if self.nt.aberta.is_none() { self.aviso(t, d, "Comece a escrever para criar uma nota"); return; }
        let a = R::new(d.x + 16.0, d.y + 14.0, d.w - 32.0, d.h - 64.0);
        let s = self.nt.string();
        // Altura da última linha vazia só conta com algo nela.
        let visto = if s.is_empty() || s.ends_with('\n') { format!("{s}\u{200B}") } else { s.clone() };
        let (cx, cy, ch) = t.lugar_do_cursor(&visto, 13.5, a.w, self.nt.pos);
        let alt = t.medir_bloco(&visto, 13.5, a.w);
        let max = (alt - a.h).max(0.0);
        if self.nt.seguir {
            if cy - self.nt.rol < 0.0 { self.nt.rol = cy; }
            if cy + ch - self.nt.rol > a.h { self.nt.rol = cy + ch - a.h; }
            self.nt.seguir = false;
        }
        self.nt.rol = self.nt.rol.clamp(0.0, max);
        self.nt.area = a;
        self.alvos[1].push((R::new(d.x, d.y, d.w, d.h - 48.0), Acao::Faz("nota_clica", 0)));
        t.recortar(a, 0.0);
        if s.is_empty() { t.texto("Escreva aqui. Salva sozinho.", R::new(a.x, a.y, a.w, 20.0), Fonte::Normal, 13.5, Lado::Esq, SUAVE); }
        let (i, f) = self.nt.faixa();
        if i != f { t.marcar(&visto, 13.5, a.w, (i, f), (a.x, a.y - self.nt.rol), com_alfa(REALCE, 0.45)); }
        t.texto(&visto, R::new(a.x, a.y - self.nt.rol, a.w, alt + 6.0), Fonte::Corrido, 13.5, Lado::Esq, BRANCO);
        if self.nt.foco == Foco::Texto { t.caixa(R::new(a.x + cx, a.y + cy - self.nt.rol + 1.0, 1.5, ch - 2.0), 0.0, REALCE); }
        t.soltar();
        let y = d.y + d.h - 42.0;
        let mut x = d.x + 10.0;
        let conf = self.nt.apagar.is_some_and(|t| t.elapsed() < Duration::from_secs(4));
        for (cmd, nome, w) in [("nota_item", "Lista", 64.0), ("nota_lembra", "Lembrar", 78.0), ("nota_copia", "Copiar", 72.0)] { self.faz(t, R::new(x, y, w, 32.0), nome, false, cmd, 0); x += w + 6.0; }
        let q = R::new(d.x + d.w - if conf { 90.0 } else { 42.0 }, y, if conf { 80.0 } else { 32.0 }, 32.0);
        let e = self.botao(1, q, 16.0, if conf { cor(0xE5484D, 0.9) } else { cor(0, 0.0) }, cor(0xFFFFFF, 0.12), Acao::Faz("nota_apaga", 0));
        if conf { t.texto("Apagar?", q, Fonte::Forte, 12.0, Lado::Centro, BRANCO); } else { t.icone("\u{E74D}", q, 13.0 * e, SUAVE); }
    }
    pub fn linha_de_texto(&mut self, t: &Tela, r: R, s: &str, dica: &str, foco: bool) {
        t.caixa(r, 11.0, cor(0xFFFFFF, if foco { 0.14 } else { 0.08 }));
        let a = R::new(r.x + 11.0, r.y, r.w - 20.0, r.h);
        if foco { return self.nt.caixa.pintar(t, s, a, 12.5, dica); }
        t.texto(if s.is_empty() { dica } else { s }, a, Fonte::Normal, 12.5, Lado::Esq, if s.is_empty() { SUAVE } else { BRANCO });
    }
    pub fn fazer_nota(&mut self, cmd: &str, n: i32) {
        let k = n.max(0) as usize;
        match cmd {
            "caderno_novo" => self.nt.foco = if self.nt.foco == Foco::Caderno { Foco::Texto } else { Foco::Caderno },
            "caderno" => { self.nt.guardar(true); self.nt.cad = k; self.nt.aberta = None; self.nt.rol_lista = 0; self.nt.listar(); }
            "nota_busca" => self.nt.foco = Foco::Busca,
            "nota_nova" => self.nt.criar(""),
            "nota_abre" => if let Some(i) = self.nt.lista.get(k) { let a = i.arq.clone(); if self.nt.aberta.as_ref() != Some(&a) { self.nt.abrir(a); } self.nt.foco = Foco::Texto; },
            "nota_item" => { self.nt.item(); self.nt.foco = Foco::Texto; }
            "nota_copia" => { let ok = widgets::copiar(&self.nt.string().replace('\n', "\r\n")); self.recado("\u{E8C8}", if ok { "Nota copiada" } else { "Não deu para copiar" }, false); }
            "nota_lembra" => { let s = info(PathBuf::new(), self.nt.string()).titulo; let x = self.painel.as_ref().map_or(0.0, |p| p.centro); self.nt.guardar(true); self.abrir_painel(Tipo::Cartao(cartoes::Cartao::Agenda), x); self.wd.campo = f!("{s} amanhã ", "{s} tomorrow "); }
            "nota_apaga" => {
                if self.nt.apagar.is_none_or(|t| t.elapsed() > Duration::from_secs(4)) { self.nt.apagar = Some(Instant::now()); return; }
                self.nt.guardar(false);
                if let Some(a) = self.nt.aberta.take() && sistema::para_lixeira(&a) { self.nt.texto.clear(); self.nt.pos = 0; self.nt.outra(); self.nt.sujo = false; }
                self.nt.apagar = None;
                self.nt.listar();
            }
            "nota_clica" => {
                self.nt.foco = Foco::Texto;
                // Clicar na caixinha marca ou desmarca o item; o resto é com `nota_pegar`.
                let Some((_, x, y)) = self.mouse else { return };
                if let Some(i) = self.nota_caixinha(x, y) { self.nt.lembrar(false); self.nt.texto[i] ^= 1; self.nt.sujo = true; }
            }
            _ => {}
        }
    }
    fn nota_letra_em(&self, x: f32, y: f32) -> usize {
        let a = self.nt.area;
        self.tela.posicao_no_texto(&self.nt.string(), 13.5, a.w, x - a.x, y - a.y + self.nt.rol).min(self.nt.texto.len())
    }
    /// A caixinha de um item sob o ponto: onde ela está no texto.
    fn nota_caixinha(&self, x: f32, y: f32) -> Option<usize> {
        let p = self.nota_letra_em(x, y);
        let i = self.nt.inicio_da_linha(p);
        (p <= i + 1 && x - self.nt.area.x < 18.0 && matches!(self.nt.texto.get(i), Some(0x2610 | 0x2611))).then_some(i)
    }
    pub fn nota_dentro(&self, x: f32, y: f32) -> bool {
        self.cartao_aberto() == Some(cartoes::Cartao::Notas) && (self.nt.caixa.dentro(x, y) || self.nt.aberta.is_some() && self.nt.area.folga(8.0).contem((x, y)))
    }
    /// Clique no texto da nota: cursor, palavra (dois) ou linha (três). A caixinha dos itens fica de fora.
    pub fn nota_pegar(&mut self, x: f32, y: f32) -> bool {
        if !self.nota_dentro(x, y) { return false; }
        let t = self.tela.clone();
        let n = &mut self.nt;
        if n.caixa.dentro(x, y) { return n.caixa.pegar(&t, if n.foco == Foco::Busca { &n.busca } else { &n.novo }, x, y); }
        if self.nota_caixinha(x, y).is_some() { return false; }
        let (p, agora) = (self.nota_letra_em(x, y), unsafe { GetTickCount64() });
        let n = &mut self.nt;
        let seguido = agora.saturating_sub(n.clique.0) <= unsafe { GetDoubleClickTime() } as u64 && (x - n.clique.1).abs() < 5.0;
        n.clique = (agora, x, if seguido { n.clique.2 % 3 + 1 } else { 1 });
        match n.clique.2 {
            1 => { n.pos = p; if !campo::apertada(VK_SHIFT) { n.anc = p; } }
            2 => { let a = n.palavra((p + 1).min(n.texto.len()), false).min(p); (n.anc, n.pos) = (a, n.palavra(a, true)); }
            _ => (n.anc, n.pos) = (n.inicio_da_linha(p), n.fim_da_linha(p)),
        }
        (n.foco, n.arrasta, n.seguida) = (Foco::Texto, n.clique.2 == 1, false);
        true
    }
    pub fn nota_puxar(&mut self, x: f32, y: f32) -> Option<bool> {
        let t = self.tela.clone();
        let n = &mut self.nt;
        let r = n.caixa.puxar(&t, if n.foco == Foco::Busca { &n.busca } else { &n.novo }, x, y);
        if r.is_some() || !n.arrasta { return r; }
        let p = self.nota_letra_em(x, y);
        let mudou = p != self.nt.pos;
        if mudou { (self.nt.pos, self.nt.seguir) = (p, true); }
        Some(mudou)
    }
    pub fn nota_tecla(&mut self, k: VIRTUAL_KEY) {
        let t = self.tela.clone();
        let n = &mut self.nt;
        if n.foco != Foco::Texto {
            let s = if n.foco == Foco::Busca { &mut n.busca } else { &mut n.novo };
            if n.caixa.tecla(&t, s, k, false) != campo::Fez::Nada { self.pedir(1); }
            return;
        }
        let i = n.inicio_da_linha(n.pos);
        let (ctrl, shift, (a, b)) = (campo::apertada(VK_CONTROL), campo::apertada(VK_SHIFT), n.faixa());
        match k {
            VK_LEFT | VK_RIGHT if ctrl => n.pos = n.palavra(n.pos, k == VK_RIGHT),
            // Sem Shift, a seta desfaz a seleção na ponta dela.
            VK_LEFT if !shift && a != b => n.pos = a,
            VK_RIGHT if !shift && a != b => n.pos = b,
            VK_LEFT => n.pos = n.vizinho(n.pos, -1),
            VK_RIGHT => n.pos = n.vizinho(n.pos, 1),
            VK_HOME => n.pos = if ctrl { 0 } else { i },
            VK_END => n.pos = if ctrl { n.texto.len() } else { n.fim_da_linha(n.pos) },
            VK_DELETE if a != b || n.pos < n.texto.len() => { n.lembrar(false); if a == b { n.pos = n.vizinho(n.pos, 1); } n.tirar(); }
            VK_UP | VK_DOWN => {
                let (s, w) = (n.string() + "\u{200B}", n.area.w);
                let (x, y, h) = self.tela.lugar_do_cursor(&s, 13.5, w, n.pos);
                let y = y + if k == VK_UP { -h / 2.0 } else { h * 1.5 };
                if y >= 0.0 { n.pos = self.tela.posicao_no_texto(&s, 13.5, w, x, y).min(n.texto.len()); } else { n.pos = 0; }
            }
            _ => return,
        }
        if k != VK_DELETE { self.nt.seguida = false; if !shift { self.nt.anc = self.nt.pos; } }
        self.nt.seguir = true;
        self.pedir(1);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn n(s: &str) -> Notas { let mut n = Notas::nova(); n.aberta = Some(PathBuf::from("x")); n.texto = s.encode_utf16().collect(); n.pos = n.texto.len(); n.outra(); n }
    #[test]
    fn escreve() {
        let mut a = n("☐ pão");
        a.letra('\r'); a.letra('o'); a.letra('v'); a.letra('o');
        assert_eq!(a.string(), "☐ pão\n☐ ovo");
        a.letra('\r'); a.letra('\r'); a.letra('x');
        assert_eq!(a.string(), "☐ pão\n☐ ovo\nx");
        a.item();
        assert_eq!((a.string().as_str(), a.pos), ("☐ pão\n☐ ovo\n☐ x", a.texto.len()));
        a.item();
        assert_eq!(a.string(), "☐ pão\n☐ ovo\nx");
        a.letra('\u{7f}');
        assert_eq!(a.string(), "☐ pão\n☐ ovo\n");
        let mut e = n("a😀");
        e.letra('\u{8}');
        assert_eq!(e.string(), "a");
        // Selecionar tudo, escrever por cima e desfazer.
        let mut f = n("um\n☐ dois");
        f.outra();
        for c in ['\u{1}', 'x'] { f.letra(c); }
        assert_eq!(f.string(), "x");
        f.letra('\u{1a}');
        assert_eq!(f.string(), "um\n☐ dois");
        (f.anc, f.pos) = (3, 5);
        f.letra('\u{8}');
        assert_eq!((f.string().as_str(), f.faixa()), ("um\ndois", (3, 3)));
        for _ in 0..4 { f.letra('\u{1a}'); }
        assert_eq!((f.string().as_str(), f.palavra(9, false), f.palavra(0, true), f.fim_da_linha(1)), ("um\n☐ dois", 5, 2, 2));
        let i = info(PathBuf::new(), "\n☑ um\n☐ dois\n".into());
        assert_eq!((i.titulo.as_str(), i.trecho.as_str(), i.feitas), ("um", "dois", (1, 2)));
        assert_eq!((nome_de_arquivo("a/b: c?"), nome_de_arquivo("con"), nome_de_arquivo("..")), ("a b c".into(), "con_".into(), "Nota".into()));
    }
}
