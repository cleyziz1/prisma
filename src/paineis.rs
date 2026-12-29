//! Painel de chamada/som e os ajustes com barra deslizante.
use super::*;

const VERDE: Cor = cor(0x3DDC6A, 1.0);
const CLARO: Cor = cor(0xFFFFFF, 0.12);
const LINHA_SOM: f32 = 40.0;

impl App {
    /// Barra deslizante com botão redondo; devolve o valor mostrado.
    pub fn deslizante(&mut self, onde: usize, t: &Tela, tr: R, valor: f32, c: Cor, acao: Acao) -> f32 {
        let v = if self.apertando(onde, &acao) { self.arraste } else { valor };
        t.caixa(tr, 3.0, cor(0xFFFFFF, 0.18));
        if v > 0.0 { t.caixa(R::new(tr.x, tr.y, (tr.w * v).max(6.0), 6.0), 3.0, c); }
        t.caixa(R::new(tr.x + tr.w * v - 7.0, tr.y - 4.0, 14.0, 14.0), 7.0, BRANCO);
        self.alvos[onde].push((R::new(tr.x - 6.0, tr.y - 15.0, tr.w + 12.0, 36.0), acao));
        v
    }

    // ---------- Chamada e som ----------

    fn alto_som(&self) -> f32 { if self.som.chamada.is_some() { 206.0 } else { 146.0 } }
    /// As duas listas inteiras e o pedaço delas que cabe na tela.
    fn listas_som(&self) -> (f32, f32) {
        let tudo = 2.0 * (30.0 + 8.0) + LINHA_SOM * (self.som.mics.len().max(1) + self.som.saidas.len().max(1)) as f32;
        let cabe = self.sh as f32 / self.esc - self.altura_barra() - 14.0 - 46.0 - self.alto_som() - 14.0;
        (tudo, tudo.min(cabe.max(120.0)))
    }
    pub fn sobra_som(&self) -> f32 { let (a, b) = self.listas_som(); a - b }
    pub fn altura_chamada(&self) -> f32 { 46.0 + self.alto_som() + self.listas_som().1 + 14.0 }

    pub fn painel_chamada(&mut self, t: &Tela, c: R) {
        let s = self.som.clone();
        t.texto(if s.chamada.is_some() { "Chamada" } else { "Som" }, R::new(c.x + 20.0, c.y + 12.0, 200.0, 26.0), Fonte::Forte, 15.5, Lado::Esq, BRANCO);
        let x = c.x + 14.0;
        let w = c.w - 28.0;
        let mut y = c.y + 46.0;

        let alt = self.alto_som();
        t.caixa(R::new(x, y, w, alt), 18.0, CARTAO);
        let mut iy = y + 14.0;
        if let Some(ch) = &s.chamada {
            let i = R::new(x + 14.0, iy, 44.0, 44.0);
            match self.icone(&ch.chave, &ch.caminho) { Some(b) => t.icone_app(&b, i), None => t.icone("\u{E717}", i, 24.0, BRANCO) }
            t.texto(&ch.nome, R::new(x + 70.0, iy, w - 84.0, 24.0), Fonte::Forte, 15.0, Lado::Esq, BRANCO);
            t.texto(&tempo(ch.desde.elapsed().as_secs_f64()), R::new(x + 70.0, iy + 22.0, 120.0, 20.0), Fonte::Forte, 13.0, Lado::Esq, VERDE);
            iy += 58.0;
        }
        let outros = if s.chamada.is_some() { "Os outros" } else { "Saída" };
        for (k, nome) in ["Você", outros].into_iter().enumerate() {
            let mudo = if k == 0 { s.mic_mudo } else { self.vol.1 };
            let p = if mudo { 0.0 } else { som::pico(&self.medidores[k]) };
            // Sobe na hora e desce devagar, como um medidor de verdade.
            let m = self.anim.entry(format!("pico{k}")).or_insert(0.0);
            *m = p.max(*m * 0.80);
            let m = *m;
            t.texto(nome, R::new(x + 14.0, iy, 80.0, 24.0), Fonte::Normal, 12.5, Lado::Esq, SUAVE);
            let b = R::new(x + 92.0, iy + 9.5, w - 92.0 - 16.0, 5.0);
            t.caixa(b, 2.5, CLARO);
            if m > 0.01 { t.caixa(R::new(b.x, b.y, (b.w * m).max(5.0), 5.0), 2.5, VERDE); }
            iy += 27.0;
        }
        iy += 6.0;
        let vermelho = cor(0xE5484D, 0.9);
        let mut botoes = vec![
            (Acao::MicMudo, if s.mic_mudo { "\u{EC54}" } else { "\u{E720}" }, if s.mic_mudo { "Mic mudo" } else { "Microfone" }, s.mic_mudo),
            (Acao::Mudo, self.icone_volume(), if self.vol.1 { "Som mudo" } else { "Som" }, self.vol.1),
        ];
        if let Some(ch) = &s.chamada {
            botoes.push((Acao::IrPara(ch.chave.clone(), ch.caminho.clone()), "\u{E8A7}", "Abrir", false));
            botoes.push((Acao::Desligar, "\u{E778}", "Desligar", true));
        }
        let lb = (w - 24.0 - 6.0 * (botoes.len() - 1) as f32) / botoes.len() as f32;
        for (k, (a, g, nome, forte)) in botoes.into_iter().enumerate() {
            let r = R::new(x + 12.0 + (lb + 6.0) * k as f32, iy, lb, 58.0);
            let e = self.botao(1, r, 16.0, if forte { vermelho } else { CLARO }, cor(0xFFFFFF, 0.10), a);
            t.icone(g, R::new(r.x, r.y + 7.0, r.w, 24.0), 17.0 * e, BRANCO);
            t.texto(nome, R::new(r.x, r.y + 32.0, r.w, 18.0), Fonte::Forte, 11.5, Lado::Centro, BRANCO);
        }
        y += alt;

        // As listas rolam quando não cabem na altura da tela.
        let (tudo, cabe) = self.listas_som();
        self.wd.x.rola_som = self.wd.x.rola_som.clamp(0.0, (tudo - cabe).max(0.0));
        let area = R::new(c.x, y, c.w, cabe);
        let mut y = y - self.wd.x.rola_som;
        t.recortar(area, 0.0);
        for (titulo, lista, g) in [("Falar em", &s.mics, "\u{E720}"), ("Ouvir em", &s.saidas, "\u{E7F5}")] {
            t.texto(titulo, R::new(c.x + 20.0, y + 4.0, 200.0, 26.0), Fonte::Forte, 12.5, Lado::Esq, SUAVE);
            y += 30.0;
            let n = lista.len().max(1) as f32;
            t.caixa(R::new(x, y, w, LINHA_SOM * n + 8.0), 18.0, CARTAO);
            if lista.is_empty() { t.texto("Nenhum encontrado", R::new(x + 16.0, y + 4.0, w - 32.0, LINHA_SOM), Fonte::Normal, 13.0, Lado::Esq, SUAVE); }
            for (k, d) in lista.iter().enumerate() {
                let r = R::new(x + 4.0, y + 4.0 + LINHA_SOM * k as f32, w - 8.0, LINHA_SOM);
                if k > 0 { t.caixa(R::new(r.x + 40.0, r.y, r.w - 50.0, 1.0), 0.0, LINHA); }
                self.botao(1, r, 14.0, cor(0, 0.0), cor(0xFFFFFF, 0.10), Acao::Padrao(d.id.clone()));
                // O clique não vale na parte escondida pela rolagem.
                if let Some((z, _)) = self.alvos[1].last_mut() { let (y0, y1) = (z.y.max(area.y), (z.y + z.h).min(area.y + area.h)); (z.y, z.h) = (y0, (y1 - y0).max(0.0)); }
                t.icone(g, R::new(r.x + 6.0, r.y, 26.0, r.h), 15.0, if d.padrao { REALCE } else { BRANCO });
                t.texto(&d.nome, R::new(r.x + 40.0, r.y, r.w - 80.0, r.h), Fonte::Forte, 12.5, Lado::Esq, BRANCO);
                if d.padrao {
                    let b = R::new(r.x + r.w - 32.0, r.y + 10.0, 20.0, 20.0);
                    t.caixa(b, 10.0, REALCE);
                    t.icone("\u{E73E}", b, 10.0, PRETO);
                }
            }
            y += LINHA_SOM * n + 8.0;
        }
        t.soltar();
        if tudo > cabe {
            let h = (cabe * cabe / tudo).max(30.0);
            t.caixa(R::new(c.x + c.w - 8.0, area.y + (cabe - h) * self.wd.x.rola_som / (tudo - cabe), 4.0, h), 2.0, cor(0xFFFFFF, 0.24));
        }
    }

    // ---------- Ajustes ----------

    /// Valor mudando enquanto arrasta.
    pub fn ajustar(&mut self, k: usize, v: f32) {
        match k { 0 => self.cfg.transparencia = v, 1 => self.cfg.desfoque = v, 3 => { self.cfg.matiz = v; self.cfg.mudar(Op::Realce, 18); self.aplicar_tema(); } _ => self.cfg.tamanho_ilha = v }
    }
    /// Soltou: aplica o que é caro recalcular e salva.
    pub fn aplicar_ajuste(&mut self, k: usize) {
        self.cfg.salvar();
        if k == 3 { self.aplicar_tema(); }
        if k == 2 {
            let e = self.esc_ilha();
            let _ = self.ilha.sup.redimensionar((ilha::LARG * e) as i32, (ilha::ALT * e) as i32);
            self.avisar(Aviso::Volume); // mostra a ilha no tamanho novo
        }
    }
}
