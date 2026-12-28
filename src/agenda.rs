//! Agenda: calendário com os lembretes de cada dia, escritos como se fala
//! ("Dentista amanhã 15:00", "Aluguel todo dia 5", "Tirar o bolo em 20 min").
use super::*;
use pessoal::*;

#[derive(Clone, PartialEq, Debug)]
pub struct Lembrete { pub data: Data, pub min: Option<i32>, pub rep: u8, pub avisado: String, pub texto: String }
pub const REPETE: [&str; 5] = ["", "todo dia", "toda semana", "todo mês", "todo ano"];

impl Lembrete {
    pub fn cai_em(&self, d: Data) -> bool {
        if d.dias() < self.data.dias() { return false; }
        match self.rep {
            0 => d == self.data, 1 => true, 2 => (d.dias() - self.data.dias()) % 7 == 0,
            // Dia 31 cai no último dia dos meses mais curtos.
            3 => d.d == self.data.d.min(dias_do_mes(d.a, d.m)),
            _ => d.m == self.data.m && d.d == self.data.d.min(dias_do_mes(d.a, d.m)),
        }
    }
    pub fn proxima(&self, desde: Data) -> Option<Data> { (0..=366).map(|i| Data::de_dias(desde.dias() + i)).find(|d| self.cai_em(*d)) }
    pub fn hora(&self) -> String { self.min.map_or("dia todo".into(), |m| format!("{:02}:{:02}", m / 60, m % 60)) }
}

impl Pessoal {
    pub fn lembretes(&self) -> Vec<Lembrete> {
        self.s("lembretes").lines().filter_map(|l| {
            let mut p = l.splitn(5, '|');
            Some(Lembrete { data: Data::de_iso(p.next()?)?, min: p.next()?.parse().ok(), rep: p.next()?.parse().ok()?, avisado: p.next()?.into(), texto: p.next()?.into() })
        }).collect()
    }
    pub fn por_lembretes(&mut self, v: &[Lembrete]) {
        let t: Vec<_> = v.iter().map(|l| format!("{}|{}|{}|{}|{}", l.data.iso(), l.min.map(|m| m.to_string()).unwrap_or_default(), l.rep, l.avisado, l.texto.replace(['\n', '\r'], " "))).collect();
        self.por("lembretes", t.join("\n"));
    }
    /// Lembretes de um dia, com a posição de cada um na lista completa.
    pub fn do_dia(&self, d: Data) -> Vec<(usize, Lembrete)> {
        let mut v: Vec<_> = self.lembretes().into_iter().enumerate().filter(|x| x.1.cai_em(d)).collect();
        v.sort_by_key(|x| x.1.min.unwrap_or(-1));
        v
    }
    /// O próximo que ainda não passou.
    pub fn proximo(&self, hoje: Data, agora: i32) -> Option<(Data, Lembrete)> {
        self.lembretes().into_iter().filter_map(|l| {
            let mut d = l.proxima(hoje)?;
            if d == hoje && l.min.is_some_and(|m| m < agora) { d = l.proxima(Data::de_dias(hoje.dias() + 1))?; }
            Some((d, l))
        }).min_by_key(|(d, l)| (d.dias(), l.min.unwrap_or(-1)))
    }
}

fn hora_de(s: &str) -> Option<i32> {
    match s { "meio-dia" => return Some(720), "meia-noite" => return Some(0), _ => {} }
    let (h, m) = s.split_once([':', 'h'])?;
    let (h, m) = (h.parse::<i32>().ok()?, if m.is_empty() && s.ends_with('h') { 0 } else { m.trim_end_matches("min").parse::<i32>().ok()? });
    ((0..24).contains(&h) && (0..60).contains(&m)).then_some(h * 60 + m)
}
fn dia_da_semana(s: &str) -> Option<i32> {
    ["domingo", "segunda", "terca", "quarta", "quinta", "sexta", "sabado"].iter().position(|d| s == *d || s.strip_suffix("-feira") == Some(d) || s.strip_suffix('s') == Some(d)).map(|i| i as i32)
}
fn unidade(s: &str) -> Option<i32> { match s { "min" | "mins" | "minuto" | "minutos" => Some(1), "h" | "hora" | "horas" => Some(60), "dia" | "dias" => Some(1440), "semana" | "semanas" => Some(10080), _ => None } }

/// Entende data, hora e repetição em qualquer ponto da frase; o que sobra é o texto.
pub fn entender(frase: &str, escolhido: Data, hoje: Data, agora: i32) -> Lembrete {
    let limpa = frase.replace(['|', '\n', '\r'], " ");
    let orig: Vec<&str> = limpa.split_whitespace().collect();
    let p: Vec<String> = orig.iter().map(|x| apps::simples(x.trim_matches([',', '.', ';', '!']))).collect();
    let tem = |i: usize| p.get(i).map_or("", |s| s.as_str());
    let mut usado = vec![false; p.len()];
    let (mut data, mut min, mut rep) = (None::<Data>, None, 0u8);
    let mais = |n: i32| Data::de_dias(hoje.dias() + n);
    let proximo_dia = |d: i32| { // próximo dia N do mês
        let mut x = Data { d, ..hoje };
        if d < hoje.d { x.m += 1; if x.m > 12 { x.m = 1; x.a += 1; } }
        x.d = d.min(dias_do_mes(x.a, x.m));
        x
    };
    let dia_valido = |s: &str| s.parse::<i32>().ok().filter(|d| (1..=31).contains(d));
    let mut i = 0;
    while i < p.len() {
        let w = tem(i);
        let mut n = 0; // quantas palavras foram entendidas a partir daqui
        if matches!(w, "todo" | "toda" | "todos" | "todas") {
            let k = if matches!(tem(i + 1), "os" | "as") { i + 2 } else { i + 1 };
            let passo = k - i + 1;
            if let Some(s) = dia_da_semana(tem(k)) { (rep, data, n) = (2, Some(mais((s - hoje.semana() as i32).rem_euclid(7))), passo); }
            else { match tem(k) {
                "dia" => if let Some(d) = dia_valido(tem(k + 1)) { (rep, data, n) = (3, Some(proximo_dia(d)), passo + 1) } else { (rep, n) = (1, passo) },
                "dias" => (rep, n) = (1, passo), "semana" | "semanas" => (rep, n) = (2, passo), "mes" | "meses" => (rep, n) = (3, passo), "ano" | "anos" => (rep, n) = (4, passo),
                _ => {}
            } }
        } else if w == "depois" && tem(i + 1) == "de" && tem(i + 2) == "amanha" { (data, n) = (Some(mais(2)), 3); }
        else if matches!(w, "em" | "daqui") {
            let k = if w == "daqui" && tem(i + 1) == "a" { i + 2 } else { i + 1 };
            let junto = tem(k).find(|c: char| !c.is_ascii_digit()).filter(|x| *x > 0);
            let achado = match (junto, tem(k).parse::<i32>()) { (Some(x), _) => unidade(&tem(k)[x..]).and_then(|u| Some((tem(k)[..x].parse::<i32>().ok()?, u, 1))), (_, Ok(q)) => unidade(tem(k + 1)).map(|u| (q, u, 2)), _ => None };
            if let Some((q, u, usadas)) = achado.filter(|x| (1..=5000).contains(&x.0)) {
                if u >= 1440 { data = Some(mais(q * u / 1440)); } else { let t = agora + q * u; data = Some(mais(t / 1440)); min = Some(t % 1440); }
                n = k - i + usadas;
            }
        } else if let Some(t) = hora_de(w) { (min, n) = (Some(t), 1); }
        else if matches!(w, "as" | "a") && let Some(h) = dia_valido(tem(i + 1)).or((tem(i + 1) == "0").then_some(0)).filter(|h| *h < 24 && w == "as") { (min, n) = (Some(h * 60), 2); if matches!(tem(i + 2), "h" | "horas") { n = 3; } }
        else if w == "hoje" { (data, n) = (Some(hoje), 1); } else if w == "amanha" { (data, n) = (Some(mais(1)), 1); }
        else if let Some(s) = dia_da_semana(w).filter(|_| data.is_none()) {
            // "segunda" sozinha no começo pode ser "segunda via": só vale como dia se não vier colada a um substantivo conhecido.
            if tem(i + 1) != "via" && tem(i + 1) != "parte" { let d = (s - hoje.semana() as i32).rem_euclid(7); (data, n) = (Some(mais(if d == 0 { 7 } else { d })), 1); }
        }
        else if w == "dia" && let Some(d) = dia_valido(tem(i + 1)) {
            (data, n) = (Some(proximo_dia(d)), 2);
            let k = if tem(i + 2) == "de" { i + 3 } else { i + 2 };
            if let Some(m) = MESES.iter().position(|m| apps::simples(m) == tem(k)) { data = Some(no_futuro(hoje, d, m as i32 + 1, None)); n = k - i + 1; }
        } else if let Some(d) = dia_valido(w) && tem(i + 1) == "de" && let Some(m) = MESES.iter().position(|m| apps::simples(m) == tem(i + 2)) { (data, n) = (Some(no_futuro(hoje, d, m as i32 + 1, None)), 3); }
        else if w.contains('/') {
            let q: Vec<Option<i32>> = w.split('/').map(|x| x.parse().ok()).collect();
            if let [Some(d), Some(m), resto @ ..] = q.as_slice() && (1..=12).contains(m) && *d >= 1 && *d <= dias_do_mes(2024, *m) && resto.len() <= 1 {
                let a = resto.first().copied().flatten().map(|a| if a < 100 { a + 2000 } else { a });
                (data, n) = (Some(no_futuro(hoje, *d, *m, a)), 1);
            }
        }
        if n > 0 {
            for k in i..(i + n).min(p.len()) { usado[k] = true; }
            // Preposições logo antes ficam sem sentido no texto.
            let mut k = i;
            while k > 0 && matches!(tem(k - 1), "as" | "a" | "no" | "na" | "de" | "em" | "para" | "pra" | "ate" | "proxima" | "proximo") && !usado[k - 1] { k -= 1; usado[k] = true; }
            i += n;
        } else { i += 1; }
    }
    let texto = orig.iter().zip(&usado).filter(|x| !x.1).map(|x| *x.0).collect::<Vec<_>>().join(" ");
    let data = data.unwrap_or_else(|| if escolhido == hoje && min.is_some_and(|m| m <= agora) { mais(1) } else { escolhido });
    let mut data = data;
    // "sexta" hoje às 10h já passou: vai para a próxima ocorrência.
    if rep == 2 && data == hoje && min.is_some_and(|m| m <= agora) { data = mais(7); }
    Lembrete { data, min, rep, avisado: String::new(), texto: if texto.is_empty() { "Lembrete".into() } else { texto } }
}
fn no_futuro(hoje: Data, d: i32, m: i32, a: Option<i32>) -> Data {
    let faz = |a: i32| Data { a, m, d: d.min(dias_do_mes(a, m)) };
    match a { Some(a) => faz(a), None => { let x = faz(hoje.a); if x.dias() < hoje.dias() { faz(hoje.a + 1) } else { x } } }
}

impl App {
    /// Chamado uma vez por segundo.
    pub fn conferir_lembretes(&mut self) {
        let t = agora();
        let (hoje, m) = (Data::hoje(), t.wHour as i32 * 60 + t.wMinute as i32);
        if self.wd.pergunta.is_some() { return; } // um de cada vez
        let iso = hoje.iso();
        let mut v = self.wd.p.lembretes();
        // Avisa também o que passou há pouco, com o PC desligado.
        let Some(i) = v.iter().position(|l| l.avisado != iso && l.cai_em(hoje) && { let q = l.min.unwrap_or(9 * 60); m >= q && m - q <= 720 }) else { return };
        v[i].avisado = iso;
        let l = v[i].clone();
        self.wd.p.por_lembretes(&v);
        let quando = if l.min.is_some_and(|q| m - q > 5) { format!("{} · era {}", l.texto, l.hora()) } else { l.texto.clone() };
        self.perguntar(widgets::Pergunta::nova("\u{EA8F}", quando, 90, &[("Ok", Acao::Responder(0)), ("+10 min", Acao::Faz("adiar", 10))]));
        self.wd.adiar = l.texto;
        widgets::tocar_alarme();
    }

}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn frases() {
        let h = Data { a: 2026, m: 12, d: 27 }; // domingo
        for (f, e) in [
            ("Dentista amanhã 15:00", "2026-12-28 15:00 0 Dentista"), ("Reunião na sexta às 14h", "2027-01-01 14:00 0 Reunião"), ("Aluguel todo dia 5", "2027-01-05 dia todo 3 Aluguel"),
            ("Tirar o bolo em 20 min", "2026-12-27 10:20 0 Tirar o bolo"), ("Ligar para a Ana daqui a 2 horas", "2026-12-27 12:00 0 Ligar para a Ana"), ("Remédio todo dia 8h30", "2026-12-28 08:30 1 Remédio"),
            ("Aniversário 12/03 todo ano", "2027-03-12 dia todo 4 Aniversário"), ("Academia toda segunda 7h", "2026-12-28 07:00 2 Academia"), ("IPVA 20 de janeiro", "2027-01-20 dia todo 0 IPVA"),
            ("Consulta dia 3 às 9", "2027-01-03 09:00 0 Consulta"), ("Comprar pão", "2026-12-27 dia todo 0 Comprar pão"), ("Festa 31/12/2026 meia-noite", "2026-12-31 00:00 0 Festa"),
            ("Pedir segunda via da conta", "2026-12-27 dia todo 0 Pedir segunda via da conta"), ("18h", "2026-12-27 18:00 0 Lembrete"), ("Remédio 09:00", "2026-12-28 09:00 0 Remédio"),
            ("Viagem depois de amanhã", "2026-12-29 dia todo 0 Viagem"), ("Entrega em 3 dias", "2026-12-30 dia todo 0 Entrega"), ("Pagar 1/2 da festa hoje", "2026-12-27 dia todo 0 Pagar da festa"),
        ] {
            let l = entender(f, h, h, 600);
            assert_eq!(format!("{} {} {} {}", l.data.iso(), l.hora(), l.rep, l.texto), e, "{f}");
        }
        let l = Lembrete { data: Data { a: 2026, m: 1, d: 31 }, min: None, rep: 3, avisado: String::new(), texto: String::new() };
        assert!(l.cai_em(Data { a: 2026, m: 2, d: 28 }) && !l.cai_em(Data { a: 2026, m: 3, d: 30 }) && l.cai_em(Data { a: 2026, m: 3, d: 31 }));
    }
}
