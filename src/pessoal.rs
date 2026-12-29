//! O que você escreve nos widgets (tarefas, nota, hábitos...), salvo em `prisma-dados.txt` ao lado do
//! programa, e as contas de calendário.
use crate::idioma::{self, ingles, tr};
use std::collections::BTreeMap;
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::System::SystemInformation::GetLocalTime;

#[derive(Default)]
pub struct Pessoal { m: BTreeMap<String, String>, pub sujo: bool }

#[derive(Clone, PartialEq)]
pub struct Tarefa { pub feita: bool, pub data: Option<Data>, pub texto: String }

fn arquivo() -> Option<std::path::PathBuf> { crate::loja::dado("prisma-dados.txt") }

impl Pessoal {
    pub fn ler() -> Pessoal {
        let t = arquivo().and_then(|a| std::fs::read_to_string(a).ok()).unwrap_or_default();
        let m = t.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.to_string(), v.replace("\\n", "\n").replace("\\b", "\\"))).collect();
        Pessoal { m, sujo: false }
    }
    pub fn salvar(&mut self) {
        if !std::mem::take(&mut self.sujo) { return; }
        let t: String = self.m.iter().map(|(k, v)| format!("{k}={}\n", v.replace('\\', "\\b").replace('\r', "").replace('\n', "\\n"))).collect();
        // Escreve ao lado e troca de uma vez: uma queda no meio não perde as notas.
        if let Some(a) = arquivo() {
            let novo = a.with_extension("novo");
            if std::fs::write(&novo, t).is_err() || std::fs::rename(&novo, &a).is_err() { self.sujo = true; }
        }
    }
    pub fn s(&self, k: &str) -> String { self.m.get(k).cloned().unwrap_or_default() }
    pub fn n(&self, k: &str, padrao: i64) -> i64 { self.m.get(k).and_then(|v| v.parse().ok()).unwrap_or(padrao) }
    pub fn por(&mut self, k: &str, v: impl ToString) { self.m.insert(k.into(), v.to_string()); self.sujo = true; }
    pub fn tirar(&mut self, k: &str) { self.m.remove(k); self.sujo = true; }
    /// Contagens que recomeçam a cada dia.
    pub fn hoje(&self, k: &str) -> i64 { self.s(k).split_once(' ').filter(|x| x.0 == Data::hoje().iso()).and_then(|x| x.1.parse().ok()).unwrap_or(0) }
    pub fn por_hoje(&mut self, k: &str, v: i64) { self.por(k, format!("{} {v}", Data::hoje().iso())); }

    /// Minutos de hoje em cada programa: caminho, nome e minutos, do mais usado para o menos.
    pub fn apps_hoje(&self) -> Vec<(String, String, i64)> {
        let s = self.s("uso_apps");
        let mut l = s.lines();
        if l.next() != Some(&Data::hoje().iso()) { return vec![]; }
        let mut v: Vec<_> = l.filter_map(|l| { let mut p = l.splitn(3, '|'); let n = p.next()?.parse().ok()?; let nome = p.next()?.into(); Some((p.next()?.into(), nome, n)) }).collect();
        v.sort_by_key(|x: &(String, String, i64)| -x.2);
        v
    }
    pub fn contar_app(&mut self, caminho: &str, nome: &str) {
        let mut v = self.apps_hoje();
        match v.iter_mut().find(|x| x.0 == caminho) { Some(x) => x.2 += 1, None => v.push((caminho.into(), nome.replace('|', " "), 1)) }
        let t: String = v.iter().map(|(c, n, m)| format!("\n{m}|{n}|{c}")).collect();
        self.por("uso_apps", format!("{}{t}", Data::hoje().iso()));
    }

    pub fn tarefas(&self) -> Vec<Tarefa> {
        self.s("tarefas").lines().filter_map(|l| {
            let mut p = l.splitn(3, '|');
            Some(Tarefa { feita: p.next()? == "1", data: Data::de_iso(p.next()?), texto: p.next()?.into() })
        }).collect()
    }
    pub fn por_tarefas(&mut self, v: &[Tarefa]) {
        let t: Vec<_> = v.iter().map(|t| format!("{}|{}|{}", t.feita as u8, t.data.map(|d| d.iso()).unwrap_or_default(), t.texto)).collect();
        self.por("tarefas", t.join("\n"));
    }
    /// Cada hábito e se já foi feito hoje.
    pub fn habitos(&self) -> Vec<(String, bool)> {
        let h = Data::hoje().iso();
        self.s("habitos").lines().filter_map(|l| l.split_once('|')).map(|(d, n)| (n.to_string(), d == h)).collect()
    }
    pub fn por_habitos(&mut self, v: &[(String, bool)]) {
        let h = Data::hoje().iso();
        let t: Vec<_> = v.iter().map(|(n, f)| format!("{}|{n}", if *f { h.as_str() } else { "" })).collect();
        self.por("habitos", t.join("\n"));
    }
    pub fn lugar(&self) -> Option<(f64, f64)> { let s = self.s("lugar"); let (a, b) = s.split_once(' ')?; Some((a.parse().ok()?, b.parse().ok()?)) }
}

/// "15:00", "15h" ou "15h30".
fn hora_escrita(s: &str) -> Option<String> {
    if ingles() && let Some(m) = idioma::hora_12(&s.to_lowercase()) { return Some(format!("{:02}:{:02}", m / 60, m % 60)); }
    let (h, m) = s.split_once([':', 'h'])?;
    let (h, m): (u8, u8) = (h.parse().ok()?, if m.is_empty() && s.ends_with('h') { 0 } else if m.len() == 2 { m.parse().ok()? } else { return None });
    (h < 24 && m < 60).then(|| format!("{h:02}:{m:02}"))
}
fn data_escrita(s: &str, hoje: Data) -> Option<Data> {
    let s = crate::apps::simples(s);
    let dia = s.trim_end_matches("-feira");
    let dia = if ingles() { idioma::palavra_de_tempo(dia).unwrap_or(dia) } else { dia };
    if let Some(n) = SEMANA.iter().position(|x| crate::apps::simples(x) == dia) {
        // O próximo dia com esse nome; se é hoje, o da semana que vem.
        let d = (n as i32 - hoje.semana() as i32).rem_euclid(7);
        return Some(Data::de_dias(hoje.dias() + if d == 0 { 7 } else { d }));
    }
    match dia {
        "hoje" => Some(hoje),
        "amanha" => Some(Data::de_dias(hoje.dias() + 1)),
        f => f.split_once('/').and_then(|(d, m)| {
            let (d, m) = idioma::dia_e_mes(d, m);
            let mut x = Data { a: hoje.a, m: m.parse().ok()?, d: d.parse().ok()? };
            if !(1..=12).contains(&x.m) || !(1..=dias_do_mes(x.a, x.m)).contains(&x.d) { return None; }
            if x.dias() < hoje.dias() { x.a += 1; }
            Some(x)
        }),
    }
}
/// "Pagar conta 05/01", "Dentista amanhã às 15:00": a data e a hora no fim da frase viram o prazo.
/// A hora fica no fim do texto, depois de um ponto; é dali que sai o lembrete.
pub fn nova_tarefa(s: &str) -> Tarefa {
    let s = s.trim().replace('|', "/");
    let hoje = Data::hoje();
    let mut p: Vec<&str> = s.split_whitespace().collect();
    let (mut data, mut hora) = (None, None);
    while let Some(u) = p.last() {
        // "3 pm" e "Jan 5" são duas palavras.
        if ingles() && let [.., a, b] = p[..] {
            let (a, b) = (a.to_lowercase(), b.to_lowercase());
            let par = idioma::mes_ingles(&a).zip(idioma::ordinal(&b)).or_else(|| idioma::mes_ingles(&b).zip(idioma::ordinal(&a)));
            let h = if matches!(b.as_str(), "am" | "pm") { hora_escrita(&format!("{a}{b}")) } else { None };
            if hora.is_none() && h.is_some() { hora = h; p.truncate(p.len() - 1); }
            else if data.is_none() && let Some((m, d)) = par {
                let faz = |a| Data { a, m, d: d.min(dias_do_mes(a, m)) };
                data = Some(if faz(hoje.a).dias() < hoje.dias() { faz(hoje.a + 1) } else { faz(hoje.a) });
                p.truncate(p.len() - 1);
            } else if hora.is_none() && let Some(h) = hora_escrita(&b) { hora = Some(h); }
            else if data.is_none() && let Some(d) = data_escrita(&b, hoje) { data = Some(d); }
            else { break; }
        } else
        if hora.is_none() && let Some(h) = hora_escrita(u) { hora = Some(h); }
        else if data.is_none() && let Some(d) = data_escrita(u, hoje) { data = Some(d); }
        else { break; }
        p.pop();
        // "às 15:00", "na sexta", "dia 05/01": a ligação sai junto.
        if p.len() > 1 && p.last().is_some_and(|x| matches!(x.to_lowercase().as_str(), "às" | "as" | "na" | "no" | "em" | "dia") && !ingles() || matches!(x.to_lowercase().as_str(), "at" | "on" | "by") && ingles()) { p.pop(); }
    }
    if p.is_empty() || (data.is_none() && hora.is_none()) { return Tarefa { feita: false, data: None, texto: s }; }
    if let (None, Some(h)) = (&data, &hora) {
        let t = agora();
        data = Some(Data::de_dias(hoje.dias() + (*h <= format!("{:02}:{:02}", t.wHour, t.wMinute)) as i32));
    }
    let texto = p.join(" ");
    Tarefa { feita: false, data, texto: hora.map_or(texto.clone(), |h| format!("{texto} · {h}")) }
}

// ---------- Datas ----------

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Data { pub a: i32, pub m: i32, pub d: i32 }
pub const MESES: [&str; 12] = ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];
pub const SEMANA: [&str; 7] = ["domingo", "segunda", "terça", "quarta", "quinta", "sexta", "sábado"];

pub fn agora() -> SYSTEMTIME { unsafe { GetLocalTime() } }
pub fn dias_do_mes(a: i32, m: i32) -> i32 { match m { 2 => if a % 4 == 0 && (a % 100 != 0 || a % 400 == 0) { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 } }

impl Data {
    pub fn hoje() -> Data { let t = agora(); Data { a: t.wYear as i32, m: t.wMonth as i32, d: t.wDay as i32 } }
    /// Dias desde 1/1/1970.
    pub fn dias(self) -> i32 {
        let a = if self.m <= 2 { self.a - 1 } else { self.a };
        let (era, m) = (a.div_euclid(400), (self.m + 9) % 12);
        let ano = a - era * 400;
        era * 146097 + ano * 365 + ano / 4 - ano / 100 + (153 * m + 2) / 5 + self.d - 1 - 719468
    }
    pub fn de_dias(n: i32) -> Data {
        // Parte de uma estimativa e anda até o dia certo.
        let mut x = Data { a: 1970 + n.div_euclid(366), m: 1, d: 1 };
        while (Data { a: x.a + 1, m: 1, d: 1 }).dias() <= n { x.a += 1; }
        while x.m < 12 && (Data { m: x.m + 1, ..x }).dias() <= n { x.m += 1; }
        x.d = n - x.dias() + 1;
        x
    }
    /// 0 é domingo.
    pub fn semana(self) -> usize { (self.dias() + 4).rem_euclid(7) as usize }
    pub fn iso(self) -> String { format!("{:04}-{:02}-{:02}", self.a, self.m, self.d) }
    pub fn de_iso(s: &str) -> Option<Data> {
        let mut p = s.split('-').map(|x| x.parse::<i32>().ok());
        Some(Data { a: p.next()??, m: p.next()??.clamp(1, 12), d: p.next()??.clamp(1, 31) })
    }
    pub fn do_ano(self) -> i32 { self.dias() - Data { a: self.a, m: 1, d: 1 }.dias() + 1 }
    pub fn total_do_ano(self) -> i32 { if dias_do_mes(self.a, 2) == 29 { 366 } else { 365 } }
    /// Semana do ano, contada como no resto do mundo: a primeira é a que tem a primeira quinta-feira.
    pub fn numero_semana(self) -> i32 {
        let quinta = Data::de_dias(self.dias() - (self.semana() as i32 + 6) % 7 + 3);
        (quinta.do_ano() - 1) / 7 + 1
    }
    pub fn quando(self) -> String {
        match self.dias() - Data::hoje().dias() { 0 => tr("hoje").into(), 1 => tr("amanhã").into(), -1 => tr("ontem").into(), n if n < 0 => f!("há {} dias", "{} days ago", -n), n if n < 7 => tr(SEMANA[self.semana()]).into(), _ if ingles() => format!("{} {}", &tr(MESES[self.m as usize - 1])[..3], self.d), _ => format!("{:02}/{:02}", self.d, self.m) }
    }
}

/// Fase da lua, de 0 (nova) a 1, passando por 0,5 (cheia).
pub fn lua(dias: f64) -> f64 { ((dias - 10962.7597) / 29.530588853).rem_euclid(1.0) }
pub fn nome_lua(f: f64) -> &'static str {
    ["Lua nova", "Crescente", "Quarto crescente", "Gibosa crescente", "Lua cheia", "Gibosa minguante", "Quarto minguante", "Minguante"][((f * 8.0).round() as usize) % 8]
}

fn em_palavras(h: u16, m: u16) -> String {
    const N: [&str; 20] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
    let hora = |h: u16| N[(h as usize + 11) % 12 + 1];
    match (h, m) {
        (0, 0) => "midnight".into(), (12, 0) => "noon".into(), (_, 0) => format!("{} o'clock", hora(h)),
        (_, 15) => format!("quarter past {}", hora(h)), (_, 30) => format!("half past {}", hora(h)), (_, 45) => format!("quarter to {}", hora(h + 1)),
        (_, 1..=9) => format!("{} oh {}", hora(h), N[m as usize]), (_, 10..=19) => format!("{} {}", hora(h), N[m as usize]),
        _ => { let d = ["twenty", "thirty", "forty", "fifty"][(m / 10 - 2) as usize]; if m % 10 == 0 { format!("{} {d}", hora(h)) } else { format!("{} {d}-{}", hora(h), N[(m % 10) as usize]) } }
    }
}
pub fn por_extenso(h: u16, m: u16) -> String {
    if ingles() { return em_palavras(h, m); }
    const N: [&str; 20] = ["zero", "um", "dois", "três", "quatro", "cinco", "seis", "sete", "oito", "nove", "dez", "onze", "doze", "treze", "quatorze", "quinze", "dezesseis", "dezessete", "dezoito", "dezenove"];
    let num = |n: u16| if n < 20 { N[n as usize].to_string() } else { let d = ["vinte", "trinta", "quarenta", "cinquenta"][(n / 10 - 2) as usize]; if n % 10 == 0 { d.into() } else { format!("{d} e {}", N[(n % 10) as usize]) } };
    let hora = match h { 0 => "meia-noite".into(), 12 => "meio-dia".into(), 1 => "uma".into(), 2 => "duas".into(), 21 => "vinte e uma".into(), 22 => "vinte e duas".into(), _ => num(h) };
    match m { 0 => if matches!(h, 0 | 12) { hora } else { format!("{hora} em ponto") }, 30 => format!("{hora} e meia"), _ => format!("{hora} e {}", num(m)) }
}
pub fn saudacao(h: u16) -> &'static str { match h { 5..=11 => "Bom dia", 12..=17 => "Boa tarde", _ => "Boa noite" } }

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn frases() {
        let h = Data::hoje();
        let t = |s: &str| { let t = nova_tarefa(s); (t.texto, t.data.map(|d| d.dias() - h.dias())) };
        assert_eq!(t("Dentista amanhã às 15:00"), ("Dentista · 15:00".into(), Some(1)));
        assert_eq!(t("Dentista 9h30 amanhã"), ("Dentista · 09:30".into(), Some(1)));
        assert_eq!(t("Ligar hoje"), ("Ligar".into(), Some(0)));
        assert_eq!(t("Comprar pão"), ("Comprar pão".into(), None));
        assert_eq!(t("amanhã"), ("amanhã".into(), None));
        let (s, d) = t("Reunião na sexta-feira 14h");
        assert_eq!(s, "Reunião · 14:00");
        assert!((1..=7).contains(&d.unwrap()) && Data::de_dias(h.dias() + d.unwrap()).semana() == 5);
        assert_eq!((por_extenso(21, 0), por_extenso(15, 5)), ("vinte e uma em ponto".into(), "quinze e cinco".into()));
        let _en = idioma::EmIngles::novo();
        for s in ["Dentist tomorrow at 3pm", "Dentist tomorrow 3 pm", "Dentist 15:00 tomorrow"] { assert_eq!(t(s), ("Dentist · 15:00".into(), Some(1)), "{s}"); }
        assert_eq!((t("Buy bread"), t("Call today")), (("Buy bread".into(), None), ("Call".into(), Some(0))));
        let n = nova_tarefa("Pay bill Jan 5");
        assert_eq!((n.texto.as_str(), n.data.map(|d| (d.d, d.m))), ("Pay bill", Some((5, 1))));
        for (h, m, s) in [(0, 0, "midnight"), (12, 0, "noon"), (21, 0, "nine o'clock"), (0, 5, "twelve oh five"), (12, 45, "quarter to one"), (23, 21, "eleven twenty-one"), (15, 30, "half past three")] { assert_eq!(por_extenso(h, m), s); }
    }
}
