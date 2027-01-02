//! QR code feito aqui mesmo, sem internet: o texto vira uma grade de quadradinhos pela norma ISO 18004,
//! em modo de bytes e com a correção de erros média, que aguenta 15% do desenho coberto.

/// Por versão: bytes de correção em cada bloco, e quantos blocos têm quantos bytes de dados (dois grupos).
const BLOCOS: [(usize, usize, usize, usize); 10] = [(10, 1, 16, 0), (16, 1, 28, 0), (26, 1, 44, 0), (18, 2, 32, 0), (24, 2, 43, 0), (16, 4, 27, 0), (18, 4, 31, 0), (22, 2, 38, 2), (22, 3, 36, 2), (26, 4, 43, 1)];
const ALINHA: [&[usize]; 10] = [&[], &[6, 18], &[6, 22], &[6, 26], &[6, 30], &[6, 34], &[6, 22, 38], &[6, 24, 42], &[6, 26, 46], &[6, 28, 50]];

/// Uma grade quadrada; `true` é escuro.
#[derive(Clone, PartialEq, Debug)]
pub struct Qr { pub n: usize, pub m: Vec<bool> }
impl Qr { pub fn em(&self, x: usize, y: usize) -> bool { self.m[y * self.n + x] } }

fn vezes(a: u8, b: u8) -> u8 {
    let (mut a, mut b, mut r) = (a as u16, b, 0u16);
    while b > 0 { if b & 1 == 1 { r ^= a; } a <<= 1; if a & 0x100 != 0 { a ^= 0x11D; } b >>= 1; }
    r as u8
}
/// Os bytes de correção (Reed-Solomon) de um bloco.
fn correcao(dados: &[u8], n: usize) -> Vec<u8> {
    let (mut g, mut raiz) = (vec![1u8], 1u8);
    for _ in 0..n {
        let mut p = vec![0u8; g.len() + 1];
        for (i, c) in g.iter().enumerate() { p[i] ^= c; p[i + 1] ^= vezes(*c, raiz); }
        (g, raiz) = (p, vezes(raiz, 2));
    }
    let mut r = vec![0u8; n];
    for d in dados {
        let f = d ^ r[0];
        r.rotate_left(1);
        r[n - 1] = 0;
        for (x, c) in r.iter_mut().zip(&g[1..]) { *x ^= vezes(*c, f); }
    }
    r
}
/// Resto da divisão usado nas marcas de formato e de versão.
fn resto(v: u32, grau: u32, g: u32) -> u32 { let mut r = v << grau; for i in (grau..32).rev() { if r >> i & 1 == 1 { r ^= g << (i - grau); } } v << grau | r }

/// Os bytes na ordem em que são desenhados, e a versão que os comporta.
fn bytes(s: &[u8]) -> Option<(usize, Vec<u8>)> {
    let cabe = |v: usize| { let (_, a, d, b) = BLOCOS[v - 1]; a * d + b * (d + 1) };
    let v = (1..=10).find(|v| s.len() + if *v < 10 { 2 } else { 3 } <= cabe(*v))?;
    let mut bits: Vec<bool> = vec![];
    let mut por = |x: usize, n: usize| bits.extend((0..n).rev().map(|i| x >> i & 1 == 1));
    por(4, 4);
    por(s.len(), if v < 10 { 8 } else { 16 });
    for b in s { por(*b as usize, 8); }
    let total = cabe(v);
    bits.extend(std::iter::repeat_n(false, 4.min(total * 8 - bits.len())));
    while bits.len() % 8 != 0 { bits.push(false); }
    let mut d: Vec<u8> = bits.chunks(8).map(|c| c.iter().fold(0, |a, b| a << 1 | *b as u8)).collect();
    for k in 0.. { if d.len() >= total { break; } d.push([0xEC, 0x11][k % 2]); }
    let (ec, a, t, b) = BLOCOS[v - 1];
    let (mut blocos, mut i) = (vec![], 0);
    for k in 0..a + b { let n = t + (k >= a) as usize; blocos.push(&d[i..i + n]); i += n; }
    let corr: Vec<_> = blocos.iter().map(|x| correcao(x, ec)).collect();
    let mut o: Vec<u8> = (0..t + 1).flat_map(|i| blocos.iter().filter_map(move |x| x.get(i).copied())).collect();
    o.extend((0..ec).flat_map(|i| corr.iter().map(move |x| x[i])));
    Some((v, o))
}
fn mascara(k: usize, x: usize, y: usize) -> bool {
    match k { 0 => (x + y) % 2 == 0, 1 => y % 2 == 0, 2 => x % 3 == 0, 3 => (x + y) % 3 == 0, 4 => (y / 2 + x / 3) % 2 == 0, 5 => x * y % 2 + x * y % 3 == 0, 6 => (x * y % 2 + x * y % 3) % 2 == 0, _ => ((x + y) % 2 + x * y % 3) % 2 == 0 }
}
/// Quanto menor, mais fácil de ler pela câmera.
fn nota(q: &Qr) -> usize {
    let (n, mut p) = (q.n, 0);
    for vira in [false, true] {
        let em = |a: usize, b: usize| if vira { q.em(a, b) } else { q.em(b, a) };
        for a in 0..n {
            let mut corre = 1;
            for b in 1..=n {
                if b < n && em(a, b) == em(a, b - 1) { corre += 1; } else { if corre >= 5 { p += corre - 2; } corre = 1; }
            }
            for b in 0..n.saturating_sub(10) {
                let v = (0..11).fold(0, |s, i| s << 1 | em(a, b + i) as u32);
                if v == 0b10111010000 || v == 0b00001011101 { p += 40; }
            }
        }
    }
    for y in 1..n { for x in 1..n { let c = q.em(x, y); if c == q.em(x - 1, y) && c == q.em(x, y - 1) && c == q.em(x - 1, y - 1) { p += 3; } } }
    let escuros = q.m.iter().filter(|c| **c).count() * 100 / (n * n);
    p + escuros.abs_diff(50) / 5 * 10
}

/// `None` quando o texto é longo demais (213 bytes) ou vazio.
pub fn gerar(s: &str) -> Option<Qr> {
    if s.is_empty() { return None; }
    let (v, dados) = bytes(s.as_bytes())?;
    let n = 17 + 4 * v;
    let (mut m, mut fixo) = (vec![false; n * n], vec![false; n * n]);
    {
        let mut por = |x: usize, y: usize, c: bool| { m[y * n + x] = c; fixo[y * n + x] = true; };
        for i in 0..n { por(i, 6, i % 2 == 0); por(6, i, i % 2 == 0); }
        for (cx, cy) in [(3i32, 3i32), (n as i32 - 4, 3), (3, n as i32 - 4)] {
            for dy in -4..=4i32 { for dx in -4..=4i32 {
                let (x, y) = (cx + dx, cy + dy);
                if (0..n as i32).contains(&x) && (0..n as i32).contains(&y) { let d = dx.abs().max(dy.abs()); por(x as usize, y as usize, d != 2 && d != 4); }
            } }
        }
        let a = ALINHA[v - 1];
        for (i, cy) in a.iter().enumerate() { for (j, cx) in a.iter().enumerate() {
            let f = a.len() - 1;
            if (i, j) == (0, 0) || (i, j) == (0, f) || (i, j) == (f, 0) { continue; }
            for dy in 0..5usize { for dx in 0..5usize { por(cx + dx - 2, cy + dy - 2, dx.abs_diff(2).max(dy.abs_diff(2)) != 1); } }
        } }
        // O lugar do formato fica guardado; o da versão já se conhece.
        for i in 0..9 { if i != 6 { por(8, i, false); por(i, 8, false); } }
        for i in 0..8 { por(n - 1 - i, 8, false); por(8, n - 1 - i, i == 7); }
        if v >= 7 {
            let b = resto(v as u32, 12, 0x1F25);
            for i in 0..18 { let c = b >> i & 1 == 1; por(n - 11 + i % 3, i / 3, c); por(i / 3, n - 11 + i % 3, c); }
        }
    }
    // Sobe e desce em pares de colunas, da direita para a esquerda, pulando a coluna 6.
    let mut bits = dados.iter().flat_map(|b| (0..8).rev().map(move |i| b >> i & 1 == 1));
    let (mut dir, mut sobe) = (n as i32 - 1, true);
    while dir > 0 {
        if dir == 6 { dir -= 1; }
        for k in 0..n {
            let y = if sobe { n - 1 - k } else { k };
            for x in [dir as usize, dir as usize - 1] { if !fixo[y * n + x] { m[y * n + x] = bits.next().unwrap_or(false); } }
        }
        (dir, sobe) = (dir - 2, !sobe);
    }
    (0..8).map(|k| {
        let mut q = Qr { n, m: m.clone() };
        for y in 0..n { for x in 0..n { if !fixo[y * n + x] && mascara(k, x, y) { q.m[y * n + x] ^= true; } } }
        // Nível médio é 00.
        let f = resto(k as u32, 10, 0x537) ^ 0x5412;
        for i in 0..15usize {
            let c = f >> i & 1 == 1;
            let (x, y) = match i { 0..=5 => (8, i), 6 => (8, 7), 7 => (8, 8), 8 => (7, 8), _ => (14 - i, 8) };
            q.m[y * n + x] = c;
            let (x, y) = if i < 8 { (n - 1 - i, 8) } else { (8, n - 15 + i) };
            q.m[y * n + x] = c;
        }
        q
    }).min_by_key(nota)
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn partes_da_norma() {
        // Exemplos conhecidos da norma: o formato "M, máscara 5" e a versão 7.
        assert_eq!(resto(5, 10, 0x537) ^ 0x5412, 0b100000011001110);
        assert_eq!(resto(7, 12, 0x1F25), 0b000111110010010100);
        // O exemplo "01234567" do anexo, versão 1-M.
        let d = [0x10, 0x20, 0x0C, 0x56, 0x61, 0x80, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11, 0xEC, 0x11];
        assert_eq!(correcao(&d, 10), [0xA5, 0x24, 0xD4, 0xC1, 0xED, 0x36, 0xC7, 0x87, 0x2C, 0x55]);
    }
    #[test]
    fn tamanhos() {
        for (tam, n) in [(1, 21), (14, 21), (15, 25), (26, 25), (27, 29), (106, 41), (107, 45), (180, 53), (181, 57), (213, 57)] { assert_eq!(gerar(&"a".repeat(tam)).unwrap().n, n, "{tam}"); }
        assert!(gerar("").is_none() && gerar(&"a".repeat(214)).is_none());
    }
    /// Grava alguns para conferir com um leitor de fora: PRISMA_QR=pasta.
    #[test]
    #[ignore]
    fn amostras() {
        let p = std::path::PathBuf::from(std::env::var("PRISMA_QR").unwrap());
        let mut o = String::new();
        for s in ["a".to_string(), "https://github.com/cleyziz1/prisma".into(), "pão, água e 🎵".into(), "x1".repeat(30), "Prisma ".repeat(15), "0123456789".repeat(14), "abcdefgh".repeat(21), "QR".repeat(95), "z9".repeat(106)] {
            let q = gerar(&s).unwrap();
            o += &format!("{s}\t{}\t{}\n", q.n, q.m.iter().map(|c| if *c { '1' } else { '0' }).collect::<String>());
        }
        std::fs::write(p.join("qr.txt"), o).unwrap();
    }
}
