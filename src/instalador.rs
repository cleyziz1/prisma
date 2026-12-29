//! A janela do instalador, das boas-vindas e do desinstalador. É o próprio prisma.exe: com "instalar" no
//! nome ou aberto pela primeira vez, ele mostra o que faz e pergunta antes de mudar qualquer coisa no PC.
//! O andamento é o símbolo do Prisma: a luz entra, atravessa o prisma e sai em cores.
use super::*;
use instalar::{Andamento, Escolha, Lugares};
use logo::{CIANO, ESPECTRO, LILAS, Luz, ROSA};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Modo { Instalar, Loja, Remover }

const L: f32 = 720.0;
const H: f32 = 500.0;
const M: f32 = 30.0; // espaço da sombra em volta
const NOITE: Cor = cor(0x07080D, 1.0);
const TINTA: Cor = cor(0xF4F6FB, 1.0);
const CINZA: Cor = cor(0x9CA6BC, 1.0);
const FIO: Cor = cor(0xFFFFFF, 0.10);
const FORMATOS: [&str; 4] = ["Cápsulas", "Unida", "Compacta", "Inteira"];
/// Os mesmos temas da vitrine do site.
const TEMAS: [u8; 7] = [0, 1, 10, 11, 12, 13, 14];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Clique { Fechar, Comecar, Voltar, Seguir, Portatil, Formato(u8), Tema(u8), Inicia, Menu, Guardar, Abrir, Idioma(u8) }

/// Um valor que chega ao alvo com um leve balanço, como as molas do launcher.
#[derive(Clone, Copy)]
struct Mola { v: f32, vel: f32, alvo: f32, k: f32 }
impl Mola {
    fn em(v: f32) -> Mola { Mola { v, vel: 0.0, alvo: v, k: 190.0 } }
    fn dura(v: f32) -> Mola { Mola { k: 420.0, ..Mola::em(v) } }
    fn anda(&mut self, dt: f32) -> bool {
        // Passos curtos: um quadro atrasado não faz a mola disparar.
        let n = (dt / 0.004).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as usize { self.vel += (self.k * (self.alvo - self.v) - 1.62 * self.k.sqrt() * self.vel) * h; self.v += self.vel * h; }
        // O que é medido em pontos da tela chega antes: menos de um quinto de ponto não se vê.
        let perto = 0.0008 * (1.0 + 0.5 * self.alvo.abs());
        if (self.alvo - self.v).abs() < perto && self.vel.abs() < 12.0 * perto { self.v = self.alvo; self.vel = 0.0; return false; }
        true
    }
}

/// A barra em miniatura de cada formato: largura do meio, da música e do relógio, vão, raio, distância do fim, e quanto é uma peça só.
fn forma(f: u8) -> [f32; 7] {
    match f { 0 => [196.0, 104.0, 92.0, 8.0, 17.0, 9.0, 0.0], 1 => [196.0, 104.0, 92.0, 0.0, 17.0, 9.0, 1.0], 2 => [172.0, 0.0, 0.0, 0.0, 17.0, 9.0, 1.0], _ => [330.0, 150.0, 176.0, 0.0, 0.0, 0.0, 1.0] }
}
fn cores(tema: u8) -> [f32; 10] {
    let p = temas::paleta(tema, None, false);
    let mut v = [0.0; 10];
    v[..3].copy_from_slice(&p.painel[..3]);
    v[3..6].copy_from_slice(&p.realce[..3]);
    v[6..9].copy_from_slice(&p.base[..3]);
    v[9] = p.claro as u8 as f32;
    v
}

struct Janela {
    t: Tela, sup: Superficie, esc: f32, modo: Modo, lugares: Lugares, temas: Vec<u8>, existe: bool, portatil: bool, e: Escolha,
    pag: Mola, logo: [Mola; 3], entra: Mola, sai: Mola, mini: Vec<Mola>, tons: Vec<Mola>, abre: Mola, feito: Mola, chaves: [Mola; 3],
    sobre: HashMap<Clique, Mola>, alvos: Vec<(R, Clique)>, mouse: Option<(f32, f32)>, apertado: Option<Clique>, foco: Option<Clique>, teclado: bool,
    obra: Option<Arc<Mutex<Andamento>>>, erro: Option<String>, passo: &'static str, mostrado: f32, ultimo: Instant, inicio: Instant, parado: bool,
    fim: bool, resposta: bool, arrastar: bool,
}
thread_local!(static J: RefCell<Option<Janela>> = const { RefCell::new(None) });

fn lerp(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
fn suave(k: f32) -> f32 { let k = k.clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }

impl Janela {
    /// Com as animações do Windows desligadas, o tempo da decoração não passa.
    fn agora(&self) -> f32 { if self.parado { 2.0 } else { self.inicio.elapsed().as_secs_f32() } }
    fn pagina(&self) -> usize { self.pag.alvo as usize }
    fn ir(&mut self, p: usize) {
        self.pag.alvo = p as f32;
        let (x, y, l) = match p { 0 => (360.0, 132.0, 168.0), 1 => (50.0, 40.0, 46.0), 2 => (360.0, 196.0, 190.0), _ => (360.0, 142.0, 168.0) };
        for (m, v) in self.logo.iter_mut().zip([x, y, l]) { m.alvo = v; }
        self.foco = None;
        // Na obra a luz mostra o andamento; nas outras páginas ela fica acesa.
        if p != 2 { self.entra.alvo = 1.0; }
    }
    fn clicar(&mut self, c: Clique) {
        match c {
            Clique::Fechar => if self.obra.is_none() { self.fim = true; },
            Clique::Comecar => { self.portatil = false; self.ir(1); }
            Clique::Portatil => { self.portatil = true; self.ir(1); }
            Clique::Voltar => { self.erro = None; self.ir(if self.pagina() == 2 && self.modo != Modo::Remover { 1 } else { 0 }); }
            Clique::Formato(f) => { self.e.formato = f; for (m, v) in self.mini.iter_mut().zip(forma(f)) { m.alvo = v; } }
            Clique::Tema(n) => { self.e.tema = n; for (m, v) in self.tons.iter_mut().zip(cores(n)) { m.alvo = v; } }
            Clique::Inicia => { self.e.inicia ^= true; self.chaves[0].alvo = self.e.inicia as u8 as f32; }
            Clique::Menu => { self.e.menu ^= true; self.chaves[1].alvo = self.e.menu as u8 as f32; }
            Clique::Guardar => { self.e.guardar ^= true; self.chaves[2].alvo = self.e.guardar as u8 as f32; }
            Clique::Idioma(i) => {
                self.e.idioma = i;
                idioma::usar(i);
                unsafe { let _ = SetWindowTextW(self.sup.hwnd, &windows::core::HSTRING::from(titulo(self.modo))); }
            }
            Clique::Abrir => { self.resposta = true; self.fim = true; }
            Clique::Seguir => if self.modo == Modo::Loja || self.portatil { self.usar_aqui(); } else { self.trabalhar(); },
        }
    }
    /// Sem instalar: guarda as escolhas ao lado do programa e abre a barra.
    fn usar_aqui(&mut self) {
        let mut c = Config::ler();
        c.mudar(Op::Formato, self.e.formato);
        c.mudar(Op::Tema, self.e.tema);
        c.mudar(Op::Idioma, self.e.idioma);
        c.salvar();
        if config::inicia_com_windows() != self.e.inicia { let _ = config::alternar_inicio(); }
        self.clicar(Clique::Abrir);
    }
    fn trabalhar(&mut self) {
        self.erro = None;
        (self.mostrado, self.passo) = (0.0, "");
        let apaga = self.modo != Modo::Remover;
        for m in [&mut self.entra, &mut self.sai] { m.alvo = if apaga { 0.0 } else { 1.0 }; }
        self.ir(2);
        let (e, remover) = (self.e, self.modo == Modo::Remover);
        self.obra = Some(instalar::em_outra_linha(move |v| {
            let l = Lugares::achar();
            // A luz se apaga antes de começar a contar.
            std::thread::sleep(Duration::from_millis(450));
            if remover {
                let eu = std::env::current_exe().map_err(|_| "Não achei o programa")?;
                // Aberto de dentro da pasta, ele a seguraria.
                let _ = std::env::set_current_dir(std::env::temp_dir());
                instalar::remover(&l, &eu, e.guardar, v)
            } else { instalar::instalar(&l, e, v) }
        }));
    }
    fn acompanhar(&mut self, dt: f32) {
        let Some(o) = &self.obra else { return };
        let (parte, fim) = { let mut a = o.lock().unwrap(); if let Some(p) = a.passos.iter().rfind(|p| p.0 <= self.mostrado) { self.passo = p.1; } (a.parte, if self.mostrado >= 0.999 || matches!(a.fim, Some(Err(_))) { a.fim.take() } else { None }) };
        // A luz anda num ritmo que dá para ver, mas nunca passa do que já foi feito.
        self.mostrado = (self.mostrado + dt * if self.parado { 9.0 } else { 0.42 }).min(parte);
        if self.mostrado > 0.0 {
            let p = if self.modo == Modo::Remover { 1.0 - self.mostrado } else { self.mostrado };
            (self.entra.alvo, self.sai.alvo) = ((p / 0.45).min(1.0), ((p - 0.45) / 0.55).max(0.0));
        }
        match fim {
            Some(Ok(())) => { self.obra = None; self.feito = Mola { k: 90.0, alvo: 1.0, ..Mola::em(0.0) }; self.ir(3); if self.modo == Modo::Remover { self.entra.alvo = 0.0; } }
            Some(Err(s)) => { self.obra = None; self.erro = Some(s); }
            None => {}
        }
    }
    /// Um passo no tempo; devolve se algo ainda se move.
    fn andar(&mut self) -> bool {
        let dt = self.ultimo.elapsed().as_secs_f32().min(0.05);
        self.ultimo = Instant::now();
        self.acompanhar(dt);
        for (_, c) in &self.alvos { self.sobre.entry(*c).or_insert(Mola::dura(0.0)); }
        let quem = self.mouse.and_then(|p| self.alvos.iter().rev().find(|(r, _)| r.contem(p)).map(|x| x.1));
        let aperta = self.apertado;
        for (c, m) in &mut self.sobre { m.alvo = if aperta == Some(*c) && quem == aperta { -0.6 } else if quem == Some(*c) { 1.0 } else { 0.0 }; }
        let parado = self.parado;
        // As cores só saem depois que a luz chega ao prisma.
        if self.pagina() != 2 { self.sai.alvo = if self.entra.v > 0.8 && self.entra.alvo > 0.0 { 1.0 } else { 0.0 }; }
        let mut vivo = self.obra.is_some();
        let soltas = [&mut self.pag, &mut self.entra, &mut self.sai, &mut self.abre, &mut self.feito].into_iter().chain(&mut self.logo).chain(&mut self.mini).chain(&mut self.tons).chain(&mut self.chaves).chain(self.sobre.values_mut());
        for m in soltas { if parado { m.v = m.alvo; m.vel = 0.0; } else { vivo |= m.anda(dt); } }
        vivo
    }

    fn sob(&self, c: Clique) -> f32 { self.sobre.get(&c).map_or(0.0, |m| m.v) }
    /// Posição e opacidade do item `i` da página `p`: um chega depois do outro, e quem sai vai para o lado contrário.
    fn item(&self, p: usize, i: usize) -> Option<f32> {
        let d = p as f32 - self.pag.v;
        let k = 1.0 - d.abs() * (2.0 + 0.14 * i as f32);
        if k <= 0.01 { return None; }
        self.t.deslocar((M + d * (90.0 + 34.0 * i as f32), M));
        Some(suave(k))
    }
    fn alvo(&mut self, p: usize, r: R, c: Clique) { if self.pagina() == p { self.alvos.push((r, c)); } }
    fn anel(&self, r: R, raio: f32, c: Clique, a: f32) { if self.teclado && self.foco == Some(c) { self.t.contorno(r.folga(3.5), raio + 3.5, 2.0, com_alfa(TINTA, 0.9 * a)); } }
    fn principal(&mut self, p: usize, r: R, s: &str, c: Clique, a: f32) {
        self.alvo(p, r, c);
        let k = self.sob(c);
        let r = r.folga(1.6 * k);
        let raio = r.h / 2.0;
        let t = &self.t;
        t.brilho((r.x + r.w * 0.3, r.y + r.h * 0.75), r.w * 0.62, r.h * 1.25, com_alfa(CIANO, (0.20 + 0.14 * k.max(0.0)) * a));
        t.brilho((r.x + r.w * 0.78, r.y + r.h * 0.75), r.w * 0.5, r.h * 1.2, com_alfa(ROSA, (0.14 + 0.12 * k.max(0.0)) * a));
        t.caixa_faixa(r, raio, (r.x, r.y), (r.x + r.w, r.y + r.h), &ESPECTRO.map(|(x, c)| (x, com_alfa(c, a))));
        if k > 0.0 { t.caixa(r, raio, cor(0xFFFFFF, 0.14 * k * a)); }
        t.texto(s, r, Fonte::Forte, 15.0, Lado::Centro, cor(0x060911, a));
        self.anel(r, raio, c, a);
    }
    fn discreto(&mut self, p: usize, r: R, s: &str, c: Clique, a: f32, caixa: bool) {
        self.alvo(p, r, c);
        let k = self.sob(c);
        let q = r.folga(1.2 * k);
        if caixa { self.t.caixa(q, q.h / 2.0, cor(0xFFFFFF, (0.06 + 0.06 * k.max(0.0)) * a)); self.t.contorno(q, q.h / 2.0, 1.0, com_alfa(FIO, 0.12 * a)); }
        self.t.texto(s, q, Fonte::Normal, 14.0, Lado::Centro, com_alfa(if caixa { TINTA } else { CINZA }, (if caixa { 1.0 } else { 0.8 + 0.2 * k.max(0.0) }) * a));
        self.anel(q, q.h / 2.0, c, a);
    }
    fn chave(&mut self, p: usize, r: R, s: &str, n: usize, c: Clique, a: f32) {
        self.alvo(p, r, c);
        let (k, v, t) = (self.sob(c).max(0.0), self.chaves[n].v, &self.t);
        t.caixa(r, 14.0, cor(0xFFFFFF, (0.05 + 0.04 * k) * a));
        t.contorno(r, 14.0, 1.0, com_alfa(FIO, 0.10 * a));
        t.texto(s, R::new(r.x + 16.0, r.y, r.w - 80.0, r.h), Fonte::Normal, 13.5, Lado::Esq, com_alfa(TINTA, a));
        let b = R::new(r.x + r.w - 54.0, r.y + (r.h - 22.0) / 2.0, 40.0, 22.0);
        t.caixa(b, 11.0, cor(0xFFFFFF, 0.14 * a));
        let l = v.clamp(0.0, 1.0);
        if l > 0.01 { t.caixa_faixa(b, 11.0, (b.x, 0.0), (b.x + b.w, 0.0), &[(0.0, com_alfa(CIANO, l * a)), (1.0, com_alfa(LILAS, l * a))]); }
        // O botão estica no caminho, como uma gota.
        let e = 16.0 + (self.chaves[n].vel.abs() * 0.7).min(6.0);
        let x = (b.x + 3.0 + 18.0 * v).min(b.x + b.w - e - 2.0).max(b.x + 2.0);
        t.caixa(R::new(x, b.y + 3.0, e, 16.0), 8.0, com_alfa(TINTA, a));
        self.anel(r, 14.0, c, a);
    }

    /// Uma tela de brinquedo com a barra que está sendo escolhida.
    fn miniatura(&self, r: R, a: f32) {
        let (t, s) = (&self.t, self.agora());
        let v = |i: usize| self.mini[i].v;
        let c = |i: usize, al: f32| { let x = |j: usize| self.tons[i + j].v.clamp(0.0, 1.0); [x(0), x(1), x(2), al * a] };
        let claro = self.tons[9].v.clamp(0.0, 1.0);
        t.recortar(r, 18.0);
        let mist = |de: u32, para: Cor, k: f32| { let d = cor(de, a); [0, 1, 2, 3].map(|i| if i == 3 { a } else { lerp(d[i], para[i], k) }) };
        t.caixa_faixa(r, 0.0, (r.x, r.y), (r.x + r.w, r.y + r.h), &[(0.0, mist(0x101A33, cor(0xBFD3EE, 1.0), claro)), (1.0, mist(0x070A14, cor(0xE9EEF8, 1.0), claro))]);
        t.brilho((r.x + r.w * 0.22, r.y + r.h * 0.4), r.w * 0.5, r.h * 1.1, c(3, 0.16));
        // Fitas de luz, como o fundo do site; andam devagar.
        for (n, cc) in [CIANO, LILAS, ROSA].into_iter().enumerate() {
            let n = n as f32;
            let onda = |x: f32, d: f32| r.y + r.h * (0.50 + 0.07 * n) + (x * 0.0125 + s * 0.35 + n * 1.3).sin() * 30.0 + (x * 0.0052 - s * 0.22 + n).sin() * 20.0 + d * (0.55 + 0.45 * (x * 0.017 + s * 0.5 + n).cos());
            let (mut p, mut q) = (vec![], vec![]);
            for i in 0..=44 { let x = r.x + r.w * i as f32 / 44.0; p.push((x, onda(x, -17.0))); q.push((x, onda(x, 17.0))); }
            let borda = p.clone();
            p.extend(q.into_iter().rev());
            let (e, d) = ((r.x, 0.0), (r.x + r.w, 0.0));
            t.forma_faixa(&p, e, d, &[(0.0, com_alfa(cc, 0.0)), (0.55, com_alfa(cc, 0.17 * a)), (1.0, com_alfa(cc, 0.30 * a))]);
            t.traco_faixa(&borda, 1.2, e, d, &[(0.0, com_alfa(TINTA, 0.0)), (1.0, com_alfa(TINTA, 0.38 * a))]);
        }
        let tinta = |al: f32| { let k = lerp(0.96, 0.10, claro); [k, k, k, al * a] };
        let meio = r.x + r.w / 2.0;
        // A ilha, no alto, respira com a música.
        let li = 104.0 + 5.0 * (s * 1.1).sin();
        let il = R::new(meio - li / 2.0, r.y + 11.0, li, 24.0);
        t.caixa(il, 12.0, cor(0x050609, 0.94 * a));
        t.caixa(R::new(il.x + 9.0, il.y + 9.0, 6.0, 6.0), 3.0, c(3, 1.0));
        for i in 0..4 { let h = 4.0 + 7.0 * (s * (3.1 + i as f32 * 0.7) + i as f32).sin().abs(); t.caixa(R::new(il.x + il.w - 30.0 + 5.0 * i as f32, il.y + 12.0 - h / 2.0, 2.6, h), 1.3, c(3, 1.0)); }
        // As três peças: música, aplicativos e relógio.
        let (h, y) = (34.0, r.y + r.h - 34.0 - v(5));
        let (wa, wm, wr, vao) = (v(0), v(1).max(0.0), v(2).max(0.0), v(3).max(0.0));
        let xa = meio - wa / 2.0 + (wm - wr) / 2.0 * (1.0 - v(6).clamp(0.0, 1.0)) * 0.0;
        let raio = v(4).max(0.0);
        let uma = v(6).clamp(0.0, 1.0);
        let (pm, pr) = (R::new(xa - vao - wm, y, wm, h), R::new(xa + wa + vao, y, wr, h));
        t.caixa(R::new(pm.x, y, wm + wa + wr + 2.0 * vao, h), raio, c(0, 0.92 * uma));
        for p in [pm, R::new(xa, y, wa, h), pr] { if p.w > 12.0 { t.caixa(p, raio.min(p.w / 2.0), c(0, 0.92 * (1.0 - uma))); } }
        let onda = s * 0.55 % 1.6;
        for i in 0..5 {
            // Uma onda passa pelos ícones, como a do mouse na barra de verdade.
            let d = (onda * 5.0 - 0.5 - i as f32) / 1.1;
            let k = (-d * d).exp() * if self.parado { 0.0 } else { 1.0 };
            let l = 18.0 + 6.0 * k;
            let (cx, by) = (meio + (xa - meio + wa / 2.0) + 30.0 * (i as f32 - 2.0), y + 26.0 - 3.0 * k);
            t.caixa(R::new(cx - l / 2.0, by - l, l, l), l * 0.28, if i == 2 { c(3, 1.0) } else { tinta([0.42, 0.30, 0.0, 0.34, 0.24][i]) });
        }
        let some = |w: f32| suave((w - 60.0) / 40.0);
        if some(wm) > 0.0 {
            let (k, x) = (some(wm), pm.x + 12.0);
            t.caixa(R::new(x, y + 8.0, 18.0, 18.0), 5.0, c(3, 0.8 * k));
            t.caixa(R::new(x + 25.0, y + 11.0, (wm - 56.0).min(50.0), 4.0), 2.0, tinta(0.75 * k));
            t.caixa(R::new(x + 25.0, y + 19.0, (wm - 72.0).min(34.0), 4.0), 2.0, tinta(0.32 * k));
        }
        if some(wr) > 0.0 { t.texto("10:30", R::new(pr.x, y, wr - 14.0, h), Fonte::Forte, 13.0, Lado::Dir, tinta(some(wr))); t.caixa(R::new(pr.x + 13.0, y + 14.0, 7.0, 7.0), 3.5, c(3, some(wr))); }
        t.soltar();
        t.contorno(r, 18.0, 1.0, com_alfa(CIANO, 0.24 * a));
    }

    fn titulo(&self, partes: [&str; 2], y: f32, tam: f32, a: f32) {
        let t = &self.t;
        let (la, lb) = (t.medir(partes[0], Fonte::Titulo, tam, 700.0).0, t.medir(partes[1], Fonte::Titulo, tam, 700.0).0);
        let x = (L - la - lb) / 2.0;
        t.texto(partes[0], R::new(x, y, la + 4.0, tam * 1.5), Fonte::Titulo, tam, Lado::Esq, com_alfa(TINTA, a));
        if lb > 0.0 { t.texto_faixa(partes[1], R::new(x + la, y, lb + 4.0, tam * 1.5), Fonte::Titulo, tam, Lado::Esq, &ESPECTRO.map(|(p, c)| (p, com_alfa(c, a)))); }
    }
    fn centro(&self, s: &str, y: f32, tam: f32, c: Cor) { self.t.texto(s, R::new(30.0, y, L - 60.0, tam * 1.9), Fonte::Normal, tam, Lado::Centro, c); }

    fn desenhar(&mut self) {
        let _m = medir("instalador: quadro");
        self.alvos.clear();
        let s = self.agora();
        self.t.comecar(&self.sup, self.esc);
        self.t.cru(true);
        self.t.deslocar((M, M));
        // A janela abre crescendo de leve.
        let ab = self.abre.v.clamp(0.0, 1.2);
        let k = 0.93 + 0.07 * ab;
        let volta = self.t.escalar(k, (L * (1.0 - k) / 2.0, H * (1.0 - k) / 2.0));
        let base = self.t.desvio();
        let q = R::new(0.0, 0.0, L, H);
        self.t.sombra(q, 28.0);
        self.t.caixa(q, 28.0, NOITE);
        self.t.recortar(q, 28.0);
        let (lx, ly, ls) = (self.logo[0].v, self.logo[1].v, self.logo[2].v);
        let luz = (self.sai.v.clamp(0.0, 1.0) * 0.7 + 0.3) * (ls / 168.0).clamp(0.35, 1.1);
        let ar = 0.5 + 0.5 * (s * 0.8).sin();
        self.t.brilho((lx - 90.0, ly + 10.0), 330.0, 280.0, com_alfa(CIANO, (0.15 + 0.03 * ar) * luz));
        self.t.brilho((lx + 110.0, ly - 10.0), 340.0, 280.0, com_alfa(LILAS, (0.17 + 0.03 * (1.0 - ar)) * luz));
        self.t.brilho((lx + 230.0, ly + 90.0), 260.0, 220.0, com_alfa(ROSA, 0.10 * luz));
        // No meio da janela os feixes vão de ponta a ponta; pequeno, no canto, viram o símbolo comum.
        let e = ls / 128.0;
        let largo = suave((ls - 60.0) / 90.0);
        let l = Luz { entra: self.entra.v, sai: self.sai.v * suave((self.entra.v - 0.8) / 0.15), de: lerp(8.0, 64.0 - (lx + 20.0) / e, largo), ate: lerp(118.0, 64.0 + (L - lx) / e * 0.96, largo) };
        logo::prisma(&self.t, R::new(lx - ls / 2.0, ly - ls / 2.0, ls, ls), l);
        // Ao terminar, um anel de luz se abre a partir do prisma.
        let f = self.feito.v;
        if f > 0.01 && f < 0.99 { let d = 60.0 + 330.0 * f; self.t.contorno(R::new(lx - d, ly - d, 2.0 * d, 2.0 * d), d, 2.0, com_alfa(LILAS, 0.5 * (1.0 - f))); }
        // As páginas usam a mesma conta de deslocamento, a partir de onde a janela está agora.
        let guarda = self.t.desvio();
        debug_assert_eq!(base, guarda);
        self.paginas(base);
        self.t.deslocar(base);
        if self.obra.is_none() {
            let x = R::new(L - 48.0, 16.0, 32.0, 32.0);
            self.alvos.push((x, Clique::Fechar));
            let k = self.sob(Clique::Fechar).max(0.0);
            self.t.caixa(x, 16.0, cor(0xFFFFFF, 0.12 * k));
            self.t.icone("\u{E8BB}", x, 11.0, com_alfa(TINTA, 0.55 + 0.45 * k));
            self.anel(x, 16.0, Clique::Fechar, 1.0);
        }
        self.t.soltar();
        self.t.contorno(q, 28.0, 1.0, FIO);
        self.t.voltar(volta);
        self.t.cru(false);
        self.t.terminar();
        let mut r = RECT::default();
        unsafe { let _ = GetWindowRect(self.sup.hwnd, &mut r); }
        self.sup.mostrar(r.left, r.top, ab.min(1.0));
    }
    fn paginas(&mut self, _base: (f32, f32)) {
        let sair = self.modo == Modo::Remover;
        // ---------- Idioma, no canto das boas-vindas ----------
        if !sair && let Some(a) = self.item(0, 0) {
            for (i, (s, nome)) in [(1, "Português"), (2, "English")].into_iter().enumerate() {
                let (c, r) = (Clique::Idioma(s), R::new(18.0 + 90.0 * i as f32, 16.0, 86.0, 32.0));
                self.alvo(0, r, c);
                let (k, sel) = (self.sob(c).max(0.0), (s == 2) == ingles());
                self.t.caixa(r, 16.0, cor(0xFFFFFF, (if sel { 0.12 } else { 0.07 * k }) * a));
                self.t.texto(nome, r, Fonte::Forte, 12.5, Lado::Centro, com_alfa(if sel { TINTA } else { CINZA }, a));
                self.anel(r, 16.0, c, a);
            }
        }
        // ---------- Boas-vindas ----------
        if let Some(a) = self.item(0, 0) { if sair { self.titulo(["Remover o ", "Prisma?"], 226.0, 34.0, a); } else { self.titulo(["O Windows através de um ", "prisma."], 226.0, 34.0, a); } }
        if let Some(a) = self.item(0, 1) {
            let (x, y) = if sair { ("A barra de tarefas do Windows volta ao lugar,", "e o programa sai do PC.") } else { ("Barra em cápsulas, ilha dinâmica, launcher e widgets.", "O Prisma fica no lugar da barra de tarefas enquanto está aberto. Ao sair, ela volta.") };
            self.centro(x, 284.0, 15.5, com_alfa(if sair { CINZA } else { TINTA }, 0.92 * a));
            self.centro(y, 310.0, if sair { 15.5 } else { 13.5 }, com_alfa(CINZA, a));
        }
        if let Some(a) = self.item(0, 2) {
            if sair {
                self.chave(0, R::new(200.0, 354.0, 320.0, 42.0), "Guardar meus ajustes e notas", 2, Clique::Guardar, a);
                self.discreto(0, R::new(200.0, 418.0, 152.0, 44.0), "Cancelar", Clique::Fechar, a, true);
                self.principal(0, R::new(368.0, 418.0, 152.0, 44.0), "Remover", Clique::Seguir, a);
            } else { self.principal(0, R::new(260.0, 366.0, 200.0, 48.0), "Começar", Clique::Comecar, a); }
        }
        if !sair && let Some(a) = self.item(0, 3) {
            if self.modo == Modo::Instalar && !nome_de_instalador() { self.discreto(0, R::new(270.0, 428.0, 180.0, 32.0), "Usar sem instalar", Clique::Portatil, a, false); }
            else { self.centro("Grátis, sem conta e sem anúncios", 430.0, 13.0, com_alfa(CINZA, 0.75 * a)); }
        }
        // ---------- Escolhas ----------
        if !sair {
            if let Some(a) = self.item(1, 0) { self.t.texto("Do seu jeito", R::new(84.0, 26.0, 400.0, 34.0), Fonte::Titulo, 21.0, Lado::Esq, com_alfa(TINTA, a)); }
            if let Some(a) = self.item(1, 1) { self.miniatura(R::new(28.0, 76.0, L - 56.0, 176.0), a); }
            if let Some(a) = self.item(1, 2) {
                let w = (L - 56.0 - 30.0) / 4.0;
                for (i, n) in FORMATOS.into_iter().enumerate() {
                    let (c, r) = (Clique::Formato(i as u8), R::new(28.0 + (w + 10.0) * i as f32, 266.0, w, 38.0));
                    self.alvo(1, r, c);
                    let (k, sel) = (self.sob(c), self.e.formato == i as u8);
                    let q = r.folga(1.2 * k);
                    self.t.caixa(q, 19.0, if sel { com_alfa(TINTA, a) } else { cor(0xFFFFFF, (0.06 + 0.06 * k.max(0.0)) * a) });
                    self.t.texto(n, q, Fonte::Forte, 13.5, Lado::Centro, if sel { cor(0x060911, a) } else { com_alfa(TINTA, a) });
                    self.anel(q, 19.0, c, a);
                }
            }
            if let Some(a) = self.item(1, 3) {
                self.t.texto("Tema", R::new(30.0, 318.0, 60.0, 34.0), Fonte::Normal, 13.5, Lado::Esq, com_alfa(CINZA, a));
                for (i, n) in self.temas.clone().into_iter().enumerate() {
                    let (c, r) = (Clique::Tema(n), R::new(84.0 + 44.0 * i as f32, 318.0, 34.0, 34.0));
                    self.alvo(1, r, c);
                    let (k, p, sel) = (self.sob(c), temas::paleta(n, None, false), self.e.tema == n);
                    let q = r.folga(-4.0 + 2.0 * k);
                    let (x, y) = (q.x + q.w / 2.0, q.y + q.h / 2.0);
                    self.t.caixa(q, q.w / 2.0, com_alfa(p.painel, a));
                    self.t.recortar(R::new(x, q.y, q.w / 2.0, q.h), 0.0);
                    self.t.caixa(q, q.w / 2.0, com_alfa(p.realce, a));
                    self.t.soltar();
                    self.t.contorno(q, q.w / 2.0, 1.0, cor(0xFFFFFF, 0.25 * a));
                    if sel { self.t.contorno(R::new(x - 18.0, y - 18.0, 36.0, 36.0), 18.0, 2.0, com_alfa(TINTA, a)); }
                    self.anel(q, q.w / 2.0, c, a);
                }
                let nome = temas::NOMES[self.e.tema as usize % temas::NOMES.len()];
                self.t.texto(nome, R::new(404.0, 318.0, 286.0, 34.0), Fonte::Forte, 13.5, Lado::Dir, com_alfa(TINTA, a));
            }
            if let Some(a) = self.item(1, 4) {
                let menu = self.modo == Modo::Instalar && !self.portatil;
                let w = if menu { (L - 66.0) / 2.0 } else { L - 56.0 };
                self.chave(1, R::new(28.0, 366.0, w, 42.0), "Abrir junto com o Windows", 0, Clique::Inicia, a);
                if menu { self.chave(1, R::new(38.0 + w, 366.0, w, 42.0), "Atalho no menu Iniciar", 1, Clique::Menu, a); }
            }
            if let Some(a) = self.item(1, 5) {
                self.discreto(1, R::new(28.0, 432.0, 110.0, 42.0), "Voltar", Clique::Voltar, a, true);
                self.t.texto("Tudo isso muda depois, em Personalizar.", R::new(156.0, 432.0, 320.0, 42.0), Fonte::Normal, 12.5, Lado::Esq, com_alfa(CINZA, 0.85 * a));
                let s = if self.modo == Modo::Loja || self.portatil { "Usar o Prisma" } else if self.existe { "Atualizar" } else { "Instalar" };
                self.principal(1, R::new(L - 28.0 - 190.0, 432.0, 190.0, 42.0), s, Clique::Seguir, a);
            }
        }
        // ---------- Andamento ----------
        if let Some(a) = self.item(2, 0) {
            match self.erro.clone() {
                None => {
                    self.t.texto(&format!("{:.0}%", self.mostrado * 100.0), R::new(0.0, 320.0, L, 60.0), Fonte::Titulo, 38.0, Lado::Centro, com_alfa(TINTA, a));
                    self.centro(if self.passo.is_empty() { "Preparando" } else { self.passo }, 384.0, 14.5, com_alfa(CINZA, a));
                }
                Some(e) => {
                    self.titulo([if sair { "Não deu para remover" } else { "Não deu para instalar" }, ""], 312.0, 26.0, a);
                    self.t.texto(&e, R::new(90.0, 356.0, L - 180.0, 44.0), Fonte::Verso, 13.5, Lado::Centro, com_alfa(CINZA, a));
                    self.discreto(2, R::new(200.0, 418.0, 152.0, 44.0), "Voltar", Clique::Voltar, a, true);
                    self.principal(2, R::new(368.0, 418.0, 152.0, 44.0), "Tentar de novo", Clique::Seguir, a);
                }
            }
        }
        // ---------- Pronto ----------
        if let Some(a) = self.item(3, 0) { if sair { self.titulo(["Prisma ", "removido."], 236.0, 34.0, a); } else { self.titulo(["Tudo ", "pronto."], 236.0, 34.0, a); } }
        if let Some(a) = self.item(3, 1) {
            if sair { self.centro(if self.e.guardar { "Seus ajustes e notas ficaram guardados para quando você voltar." } else { "Os ajustes e as notas foram apagados." }, 298.0, 15.0, com_alfa(CINZA, a)); }
            else {
                // Como se usa e, principalmente, como se sai.
                let dicas = [("Win", "abre o launcher"), ("Win + S", "pesquisa"), ("Personalizar › Geral", "sair do Prisma")];
                let larg: Vec<(f32, f32)> = dicas.iter().map(|(x, y)| (self.t.medir(x, Fonte::Forte, 12.5, 300.0).0 + 20.0, self.t.medir(y, Fonte::Normal, 13.0, 300.0).0 + 8.0)).collect();
                let mut x = (L - larg.iter().map(|(p, q)| p + q + 4.0).sum::<f32>() - 22.0 * 2.0) / 2.0;
                for ((n, o), (p, q)) in dicas.into_iter().zip(larg) {
                    let r = R::new(x, 304.0, p, 28.0);
                    self.t.caixa(r, 9.0, cor(0xFFFFFF, 0.08 * a));
                    self.t.contorno(r, 9.0, 1.0, com_alfa(FIO, 0.14 * a));
                    self.t.texto(n, r, Fonte::Forte, 12.5, Lado::Centro, com_alfa(TINTA, a));
                    self.t.texto(o, R::new(x + p + 8.0, 304.0, q + 6.0, 28.0), Fonte::Normal, 13.0, Lado::Esq, com_alfa(CINZA, a));
                    x += p + q + 26.0;
                }
            }
        }
        if let Some(a) = self.item(3, 2) {
            let r = R::new(255.0, 384.0, 210.0, 48.0);
            if sair { self.discreto(3, r, "Fechar", Clique::Fechar, a, true); } else { self.principal(3, r, "Abrir o Prisma", Clique::Abrir, a); }
        }
    }

    fn tecla(&mut self, k: u16) {
        let principal = self.alvos.iter().map(|x| x.1).find(|c| matches!(c, Clique::Comecar | Clique::Seguir | Clique::Abrir));
        match VIRTUAL_KEY(k) {
            VK_ESCAPE => self.clicar(Clique::Fechar),
            VK_TAB if !self.alvos.is_empty() => {
                let n = self.alvos.len();
                let atras = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
                let i = self.foco.and_then(|f| self.alvos.iter().position(|a| a.1 == f));
                let i = match i { Some(i) => (i + if atras { n - 1 } else { 1 }) % n, None => 0 };
                (self.foco, self.teclado) = (Some(self.alvos[i].1), true);
            }
            // Remover pede uma escolha clara: Enter só vale com o botão em foco.
            VK_RETURN => if let Some(c) = self.foco.or(principal.filter(|_| self.modo != Modo::Remover)) { self.clicar(c); },
            VK_SPACE => if let Some(c) = self.foco { self.clicar(c); },
            _ => {}
        }
    }
}

fn nome_de_instalador() -> bool { std::env::current_exe().ok().and_then(|e| Some(e.file_stem()?.to_string_lossy().to_lowercase())).is_some_and(|n| n.contains("instalar")) }
/// Se é hora de mostrar a janela antes de tudo, e em que modo.
pub fn primeira_vez() -> Option<Modo> {
    if loja::empacotado() { return instalar::novo_aqui().then_some(Modo::Loja); }
    unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
    (nome_de_instalador() || instalar::novo_aqui()).then_some(Modo::Instalar)
}

unsafe extern "system" fn proc_i(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let tratou = J.with(|j| {
        let Ok(mut j) = j.try_borrow_mut() else { return false };
        let Some(j) = j.as_mut() else { return false };
        let p = ((lp.0 & 0xFFFF) as i16 as f32 / j.esc - M, ((lp.0 >> 16) & 0xFFFF) as i16 as f32 / j.esc - M);
        let em = |j: &Janela| j.alvos.iter().rev().find(|(r, _)| r.contem(p)).map(|x| x.1);
        match msg {
            WM_MOUSEMOVE => {
                if j.mouse.is_none() { let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 }; unsafe { let _ = TrackMouseEvent(&mut t); } }
                j.mouse = Some(p);
            }
            WM_MOUSELEAVE => j.mouse = None,
            WM_LBUTTONDOWN => { j.mouse = Some(p); j.teclado = false; j.apertado = em(j); if j.apertado.is_none() { j.arrastar = true; } else { unsafe { SetCapture(h); } } }
            WM_LBUTTONUP => { unsafe { let _ = ReleaseCapture(); } if let Some(c) = j.apertado.take() && em(j) == Some(c) { j.clicar(c); } }
            WM_KEYDOWN => j.tecla(wp.0 as u16),
            WM_CLOSE => j.clicar(Clique::Fechar),
            _ => return false,
        }
        true
    });
    // O arrasto prende a mensagem até o fim, então acontece fora do empréstimo.
    if msg == WM_LBUTTONDOWN && J.with(|j| j.try_borrow_mut().is_ok_and(|mut j| j.as_mut().is_some_and(|j| std::mem::take(&mut j.arrastar)))) { unsafe { let _ = ReleaseCapture(); SendMessageW(h, WM_NCLBUTTONDOWN, Some(WPARAM(HTCAPTION as usize)), Some(lp)); } }
    if tratou { LRESULT(0) } else { unsafe { DefWindowProcW(h, msg, wp, lp) } }
}

fn titulo(modo: Modo) -> &'static str { tr(match modo { Modo::Instalar => "Instalar o Prisma", Modo::Loja => "Bem-vindo ao Prisma", Modo::Remover => "Remover o Prisma" }) }
fn animacoes_do_windows() -> bool {
    let mut b = windows::core::BOOL(1);
    unsafe { let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut b as *mut _ as _), Default::default()); }
    b.as_bool()
}

fn nova(modo: Modo, sup: Superficie, esc: f32) -> Result<Janela> {
    let lugares = Lugares::achar();
    let existe = lugares.instalada().is_some();
    // Quem já usa o Prisma vê as escolhas que já tinha.
    let de = if modo == Modo::Loja { None } else if existe { Some(lugares.pasta.join("prisma.cfg")) } else { instalar::aberto_em().map(|e| e.with_file_name("prisma.cfg")) };
    let c = de.map(|a| Config::ler_de(&a)).unwrap_or_default();
    let e = Escolha { formato: c.op(Op::Formato), tema: c.op(Op::Tema), inicia: modo != Modo::Loja && lugares.inicia(), menu: true, guardar: true, idioma: c.op(Op::Idioma) };
    let mut temas = TEMAS.to_vec();
    if !temas.contains(&e.tema) { temas.push(e.tema); }
    let m = |v: bool| Mola::dura(v as u8 as f32);
    let agora = Instant::now();
    let mut j = Janela {
        t: Tela::nova()?, sup, esc, modo, lugares, temas, existe, portatil: false, e, pag: Mola { k: 120.0, ..Mola::em(0.0) }, logo: [Mola::em(360.0), Mola::em(132.0), Mola::em(168.0)].map(|m| Mola { k: 110.0, ..m }),
        entra: Mola { k: 26.0, alvo: 1.0, ..Mola::em(0.0) }, sai: Mola { k: 16.0, ..Mola::em(0.0) }, mini: forma(e.formato).map(Mola::em).to_vec(), tons: cores(e.tema).map(|v| Mola { k: 90.0, ..Mola::em(v) }).to_vec(),
        abre: Mola { alvo: 1.0, ..Mola::em(0.0) }, feito: Mola::em(0.0), chaves: [m(e.inicia), m(e.menu), m(e.guardar)], sobre: Default::default(), alvos: vec![], mouse: None, apertado: None, foco: None, teclado: false,
        obra: None, erro: None, passo: "", mostrado: 0.0, ultimo: agora, inicio: agora, parado: !animacoes_do_windows(), fim: false, resposta: false, arrastar: false,
    };
    j.ir(0);
    Ok(j)
}

/// Mostra a janela e espera. Verdadeiro: siga e abra a barra a partir deste mesmo programa.
pub fn abrir(modo: Modo) -> Result<bool> {
    unsafe {
        let nome = w!("PrismaInstalador");
        // Um segundo clique no arquivo só traz a janela que já está aberta.
        if let Ok(h) = FindWindowW(nome, None) && !h.is_invalid() { let _ = SetForegroundWindow(h); return Ok(false); }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let eu = windows::Win32::System::LibraryLoader::GetModuleHandleW(None)?;
        let icone = LoadIconW(Some(eu.into()), windows::core::PCWSTR(1 as _)).unwrap_or_default();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc_i), lpszClassName: nome, hIcon: icone, hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() });
        let a = sistema::area_util();
        // Em telas pequenas a janela encolhe para caber.
        let cabe = ((a.right - a.left) as f32 / (L + 2.0 * M)).min((a.bottom - a.top) as f32 / (H + 2.0 * M));
        let esc = (GetDpiForSystem() as f32 / 96.0).min(cabe);
        let (w, h) = (((L + 2.0 * M) * esc) as i32, ((H + 2.0 * M) * esc) as i32);
        let titulo = titulo(modo);
        let sup = Superficie::com("PrismaInstalador", titulo, WS_EX_LAYERED | WS_EX_APPWINDOW, WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX, None, w, h)?;
        let hwnd = sup.hwnd;
        let _ = SetWindowPos(hwnd, None, a.left + (a.right - a.left - w) / 2, a.top + (a.bottom - a.top - h) / 2, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        let mut j = nova(modo, sup, esc)?;
        j.desenhar();
        J.with(|x| *x.borrow_mut() = Some(j));
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let mut m = MSG::default();
        let mut fechando = false;
        loop {
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
            let oculta = IsIconic(hwnd).as_bool();
            let frente = GetForegroundWindow() == hwnd;
            let (vivo, espera, acabou) = J.with(|j| {
                let mut j = j.borrow_mut();
                let j = j.as_mut().unwrap();
                if j.fim && !fechando { fechando = true; j.abre = Mola { alvo: 0.0, ..Mola::dura(j.abre.v) }; }
                let vivo = j.andar();
                if !oculta { j.desenhar(); }
                (vivo, if !frente || j.parado { 200 } else if j.pagina() == 1 { 33 } else { 60 }, fechando && j.abre.v <= 0.02)
            });
            if acabou { break; }
            // Com algo se movendo, um desenho por quadro da tela; parada, só a luz respira, bem mais devagar.
            if vivo && !oculta { let _ = DwmFlush(); } else { MsgWaitForMultipleObjects(None, false, espera, QS_ALLINPUT); }
        }
        let _ = ShowWindow(hwnd, SW_HIDE);
        medir::gravar();
        let j = J.with(|j| j.borrow_mut().take()).unwrap();
        let (sim, aqui, exe) = (j.resposta, modo == Modo::Loja || j.portatil, j.lugares.exe());
        let Janela { t, sup, .. } = j;
        drop(t);
        sup.fechar();
        if sim && !aqui { let _ = std::process::Command::new(&exe).current_dir(exe.parent().unwrap_or(&exe)).spawn(); }
        Ok(sim && aqui)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn mola_chega() {
        for dt in [0.004, 0.016, 0.05] {
            let mut m = Mola { alvo: 1.0, ..Mola::em(0.0) };
            let (mut maior, mut n) = (0f32, 0);
            while m.anda(dt) { maior = maior.max(m.v); n += 1; assert!(n < 2000); }
            assert!(m.v == 1.0 && maior < 1.12, "{dt} {maior}");
        }
    }
    fn janela(modo: Modo) -> Janela {
        let s = Superficie::com("Static", "teste", WS_EX_LAYERED | WS_EX_TOOLWINDOW, WS_POPUP, None, (L + 2.0 * M) as i32, (H + 2.0 * M) as i32).unwrap();
        let mut j = nova(modo, s, 1.0).unwrap();
        j.parado = true;
        j.andar();
        j.desenhar();
        j
    }
    #[test]
    fn caminho_das_paginas() {
        let mut j = janela(Modo::Loja);
        let tem = |j: &Janela, c: Clique| j.alvos.iter().any(|a| a.1 == c);
        assert!(tem(&j, Clique::Comecar) && !tem(&j, Clique::Seguir));
        j.tecla(VK_RETURN.0);
        j.andar(); j.desenhar();
        // Pela loja não há atalho a criar, e nada foi mudado até aqui.
        assert!(j.pagina() == 1 && tem(&j, Clique::Seguir) && tem(&j, Clique::Inicia) && !tem(&j, Clique::Menu) && !j.fim);
        let antes = j.e;
        j.clicar(Clique::Formato(2)); j.clicar(Clique::Tema(13)); j.clicar(Clique::Inicia);
        assert_eq!(j.e, Escolha { formato: 2, tema: 13, inicia: !antes.inicia, ..antes });
        j.tecla(VK_ESCAPE.0);
        assert!(j.fim && !j.resposta);
        // Enter sozinho nunca remove.
        let mut j = janela(Modo::Remover);
        j.tecla(VK_RETURN.0);
        assert!(j.obra.is_none() && j.pagina() == 0);
    }
    #[test]
    fn alvos_dentro_da_janela() {
        for modo in [Modo::Instalar, Modo::Loja, Modo::Remover] {
            let mut j = janela(modo);
            for p in 0..4 {
                j.erro = (p == 2).then(|| "Erro de teste".into());
                j.ir(p); j.andar(); j.desenhar();
                for (i, (r, c)) in j.alvos.iter().enumerate() {
                    assert!(r.x >= 0.0 && r.y >= 0.0 && r.x + r.w <= L && r.y + r.h <= H, "{c:?}");
                    for (q, d) in &j.alvos[..i] { assert!(r.x >= q.x + q.w || q.x >= r.x + r.w || r.y >= q.y + q.h || q.y >= r.y + r.h, "{c:?} sobre {d:?}"); }
                }
            }
        }
    }
}
