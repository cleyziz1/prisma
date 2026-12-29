//! Contas escritas do jeito comum: "12,5 x 3", "(2+3)^2", "200 + 10%", "15% de 80".
use crate::idioma::ingles;

struct Leitor<'a> { s: &'a [char], i: usize }
impl Leitor<'_> {
    fn ve(&self) -> Option<char> { self.s.get(self.i).copied() }
    fn come(&mut self, c: char) -> bool { let sim = self.ve() == Some(c); self.i += sim as usize; sim }
    fn soma(&mut self) -> Option<f64> {
        let mut v = self.vezes()?.0;
        loop {
            let sinal = if self.come('+') { 1.0 } else if self.come('-') { -1.0 } else { return Some(v) };
            // "200 + 10%" soma dez por cento de 200.
            let (d, porcento) = self.vezes()?;
            v += sinal * if porcento { v * d } else { d };
        }
    }
    /// O valor e se ele é só uma porcentagem.
    fn vezes(&mut self) -> Option<(f64, bool)> {
        let (mut v, mut porcento) = self.sinal()?;
        loop {
            if self.come('*') { v *= self.sinal()?.0; } else if self.come('/') { v /= self.sinal()?.0; } else { return Some((v, porcento)); }
            porcento = false;
        }
    }
    fn sinal(&mut self) -> Option<(f64, bool)> {
        if self.come('-') { return self.sinal().map(|(v, p)| (-v, p)); }
        let mut v = self.valor()?;
        if self.come('^') { v = v.powf(self.sinal()?.0); }
        let porcento = self.come('%');
        Some((if porcento { v / 100.0 } else { v }, porcento))
    }
    fn valor(&mut self) -> Option<f64> {
        if self.come('(') { let v = self.soma()?; return self.come(')').then_some(v); }
        if self.s[self.i..].starts_with(&['r', 'a', 'i', 'z']) { self.i += 4; return self.valor().map(f64::sqrt); }
        if self.s[self.i..].starts_with(&['p', 'i']) { self.i += 2; return Some(std::f64::consts::PI); }
        let ini = self.i;
        while self.ve().is_some_and(|c| c.is_ascii_digit() || c == ',' || c == '.') { self.i += 1; }
        numero(&self.s[ini..self.i].iter().collect::<String>())
    }
}

/// "1.234,5" e "1.000" usam ponto de milhar; "1.5" e "0.125" usam ponto decimal.
fn numero(s: &str) -> Option<f64> {
    if ingles() {
        // Em inglês é o contrário: "1,234.5" e "1,000" são milhares. Uma vírgula fora do lugar ainda vale como decimal.
        let (i, d) = s.split_once('.').map_or((s, None), |(i, d)| (i, Some(d)));
        let mut g = i.split(',');
        let certo = g.next().is_some_and(|x| (1..=3).contains(&x.len())) && g.all(|x| x.len() == 3);
        return if !s.contains(',') { s.parse().ok() } else if certo { format!("{}.{}", i.replace(',', ""), d.unwrap_or("0")).parse().ok() } else if d.is_none() { s.replace(',', ".").parse().ok() } else { None };
    }
    if s.contains(',') { return s.replace('.', "").replace(',', ".").parse().ok(); }
    let mut p = s.split('.');
    let inicio = p.next()?;
    let resto: Vec<_> = p.collect();
    let milhar = !resto.is_empty() && (1..=3).contains(&inicio.len()) && inicio != "0" && resto.iter().all(|g| g.len() == 3);
    if milhar { s.replace('.', "").parse().ok() } else { s.parse().ok() }
}

/// O resultado, se o texto for mesmo uma conta.
pub fn conta(s: &str) -> Option<f64> {
    let s: Vec<char> = s.to_lowercase().replace("raiz de", "raiz").replace("square root of", "raiz").replace("root of", "raiz").replace("sqrt of", "raiz").replace("sqrt", "raiz").replace(" de ", "*").replace(" of ", "*").chars().filter(|c| !c.is_whitespace()).map(|c| match c { 'x' | '×' => '*', '÷' | ':' => '/', '−' => '-', c => c }).collect();
    if s.len() > 120 || !(s.iter().skip(1).any(|c| "+-*/^%".contains(*c)) || s.starts_with(&['r', 'a', 'i', 'z'])) { return None; }
    let mut l = Leitor { s: &s, i: 0 };
    let v = l.soma()?;
    (l.i == s.len() && v.is_finite()).then_some(v)
}

/// Número pronto para ler ou colar: vírgula decimal e sem zeros sobrando.
pub fn escrever(v: f64) -> String {
    if v != 0.0 && !(1e-8..1e15).contains(&v.abs()) { return format!("{v:e}").replace('.', if ingles() { "." } else { "," }); }
    let s = format!("{v:.8}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.replace('.', if ingles() { "." } else { "," }) }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn contas() {
        for (s, r) in [("2+3*4", "14"), ("(2+3)^2", "25"), ("12,5 x 3", "37,5"), ("200 + 10%", "220"), ("200-10%", "180"), ("15% de 80", "12"), ("1.000/4", "250"), ("1.5*2", "3"), ("0.125*8", "1"), ("-3+1", "-2"), ("10/3", "3,33333333"), ("raiz 81", "9"), ("raiz de 16 + 1", "5"), ("2*pi", "6,28318531"), ("0,1+0,2", "0,3")] {
            assert_eq!(conta(s).map(escrever).as_deref(), Some(r), "{s}");
        }
        for s in ["", "42", "-5", "7-zip", "3x", "1/0", "(2+3", "brave", "c++", "2+*3"] { assert_eq!(conta(s), None, "{s}"); }
    }
}
