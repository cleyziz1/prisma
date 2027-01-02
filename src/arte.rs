//! Widgets desenhados: relógio de segmentos, cidades, pontos do mês, previsão, arco do sol, baterias e outros.
//! Cada um é uma peça que a barra põe no lugar do ícone. Aqui fica também o vidro líquido.
use super::*;
use widgets::{Bloco, CIDADES, Peca, ceu, hora_em, pct};
use pessoal::{Data, MESES, SEMANA, agora, dias_do_mes};

#[derive(Clone, PartialEq, Debug)]
pub enum Arte {
    Segmentos([u8; 4]),
    /// Sigla, hora, minuto e se lá é dia.
    Cidades(Vec<(String, u16, u16, bool)>),
    /// Quantos já passaram, o total e as fileiras.
    Pontos(u16, u16, u16),
    /// Inicial e número de cada dia, e qual é hoje.
    Semana(Vec<(String, i32)>, usize),
    Duas(String, String),
    /// Dia, desenho, máxima e mínima.
    Previsao(Vec<(String, &'static str, i32, i32)>),
    /// Onde o sol está entre o nascer e o pôr; fora disso é noite.
    Arco(Option<f32>, String, String),
    Medidores(f32, f32),
    Onda(f32, bool), Celulas(f32), Nucleo(f32, bool), Ponteiro(f32),
    Trafego(Vec<f32>),
    /// Minutos de uso em cada hora e a hora de agora.
    Linha(Vec<u8>, usize),
    Nivel(f32, bool),
    Faixa(f32, bool),
    Tecla(String),
}
use Arte::*;

const VERDE: Cor = cor(0x3DDC6A, 1.0);
const AMBAR: Cor = cor(0xFFB340, 1.0);
const RUBRO: Cor = cor(0xFF6B62, 1.0);
/// Dos algarismos de sete segmentos: em cima, direita alta e baixa, embaixo, esquerda baixa e alta, meio.
const SETE: [u8; 10] = [0b0111111, 0b0000110, 0b1011011, 0b1001111, 0b1100110, 0b1101101, 0b1111101, 0b0000111, 0b1111111, 0b1101111];

impl Arte {
    pub fn largura(&self) -> f32 {
        match self {
            Segmentos(_) => 63.0, Cidades(v) => 50.0 * v.len() as f32 - 4.0, Pontos(_, t, f) => 6.0 * t.div_ceil(*f) as f32 - 2.0, Semana(v, _) => 22.0 * v.len() as f32,
            Duas(..) => 68.0, Previsao(v) => 54.0 * v.len() as f32 - 6.0, Arco(..) => 96.0, Medidores(..) => 62.0, Trafego(_) => 54.0, Linha(..) => 94.0, Nivel(..) => 72.0,
            Tecla(s) => 14.0 + 8.0 * s.chars().count() as f32, Ponteiro(_) => 28.0, _ => 24.0,
        }
    }
    /// Cabe na barra em pé, no lugar do ícone?
    pub fn curta(&self) -> bool { self.largura() <= 28.0 }

    pub fn desenhar(&self, t: &Tela, x: f32, cy: f32, c: Cor) {
        let roda = |m: (f32, f32), r: f32, f: f32| { let a = f * std::f32::consts::TAU; (m.0 + r * a.sin(), m.1 - r * a.cos()) };
        let carga = |v: f32| if v <= 0.2 { RUBRO } else if v <= 0.4 { AMBAR } else { VERDE };
        match self {
            Segmentos(d) => {
                for (k, n) in d.iter().enumerate() {
                    let (qx, qy, w, h) = (x + 15.0 * k as f32 + if k > 1 { 7.0 } else { 0.0 }, cy - 10.0, 11.0, 20.0);
                    let (e, m) = (2.4, h / 2.0);
                    let s = SETE[*n as usize % 10];
                    for (i, r) in [R::new(qx + e, qy, w - 2.0 * e, e), R::new(qx + w - e, qy + 1.2, e, m - 2.0), R::new(qx + w - e, qy + m + 0.8, e, m - 2.0), R::new(qx + e, qy + h - e, w - 2.0 * e, e), R::new(qx, qy + m + 0.8, e, m - 2.0), R::new(qx, qy + 1.2, e, m - 2.0), R::new(qx + e, qy + m - e / 2.0, w - 2.0 * e, e)].into_iter().enumerate() {
                        t.caixa(r, 1.2, if s >> i & 1 == 1 { c } else { cor(0xFFFFFF, 0.08) });
                    }
                }
                for d in [-4.5, 2.5] { t.caixa(R::new(x + 29.5, cy + d, 2.4, 2.4), 1.2, c); }
            }
            Cidades(v) => for (k, (sigla, h, m, dia)) in v.iter().enumerate() {
                let q = (x + 50.0 * k as f32 + 10.0, cy);
                // Claro onde é dia, escuro onde é noite, em qualquer tema.
                t.cru(true);
                t.caixa(R::new(q.0 - 10.0, q.1 - 10.0, 20.0, 20.0), 10.0, if *dia { cor(0xF4F4F6, 1.0) } else { cor(0x26272C, 1.0) });
                let tinta = if *dia { cor(0x1B1C20, 1.0) } else { cor(0xF4F4F6, 1.0) };
                let min = *m as f32 / 60.0;
                t.traco(&[q, roda(q, 4.6, ((h % 12) as f32 + min) / 12.0)], 1.7, tinta);
                t.traco(&[q, roda(q, 7.4, min)], 1.2, tinta);
                t.caixa(R::new(q.0 - 1.3, q.1 - 1.3, 2.6, 2.6), 1.3, AMBAR);
                t.cru(false);
                t.texto(sigla, R::new(q.0 + 12.5, cy - 9.0, 26.0, 18.0), Fonte::Forte, 10.0, Lado::Esq, SUAVE);
            },
            Pontos(feitos, total, fileiras) => {
                let col = total.div_ceil(*fileiras);
                let y0 = cy - (6.0 * *fileiras as f32 - 2.0) / 2.0;
                for i in 0..*total { t.caixa(R::new(x + 6.0 * (i % col) as f32, y0 + 6.0 * (i / col) as f32, 4.0, 4.0), 2.0, if i + 1 == *feitos { BRANCO } else if i < *feitos { c } else { cor(0xFFFFFF, 0.16) }); }
            }
            Semana(v, hoje) => for (k, (ini, n)) in v.iter().enumerate() {
                let q = R::new(x + 22.0 * k as f32, cy - 14.0, 21.0, 28.0);
                let e = k == *hoje;
                if e { t.caixa(q, 7.0, c); }
                // A cor do widget é clara nos temas escuros e escura nos claros; o texto em cima dela é o contrário.
                let sobre = if t.tema_atual().claro { cor(0xFFFFFF, 1.0) } else { cor(0x101114, 1.0) };
                let (a, b) = if e { (sobre, sobre) } else { (SUAVE, BRANCO) };
                t.cru(e);
                t.texto(ini, R::new(q.x, q.y + 2.0, q.w, 11.0), Fonte::Forte, 8.5, Lado::Centro, a);
                t.texto(&n.to_string(), R::new(q.x, q.y + 11.5, q.w, 15.0), Fonte::Forte, 11.5, Lado::Centro, b);
                t.cru(false);
            },
            Duas(a, b) => {
                t.texto(a, R::new(x, cy - 15.0, 80.0, 14.0), Fonte::Forte, 10.0, Lado::Esq, c);
                t.texto(b, R::new(x, cy - 2.5, 80.0, 17.0), Fonte::Forte, 12.5, Lado::Esq, BRANCO);
            }
            Previsao(v) => for (k, (dia, g, max, min)) in v.iter().enumerate() {
                let qx = x + 54.0 * k as f32;
                t.texto(g, R::new(qx, cy - 14.0, 22.0, 28.0), Fonte::Emoji, 14.0, Lado::Centro, BRANCO);
                t.texto(dia, R::new(qx + 22.0, cy - 14.5, 30.0, 14.0), Fonte::Forte, 9.5, Lado::Esq, SUAVE);
                t.texto(&format!("{max}°"), R::new(qx + 22.0, cy - 2.0, 18.0, 15.0), Fonte::Forte, 11.0, Lado::Esq, BRANCO);
                t.texto(&format!("{min}°"), R::new(qx + 37.0, cy - 2.0, 18.0, 15.0), Fonte::Normal, 10.0, Lado::Esq, SUAVE);
            },
            Arco(f, nasce, poe) => {
                let ponto = |k: f32| (x + 6.0 + 84.0 * k, cy + 2.0 - 13.0 * (k * std::f32::consts::PI).sin());
                let linha: Vec<_> = (0..=24).map(|i| ponto(i as f32 / 24.0)).collect();
                t.traco(&linha, 1.6, cor(0xFFFFFF, 0.20));
                if let Some(f) = f {
                    let feito: Vec<_> = (0..=24).map(|i| ponto(f * i as f32 / 24.0)).collect();
                    t.traco(&feito, 2.0, AMBAR);
                    let p = ponto(*f);
                    t.caixa(R::new(p.0 - 5.0, p.1 - 5.0, 10.0, 10.0), 5.0, com_alfa(AMBAR, 0.35));
                    t.caixa(R::new(p.0 - 3.2, p.1 - 3.2, 6.4, 6.4), 3.2, AMBAR);
                }
                t.texto(nasce, R::new(x, cy + 2.5, 48.0, 13.0), Fonte::Forte, 9.5, Lado::Esq, SUAVE);
                t.texto(poe, R::new(x + 48.0, cy + 2.5, 48.0, 13.0), Fonte::Forte, 9.5, Lado::Dir, SUAVE);
            }
            Medidores(a, b) => for (k, (v, nome)) in [(a, "CPU"), (b, "RAM")].into_iter().enumerate() {
                let m = (x + 13.0 + 35.0 * k as f32, cy + 3.5);
                t.arco(m, 12.0, 3.0, -0.25, 0.25, cor(0xFFFFFF, 0.16));
                if *v > 0.01 { t.arco(m, 12.0, 3.0, -0.25, -0.25 + 0.5 * v.min(1.0), if *v >= 0.9 { RUBRO } else if k == 0 { c } else { AMBAR }); }
                t.texto(&format!("{}", (v * 100.0).round()), R::new(m.0 - 12.0, cy - 7.5, 24.0, 13.0), Fonte::Forte, 9.5, Lado::Centro, BRANCO);
                t.texto(nome, R::new(m.0 - 14.0, cy + 4.0, 28.0, 11.0), Fonte::Forte, 7.5, Lado::Centro, SUAVE);
            },
            Onda(v, tomada) => {
                let q = R::new(x, cy - 12.0, 24.0, 24.0);
                t.caixa(q, 8.0, cor(0xFFFFFF, 0.12));
                t.recortar(q, 8.0);
                let nivel = q.y + q.h * (1.0 - v.clamp(0.0, 1.0));
                let topo = |fase: f32, alto: f32| { let mut p: Vec<(f32, f32)> = (0..=12).map(|i| { let k = i as f32 / 12.0; (q.x + q.w * k, nivel + alto * (k * std::f32::consts::TAU + fase).sin()) }).collect(); p.extend([(q.x + q.w, q.y + q.h), (q.x, q.y + q.h)]); p };
                let cheia = if *tomada { VERDE } else if *v <= 0.2 { RUBRO } else { cor(0x3EA6FF, 1.0) };
                t.forma(&topo(2.2, 1.8), com_alfa(cheia, 0.45));
                t.forma(&topo(0.0, 1.5), cheia);
                t.soltar();
                t.texto(&format!("{}", (v * 100.0).round()), q, Fonte::Forte, 10.5, Lado::Centro, BRANCO);
            }
            Celulas(v) => {
                let n = (v * 20.0).ceil() as i32;
                // Enche de baixo para cima, da esquerda para a direita.
                for i in 0..20 { let (col, lin) = (i % 5, i / 5); t.caixa(R::new(x + 5.0 * col as f32, cy + 6.0 - 5.0 * lin as f32, 3.6, 3.6), 1.8, if i < n { carga(*v) } else { cor(0xFFFFFF, 0.16) }); }
            }
            Nucleo(v, tomada) => {
                let m = (x + 12.0, cy);
                let c = if *tomada { VERDE } else { carga(*v) };
                for i in 0..12 { let de = (i as f32 + 0.16) / 12.0; t.arco(m, 11.0, 2.2, de, de + 0.05, if (i as f32) < v * 12.0 { c } else { cor(0xFFFFFF, 0.16) }); }
                t.brilho(m, 9.0, 9.0, com_alfa(c, 0.55));
                t.caixa(R::new(m.0 - 6.5, m.1 - 6.5, 13.0, 13.0), 6.5, cor(0x0B0B0C, 0.75));
                t.texto(&format!("{}", (v * 100.0).round()), R::new(m.0 - 9.0, m.1 - 7.0, 18.0, 14.0), Fonte::Forte, 8.0, Lado::Centro, BRANCO);
            }
            Ponteiro(v) => {
                let m = (x + 14.0, cy + 6.0);
                for i in 0..=8 { let f = -0.25 + 0.5 * i as f32 / 8.0; t.traco(&[roda(m, 13.0, f), roda(m, if i % 4 == 0 { 9.5 } else { 11.0 }, f)], 1.4, if i < 2 { RUBRO } else { SUAVE }); }
                t.traco(&[m, roda(m, 9.5, -0.25 + 0.5 * v.clamp(0.0, 1.0))], 2.0, AMBAR);
                t.caixa(R::new(m.0 - 2.5, m.1 - 2.5, 5.0, 5.0), 2.5, BRANCO);
            }
            Trafego(v) => cartoes::grafico(t, R::new(x, cy - 9.0, 54.0, 18.0), v, v.iter().copied().fold(50_000.0, f32::max), c),
            Linha(v, hora) => for (i, m) in v.iter().enumerate().take(24) {
                let qx = x + 4.0 * i as f32;
                let h = if *m > 0 { 3.0 + 13.0 * (*m as f32 / 60.0).min(1.0) } else { 2.0 };
                t.caixa(R::new(qx, cy + 9.0 - h, 2.8, h), 1.4, if *m > 0 { c } else { cor(0xFFFFFF, if i > *hora { 0.10 } else { 0.20 }) });
                if i == *hora { t.caixa(R::new(qx + 0.1, cy + 11.0, 2.6, 2.6), 1.3, BRANCO); }
            },
            Nivel(v, mudo) => {
                let q = R::new(x, cy - 4.0, 72.0, 8.0);
                t.caixa(q, 4.0, cor(0xFFFFFF, 0.16));
                if *v > 0.0 { t.caixa(R::new(q.x, q.y, (q.w * v.min(1.0)).max(8.0), q.h), 4.0, if *mudo { SUAVE } else { c }); }
            }
            Faixa(f, toca) => {
                let m = (x + 12.0, cy);
                t.arco(m, 10.5, 2.6, 0.0, 1.0, cor(0xFFFFFF, 0.16));
                if *f > 0.005 { t.arco(m, 10.5, 2.6, 0.0, f.min(1.0), c); }
                t.icone(if *toca { "\u{F8AE}" } else { "\u{F5B0}" }, R::new(x, cy - 12.0, 24.0, 24.0), 9.5, BRANCO);
            }
            Tecla(s) => {
                let q = R::new(x, cy - 10.0, self.largura(), 20.0);
                t.caixa(R::new(q.x, q.y + 1.5, q.w, q.h), 6.0, cor(0, 0.25));
                t.caixa(q, 6.0, cor(0xFFFFFF, 0.16));
                t.texto(s, q, Fonte::Forte, 11.0, Lado::Centro, BRANCO);
            }
        }
    }
}

/// O idioma do teclado no programa em uso, como "POR" ou "ENG".
pub fn lingua(janela: HWND) -> String {
    use windows::Win32::Globalization::*;
    unsafe {
        let h = GetKeyboardLayout(GetWindowThreadProcessId(janela, None));
        let mut b = [0u16; 9];
        let n = GetLocaleInfoW((h.0 as usize & 0xFFFF) as u32, LOCALE_SISO639LANGNAME2, Some(&mut b));
        if n <= 1 { "—".into() } else { String::from_utf16_lossy(&b[..n as usize - 1]).to_uppercase() }
    }
}

/// Passa a janela em uso para o próximo idioma de teclado instalado.
pub fn proxima_lingua(janela: HWND) {
    unsafe {
        let mut v = [HKL::default(); 16];
        let n = (GetKeyboardLayoutList(Some(&mut v)).max(0) as usize).min(v.len());
        if n < 2 { return sistema::abrir("ms-settings:regionlanguage"); }
        let atual = GetKeyboardLayout(GetWindowThreadProcessId(janela, None));
        let i = v[..n].iter().position(|h| *h == atual).map_or(0, |i| (i + 1) % n);
        let _ = PostMessageW(Some(janela), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(v[i].0 as isize));
    }
}

/// Preto no branco, com a margem que as câmeras pedem e cada quadradinho em pixels inteiros.
pub fn desenhar_qr(t: &Tela, q: &qr::Qr, r: R) {
    let e = t.escala_atual();
    let m = ((r.w.min(r.h) * e / (q.n + 8) as f32).floor() / e).max(1.0 / e);
    let l = m * q.n as f32;
    let (x0, y0) = (((r.x + (r.w - l) / 2.0) * e).round() / e, ((r.y + (r.h - l) / 2.0) * e).round() / e);
    t.cru(true);
    t.caixa(R::new(x0 - 4.0 * m, y0 - 4.0 * m, l + 8.0 * m, l + 8.0 * m), 10.0, cor(0xFFFFFF, 1.0));
    for y in 0..q.n {
        let mut x = 0;
        while x < q.n {
            let fim = (x..q.n).find(|k| !q.em(*k, y)).unwrap_or(q.n);
            if fim > x { t.caixa(R::new(x0 + m * x as f32, y0 + m * y as f32, m * (fim - x) as f32, m), 0.0, cor(0, 1.0)); }
            x = fim + 1;
        }
    }
    t.cru(false);
}

fn so(a: Arte) -> Bloco { Bloco { peca: Peca::Arte(a), ..Default::default() } }

impl App {
    /// O que cada widget desenhado mostra agora.
    pub fn bloco_arte(&self, id: &str) -> Option<Bloco> {
        let (t, hoje) = (agora(), Data::hoje());
        let (h, m) = (t.wHour, t.wMinute);
        let breve = |s: &str, n: usize| tr(s).chars().take(n).collect::<String>().to_uppercase();
        let espera = |id| Bloco { glifo: widgets::info(id).glifo, texto: "…".into(), ..Default::default() };
        let (l, p) = (&self.wd.l, &self.wd.p);
        Some(match id {
            "segmentos" => so(Segmentos([(h / 10) as u8, (h % 10) as u8, (m / 10) as u8, (m % 10) as u8])),
            "cidades" => {
                let k0 = p.n("cidade_mundo", 0).max(0) as usize;
                so(Cidades((0..3).map(|i| { let k = (k0 + i) % CIDADES.len(); let (h, m, _) = hora_em(k); (CIDADES[k].0.split(' ').map(|x| x.chars().next().unwrap_or(' ')).collect::<String>(), CIDADES[k].0, h, m) })
                    .map(|(ini, nome, h, m)| (if ini.chars().count() > 1 { ini } else { breve(nome, 3) }, h, m, (6..18).contains(&h))).collect()))
            }
            "pontos_dia" => Bloco { texto: pct((h * 60 + m) as f32 / 1440.0), minimo: "00%", ..so(Pontos(h + 1, 24, 3)) },
            "pontos_mes" => { let n = dias_do_mes(hoje.a, hoje.m); Bloco { texto: pct(hoje.d as f32 / n as f32), minimo: "00%", sub: breve(MESES[hoje.m as usize - 1], 3).to_lowercase(), ..so(Pontos(hoje.d as u16, n as u16, 3)) } }
            "pontos_ano" => { let s = (hoje.do_ano() - 1) / 7 + 1; Bloco { texto: pct(hoje.do_ano() as f32 / hoje.total_do_ano() as f32), minimo: "00%", sub: hoje.a.to_string(), ..so(Pontos(s.min(52) as u16, 52, 4)) } }
            "sete_dias" => { let d0 = hoje.dias() - hoje.semana() as i32; so(Semana((0..7).map(|i| (breve(SEMANA[i as usize], 1), Data::de_dias(d0 + i).d)).collect(), hoje.semana())) }
            "data_inteira" => so(Duas(breve(SEMANA[hoje.semana()], 20), if ingles() { format!("{} {}", &tr(MESES[hoje.m as usize - 1])[..3], hoje.d) } else { format!("{} {}", hoje.d, breve(MESES[hoje.m as usize - 1], 3).to_lowercase()) })),
            "previsao" | "arco_sol" | "clima_mais" => {
                if p.lugar().is_none() { return Some(Bloco { glifo: widgets::info(id).glifo, texto: tr("Escolher cidade").into(), ..Default::default() }); }
                let Some(c) = &l.clima else { return Some(espera(id)) };
                match id {
                    "previsao" => so(Previsao(c.dias.iter().enumerate().skip(1).take(3).map(|(i, d)| (breve(SEMANA[Data::de_dias(hoje.dias() + i as i32).semana()], 3), ceu(d.codigo, true).0, d.max.round() as i32, d.min.round() as i32)).collect())),
                    "arco_sol" => { let Some(d) = c.dias.first() else { return Some(espera(id)) }; let n = (h * 60 + m) as f32; let f = (n - d.nasce as f32) / (d.poe as f32 - d.nasce as f32).max(1.0); so(Arco((0.0..=1.0).contains(&f).then_some((f * 100.0).round() / 100.0), widgets::hm(d.nasce as i64), widgets::hm(d.poe as i64))) }
                    _ => { let (max, min) = c.dias.first().map_or((0, 0), |d| (d.max.round() as i32, d.min.round() as i32)); Bloco { peca: Peca::Emoji(ceu(c.codigo, c.dia).0), texto: format!("{}°", c.temp.round()), sub: format!("↑{max}° ↓{min}° · {} km/h", c.vento.round()), ..Default::default() } }
                }
            }
            "medidores" => so(Medidores((l.cpu * 100.0).round() / 100.0, (l.ram.0 as f32 / l.ram.1.max(1) as f32 * 100.0).round() / 100.0)),
            "bateria_onda" | "bateria_pontos" | "bateria_nucleo" | "bateria_ponteiro" => {
                let Some((b, tomada)) = self.bat else { return Some(Bloco { glifo: "\u{E83F}", texto: tr("sem bateria").into(), ..Default::default() }) };
                let v = b as f32 / 100.0;
                let texto = if matches!(id, "bateria_pontos" | "bateria_ponteiro") { format!("{b}%") } else { String::new() };
                Bloco { texto, minimo: "", alerta: b <= 20 && !tomada, ..so(match id { "bateria_onda" => Onda(v, tomada), "bateria_pontos" => Celulas(v), "bateria_nucleo" => Nucleo(v, tomada), _ => Ponteiro(v) }) }
            }
            "trafego" => Bloco { texto: format!("↓ {}/s", widgets::tamanho(l.rede.0)), minimo: "↓ 000 KB/s", ..so(Trafego(l.hist_rede.clone())) },
            "linha_dia" => Bloco { texto: widgets::duracao(p.hoje("tela") as u64), ..so(Linha((0..24).map(|i| p.hoje(&format!("tela_{i}")).clamp(0, 60) as u8).collect(), h as usize)) },
            "barra_volume" => Bloco { glifo: self.icone_volume(), texto: if self.vol.1 { tr("mudo").into() } else { pct(self.vol.0) }, minimo: "00%", ..so(Nivel(self.vol.0, self.vol.1)) },
            "faixa" => so(Faixa(if self.m.dur > 0.0 { ((self.m.agora() / self.m.dur) as f32 * 100.0).round() / 100.0 } else { 0.0 }, self.m.tocando)),
            "idioma_teclado" => so(Tecla(lingua(self.foco))),
            _ => return None,
        })
    }

    /// Brilho nas bordas e um reflexo que escorre: o acabamento líquido, para qualquer peça de vidro.
    pub fn liquido(&self, t: &Tela, r: R, raio: f32) { if self.cfg.op(Op::Acabamento) == 4 { liquido(t, r, raio); } }
    /// O fundo da barra, mais fechado enquanto uma janela passa por trás dela.
    pub fn fundo_da_barra(&mut self) -> Cor {
        let f = self.suave("barra_cheia".into(), if self.atras { 1.0 } else { 0.0 });
        let mut c = self.cfg.fundo();
        c[3] += (c[3].max(0.97) - c[3]) * f;
        c
    }
    /// Há uma janela atrás da barra? Só olha quando o ajuste está ligado.
    pub fn ver_atras(&mut self) {
        let sim = self.cfg.op(Op::BarraCheia) == 1 && self.visivel && !self.recolhida && {
            // Dois pixels a mais: maximizada, a janela só encosta na barra.
            let (alto, lado) = (self.barra_px() + self.folga_px() + 2, self.lateral());
            let (x0, y0, x1, y1) = match lado { 1 => (0, 0, alto, self.sh), 2 => (self.sw - alto, 0, self.sw, self.sh), _ if self.no_topo() => (0, 0, self.sw, alto), _ => (0, self.sh - alto, self.sw, self.sh) };
            self.grupos.iter().flat_map(|g| &g.janelas).any(|h| unsafe { IsWindowVisible(*h).as_bool() && !IsIconic(*h).as_bool() } && { let m = animacao::moldura(*h); m.left < x1 && m.right > x0 && m.top < y1 && m.bottom > y0 })
        };
        if sim != self.atras { self.atras = sim; self.pedir(0); }
    }
    /// O Caps Lock ou o Num Lock acabou de mudar.
    pub fn avisar_trava(&mut self, k: VIRTUAL_KEY) {
        let liga = unsafe { GetKeyState(k.0 as i32) } & 1 == 1;
        self.recado_curto(if liga { "\u{E72E}" } else { "\u{E785}" }, match (k == VK_CAPITAL, liga) { (true, true) => "Caps Lock ligado", (true, false) => "Caps Lock desligado", (false, true) => "Num Lock ligado", _ => "Num Lock desligado" });
    }
    /// Notificações de cada programa da barra, para o selo no ícone dele.
    pub fn avisos_de(&self, i: usize) -> usize {
        let Some(g) = self.grupos.get(i) else { return 0 };
        let l = avisos::LISTA.lock().unwrap();
        if l.is_empty() { return 0; }
        let dele = |chave: &str, nome: &str| { let nome = apps::simples(nome); l.iter().filter(|n| (!n.aumid.is_empty() && n.aumid.eq_ignore_ascii_case(chave)) || (!nome.is_empty() && apps::simples(&n.app) == nome)).count() };
        if g.membros.is_empty() { dele(&g.chave, &g.nome) } else { g.membros.iter().filter_map(|m| self.grupos.iter().find(|x| x.chave == *m)).map(|x| dele(&x.chave, &x.nome)).sum() }
    }
    /// O selo no canto do ícone `c`: o número ou só um ponto.
    pub fn selo(&self, t: &Tela, i: usize, c: R) {
        let modo = self.cfg.op(Op::Selos);
        if modo == 0 { return; }
        let n = self.avisos_de(i);
        if n == 0 { return; }
        t.cru(true);
        if modo == 2 { t.caixa(R::new(c.x + c.w - 6.0, c.y - 1.0, 8.0, 8.0), 4.0, cor(0xF0443C, 1.0)); }
        else {
            let s = if n > 9 { "9+".into() } else { n.to_string() };
            let w = if n > 9 { 17.0 } else { 13.0 };
            let q = R::new(c.x + c.w - w + 4.0, c.y - 3.0, w, 13.0);
            t.caixa(q, 6.5, cor(0xF0443C, 1.0));
            t.texto(&s, q, Fonte::Forte, 9.0, Lado::Centro, cor(0xFFFFFF, 1.0));
        }
        t.cru(false);
    }
}

pub fn liquido(t: &Tela, r: R, raio: f32) {
    let claro = t.tema_atual().claro;
    let (b, realce) = (|a: f32| cor(0xFFFFFF, a), t.tema_atual().realce);
    let forca = if claro { 1.0 } else { 0.72 };
    t.cru(true);
    t.recortar(r, raio);
    // Luz de cima, como em uma gota, e a cor do tema refletida no fundo.
    t.fundir(R::new(r.x, r.y, r.w, r.h.min(90.0) * 0.5), b(0.20 * forca), b(0.0));
    t.brilho((r.x + r.w * 0.82, r.y + r.h), r.w.min(260.0) * 0.5, r.h.min(160.0) * 0.55, com_alfa(realce, 0.20));
    t.brilho((r.x + r.w * 0.14, r.y), r.w.min(220.0) * 0.4, r.h.min(120.0) * 0.5, b(0.16 * forca));
    t.soltar();
    // As bordas dobram a luz: claras em cantos opostos, com um fio frio e outro quente por dentro.
    let (a, z) = ((r.x, r.y), (r.x + r.w.min(r.h * 4.0), r.y + r.h));
    t.contorno_faixa(r.folga(-1.6), (raio - 1.6).max(0.0), 1.4, a, z, &[(0.0, cor(0x7FE7FF, 0.28)), (0.4, cor(0x7FE7FF, 0.0)), (0.6, cor(0xFF9AD5, 0.0)), (1.0, cor(0xFF9AD5, 0.26))]);
    t.contorno_faixa(r.folga(-0.5), (raio - 0.5).max(0.0), 1.0, a, z, &[(0.0, b(0.85 * forca)), (0.35, b(0.14)), (0.65, b(0.10)), (1.0, b(0.60 * forca))]);
    t.cru(false);
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn larguras() {
        assert!(Onda(0.5, false).curta() && Nucleo(1.0, true).curta() && Faixa(0.0, false).curta() && !Medidores(0.1, 0.2).curta());
        assert_eq!((Pontos(3, 31, 3).largura(), Pontos(3, 24, 3).largura()), (64.0, 46.0));
    }
    #[test]
    fn lingua_do_teclado() { let s = lingua(HWND::default()); assert!(!s.is_empty() && s.chars().count() <= 3, "{s}"); }
}
