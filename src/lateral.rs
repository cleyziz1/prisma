//! A barra em pé, na esquerda ou na direita da tela. As mesmas partes da barra deitada, na mesma ordem,
//! cada uma reduzida ao que cabe na largura.
use super::*;
use widgets::Peca;

impl App {
    /// 0 deitada, 1 na esquerda, 2 na direita.
    pub fn lateral(&self) -> u8 { if self.cfg.op(Op::Barra) == 3 { 0 } else { self.cfg.op(Op::BarraLugar).saturating_sub(1) } }
    /// Quanto a barra em pé ocupa de cada lado, como `altura_barra`.
    pub fn lados(&self) -> (f32, f32) {
        let l = if self.cfg.op(Op::Barra) == 2 { 0.0 } else { ALTURA * self.cfg.escala_barra() };
        match self.lateral() { 1 => (l, 0.0), 2 => (0.0, l), _ => (0.0, 0.0) }
    }
    /// O meio da barra, para os painéis que não saem de nenhum botão.
    pub fn meio_barra(&self) -> f32 { (if self.lateral() > 0 { self.sh } else { self.sw }) as f32 / self.esc / 2.0 }

    pub fn desenhar_lateral(&mut self) {
        let _m = medir("desenho barra");
        let quer = if self.visivel && !self.recolhida { 1.0 } else { 0.0 };
        if self.abre != quer {
            let s = self.dt.min(0.034);
            self.abre = if self.cfg.op(Op::Movimento) == 2 { quer } else if quer > 0.0 { (self.abre + s / 0.40).min(1.0) } else { (self.abre - s / 0.28).max(0.0) };
            self.animando |= self.abre != quer;
        }
        let t = self.tela.clone();
        self.alvos[0].clear();
        self.partes.clear();
        let (eb, direita) = (self.esc_barra(), self.lateral() == 2);
        let mostra = |o: Op| self.cfg.op(o) == 1;
        let formato = self.cfg.op(Op::Formato);
        let canto = PILULA / 2.0 * [1.0, 0.5, 0.16][self.cfg.op(Op::BarraCantos) as usize % 3];
        let (x, cx, tudo) = ((ALTURA - PILULA) / 2.0, ALTURA / 2.0, self.sh as f32 / eb);
        let passo: f32 = [31.0, 34.0, 41.0][self.cfg.op(Op::Espaco) as usize % 3];
        let lado = passo.min(35.0) - 2.0;
        let hover = cor(0xFFFFFF, 0.13);
        let vista = self.a_vista();
        let baixa = self.wd.l.baixando.first().cloned().filter(|_| mostra(Op::Downloads));
        let (pilha, avisos) = if mostra(Op::Pilha) && self.cfg.op(Op::Avisos) < 2 { self.pilha_de_avisos() } else { (vec![], 0) };
        let chamada = self.som.chamada.is_some();
        let mut botoes = vec![(Acao::Iniciar, "")];
        if mostra(Op::MostraBusca) { botoes.extend([(Acao::Busca, "\u{E721}"), (Acao::Tarefas, "\u{E7C4}")]); }
        let blocos: Vec<_> = self.na_barra().into_iter().map(|id| (id, self.bloco(id))).filter(|b| !matches!(b.1.peca, Peca::Linha | Peca::Espaco)).collect();
        let curto = |b: &widgets::Bloco| !b.texto.is_empty() && b.texto.chars().count() <= 6;
        let h_bloco = |b: &widgets::Bloco| if curto(b) { 42.0 } else { 32.0 };
        let mut altos = [
            10.0 + passo * botoes.len() as f32 + 11.0 + passo * vista.len() as f32, if self.m.ativa && mostra(Op::MostraMusica) { PILULA } else { 0.0 }, 0.0, if baixa.is_some() { 52.0 } else { 0.0 },
            if mostra(Op::MostraEstado) { 8.0 + 28.0 * (3 + self.bat.is_some() as usize + chamada as usize) as f32 } else { 0.0 }, if mostra(Op::MostraRelogio) { 58.0 } else { 0.0 },
            if self.nova.is_some() { PILULA } else { 0.0 }, if avisos > 0 { 14.0 + 24.0 + 15.0 * pilha.len().saturating_sub(1) as f32 } else { 0.0 }];
        // Os widgets ficam com o que sobra: os últimos saem primeiro.
        let usado = altos.iter().filter(|a| **a > 0.0).map(|a| a + VAO).sum::<f32>();
        let topo = self.alto_menus() / self.cfg.escala_barra();
        let (mut cabem, mut soma) = (0, 8.0);
        for b in &blocos { if usado + soma + h_bloco(&b.1) + VAO > tudo - topo - 12.0 { break; } soma += h_bloco(&b.1); cabem += 1; }
        if cabem > 0 { altos[2] = soma; }
        let total = altos.iter().filter(|a| **a > 0.0).map(|a| a + VAO).sum::<f32>() - VAO;
        let alvo = if self.cfg.op(Op::Lado) == 1 { topo + 8.0 } else { (topo + (tudo - topo - total) / 2.0).max(topo + 4.0) };
        let mut y = self.suave("barra_y".into(), alvo);

        t.comecar(&self.barra, eb);
        let (v, fundo) = (self.v_barra.clone(), self.cfg.fundo());
        if formato == 3 { t.vidro(R::new(0.0, topo, ALTURA, tudo - topo), 0.0, v.as_ref(), fundo); } else if formato != 0 { t.vidro(R::new(x, y, PILULA, total), canto, v.as_ref(), fundo); }
        let inicio = y;
        for p in self.cfg.ordem {
            let h = altos[p];
            if h <= 0.0 { continue; }
            if formato == 0 { t.vidro(R::new(x, y, PILULA, h), canto, v.as_ref(), fundo); } else if y > inicio { t.caixa(R::new(cx - 8.0, y - VAO / 2.0 - 0.5, 16.0, 1.0), 0.0, LINHA); }
            let casa = |k: f32| R::new(cx - lado / 2.0, y + 5.0 + passo * k + (passo - lado) / 2.0, lado, lado);
            let peca = R::new(x, y, PILULA, h);
            match p {
                0 => {
                    for (k, (acao, g)) in botoes.iter().enumerate() {
                        let r = casa(k as f32);
                        let e = self.botao(0, r, 10.0, VAZIA, hover, acao.clone());
                        let my = r.y + r.h / 2.0;
                        if g.is_empty() { for (dx, dy) in [(-8.0, -8.0), (1.0, -8.0), (-8.0, 1.0), (1.0, 1.0)] { t.caixa(R::new(cx + dx * e, my + dy * e, 7.0 * e, 7.0 * e), 1.5, REALCE); } } else { t.icone(g, r, 15.0 * e, BRANCO); }
                    }
                    let y2 = passo * botoes.len() as f32;
                    t.caixa(R::new(cx - 8.0, y + 5.0 + y2 + 5.0, 16.0, 1.0), 0.0, LINHA);
                    let mut lugares = vec![];
                    for (k, i) in vista.iter().copied().enumerate() {
                        let r = { let r = casa((botoes.len() + k) as f32); R::new(r.x, r.y + 11.0, r.w, r.h) };
                        let e = self.botao(0, r, 10.0, VAZIA, hover, Acao::App(i));
                        let my = r.y + r.h / 2.0;
                        let l = 22.0 * e;
                        self.icone_do_grupo(&t, i, R::new(cx - l / 2.0, my - l / 2.0, l, l), false);
                        let js = self.janelas_de(i);
                        let ativo = js.contains(&self.foco);
                        let px = (cx * eb) as i32;
                        lugares.extend(js.iter().map(|j| (j.0 as isize, if direita { self.sw - px } else { px }, (my * eb) as i32)));
                        // A marca fica do lado da borda da tela.
                        let m = self.suave(format!("i{}", self.grupos[i].chave), if js.is_empty() { 0.0 } else if ativo { 12.0 } else { 4.0 });
                        if m > 0.5 { t.caixa(R::new(if direita { r.x + r.w + 0.5 } else { r.x - 3.0 }, my - m / 2.0, 2.5, m), 1.25, if ativo { REALCE } else { SUAVE }); }
                    }
                    *animacao::ICONES.lock().unwrap() = lugares;
                }
                1 => { self.botao(0, peca, canto, VAZIA, hover, Acao::Musica); self.capa_em(&t, R::new(cx - 13.0, y + h / 2.0 - 13.0, 26.0, 26.0), 13.0); }
                2 => {
                    let mut wy = y + 4.0;
                    for (id, b) in blocos.iter().take(cabem) {
                        let (id, wh) = (*id, h_bloco(b));
                        let r = R::new(x + 3.0, wy, PILULA - 6.0, wh);
                        let e = self.botao(0, r, 11.0, VAZIA, hover, Acao::Widget(id));
                        let c = if b.alerta { cor(0xFF6B62, 1.0) } else { self.matiz(id) };
                        let q = R::new(cx - 14.0, wy + if curto(b) { 1.0 } else { 2.0 }, 28.0, 28.0);
                        match &b.peca {
                            Peca::Anel(f) => { let m = (cx, q.y + 14.0); t.arco(m, 7.5, 3.0, 0.0, 1.0, LINHA); if *f > 0.01 { t.arco(m, 7.5, 3.0, 0.0, f.min(1.0), c); } }
                            Peca::Emoji(g) => t.texto(g, q, Fonte::Emoji, 15.0, Lado::Centro, BRANCO),
                            Peca::Lua(f) => cartoes::desenhar_lua(&t, (cx, q.y + 14.0), 8.5, *f),
                            Peca::Ponteiros(h, m) => cartoes::ponteiros(&t, (cx, q.y + 14.0), 12.0, *h, *m, None, c),
                            _ => t.icone(if b.glifo.is_empty() { widgets::info(id).glifo } else { b.glifo }, q, 15.0 * e, c),
                        }
                        if curto(b) { t.texto(&b.texto, R::new(x, wy + 26.0, PILULA, 14.0), Fonte::Forte, 9.5, Lado::Centro, BRANCO); }
                        wy += wh;
                    }
                }
                3 => if let Some(b) = &baixa {
                    self.botao(0, peca, canto, VAZIA, hover, Acao::Baixando);
                    let m = (cx, y + 20.0);
                    t.arco(m, 9.0, 3.0, 0.0, 1.0, LINHA);
                    match b.parte() { Some(f) => if f > 0.01 { t.arco(m, 9.0, 3.0, 0.0, f, REALCE) }, None => { let g = self.inicio.elapsed().as_secs_f32() % 2.0 / 2.0; t.arco(m, 9.0, 3.0, g, g + 0.25, REALCE); } }
                    if let Some(f) = b.parte() { t.texto(&format!("{}%", (f * 100.0).round()), R::new(x, y + 33.0, PILULA, 14.0), Fonte::Forte, 9.5, Lado::Centro, BRANCO); }
                },
                4 => {
                    let l = |k: usize| R::new(cx - 14.0, y + 4.0 + 28.0 * k as f32, 28.0, 28.0);
                    let e = self.botao(0, l(0), 14.0, VAZIA, hover, Acao::Bandeja);
                    t.icone(if direita { "\u{E76B}" } else { "\u{E76C}" }, l(0), 10.0 * e, SUAVE);
                    let mut k = 1;
                    if chamada { let mudo = self.som.mic_mudo; self.botao(0, l(1), 13.0, if mudo { cor(0xE5484D, 0.9) } else { cor(0x2FA84F, 0.9) }, hover, Acao::Chamada); t.icone(if mudo { "\u{EC54}" } else { "\u{E720}" }, l(1), 13.0, BRANCO); k = 2; }
                    self.botao(0, R::new(cx - 14.0, l(k).y, 28.0, y + h - 4.0 - l(k).y), 14.0, VAZIA, hover, Acao::Rapido);
                    let rede = self.rede.load(Ordering::Relaxed);
                    t.icone(if rede { "\u{E701}" } else { "\u{EB55}" }, l(k), 15.0, if rede { BRANCO } else { SUAVE });
                    t.icone(self.icone_volume(), l(k + 1), 15.0, BRANCO);
                    if let Some((pct, tomada)) = self.bat { t.texto(&pct.to_string(), l(k + 2), Fonte::Forte, 11.5, Lado::Centro, if tomada { cor(0x3DDC6A, 1.0) } else if pct <= 20 { cor(0xFF5A52, 1.0) } else { BRANCO }); }
                }
                6 => {
                    self.botao(0, peca.folga(-4.0), (canto - 4.0).max(2.0), midia::CORAL, cor(0xFFFFFF, 0.22), Acao::Novidade);
                    let n = atualizar::PARTE.load(Ordering::Relaxed);
                    if n > 0 { t.arco((cx, y + h / 2.0), 8.0, 2.5, 0.0, n.min(100) as f32 / 100.0, PRETO); } else { t.icone("\u{E896}", peca, 14.0, ESCURO); }
                }
                7 => {
                    self.botao(0, peca, canto, VAZIA, hover, Acao::VerAvisos);
                    for (k, n) in pilha.iter().enumerate() {
                        let c = R::new(cx - 12.0, y + 7.0 + 15.0 * k as f32, 24.0, 24.0);
                        if k > 0 { t.caixa(c.folga(2.0), 14.0, cor(0x0B0B0C, 1.0)); }
                        match self.icone_do_aviso(n) { Some(b) => t.icone_app(&b, c.folga(-1.0)), None => { t.caixa(c, 12.0, cor(0xFFFFFF, 0.18)); t.icone("\u{EA8F}", c, 12.0, BRANCO); } }
                    }
                }
                _ => {
                    self.botao(0, peca, canto, VAZIA, hover, Acao::Relogio);
                    let (hora, data) = relogio();
                    let (a, b) = hora.split_once(':').unwrap_or((&hora, ""));
                    for (s, dy, f, tam, c) in [(a, 5.0, Fonte::Forte, 14.5, BRANCO), (b.split(' ').next().unwrap_or(b), 21.0, Fonte::Forte, 14.5, BRANCO), (data.rsplit(' ').next().unwrap_or(&data), 38.0, Fonte::Normal, 10.5, SUAVE)] { t.texto(s, R::new(x, y + dy, PILULA, 16.0), f, tam, Lado::Centro, c); }
                    if self.wd.x.nao_vistos > 0 && avisos == 0 { t.caixa(R::new(x + PILULA - 11.0, y + 5.0, 6.0, 6.0), 3.0, REALCE); }
                }
            }
            y += h + VAO;
        }
        t.terminar();
        let k = 1.0 - (1.0 - self.abre).powi(3);
        let some = (self.barra_px() as f32 * (1.0 - k)).round() as i32;
        self.barra.mostrar(if direita { self.sw - self.barra_px() + some } else { -some }, 0, if self.abre <= 0.0 { 0.0 } else { 1.0 });
        if self.abre <= 0.0 && !self.visivel { self.barra_na_tela = false; unsafe { let _ = ShowWindow(self.barra.hwnd, SW_HIDE); } }
        self.situar_pets();
    }
}
