//! O cartão de mídia completo, usado com a Dynamic Island desligada: junta a música e o que a ilha
//! mostraria. Os avisos aparecem no alto dele; com ele fechado, sobem do mesmo lugar por instantes.
use super::*;
use cartoes::Cartao;
use pessoal::*;

const LEVE: Cor = cor(0xFFFFFF, 0.10);
const LINHA_LISTA: f32 = 44.0;
const LINHA_DIA: f32 = 32.0;

impl App {
    /// Com a ilha desligada, o cartão de mídia faz as vezes dela.
    pub fn sem_ilha(&self) -> bool { !self.cfg.ilha }
    pub fn cartao_midia_aberto(&self) -> bool { self.sem_ilha() && self.cartao_aberto() == Some(Cartao::Midia) && self.painel.as_ref().is_some_and(|p| p.fechando.is_none()) }
    /// Um painel com a música está aberto.
    pub fn vendo_musica(&self) -> bool { self.painel.as_ref().is_some_and(|p| matches!(p.tipo, Tipo::Musica | Tipo::Cartao(Cartao::Midia))) }

    pub fn c_midia(&mut self, t: &Tela, c: R) {
        let r = c.folga(-18.0);
        let h = agora();
        // Cabeçalho
        t.texto(saudacao(h.wHour), R::new(r.x, r.y - 2.0, r.w - 120.0, 26.0), Fonte::Forte, 17.0, Lado::Esq, BRANCO);
        t.texto(&cartoes::data_longa(), R::new(r.x, r.y + 23.0, r.w - 120.0, 18.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
        t.texto(&format!("{:02}:{:02}", h.wHour, h.wMinute), R::new(r.x, r.y, r.w - 38.0, 40.0), Fonte::Forte, 26.0, Lado::Dir, BRANCO);
        let q = R::new(r.x + r.w - 30.0, r.y + 5.0, 32.0, 32.0);
        let e = self.botao(1, q, 16.0, cor(0, 0.0), LEVE, Acao::Launcher(1));
        t.icone("\u{E713}", q, 14.0 * e, SUAVE);

        let mut y = r.y + 52.0;
        y += self.midia_bloco(t, R::new(r.x, y, r.w, 0.0)) + 8.0;
        self.midia_tempo(t, R::new(r.x, y, r.w, 42.0));
        y += 50.0;

        // Abas
        let aba = self.wd.x.aba_midia;
        let pendentes = self.wd.p.tarefas().iter().filter(|t| !t.feita).count();
        let avisos = avisos::LISTA.lock().unwrap().clone();
        let base = R::new(r.x, y, r.w, 32.0);
        t.caixa(base, 16.0, cor(0xFFFFFF, 0.07));
        let l = (r.w - 6.0) / 3.0;
        let k = self.suave("mid_aba".into(), aba as f32);
        t.caixa(R::new(r.x + 3.0 + l * k, y + 3.0, l, 26.0), 13.0, cor(0xFFFFFF, 0.16));
        let conta = |s: &str, n: usize| if n > 0 { format!("{}  {n}", tr(s)) } else { tr(s).to_string() };
        for (i, s) in [tr("Copiados").to_string(), conta("Tarefas", pendentes), conta("Avisos", avisos.len())].into_iter().enumerate() {
            let q = R::new(r.x + 3.0 + l * i as f32, y + 3.0, l, 26.0);
            self.botao(1, q, 13.0, cor(0, 0.0), cor(0xFFFFFF, 0.06), Acao::Faz("mid_aba", i as i32));
            t.texto(&s, q, Fonte::Forte, 12.5, Lado::Centro, if i == aba { BRANCO } else { SUAVE });
        }
        y += 40.0;

        // De baixo para cima: o campo, os compromissos do dia e a semana. A lista fica com o que sobra.
        let campo = R::new(r.x, r.y + r.h - 36.0, r.w, 36.0);
        let dia = Data::de_dias(self.wd.x.dia);
        let lembretes = self.wd.p.do_dia(dia);
        let mut marcados: Vec<_> = self.wd.p.tarefas().into_iter().enumerate().filter(|(_, x)| x.data == Some(dia)).map(|(i, x)| match x.texto.rsplit_once(" · ") {
            Some((n, h)) => (h.to_string(), n.to_string(), x.feita, "tarefa", "tarefa_x", i), None => (String::new(), x.texto.clone(), x.feita, "tarefa", "tarefa_x", i) }).collect();
        marcados.extend(lembretes.into_iter().map(|(i, l)| (if l.min.is_some() { l.hora() } else { String::new() }, l.texto, false, "", "lembrete_x", i)));
        marcados.sort_by(|a, b| (a.2, a.0.is_empty(), &a.0).cmp(&(b.2, b.0.is_empty(), &b.0)));
        let livre = campo.y - y - 100.0;
        let cabem = (((livre - 2.0 * LINHA_LISTA) / (LINHA_DIA + 4.0)).max(1.0) as usize).min(3);
        let mostra = marcados.len().clamp(1, cabem);
        let y_dia = campo.y - 6.0 - (LINHA_DIA + 4.0) * mostra as f32;
        let y_semana = y_dia - 88.0;
        let area = R::new(r.x - 4.0, y, r.w + 8.0, y_semana - 10.0 - y);
        match aba { 0 => self.midia_copias(t, area), 1 => self.midia_tarefas(t, area), _ => self.midia_avisos(t, area, &avisos) }
        self.midia_semana(t, R::new(r.x, y_semana, r.w, 84.0), dia);

        let escrito = self.wd.campo.trim().to_string();
        if !escrito.is_empty() {
            // O que foi entendido, antes do Enter.
            let l = agenda::entender(&escrito, dia, Data::hoje(), h.wHour as i32 * 60 + h.wMinute as i32);
            let s = format!("{} · {}{}{}", l.texto, l.data.quando(), l.min.map_or(String::new(), |_| f!(" às {}", " at {}", l.hora())), if l.rep > 0 { format!(" · {}", tr(agenda::REPETE[l.rep as usize % 5])) } else { String::new() });
            t.texto(&s, R::new(r.x + 4.0, y_dia, r.w - 8.0, LINHA_DIA), Fonte::Normal, 12.5, Lado::Esq, REALCE);
        } else if marcados.is_empty() {
            t.texto("Nada marcado neste dia", R::new(r.x, y_dia, r.w, LINHA_DIA), Fonte::Normal, 12.5, Lado::Centro, SUAVE);
        } else {
            let sobra = marcados.len() - mostra;
            for (k, (hora, nome, feita, marca, tira, i)) in marcados.into_iter().take(mostra).enumerate() {
                let q = R::new(r.x, y_dia + (LINHA_DIA + 4.0) * k as f32, r.w, LINHA_DIA);
                if marca.is_empty() { t.caixa(q, 9.0, CARTAO); } else { self.botao(1, q, 9.0, CARTAO, LEVE, Acao::Faz(marca, i as i32)); }
                t.caixa(R::new(q.x + 1.0, q.y + 7.0, 3.0, q.h - 14.0), 1.5, REALCE);
                t.texto(if hora.is_empty() { "dia todo" } else { &hora }, R::new(q.x + 12.0, q.y, 54.0, q.h), Fonte::Forte, 12.0, Lado::Esq, SUAVE);
                t.texto(&nome, R::new(q.x + 68.0, q.y, q.w - 132.0, q.h), Fonte::Normal, 13.0, Lado::Esq, if feita { SUAVE } else { BRANCO });
                if self.sobre(1, q) { self.glifo(t, R::new(q.x + q.w - 30.0, q.y + 3.0, 26.0, 26.0), "\u{E711}", SUAVE, tira, i as i32); }
                else if sobra > 0 && k + 1 == mostra { t.texto(&f!("e mais {sobra}", "and {sobra} more"), R::new(q.x, q.y, q.w - 12.0, q.h), Fonte::Normal, 11.0, Lado::Dir, SUAVE); }
            }
        }
        self.alvos[1].push((campo, Acao::Faz("mid_campo", 0)));
        self.campo(t, campo, "Adicionar: almoço 13:00");
        self.midia_aviso(t, c);
    }

    /// A música, no desenho escolhido para o painel dela. Devolve a altura que usou.
    fn midia_bloco(&mut self, t: &Tela, r: R) -> f32 {
        let estilo = self.cfg.op(Op::PainelMusica);
        if !self.m.ativa {
            t.caixa(R::new(r.x, r.y, r.w, 60.0), 18.0, CARTAO);
            t.icone("\u{E8D6}", R::new(r.x + 12.0, r.y + 12.0, 36.0, 36.0), 18.0, REALCE);
            t.texto("Nada tocando", R::new(r.x + 60.0, r.y + 11.0, r.w - 70.0, 20.0), Fonte::Forte, 13.5, Lado::Esq, BRANCO);
            t.texto("A música e os vídeos aparecem aqui", R::new(r.x + 60.0, r.y + 31.0, r.w - 70.0, 18.0), Fonte::Normal, 12.0, Lado::Esq, SUAVE);
            return 60.0;
        }
        let tempo = self.m.dur > 0.0;
        let q = R::new(r.x, r.y, r.w, if tempo { 138.0 } else { 112.0 });
        t.caixa(q, 18.0, if estilo == 0 { com_alfa(self.m.cor, 0.24) } else { CARTAO });
        let l = 80.0;
        let capa = R::new(q.x + 12.0, q.y + 12.0, l, l);
        if estilo == 1 {
            // O disco, com o andamento em volta.
            self.capa_em(t, capa.folga(-5.0), l / 2.0 - 5.0);
            let p = (capa.x + l / 2.0, capa.y + l / 2.0);
            t.arco(p, l / 2.0 - 1.5, 3.0, 0.0, 1.0, cor(0xFFFFFF, 0.13));
            let f = self.parte_da_musica();
            if f > 0.002 { t.arco(p, l / 2.0 - 1.5, 3.0, 0.0, f, REALCE); }
            t.caixa(R::new(p.0 - 5.0, p.1 - 5.0, 10.0, 10.0), 5.0, cor(0x222327, 0.9));
        } else { self.capa_em(t, capa, 14.0); }
        let x = capa.x + l + 14.0;
        let w = q.x + q.w - 12.0 - x;
        let letra = !self.wd.x.letra.is_empty();
        let lt = if letra { w - 34.0 } else { w };
        t.texto(&self.m.titulo, R::new(x, q.y + 10.0, lt, 21.0), Fonte::Forte, 14.5, Lado::Esq, BRANCO);
        t.texto(&self.m.artista, R::new(x, q.y + 31.0, lt, 18.0), Fonte::Normal, 12.5, Lado::Esq, SUAVE);
        if letra {
            let b = R::new(q.x + q.w - 40.0, q.y + 10.0, 30.0, 30.0);
            let e = self.botao(1, b, 15.0, cor(0, 0.0), LEVE, Acao::Faz("mid_letra", 0));
            t.icone("\u{ED1E}", b, 14.0 * e, SUAVE);
        }
        self.toca_botoes(t, x + w / 2.0, q.y + 79.0);
        if tempo { self.linha_do_tempo(t, R::new(q.x + 12.0, q.y + 109.0, q.w - 24.0, 5.0)); }
        q.h
    }

    /// Timer e foco: um clique começa; enquanto andam, mostram quanto falta.
    fn midia_tempo(&mut self, t: &Tela, r: R) {
        t.caixa(r, 14.0, CARTAO);
        let (tm, fo) = (&self.wd.t.timer, &self.wd.t.pomo);
        let (anda, resta, parte) = (tm.anda(), widgets::relogio_de(tm.resta()), tm.parte());
        let (foca, falta) = (fo.anda(), widgets::relogio_de(fo.resta()));
        // Pausado no meio continua à vista, para poder voltar.
        let aberto = anda || (parte > 0.0 && parte < 1.0);
        let foco = if foca { falta } else { f!("Foco {}", "Focus {}", self.wd.p.n("foco", 25)) };
        let lf = t.medir(&foco, Fonte::Forte, 12.5, 100.0).0 + 40.0;
        let q = R::new(r.x + r.w - lf - 6.0, r.y + 6.0, lf, 30.0);
        self.botao(1, q, 15.0, if foca { cor(0xFFFFFF, 0.14) } else { REALCE }, LEVE, Acao::Faz("pomo", 0));
        let ct = if foca { BRANCO } else { ESCURO };
        t.icone(if foca { "\u{F8AE}" } else { "\u{E7B3}" }, R::new(q.x + 8.0, q.y, 20.0, q.h), 12.5, ct);
        t.texto(&foco, R::new(q.x + 30.0, q.y, q.w - 34.0, q.h), Fonte::Forte, 12.5, Lado::Esq, ct);
        t.icone("\u{E916}", R::new(r.x + 8.0, r.y, 24.0, r.h), 14.0, if aberto { REALCE } else { SUAVE });
        if aberto {
            t.texto(&resta, R::new(r.x + 38.0, r.y, 80.0, r.h), Fonte::Forte, 15.0, Lado::Esq, BRANCO);
            for (k, (s, cmd)) in [(if anda { "Pausar" } else if ingles() { "Resume" } else { "Voltar" }, "timer"), ("Zerar", "timer_zera")].into_iter().enumerate() { self.faz(t, R::new(q.x - 130.0 + 65.0 * k as f32, q.y, 60.0, 30.0), s, false, cmd, 0); }
            t.caixa(R::new(r.x + 12.0, r.y + r.h - 3.0, (r.w - 24.0) * parte, 2.0), 1.0, REALCE);
        } else {
            t.texto("Timer", R::new(r.x + 38.0, r.y, 80.0, r.h), Fonte::Normal, 13.0, Lado::Esq, SUAVE);
            for (k, m) in [5, 15].into_iter().enumerate() { self.faz(t, R::new(q.x - 130.0 + 65.0 * k as f32, q.y, 60.0, 30.0), &format!("{m} min"), false, "mid_timer", m); }
        }
    }

    /// Prepara uma lista que rola: devolve quais linhas aparecem.
    fn midia_lista(&mut self, area: R, n: usize) -> Vec<(usize, R)> {
        self.wd.x.rola_midia = self.wd.x.rola_midia.clamp(0.0, (n as f32 * LINHA_LISTA - 4.0 - area.h).max(0.0));
        let rola = self.wd.x.rola_midia;
        (0..n).map(|i| (i, R::new(area.x, area.y + LINHA_LISTA * i as f32 - rola, area.w, LINHA_LISTA - 4.0))).filter(|(_, q)| q.y + q.h > area.y && q.y < area.y + area.h).collect()
    }
    /// O fundo de uma linha: só a parte à vista responde ao clique. Verdadeiro se os botões dela cabem.
    fn midia_linha(&mut self, area: R, q: R, a: Acao) -> bool {
        let (y0, y1) = (q.y.max(area.y), (q.y + q.h).min(area.y + area.h));
        self.botao(1, R::new(q.x, y0, q.w, (y1 - y0).max(0.0)), 12.0, cor(0, 0.0), LEVE, a);
        q.y + 6.0 >= area.y && q.y + q.h - 6.0 <= area.y + area.h
    }
    fn midia_vazio(&self, t: &Tela, area: R, g: &str, s: &str) {
        let m = area.y + area.h / 2.0;
        t.icone(g, R::new(area.x, m - 32.0, area.w, 28.0), 19.0, SUAVE);
        self.aviso(t, R::new(area.x, m, area.w, 22.0), s);
    }
    fn midia_copias(&mut self, t: &Tela, area: R) {
        let ligado = self.cfg.op(Op::Copias) > 0;
        let arquivos = self.wd.x.prat.len();
        let copias: Vec<_> = self.wd.x.copias.iter().enumerate().map(|(i, c)| (i, c.texto.split_whitespace().take(24).collect::<Vec<_>>().join(" ").chars().take(90).collect::<String>(), c.fixa)).collect();
        if !ligado && arquivos == 0 {
            let m = area.y + area.h / 2.0;
            self.aviso(t, R::new(area.x, m - 34.0, area.w, 22.0), "Guarda o que você copiar, só na memória");
            return self.faz(t, R::new(area.x + area.w / 2.0 - 60.0, m - 4.0, 120.0, 32.0), "Ligar", true, "copia_liga", 1);
        }
        if copias.is_empty() && arquivos == 0 { return self.midia_vazio(t, area, "\u{E8C8}", "O que você copiar aparece aqui"); }
        let antes = (arquivos > 0) as usize;
        t.recortar(area, 12.0);
        for (k, q) in self.midia_lista(area, copias.len() + antes) {
            let b = R::new(q.x + 6.0, q.y + 5.0, 30.0, 30.0);
            if k < antes {
                self.midia_linha(area, q, Acao::Widget("prateleira"));
                t.caixa(b, 9.0, LEVE);
                t.icone("\u{E8E5}", b, 14.0, REALCE);
                t.texto(&if arquivos == 1 { tr("1 arquivo na prateleira").to_string() } else { f!("{arquivos} arquivos na prateleira", "{arquivos} files on the shelf") }, R::new(q.x + 46.0, q.y, q.w - 56.0, q.h), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
                continue;
            }
            let (i, texto, fixa) = &copias[k - antes];
            let cabe = self.midia_linha(area, q, Acao::Faz("copia_usar", *i as i32));
            t.caixa(b, 9.0, LEVE);
            t.icone(if texto.starts_with("http") || texto.starts_with("www.") { "\u{E71B}" } else { "\u{E8D2}" }, b, 13.0, BRANCO);
            t.texto(texto, R::new(q.x + 46.0, q.y, q.w - 112.0, q.h), Fonte::Normal, 13.0, Lado::Esq, BRANCO);
            if cabe {
                if *fixa || self.sobre(1, q) { self.glifo(t, R::new(q.x + q.w - 62.0, q.y + 6.0, 28.0, 28.0), if *fixa { "\u{E841}" } else { "\u{E718}" }, if *fixa { REALCE } else { SUAVE }, "copia_fixa", *i as i32); }
                self.glifo(t, R::new(q.x + q.w - 32.0, q.y + 6.0, 28.0, 28.0), "\u{E711}", SUAVE, "copia_x", *i as i32);
            }
        }
        t.soltar();
    }
    fn midia_tarefas(&mut self, t: &Tela, area: R) {
        let mut v: Vec<_> = self.wd.p.tarefas().into_iter().enumerate().collect();
        if v.is_empty() { return self.midia_vazio(t, area, "\u{E73E}", "Nenhuma tarefa. Escreva uma no campo abaixo"); }
        v.sort_by_key(|x| x.1.feita);
        let c = self.cor_h(45.0);
        t.recortar(area, 12.0);
        for (k, q) in self.midia_lista(area, v.len()) {
            let (i, x) = &v[k];
            let cabe = self.midia_linha(area, q, Acao::Faz("tarefa", *i as i32));
            let b = R::new(q.x + 12.0, q.y + 11.0, 18.0, 18.0);
            if x.feita { t.caixa(b, 9.0, c); t.icone("\u{E73E}", b, 11.0, ESCURO); } else { t.contorno(b.folga(-0.8), 8.2, 1.6, cor(0xFFFFFF, 0.45)); }
            let quando = x.data.map(|d| d.quando()).unwrap_or_default();
            t.texto(&x.texto, R::new(q.x + 46.0, q.y, q.w - 160.0, q.h), Fonte::Normal, 13.0, Lado::Esq, if x.feita { SUAVE } else { BRANCO });
            t.texto(&quando, R::new(q.x, q.y, q.w - 38.0, q.h), Fonte::Normal, 11.0, Lado::Dir, SUAVE);
            if cabe { self.glifo(t, R::new(q.x + q.w - 32.0, q.y + 6.0, 28.0, 28.0), "\u{E711}", SUAVE, "tarefa_x", *i as i32); }
        }
        t.soltar();
    }
    fn midia_avisos(&mut self, t: &Tela, area: R, v: &[avisos::Notif]) {
        if v.is_empty() {
            return match avisos::FALTA.load(Ordering::Relaxed) {
                0 => self.midia_vazio(t, area, "\u{EA8F}", "Nenhuma notificação nova"),
                f => {
                    let m = area.y + area.h / 2.0;
                    self.aviso(t, R::new(area.x, m - 34.0, area.w, 22.0), if f == 1 { "As notificações estão desligadas no Windows" } else { "O Windows não deixou ler as notificações" });
                    self.faz(t, R::new(area.x + area.w / 2.0 - 75.0, m - 4.0, 150.0, 32.0), "Abrir no Windows", true, "avisos_liga", f as i32);
                }
            };
        }
        t.recortar(area, 12.0);
        for (k, q) in self.midia_lista(area, v.len()) {
            let n = &v[k];
            let cabe = self.midia_linha(area, q, Acao::AbrirAviso(n.id));
            let i = R::new(q.x + 7.0, q.y + 6.0, 28.0, 28.0);
            match self.icone_do_aviso(n) { Some(b) => t.icone_app(&b, i), None => t.icone("\u{EA8F}", i, 17.0, REALCE) }
            let w = q.w - 46.0 - 76.0;
            t.texto(&n.titulo, R::new(q.x + 46.0, q.y + 2.0, w, 19.0), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
            t.texto(if n.texto.is_empty() { &n.app } else { &n.texto }, R::new(q.x + 46.0, q.y + 20.0, w, 17.0), Fonte::Normal, 11.5, Lado::Esq, SUAVE);
            t.texto(&avisos::ha_quanto(n.quando), R::new(q.x, q.y, q.w - 38.0, q.h), Fonte::Normal, 11.0, Lado::Dir, SUAVE);
            if cabe {
                let b = R::new(q.x + q.w - 32.0, q.y + 6.0, 28.0, 28.0);
                let e = self.botao(1, b, 14.0, cor(0, 0.0), cor(0xFFFFFF, 0.12), Acao::ApagarAviso(n.id));
                t.icone("\u{E711}", b, 12.0 * e, SUAVE);
            }
        }
        t.soltar();
    }

    /// A semana do dia escolhido, com um ponto nos dias que têm algo marcado.
    fn midia_semana(&mut self, t: &Tela, r: R, dia: Data) {
        let mes = tr(MESES[dia.m as usize - 1]);
        t.texto(&format!("{}{} {}", mes[..1].to_uppercase(), &mes[1..], dia.a), R::new(r.x, r.y, 170.0, 24.0), Fonte::Forte, 13.5, Lado::Esq, BRANCO);
        self.glifo(t, R::new(r.x + r.w - 58.0, r.y - 2.0, 28.0, 28.0), "\u{E76B}", SUAVE, "mid_dia", dia.dias() - 7);
        self.glifo(t, R::new(r.x + r.w - 28.0, r.y - 2.0, 28.0, 28.0), "\u{E76C}", SUAVE, "mid_dia", dia.dias() + 7);
        let hoje = Data::hoje();
        if hoje != dia { self.faz(t, R::new(r.x + r.w - 116.0, r.y, 52.0, 24.0), "Hoje", false, "mid_dia", hoje.dias()); }
        let ini = dia.dias() - dia.semana() as i32;
        let (tarefas, lembretes) = (self.wd.p.tarefas(), self.wd.p.lembretes());
        let l = r.w / 7.0;
        for i in 0..7 {
            let d = Data::de_dias(ini + i);
            let q = R::new(r.x + l * i as f32, r.y + 28.0, l, 56.0);
            let sel = d == dia;
            t.texto(["dom", "seg", "ter", "qua", "qui", "sex", "sáb"][i as usize], R::new(q.x, q.y, q.w, 18.0), Fonte::Normal, 11.0, Lado::Centro, SUAVE);
            let b = R::new(q.x + l / 2.0 - 16.0, q.y + 20.0, 32.0, 34.0);
            self.botao(1, b, 11.0, if sel { REALCE } else { cor(0, 0.0) }, LEVE, Acao::Faz("mid_dia", d.dias()));
            let c = if sel { ESCURO } else if d == hoje { REALCE } else { BRANCO };
            t.texto(&d.d.to_string(), R::new(b.x, b.y + 3.0, b.w, 24.0), Fonte::Forte, 13.5, Lado::Centro, c);
            let n = (tarefas.iter().filter(|t| !t.feita && t.data == Some(d)).count() + lembretes.iter().filter(|x| x.cai_em(d)).count()).min(3);
            for k in 0..n { t.caixa(R::new(b.x + b.w / 2.0 - 1.5 + 5.0 * (k as f32 - (n - 1) as f32 / 2.0), b.y + 27.0, 3.0, 3.0), 1.5, if sel { ESCURO } else { REALCE }); }
        }
    }

    /// O que a ilha mostraria agora, por cima do cabeçalho.
    fn midia_aviso(&mut self, t: &Tela, c: R) {
        self.ilha.vaga = None;
        let modo = self.ilha.modo;
        // A faixa que começou já está à vista logo abaixo.
        if matches!(modo, ilha::Modo::Nada | ilha::Modo::Fio | ilha::Modo::Aberta | ilha::Modo::Aviso(Aviso::Faixa)) { return; }
        let h = self.tamanho_modo(modo).1.max(54.0);
        let k = self.suave("ilha".into(), 1.0);
        let r = R::new(c.x + 8.0, c.y + 8.0 - 14.0 * (1.0 - k), c.w - 16.0, h);
        self.ilha.vaga = Some(r);
        let raio = self.canto(20.0).min(h / 2.0);
        t.recortar_suave(r, raio, k);
        t.caixa(r, raio, com_alfa(t.tema_atual().painel, 1.0));
        t.caixa(r, raio, cor(0xFFFFFF, 0.11));
        // O desenho da ilha usa a lista de cliques dela; aqui ela vira a do painel.
        let mouse = self.mouse;
        self.mouse = mouse.map(|(j, x, y)| (if j == 1 { 2 } else { 9 }, x, y));
        let lista = std::mem::take(&mut self.alvos[2]);
        self.alvos[2].push((r, Acao::Ilha));
        self.conteudo_ilha(t, r, modo);
        let novos = std::mem::replace(&mut self.alvos[2], lista);
        self.alvos[1].extend(novos);
        self.mouse = mouse;
        t.soltar();
    }

    pub fn fazer_midia(&mut self, cmd: &str, n: i32) {
        match cmd {
            "mid_aba" => { self.wd.x.aba_midia = (n as usize).min(2); self.wd.x.rola_midia = 0.0; if n == 2 { avisos::ler(); } }
            "mid_dia" => self.wd.x.dia = n,
            "mid_timer" => { self.wd.p.por("timer", n); self.wd.t.timer.preparar(Duration::from_secs(60 * n as u64)); self.wd.t.timer.alternar(); self.conferir_widgets(); }
            "mid_letra" => { let x = self.painel.as_ref().map_or(self.meio_barra(), |p| p.centro); self.abrir_painel(Tipo::Cartao(Cartao::Letra), x); }
            // Aberto só com o mouse, ele não tem o teclado; clicar no campo pede.
            _ => { self.por_mouse = None; sistema::frente(self.sup.hwnd); }
        }
        self.pedir_quadro();
    }
}
