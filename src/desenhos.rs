//! Outros desenhos para o painel rápido e o de música, a imagem atrás dos painéis e a letra da música.
use super::*;

const LEVE: Cor = cor(0xFFFFFF, 0.10);
pub const LARGURA_LETRA: f32 = 300.0;

impl App {
    pub fn tamanho_rapido(&self) -> (f32, f32) {
        match self.cfg.op(Op::Rapido) { 1 => (352.0, 330.0), 2 => (372.0, 262.0), _ => (300.0, 124.0 + 40.0 * if self.bat.is_some() { 5.0 } else { 4.0 }) }
    }
    pub fn tamanho_musica(&self) -> (f32, f32) {
        let (w, h): (f32, f32) = match self.cfg.op(Op::PainelMusica) { 1 => (320.0, 424.0), 2 => (470.0, 168.0), _ => (340.0, 440.0) };
        if self.ver_letra { (w + LARGURA_LETRA, h.max(260.0)) } else { (w, h) }
    }

    // ---------- Painel rápido ----------

    fn fileira(&mut self, t: &Tela, r: R) {
        let claro = sistema::windows_claro();
        let itens = [("\u{E74F}", self.vol.1, Acao::Mudo), (if self.som.mic_mudo { "\u{EC54}" } else { "\u{E720}" }, self.som.mic_mudo, Acao::MicMudo), ("\u{E708}", !claro, Acao::TemaWindows(!claro)),
            ("\u{E722}", false, Acao::Abrir("ms-screenclip:".into())), ("\u{E72E}", false, Acao::Energia(0)), ("\u{E713}", false, Acao::Abrir("ms-settings:".into()))];
        let d = 44.0;
        let v = (r.w - d * itens.len() as f32) / (itens.len() - 1) as f32;
        for (i, (g, on, a)) in itens.into_iter().enumerate() {
            let q = R::new(r.x + (d + v) * i as f32, r.y, d, d);
            let e = self.botao(1, q, d / 2.0, if on { REALCE } else { cor(0xFFFFFF, 0.11) }, LEVE, a);
            t.icone(g, q, 16.0 * e, if on { ESCURO } else { BRANCO });
        }
    }
    /// Controle em pé: enche de baixo para cima.
    fn coluna(&mut self, t: &Tela, r: R, v: f32, g: &str, c: Cor, a: Acao) {
        let v = if self.apertando(1, &a) { self.arraste } else { v };
        let chave = format!("col{a:?}");
        let k = self.suave(chave, v);
        t.recortar(r, 22.0);
        t.caixa(r, 0.0, cor(0xFFFFFF, 0.11));
        t.caixa(R::new(r.x, r.y + r.h * (1.0 - k), r.w, r.h * k), 0.0, c);
        t.soltar();
        t.icone(g, R::new(r.x, r.y + r.h - 44.0, r.w, 40.0), 18.0, if k > 0.16 { ESCURO } else { BRANCO });
        self.alvos[1].push((r, a));
    }
    pub fn rapido_blocos(&mut self, t: &Tela, c: R) {
        let r = c.folga(-14.0);
        let rede = self.rede.load(Ordering::Relaxed);
        let bat = self.bat.map(|(p, tom)| format!("{p}%{}", if tom { tr(" na tomada") } else { "" })).unwrap_or_else(|| tr("Na tomada").into());
        let l = 104.0;
        let itens = [("\u{E701}", "Rede", if rede { tr("Conectado").to_string() } else { tr("Sem internet").into() }, 210.0, "ms-settings:network-status"), ("\u{E702}", "Bluetooth", tr("Dispositivos").into(), 235.0, "ms-settings:bluetooth"),
            ("\u{E7F5}", "Som", tr("Dispositivos").into(), 330.0, ""), ("\u{E83F}", "Bateria", bat, 135.0, "ms-settings:powersleep")];
        for (i, (g, nome, sub, m, uri)) in itens.into_iter().enumerate() {
            let q = R::new(r.x + (l + 8.0) * (i % 2) as f32, r.y + (l + 8.0) * (i / 2) as f32, l, l);
            let m = self.cor_h(m);
            let e = self.botao(1, q, 26.0, com_alfa(m, 0.26), LEVE, if uri.is_empty() { Acao::Chamada } else { Acao::Abrir(uri.into()) });
            t.icone(g, R::new(q.x + 10.0, q.y + 12.0, 32.0, 32.0), 22.0 * e, m);
            t.texto(nome, R::new(q.x + 14.0, q.y + 54.0, l - 20.0, 20.0), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
            t.texto(&sub, R::new(q.x + 14.0, q.y + 73.0, l - 18.0, 18.0), Fonte::Normal, 11.0, Lado::Esq, SUAVE);
        }
        let x = r.x + 2.0 * (l + 8.0);
        let w = (r.x + r.w - x - 8.0) / 2.0;
        let h = 2.0 * l + 8.0;
        let (v, g) = (if self.vol.1 { 0.0 } else { self.vol.0 }, self.icone_volume());
        let m = self.cor_h(330.0);
        self.coluna(t, R::new(x, r.y, w, h), v, g, m, Acao::Volume);
        let (b, m) = (self.wd.l.brilho.map_or(0.0, |b| b as f32 / 100.0), self.cor_h(45.0));
        self.coluna(t, R::new(x + w + 8.0, r.y, w, h), b, "\u{E706}", m, Acao::Brilho);
        self.fileira(t, R::new(r.x + 4.0, r.y + h + 18.0, r.w - 8.0, 44.0));
    }
    pub fn rapido_medidores(&mut self, t: &Tela, c: R) {
        let r = c.folga(-16.0);
        let bat = self.bat;
        let l = (r.w - 24.0) / 3.0;
        let itens = [("Volume", if self.vol.1 { 0.0 } else { self.vol.0 }, self.icone_volume(), 330.0, Some(Acao::Volume)), ("Brilho", self.wd.l.brilho.map_or(0.0, |b| b as f32 / 100.0), "\u{E706}", 45.0, Some(Acao::Brilho)),
            (if bat.is_some_and(|b| b.1) { "Na tomada" } else { "Bateria" }, bat.map_or(1.0, |b| b.0 as f32 / 100.0), "\u{E83F}", 135.0, None)];
        for (i, (nome, v, g, m, a)) in itens.into_iter().enumerate() {
            let q = R::new(r.x + (l + 12.0) * i as f32, r.y, l, 150.0);
            let v = if a.as_ref().is_some_and(|a| self.apertando(1, a)) { self.arraste } else { v };
            let k = self.suave(format!("med{i}"), v);
            let (p, cr) = ((q.x + l / 2.0, q.y + 54.0), self.cor_h(m));
            // Três quartos de volta, abertos embaixo.
            t.arco(p, 43.0, 9.0, -0.375, 0.375, cor(0xFFFFFF, 0.13));
            if k > 0.01 { t.arco(p, 43.0, 9.0, -0.375, -0.375 + 0.75 * k, cr); }
            t.texto(&format!("{}", (v * 100.0).round()), R::new(q.x, p.1 - 20.0, l, 34.0), Fonte::Forte, 25.0, Lado::Centro, BRANCO);
            t.icone(g, R::new(q.x, p.1 + 26.0, l, 24.0), 14.0, cr);
            t.texto(nome, R::new(q.x, q.y + 112.0, l, 20.0), Fonte::Forte, 12.0, Lado::Centro, SUAVE);
            match a { Some(a) => self.alvos[1].push((R::new(q.x + 6.0, q.y, l - 12.0, 104.0), a)), None => self.alvos[1].push((R::new(q.x, q.y, l, 130.0), Acao::Abrir("ms-settings:powersleep".into()))) }
        }
        let y = r.y + 144.0;
        let w = (r.w - 16.0) / 3.0;
        for (i, (g, nome, a)) in [("\u{E701}", "Rede", Acao::Abrir("ms-settings:network-status".into())), ("\u{E702}", "Bluetooth", Acao::Abrir("ms-settings:bluetooth".into())), ("\u{E7F5}", "Som", Acao::Chamada)].into_iter().enumerate() {
            let q = R::new(r.x + (w + 8.0) * i as f32, y, w, 32.0);
            self.botao(1, q, 16.0, cor(0xFFFFFF, 0.09), LEVE, a);
            let tw = t.medir(nome, Fonte::Forte, 12.0, w).0 + 22.0;
            t.icone(g, R::new(q.x + (w - tw) / 2.0, q.y, 16.0, q.h), 13.0, REALCE);
            t.texto(nome, R::new(q.x + (w - tw) / 2.0 + 22.0, q.y, w, q.h), Fonte::Forte, 12.0, Lado::Esq, BRANCO);
        }
        self.fileira(t, R::new(r.x + 6.0, r.y + r.h - 44.0, r.w - 12.0, 44.0));
    }

    // ---------- Música ----------

    pub fn toca_botoes(&mut self, t: &Tela, cx: f32, cy: f32) {
        let toca = if self.m.tocando { "\u{F8AE}" } else { "\u{F5B0}" };
        for (a, g, dx, d, forte) in [(Acao::Anterior, "\u{F8AC}", -58.0, 40.0, false), (Acao::PlayPause, toca, 0.0, 54.0, true), (Acao::Proxima, "\u{F8AD}", 58.0, 40.0, false)] {
            let q = R::new(cx + dx - d / 2.0, cy - d / 2.0, d, d);
            let e = self.botao(1, q, d / 2.0, if forte { REALCE } else { cor(0xFFFFFF, 0.11) }, LEVE, a);
            t.icone(g, q, if forte { 20.0 } else { 14.0 } * e, if forte { ESCURO } else { BRANCO });
        }
    }
    pub fn parte_da_musica(&self) -> f32 { if self.apertando(1, &Acao::Posicao) { self.arraste } else if self.m.dur > 0.0 { (self.m.agora() / self.m.dur) as f32 } else { 0.0 } }
    pub fn linha_do_tempo(&mut self, t: &Tela, tr: R) {
        if self.m.dur <= 0.0 { return; }
        let f = self.parte_da_musica();
        t.caixa(tr, 3.0, cor(0xFFFFFF, 0.18));
        if f > 0.0 { t.caixa(R::new(tr.x, tr.y, (tr.w * f).max(6.0), tr.h), 3.0, REALCE); }
        self.alvos[1].push((R::new(tr.x, tr.y - 9.0, tr.w, 24.0), Acao::Posicao));
        let r = R::new(tr.x, tr.y + 9.0, tr.w, 18.0);
        t.texto(&tempo(f as f64 * self.m.dur), r, Fonte::Forte, 11.5, Lado::Esq, SUAVE);
        t.texto(&tempo(self.m.dur), r, Fonte::Forte, 11.5, Lado::Dir, SUAVE);
    }
    pub fn musica_disco(&mut self, t: &Tela, c: R) {
        let r = c.folga(-20.0);
        let (p, raio) = ((c.x + c.w / 2.0, r.y + 98.0), 86.0);
        self.capa_em(t, R::new(p.0 - raio, p.1 - raio, 2.0 * raio, 2.0 * raio), raio);
        t.arco(p, raio + 8.0, 4.0, 0.0, 1.0, cor(0xFFFFFF, 0.13));
        let f = self.parte_da_musica();
        if f > 0.002 { t.arco(p, raio + 8.0, 4.0, 0.0, f, REALCE); }
        t.caixa(R::new(p.0 - 9.0, p.1 - 9.0, 18.0, 18.0), 9.0, cor(0x222327, 0.9));
        t.texto(&self.m.titulo, R::new(r.x, r.y + 208.0, r.w, 26.0), Fonte::Forte, 17.0, Lado::Centro, BRANCO);
        t.texto(&self.m.artista, R::new(r.x, r.y + 233.0, r.w, 20.0), Fonte::Normal, 13.0, Lado::Centro, SUAVE);
        self.toca_botoes(t, p.0, r.y + 290.0);
        self.linha_do_tempo(t, R::new(r.x, r.y + 336.0, r.w, 6.0));
        let (al, re) = (self.m.aleatorio, self.m.repetir);
        for (a, g, x, on) in [(Acao::Aleatorio, "\u{E8B1}", r.x, al), (Acao::Repetir, "\u{E8EE}", r.x + r.w - 34.0, re)] {
            let q = R::new(x, r.y + 273.0, 34.0, 34.0);
            let e = self.botao(1, q, 17.0, cor(0, 0.0), LEVE, a);
            t.icone(g, q, 15.0 * e, if on { REALCE } else { SUAVE });
        }
    }
    pub fn musica_faixa(&mut self, t: &Tela, c: R) {
        let r = c.folga(-16.0);
        self.capa_em(t, R::new(r.x, r.y, 136.0, 136.0), 18.0);
        let x = r.x + 154.0;
        let w = c.w - 170.0 - 16.0;
        t.texto(&self.m.titulo, R::new(x, r.y, w - 34.0, 24.0), Fonte::Forte, 16.0, Lado::Esq, BRANCO);
        t.texto(&self.m.artista, R::new(x, r.y + 24.0, w - 34.0, 20.0), Fonte::Normal, 13.0, Lado::Esq, SUAVE);
        self.toca_botoes(t, x + w / 2.0, r.y + 76.0);
        self.linha_do_tempo(t, R::new(x, r.y + 112.0, w, 6.0));
    }
    /// Botão que mostra a letra, só quando há uma.
    pub fn botao_letra(&mut self, t: &Tela, r: R, c: Cor) {
        if self.wd.x.letra.is_empty() { return; }
        let e = self.botao(1, r, r.h / 2.0, if self.ver_letra { com_alfa(c, 0.16) } else { cor(0, 0.0) }, com_alfa(c, 0.12), Acao::VerLetra);
        t.icone("\u{ED1E}", r, 15.0 * e, c);
    }
    pub fn coluna_letra(&mut self, t: &Tela, r: R, forte: Cor, fraca: Cor) {
        let i = self.linha_da_letra();
        let alvo = i.map_or(0.0, |i| i as f32);
        let k = self.suave("letra".into(), alvo);
        t.recortar(r, 0.0);
        let linha = 46.0;
        for (n, (_, s)) in self.wd.x.letra.iter().enumerate() {
            let y = r.y + r.h / 2.0 - linha / 2.0 + (n as f32 - k) * linha;
            if y < r.y - linha || y > r.y + r.h { continue; }
            let d = (n as f32 - k).abs();
            let c = if i == Some(n) { forte } else { com_alfa(fraca, fraca[3] * (1.0 - d / 5.0).clamp(0.12, 1.0)) };
            t.texto(if s.is_empty() { "♪" } else { s }, R::new(r.x, y, r.w, linha), Fonte::Verso, 15.0, Lado::Esq, c);
        }
        t.soltar();
    }

    // ---------- Imagem atrás dos painéis ----------

    /// A imagem escolhida para o fundo, e o que a identifica.
    fn imagem_de_fundo(&mut self) -> Option<(usize, ID2D1Bitmap)> {
        match self.cfg.op(Op::FundoPainel) {
            1 => self.papel_img.clone().map(|b| (1, b)),
            2 => {
                let i = self.m.capa.clone()?;
                let id = Arc::as_ptr(&i) as usize;
                if self.capa_fundo.as_ref().is_none_or(|c| c.0 != id) { self.capa_fundo = Some((id, self.tela.bitmap(&vidro::desfocar(&i, 5).0)?)); }
                self.capa_fundo.clone()
            }
            _ => None,
        }
    }
    pub fn chave_de_fundo(&mut self) -> usize { self.imagem_de_fundo().map_or(0, |x| x.0) }
    /// Devolve falso quando não há imagem e vale o vidro.
    pub fn fundo_com_imagem(&mut self, t: &Tela, c: R, raio: f32) -> bool {
        let Some((_, b)) = self.imagem_de_fundo() else { return false };
        t.imagem_redonda(&b, c, raio);
        let p = t.tema_atual().painel;
        t.cru(true);
        t.caixa(c, raio, com_alfa(p, if t.tema_atual().claro { 0.78 } else { 0.74 }));
        t.cru(false);
        true
    }
}
