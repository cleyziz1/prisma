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
            self.abre = if self.cfg.op(Op::Movimento) == 2 { quer } else if quer > 0.0 { (self.abre + s / 0.50).min(1.0) } else { (self.abre - s / 0.32).max(0.0) };
            self.animando |= self.abre != quer;
        }
        let t = self.tela.clone();
        self.alvos[0].clear();
        self.partes.clear();
        let (eb, direita) = (self.esc_barra(), self.lateral() == 2);
        let mostra = |o: Op| self.cfg.op(o) == 1;
        let formato = self.cfg.op(Op::Formato);
        let compacta = formato == 2;
        let canto = PILULA / 2.0 * [1.0, 0.5, 0.16][self.cfg.op(Op::BarraCantos) as usize % 3];
        let (x, cx, tudo) = ((ALTURA - PILULA) / 2.0, ALTURA / 2.0, self.sh as f32 / eb);
        // Em pixels inteiros, como na barra deitada: todos do mesmo tamanho e à mesma distância.
        let largo: f32 = [31.0, 34.0, 41.0][self.cfg.op(Op::Espaco) as usize % 3];
        let passo = (largo * eb).round() / eb;
        let lado = ((largo.min(35.0) * eb).round() - 2.0) / eb;
        let folga = ((passo - lado) / 2.0 * eb).floor() / eb;
        let l_icone = { let n = (22.0 * eb).round(); (if (n - lado * eb).round() as i32 % 2 == 0 { n } else { n + 1.0 }) / eb };
        let hover = cor(0xFFFFFF, 0.13);
        let vista = self.a_vista();
        let baixa = self.wd.l.baixando.first().cloned().filter(|_| mostra(Op::Downloads));
        let (pilha, avisos) = if mostra(Op::Pilha) && self.cfg.op(Op::Avisos) < 2 { self.pilha_de_avisos() } else { (vec![], 0) };
        let chamada = self.som.chamada.is_some();
        let mut botoes = vec![(Acao::Iniciar, "")];
        if mostra(Op::MostraBusca) { botoes.extend([(Acao::Busca, "\u{E721}"), (Acao::Tarefas, "\u{E7C4}")]); }
        let blocos: Vec<_> = if self.mostra_widgets() { self.na_barra() } else { vec![] }.into_iter().map(|id| (id, self.bloco(id))).filter(|b| !matches!(b.1.peca, Peca::Linha | Peca::Espaco)).collect();
        let curto = |b: &widgets::Bloco| !b.texto.is_empty() && b.texto.chars().count() <= 6;
        let h_bloco = |b: &widgets::Bloco| if curto(b) { 42.0 } else { 32.0 };
        let mut altos = [
            8.0 + passo * (botoes.len() + vista.len()) as f32 + 11.0, if (self.m.ativa || self.sem_ilha()) && mostra(Op::MostraMusica) { PILULA } else { 0.0 }, 0.0, if baixa.is_some() { if compacta { 40.0 } else { 52.0 } } else { 0.0 },
            if mostra(Op::MostraEstado) { 8.0 + 28.0 * (3 + self.bat.is_some() as usize + chamada as usize) as f32 } else { 0.0 }, if mostra(Op::MostraRelogio) { if compacta { 44.0 } else { 58.0 } } else { 0.0 },
            if self.nova.is_some() { PILULA } else { 0.0 }, if avisos > 0 { 12.0 + 27.0 * pilha.len() as f32 - 3.0 } else { 0.0 }];
        // Os widgets ficam com o que sobra: os últimos saem primeiro.
        let usado = altos.iter().filter(|a| **a > 0.0).map(|a| a + VAO).sum::<f32>();
        let topo = self.alto_menus() / self.cfg.escala_barra();
        let (mut cabem, mut soma) = (0, 8.0);
        for b in &blocos { if usado + soma + h_bloco(&b.1) + VAO > tudo - topo - 12.0 { break; } soma += h_bloco(&b.1); cabem += 1; }
        self.wd.cabem = cabem;
        if cabem > 0 { altos[2] = soma; }
        let total = altos.iter().filter(|a| **a > 0.0).map(|a| a + VAO).sum::<f32>() - VAO;
        let alvo = if self.cfg.op(Op::Lado) == 1 { topo + 8.0 } else { (topo + (tudo - topo - total) / 2.0).max(topo + 4.0) };
        let y0 = self.suave("barra_y".into(), alvo);
        // Onde cada parte fica, na ordem escolhida.
        let mut lugar = vec![];
        let mut dy = 0.0;
        for p in self.cfg.ordem {
            let h = self.suave(format!("lat{p}"), altos[p]);
            if h > 1.0 { lugar.push((p, y0 + dy, h)); dy += h + VAO; }
        }
        // A onda dos ícones, de pé: os perto do mouse crescem para dentro da tela e o resto abre espaço.
        let forca = FORCAS[self.cfg.op(Op::Onda) as usize & 3];
        let (de, ate) = (self.anim.get("lat_de").copied().unwrap_or(0.0), self.anim.get("lat_ate").copied().unwrap_or(0.0));
        let segura = self.arr.as_ref().is_some_and(|a| a.ativo);
        let dentro = self.mouse.filter(|m| m.0 == 0 && !segura && !self.recolhida && forca > 0.0 && (de..=ate).contains(&m.2));
        if let Some(m) = dentro { self.onda_x = m.2; }
        let forca = forca * self.suave("onda".into(), if dentro.is_some() { 1.0 } else { 0.0 });
        let risco = (11.0 * eb).round() / eb;
        let k0 = lugar.iter().position(|l| l.0 == 0).unwrap_or(0);
        let py0 = ((lugar[k0].1 + 4.0) * eb).round() / eb;
        let casas: Vec<f32> = (0..botoes.len() + vista.len()).map(|i| py0 + passo * i as f32 + if i >= botoes.len() { risco } else { 0.0 }).collect();
        self.fila = (py0 + passo * botoes.len() as f32 + risco, passo);
        let fim = lugar.iter().map(|l| l.1 + l.2).fold(0.0, f32::max);
        let onda = onda::onda(&casas, passo, l_icone, forca, self.onda_x, ((lugar[0].1 - topo - 4.0).max(0.0), (tudo - 4.0 - fim).max(0.0)));
        let cresceu = onda.total();
        for (i, l) in lugar.iter_mut().enumerate() { l.1 += onda.desvio + if i > k0 { cresceu } else { 0.0 }; if i == k0 { l.2 += cresceu; } }
        self.anim.insert("lat_de".into(), lugar[k0].1);
        self.anim.insert("lat_ate".into(), lugar[k0].1 + lugar[k0].2);
        let (inicio, total) = (lugar[0].1, dy - VAO + cresceu);

        t.comecar(&self.barra, eb);
        t.deslocar((self.desvio_barra().0 as f32 / eb, 0.0));
        let (v, fundo, liquido) = (self.v_barra.clone(), self.fundo_da_barra(), self.cfg.op(Op::Acabamento) == 4);
        let vidro = |r: R, raio: f32| { t.vidro(r, raio, v.as_ref(), fundo); if liquido { arte::liquido(&t, r, raio); } };
        let (abre, anima, chega) = (self.abre, self.cfg.op(Op::BarraAnima), |k: f32| 1.0 - (1.0 - k.clamp(0.0, 1.0)).powi(3));
        let mut camadas = 0;
        if anima == 0 && abre < 1.0 {
            // Do centro, como na barra deitada: a gota nasce no meio e se estica para cima e para baixo.
            let (a, b) = if formato == 3 { (topo, tudo) } else { (inicio, inicio + total) };
            let (nasce, estica) = (chega(abre / 0.34), chega((abre - 0.16) / 0.84));
            let (w, h) = (if formato == 3 { ALTURA } else { PILULA } * nasce, (PILULA + (b - a - PILULA) * estica) * nasce);
            let gota = R::new(cx - w / 2.0, (a + b - h) / 2.0, w, h);
            let raio = if formato == 3 { w / 2.0 * (1.0 - estica) } else { (canto * nasce).min(w / 2.0) };
            let dentro = ((estica - 0.2) / 0.6).clamp(0.0, 1.0);
            t.recortar_suave(gota, raio, nasce);
            if dentro < 1.0 { t.recortar_suave(gota, 0.0, 1.0 - dentro); t.vidro(gota, raio, v.as_ref(), fundo); t.soltar(); }
            t.recortar_suave(gota, 0.0, dentro);
            camadas = 2;
        }
        let base = t.desvio();
        let quantas = lugar.len();
        if formato == 3 { vidro(R::new(0.0, topo, ALTURA, tudo - topo), 0.0); } else if formato != 0 { vidro(R::new(x, inicio, PILULA, total), canto); }
        if formato != 0 { for l in &lugar { if l.1 > inicio + 1.0 { t.caixa(R::new(cx - 8.0, l.1 - VAO / 2.0 - 0.5, 16.0, 1.0), 0.0, LINHA); } } }
        for (i, (p, y, h)) in lugar.into_iter().enumerate() {
            if anima == 2 && abre < 1.0 {
                let k = chega(abre * (1.0 + 0.14 * quantas as f32) - 0.14 * i as f32);
                t.deslocar((base.0 + ((ALTURA + 2.0) * (1.0 - k) * if direita { 1.0 } else { -1.0 } * eb).round() / eb, base.1));
            }
            if formato == 0 { vidro(R::new(x, y, PILULA, h), canto); }
            let peca = R::new(x, y, PILULA, h);
            match p {
                0 => {
                    let viva = forca > 0.0;
                    let hover = if self.cfg.op(Op::Onda) > 0 { VAZIA } else { hover };
                    let cresce = |s: f32| (s - 1.0) * l_icone / 2.0 * if direita { -1.0 } else { 1.0 };
                    let x0 = ((cx - lado / 2.0) * eb).round() / eb;
                    let mut andou = onda.desvio;
                    let mut by = casas[0];
                    for (k, (acao, g)) in botoes.iter().enumerate() {
                        let (s, sobra) = (onda.escala[k], onda.sobra[k]);
                        by = casas[k] + andou;
                        let r = R::new(x0, by + folga, lado, lado + sobra);
                        let e = self.botao(0, r, 10.0, VAZIA, hover, acao.clone());
                        let s = if viva { s * e } else { s };
                        let (mx, my, px) = (x0 + lado / 2.0 + cresce(s), r.y + r.h / 2.0, |v: f32| if viva { v } else { (v * eb).round() / eb });
                        if g.is_empty() {
                            let (l, m) = (px(7.0 * s), px(8.0 * s));
                            for (dx, dy) in [(-m, -m), (m - l, -m), (-m, m - l), (m - l, m - l)] { t.caixa(R::new(mx + dx, my + dy, l, l), 1.5 * s, REALCE); }
                        } else { t.icone(g, R::new(mx - 30.0, my - 30.0, 60.0, 60.0), 15.0 * s, BRANCO); }
                        andou += sobra;
                        by += passo + sobra;
                    }
                    t.caixa(R::new(cx - 8.0, by + 5.0, 16.0, 1.0), 0.0, LINHA);
                    let mut lugares = vec![];
                    let andou_ate: Vec<f32> = onda.sobra[botoes.len()..].iter().map(|s| { let a = andou; andou += s; a }).collect();
                    for (k, i) in self.por_cima(&vista) {
                        let n = botoes.len() + k;
                        let (s, sobra) = (onda.escala[n], onda.sobra[n]);
                        let chave = self.grupos[i].chave.clone();
                        let (onde, leva) = self.casa_do(&chave, k);
                        let anda = (onde - k as f32) * passo;
                        let r = R::new(x0, casas[n] + andou_ate[k] + anda + folga, lado, lado + sobra);
                        let my = r.y + r.h / 2.0;
                        let js = self.janelas_de(i);
                        let px = (cx * eb) as i32;
                        lugares.extend(js.iter().map(|j| (j.0 as isize, if direita { self.sw - px } else { px }, ((casas[n] + folga + lado / 2.0) * eb) as i32)));
                        let e = self.botao(0, r, 10.0, VAZIA, hover, Acao::App(i));
                        // O que passa da barra também é clicável.
                        if s > 1.05 { let a = l_icone * s; self.alvos[0].push((R::new(if direita { x0 + (lado + l_icone) / 2.0 - a } else { x0 }, r.y, a, r.h), Acao::App(i))); }
                        let viva = viva || anda != 0.0 || leva > 0.0;
                        let s = if viva { s * e } else { s } * (1.0 + 0.14 * leva);
                        let l = l_icone * s;
                        let c = R::new(x0 + (lado - l) / 2.0 + cresce(s) + 3.0 * leva * if direita { -1.0 } else { 1.0 }, my - l / 2.0, l, l);
                        self.icone_do_grupo(&t, i, c, viva);
                        self.selo(&t, i, c);
                        // A marca fica do lado da borda da tela.
                        let ativo = js.contains(&self.foco);
                        let m = self.suave(format!("i{}", self.grupos[i].chave), if js.is_empty() { 0.0 } else if ativo { 12.0 } else { 4.0 });
                        if m > 0.5 { t.caixa(R::new(if direita { x0 + lado - 1.0 } else { x0 - 1.5 }, my - m / 2.0, 2.5, m), 1.25, if ativo { REALCE } else { SUAVE }); }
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
                            Peca::Arte(a) if a.curta() => a.desenhar(&t, cx - a.largura() / 2.0, q.y + 14.0, c),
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
                    if !compacta && let Some(f) = b.parte() { t.texto(&format!("{}%", (f * 100.0).round()), R::new(x, y + 33.0, PILULA, 14.0), Fonte::Forte, 9.5, Lado::Centro, BRANCO); }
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
                    if let Some((pct, tomada)) = self.bat {
                        let c = if tomada { cor(0x3DDC6A, 1.0) } else if pct <= 20 { cor(0xFF5A52, 1.0) } else { BRANCO };
                        if compacta {
                            let q = l(k + 2);
                            let b = R::new(cx - 11.0, q.y + 8.5, 21.0, 11.0);
                            t.caixa(b, 3.5, cor(0xFFFFFF, 0.28));
                            t.caixa(R::new(b.x + 22.0, b.y + 3.5, 1.5, 4.0), 0.7, cor(0xFFFFFF, 0.28));
                            t.caixa(R::new(b.x, b.y, (21.0 * pct as f32 / 100.0).max(4.0), 11.0), 3.5, c);
                        } else { t.texto(&pct.to_string(), l(k + 2), Fonte::Forte, 11.5, Lado::Centro, c); }
                    }
                }
                6 => {
                    self.botao(0, peca.folga(-4.0), (canto - 4.0).max(2.0), midia::CORAL, cor(0xFFFFFF, 0.22), Acao::Novidade);
                    let n = atualizar::PARTE.load(Ordering::Relaxed);
                    if n > 0 { t.arco((cx, y + h / 2.0), 8.0, 2.5, 0.0, n.min(100) as f32 / 100.0, PRETO); } else { t.icone("\u{E896}", peca, 14.0, ESCURO); }
                }
                7 => {
                    self.botao(0, peca, canto, VAZIA, hover, Acao::VerAvisos);
                    for (k, n) in pilha.iter().enumerate() {
                        let c = R::new(cx - 12.0, y + 6.0 + 27.0 * k as f32, 24.0, 24.0);

                        match self.icone_do_aviso(n) { Some(b) => t.icone_app(&b, c.folga(-1.0)), None => { t.caixa(c, 12.0, cor(0xFFFFFF, 0.18)); t.icone("\u{EA8F}", c, 12.0, BRANCO); } }
                    }
                }
                _ => {
                    self.botao(0, peca, canto, VAZIA, hover, Acao::Relogio);
                    let (hora, data) = relogio();
                    let (a, b) = hora.split_once(':').unwrap_or((&hora, ""));
                    for (s, dy, f, tam, c) in [(a, 5.0, Fonte::Forte, 14.5, BRANCO), (b.split(' ').next().unwrap_or(b), 21.0, Fonte::Forte, 14.5, BRANCO), (data.rsplit(' ').next().unwrap_or(&data), 38.0, Fonte::Normal, 10.5, SUAVE)].into_iter().take(if compacta { 2 } else { 3 }) { t.texto(s, R::new(x, y + dy, PILULA, 16.0), f, tam, Lado::Centro, c); }
                    if self.wd.x.nao_vistos > 0 && avisos == 0 { t.caixa(R::new(x + PILULA - 11.0, y + 5.0, 6.0, 6.0), 3.0, REALCE); }
                }
            }
        }
        t.deslocar(base);
        for _ in 0..camadas { t.soltar(); }
        t.terminar();
        let larg = self.barra_px() as f32;
        let some = if abre <= 0.0 { larg } else { match anima { 1 => larg * (1.0 - chega(abre)), 3 => 16.0 * eb * (1.0 - chega(abre)), _ => 0.0 } } as i32;
        self.barra.mostrar(if direita { self.sw - self.barra_px() - self.folga_px() + some } else { -some }, 0, if anima == 3 || abre <= 0.0 { chega(abre) } else { 1.0 });
        if self.abre <= 0.0 && !self.visivel { self.barra_na_tela = false; unsafe { let _ = ShowWindow(self.barra.hwnd, SW_HIDE); } }
        self.situar_pets();
    }
}
