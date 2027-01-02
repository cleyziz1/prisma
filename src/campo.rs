//! Caixas de texto do Prisma: cursor, seleção e desfazer, pelo teclado e pelo mouse. O texto em si fica com quem
//! usa a caixa; aqui só ficam o cursor e o que é preciso para desenhar e editar.
use super::*;
use windows::Win32::System::SystemInformation::GetTickCount64;

/// Quantas letras cabem digitando nas buscas, e quantas colando.
const DIGITA: usize = 60;
const COLA: usize = 300;
/// Quantas mudanças o Ctrl + Z lembra.
const LEMBRA: usize = 60;

/// Onde está o cursor e onde a seleção começou, contados em letras.
#[derive(Default)]
pub struct Campo {
    pos: usize, ancora: usize,
    /// O texto como a caixa o deixou: se mudou por fora, o cursor vai para o fim e não há o que desfazer.
    visto: String, voltas: Vec<(String, usize)>, seguida: bool,
    /// A caixa na janela, o tamanho da letra, se tem várias linhas e quanto o texto rolou.
    lugar: Option<(R, f32, bool)>, rol: f32, segue: bool,
    arrasta: bool,
    /// Último clique: quando, onde e quantos seguidos.
    clique: (u64, f32, u32),
}
/// O que uma tecla fez na caixa.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fez { Nada, Moveu, Mudou }

fn byte(s: &str, n: usize) -> usize { s.char_indices().nth(n).map_or(s.len(), |c| c.0) }
fn em_16(s: &str, n: usize) -> usize { s.chars().take(n).map(char::len_utf16).sum() }
fn de_16(s: &str, u: usize) -> usize { s.chars().scan(0, |a, c| { *a += c.len_utf16(); Some(*a) }).take_while(|a| *a <= u).count() }
/// Uma linha vazia no fim só tem altura com algo nela.
fn com_fim(s: &str) -> String { if s.is_empty() || s.ends_with('\n') { format!("{s}\u{200B}") } else { s.into() } }
/// Do ponto `p`, o começo da palavra de antes ou o fim da de depois.
fn palavra(s: &str, p: usize, frente: bool) -> usize {
    let v: Vec<char> = s.chars().collect();
    let mut p = p.min(v.len());
    if frente {
        while p < v.len() && v[p].is_whitespace() { p += 1; }
        while p < v.len() && !v[p].is_whitespace() { p += 1; }
    } else {
        while p > 0 && v[p - 1].is_whitespace() { p -= 1; }
        while p > 0 && !v[p - 1].is_whitespace() { p -= 1; }
    }
    p
}
/// Começo e fim da linha em que está `p`.
fn linha(s: &str, p: usize) -> (usize, usize) {
    let v: Vec<char> = s.chars().collect();
    let p = p.min(v.len());
    (v[..p].iter().rposition(|c| *c == '\n').map_or(0, |i| i + 1), v[p..].iter().position(|c| *c == '\n').map_or(v.len(), |i| p + i))
}
pub fn apertada(k: VIRTUAL_KEY) -> bool { unsafe { GetKeyState(k.0 as i32) < 0 } }

impl Campo {
    /// Um desenho novo começou: a caixa só vale se aparecer nele.
    pub fn sumir(&mut self) { self.lugar = None; }
    fn cabe(&mut self, s: &str) {
        if self.visto == s { return; }
        self.visto = s.into();
        self.voltas.clear();
        (self.seguida, self.segue) = (false, true);
        self.ir(s.chars().count(), false);
    }
    fn faixa(&self) -> (usize, usize) { (self.pos.min(self.ancora), self.pos.max(self.ancora)) }
    pub fn tem_selecao(&self) -> bool { self.pos != self.ancora }
    fn tudo(&mut self, s: &str) { (self.ancora, self.pos) = (0, s.chars().count()); }
    fn ir(&mut self, p: usize, estende: bool) { self.pos = p; if !estende { self.ancora = p; } }
    fn escolhido(&self, s: &str) -> String { let (a, b) = self.faixa(); s[byte(s, a)..byte(s, b)].to_string() }
    /// Guarda o texto de antes de uma mudança. Letras digitadas em seguida contam como uma só.
    fn lembrar(&mut self, s: &str, digitando: bool) {
        if digitando && self.seguida && !self.tem_selecao() { return; }
        self.voltas.push((s.into(), self.pos));
        if self.voltas.len() > LEMBRA { self.voltas.remove(0); }
        self.seguida = digitando;
    }
    fn desfazer(&mut self, s: &mut String) { if let Some((t, p)) = self.voltas.pop() { *s = t; self.ir(p, false); } self.seguida = false; }
    /// Tira o que está selecionado; devolve se havia algo.
    fn tirar(&mut self, s: &mut String) -> bool {
        let (a, b) = self.faixa();
        s.replace_range(byte(s, a)..byte(s, b), "");
        self.ir(a, false);
        a != b
    }
    /// Põe `novo` no lugar da seleção, até o texto ter `max` letras.
    fn escrever(&mut self, s: &mut String, novo: &str, max: usize) {
        self.tirar(s);
        let novo: String = novo.chars().take(max.saturating_sub(s.chars().count())).collect();
        s.insert_str(byte(s, self.pos), &novo);
        self.ir(self.pos + novo.chars().count(), false);
    }
    fn apagar(&mut self, s: &mut String, frente: bool) {
        if !self.tem_selecao() { self.pos = if frente { (self.pos + 1).min(s.chars().count()) } else { self.pos.saturating_sub(1) }; }
        self.tirar(s);
    }
    /// Teclas que movem o cursor. `lista`: no fim do texto e sem seleção, as setas são da lista de aplicativos.
    fn mover(&mut self, s: &str, k: VIRTUAL_KEY, (ctrl, shift): (bool, bool), lista: bool, linhas: bool) -> bool {
        let (n, (a, b)) = (s.chars().count(), self.faixa());
        if n == 0 { return false; }
        if lista && !ctrl && !shift && a == b && self.pos == n && matches!(k, VK_LEFT | VK_RIGHT) { return false; }
        let p = match k {
            VK_HOME => if linhas && !ctrl { linha(s, self.pos).0 } else { 0 },
            VK_END => if linhas && !ctrl { linha(s, self.pos).1 } else { n },
            VK_LEFT | VK_RIGHT if ctrl => palavra(s, self.pos, k == VK_RIGHT),
            // Sem Shift, a seta desfaz a seleção na ponta dela.
            VK_LEFT if !shift && a != b => a,
            VK_RIGHT if !shift && a != b => b,
            VK_LEFT => self.pos.saturating_sub(1),
            VK_RIGHT => (self.pos + 1).min(n),
            _ => return false,
        };
        self.ir(p, shift);
        true
    }

    /// Letras e Ctrl com letra. `max` é o limite digitando e colando; `vale` diz que letras a caixa aceita.
    pub fn letra(&mut self, s: &mut String, l: char, max: (usize, usize), vale: &dyn Fn(char) -> bool) -> Fez {
        self.cabe(s);
        let (antes, sel) = (s.clone(), self.tem_selecao());
        let volta = (self.pos, self.ancora);
        let linhas = vale('\n');
        match l {
            '\u{1}' => self.tudo(s),
            '\u{1a}' => self.desfazer(s),
            '\u{3}' | '\u{18}' => {
                let e = self.escolhido(s).replace('\n', "\r\n");
                if !e.is_empty() && widgets::copiar(&e) && l == '\u{18}' { self.lembrar(s, false); self.tirar(s); }
            }
            '\u{16}' => if let Some(v) = widgets::colado() {
                let v: String = if linhas { v.chars().filter(|c| vale(*c)).collect() } else { v.trim().chars().filter(|c| vale(*c)).collect() };
                self.lembrar(s, false);
                self.escrever(s, &v, max.1);
            },
            '\u{8}' => { self.lembrar(s, false); self.apagar(s, false); }
            // Ctrl + Backspace apaga a palavra de antes.
            '\u{7f}' => { self.lembrar(s, false); if !sel { self.pos = palavra(s, self.pos, false); } self.tirar(s); }
            '\r' if linhas => { self.lembrar(s, false); self.escrever(s, "\n", max.1); }
            l if vale(l) && !l.is_control() => if sel || s.chars().count() < max.0 { self.lembrar(s, true); self.escrever(s, l.encode_utf8(&mut [0; 4]), max.1); },
            _ => return Fez::Nada,
        }
        self.segue = true;
        if *s != antes { self.visto = s.clone(); return Fez::Mudou; }
        // Nada mudou no texto: não há o que desfazer.
        if self.voltas.last().is_some_and(|v| v.0 == *s && !self.seguida) { self.voltas.pop(); }
        if volta != (self.pos, self.ancora) { Fez::Moveu } else { Fez::Nada }
    }
    /// Setas, Home, End e Delete.
    pub fn tecla(&mut self, tela: &Tela, s: &mut String, k: VIRTUAL_KEY, lista: bool) -> Fez {
        self.cabe(s);
        let (mods, bloco) = ((apertada(VK_CONTROL), apertada(VK_SHIFT)), self.lugar.filter(|l| l.2));
        self.segue = true;
        if k == VK_DELETE {
            if s.is_empty() { return Fez::Nada; }
            let antes = s.clone();
            self.lembrar(s, false);
            self.apagar(s, true);
            if *s == antes { self.voltas.pop(); return Fez::Moveu; }
            self.visto = s.clone();
            return Fez::Mudou;
        }
        if let (VK_UP | VK_DOWN, Some((r, tam, _))) = (k, bloco) {
            let v = com_fim(s);
            let (x, y, h) = tela.lugar_do_cursor(&v, tam, r.w, em_16(s, self.pos));
            let y = y + if k == VK_UP { -h / 2.0 } else { h * 1.5 };
            let p = if y < 0.0 { 0 } else { de_16(s, tela.posicao_no_texto(&v, tam, r.w, x, y)) };
            self.ir(p, mods.1);
            return Fez::Moveu;
        }
        if self.mover(s, k, mods, lista, bloco.is_some()) { self.seguida = false; Fez::Moveu } else { Fez::Nada }
    }

    /// Desenha uma linha de texto na caixa `area`, com o cursor e a seleção; vazia, mostra `dica`.
    pub fn pintar(&mut self, t: &Tela, s: &str, area: R, tam: f32, dica: &str) {
        self.cabe(s);
        self.lugar = Some((area, tam, false));
        let (alto, meio) = (tam + 3.0, area.y + area.h / 2.0);
        if s.is_empty() {
            self.rol = 0.0;
            t.texto(dica, area, Fonte::Normal, tam, Lado::Esq, SUAVE);
            return t.caixa(R::new(area.x - 2.0, meio - alto / 2.0, 1.5, alto), 0.0, REALCE);
        }
        let x = |p: usize| t.x_da_letra(s, tam, p);
        let (cur, fim, (a, b)) = (x(self.pos), x(s.chars().count()), self.faixa());
        // O texto comprido rola para o cursor ficar à vista.
        self.rol = self.rol.clamp((cur - area.w + 3.0).max(0.0), cur).min((fim - area.w + 3.0).max(0.0));
        let x0 = area.x - self.rol;
        t.recortar(R::new(area.x - 2.0, area.y, area.w + 4.0, area.h), 0.0);
        if a != b { let (xa, xb) = (x(a), x(b)); t.caixa(R::new(x0 + xa, meio - alto / 2.0 - 2.0, xb - xa, alto + 4.0), 3.0, com_alfa(REALCE, 0.45)); }
        t.linha(s, x0, area.y, area.h, tam, BRANCO);
        t.caixa(R::new(x0 + cur, meio - alto / 2.0, 1.5, alto), 0.0, REALCE);
        t.soltar();
    }
    /// Desenha um texto de várias linhas, rolando para o cursor ficar à vista.
    pub fn pintar_bloco(&mut self, t: &Tela, s: &str, a: R, tam: f32, dica: &str) {
        self.cabe(s);
        self.lugar = Some((a, tam, true));
        let v = com_fim(s);
        let (cx, cy, ch) = t.lugar_do_cursor(&v, tam, a.w, em_16(s, self.pos));
        let alt = t.medir_bloco(&v, tam, a.w);
        if self.segue { self.rol = self.rol.clamp((cy + ch - a.h).max(0.0), cy.max((cy + ch - a.h).max(0.0))); self.segue = false; }
        self.rol = self.rol.clamp(0.0, (alt - a.h).max(0.0));
        t.recortar(a.folga(2.0), 0.0);
        if s.is_empty() { t.texto(dica, R::new(a.x, a.y, a.w, 20.0), Fonte::Normal, tam, Lado::Esq, SUAVE); }
        let (i, f) = self.faixa();
        if i != f { t.marcar(&v, tam, a.w, (em_16(s, i), em_16(s, f)), (a.x, a.y - self.rol), com_alfa(REALCE, 0.45)); }
        t.texto(&v, R::new(a.x, a.y - self.rol, a.w, alt + 6.0), Fonte::Corrido, tam, Lado::Esq, BRANCO);
        t.caixa(R::new(a.x + cx, a.y + cy - self.rol + 1.0, 1.5, ch - 2.0), 0.0, REALCE);
        t.soltar();
    }

    pub fn dentro(&self, x: f32, y: f32) -> bool { self.lugar.is_some_and(|(r, _, _)| r.folga(4.0).contem((x, y))) }
    /// A letra mais perto do ponto.
    fn letra_em(&self, tela: &Tela, s: &str, x: f32, y: f32) -> usize {
        match self.lugar {
            Some((r, tam, true)) => { let v = com_fim(s); de_16(s, tela.posicao_no_texto(&v, tam, r.w, x - r.x, y - r.y + self.rol)) }
            Some((r, tam, false)) => tela.letra_em(s, tam, x - r.x + self.rol),
            None => 0,
        }
    }
    /// Clique na caixa: põe o cursor ali; dois seguidos escolhem a palavra e três, tudo (ou a linha). Com Shift, estende.
    pub fn pegar(&mut self, tela: &Tela, s: &str, x: f32, y: f32) -> bool {
        if !self.dentro(x, y) { return false; }
        self.cabe(s);
        let (p, agora) = (self.letra_em(tela, s, x, y), unsafe { GetTickCount64() });
        let bloco = self.lugar.is_some_and(|l| l.2);
        let seguido = agora.saturating_sub(self.clique.0) <= unsafe { GetDoubleClickTime() } as u64 && (x - self.clique.1).abs() < 5.0;
        let n = if seguido { self.clique.2 % 3 + 1 } else { 1 };
        self.clique = (agora, x, n);
        match n {
            1 => self.ir(p, apertada(VK_SHIFT)),
            2 => { let a = palavra(s, (p + 1).min(s.chars().count()), false).min(p); (self.ancora, self.pos) = (a, palavra(s, a, true)); }
            _ if bloco => (self.ancora, self.pos) = linha(s, p),
            _ => self.tudo(s),
        }
        (self.arrasta, self.seguida) = (n == 1, false);
        true
    }
    /// O mouse andou com o botão apertado: a seleção vai até ele. `None` se não é um arraste da caixa.
    pub fn puxar(&mut self, tela: &Tela, s: &str, x: f32, y: f32) -> Option<bool> {
        if !self.arrasta { return None; }
        let p = self.letra_em(tela, s, x, y);
        let mudou = p != self.pos;
        // Fora da caixa, o texto rola até a ponta da seleção.
        if mudou { (self.pos, self.segue) = (p, true); }
        Some(mudou)
    }
    pub fn soltar(&mut self) { self.arrasta = false; }
}

impl App {
    /// A caixa de busca do launcher, da pesquisa, da central e dos espaços.
    pub fn caixa_busca(&mut self, t: &Tela, area: R, tam: f32, dica: &'static str) { let l = &mut self.lanc; l.campo.pintar(t, &l.busca, area, tam, dica); }
    /// O mouse está sobre uma caixa de texto da janela `j`?
    pub fn no_campo(&self, j: usize, x: f32, y: f32) -> bool { match j { 3 => self.lanc.campo.dentro(x, y), 1 => self.wd.caixa.dentro(x, y) || self.nota_dentro(x, y), _ => false } }
    pub fn campo_pegar(&mut self, j: usize, x: f32, y: f32) -> bool {
        let t = self.tela.clone();
        match j { 3 => self.lanc.campo.pegar(&t, &self.lanc.busca, x, y), 1 => self.wd.caixa.pegar(&t, &self.wd.campo, x, y) || self.nota_pegar(x, y), _ => false }
    }
    pub fn campo_puxar(&mut self, j: usize, x: f32, y: f32) -> bool {
        let t = self.tela.clone();
        let r = match j { 3 => self.lanc.campo.puxar(&t, &self.lanc.busca, x, y), 1 => self.wd.caixa.puxar(&t, &self.wd.campo, x, y).or_else(|| self.nota_puxar(x, y)), _ => None };
        if r == Some(true) { self.pedir(j); }
        r.is_some()
    }
    pub fn campo_soltar(&mut self) { self.lanc.campo.soltar(); self.wd.caixa.soltar(); self.nt.soltar(); }

    /// Letra na busca. Devolve se o texto mudou.
    pub fn campo_letra(&mut self, l: char) -> bool {
        // Aqui Ctrl + Backspace e Esc limpam tudo.
        if l == '\u{7f}' { self.lanc.campo.tudo(&self.lanc.busca); }
        let f = self.lanc.campo.letra(&mut self.lanc.busca, l, (DIGITA, COLA), &|c| !c.is_control());
        if f == Fez::Moveu { self.pedir_quadro(); }
        f == Fez::Mudou
    }
    /// Devolve se a tecla era da caixa de busca.
    pub fn campo_tecla(&mut self, k: VIRTUAL_KEY) -> bool {
        let t = self.tela.clone();
        let lista = self.lanc.aba == 0;
        match self.lanc.campo.tecla(&t, &mut self.lanc.busca, k, lista) {
            Fez::Nada => return false,
            Fez::Moveu => self.pedir_quadro(),
            Fez::Mudou => self.texto_mudou(),
        }
        true
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn no_fim(s: &str) -> Campo { let mut c = Campo::default(); c.cabe(s); c }
    fn anda(c: &mut Campo, s: &str, k: VIRTUAL_KEY, ctrl: bool, shift: bool) -> bool { c.mover(s, k, (ctrl, shift), false, false) }
    fn digita(c: &mut Campo, s: &mut String, t: &str) { for l in t.chars() { c.letra(s, l, (100, COLA), &|c| c == '\n' || !c.is_control()); } }
    #[test]
    fn escolher_e_trocar() {
        let mut s = String::from("bloco de ação");
        let mut c = no_fim(&s);
        c.tudo(&s);
        assert_eq!(c.escolhido(&s), "bloco de ação");
        c.escrever(&mut s, "é", COLA); // digitar por cima troca tudo
        assert_eq!((s.as_str(), c.pos, c.ancora), ("é", 1, 1));
        c.tudo(&s);
        c.apagar(&mut s, false);
        assert_eq!((s.as_str(), c.pos), ("", 0));
        c.apagar(&mut s, false); // vazio não quebra
        c.escrever(&mut s, &"a".repeat(400), COLA);
        assert_eq!(s.len(), COLA);
    }
    #[test]
    fn no_meio_do_texto() {
        let mut s = String::from("maça boa");
        let mut c = no_fim(&s);
        assert!(anda(&mut c, &s, VK_LEFT, true, false) && c.pos == 5);
        assert!(anda(&mut c, &s, VK_LEFT, false, true) && anda(&mut c, &s, VK_LEFT, false, true));
        assert_eq!(c.escolhido(&s), "a ");
        assert!(anda(&mut c, &s, VK_LEFT, false, false) && c.faixa() == (3, 3));
        c.apagar(&mut s, true);
        c.escrever(&mut s, "ã", COLA);
        assert_eq!(s, "maçã boa");
        assert!(anda(&mut c, &s, VK_HOME, false, true));
        assert_eq!(c.escolhido(&s), "maçã");
        s.clear(); // apagado por fora
        c.cabe(&s);
        assert_eq!(c.faixa(), (0, 0));
    }
    #[test]
    fn setas_da_lista() {
        let s = "abc";
        let mut c = no_fim(s);
        let mut m = |k, shift| c.mover(s, k, (false, shift), true, false);
        assert!(!m(VK_RIGHT, false) && !m(VK_LEFT, false)); // vão para a lista
        assert!(m(VK_LEFT, true) && m(VK_LEFT, false) && m(VK_LEFT, false) && !m(VK_UP, false));
        assert_eq!(c.pos, 1);
        assert!(!anda(&mut no_fim(""), "", VK_HOME, false, false));
        assert_eq!((palavra("um dois", 4, false), palavra("um dois", 0, true), palavra("um dois", 2, true)), (3, 2, 7));
    }
    #[test]
    fn desfazer_e_linhas() {
        let mut s = String::new();
        let mut c = no_fim("");
        digita(&mut c, &mut s, "pão\re leite");
        assert_eq!((s.as_str(), linha(&s, 5), linha(&s, 1)), ("pão\ne leite", (4, 11), (0, 3)));
        assert!(c.mover(&s, VK_HOME, (false, false), false, true) && c.pos == 4);
        digita(&mut c, &mut s, "\u{1}x"); // selecionar tudo e escrever por cima
        assert_eq!(s, "x");
        digita(&mut c, &mut s, "\u{1a}");
        assert_eq!(s, "pão\ne leite");
        digita(&mut c, &mut s, "\u{1a}");
        assert_eq!(s, "pão\n"); // o que foi digitado junto volta junto
        digita(&mut c, &mut s, "\u{1a}\u{1a}\u{1a}\u{1a}");
        assert_eq!(s, "");
        // Outro texto na mesma caixa: o desfazer não traz o antigo.
        digita(&mut c, &mut s, "nota a");
        s = "nota b".into();
        digita(&mut c, &mut s, "\u{1a}");
        assert_eq!((s.as_str(), c.pos), ("nota b", 6));
        digita(&mut c, &mut s, "\u{7f}");
        assert_eq!(s, "nota ");
        assert_eq!((em_16("a😀b", 2), de_16("a😀b", 3), de_16("a😀b", 2)), (3, 2, 1));
    }
}
