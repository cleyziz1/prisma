//! Prévias ao vivo das janelas de um aplicativo: pare o mouse no ícone dele na barra, ou clique quando há mais de uma.
use super::*;
use windows::Win32::Graphics::Dwm::*;

const LARGO: f32 = 228.0;
const ALTO: f32 = 128.0;
const TITULO: f32 = 34.0;
const ESPACO: f32 = 8.0;
const BORDA: f32 = 12.0;

pub struct Previa { pub h: HWND, mini: isize, tam: (f32, f32) }

/// Colunas para `n` janelas: 4 ficam melhor em dois pares.
fn colunas(n: usize, cabem: usize) -> usize { (match n { 0..=3 => n, 4 => 2, _ => 3 }).clamp(1, cabem.max(1)) }

impl App {
    /// Quantas aparecem e em quantas colunas.
    fn plano_previas(&self, chave: &str) -> (usize, usize, usize) {
        let n = self.grupos.iter().find(|g| g.chave == chave).map_or(0, |g| g.janelas.len());
        let (lw, lh) = (self.sw as f32 / self.esc, self.sh as f32 / self.esc - self.altura_barra());
        let c = colunas(n, ((lw - 60.0) / (LARGO + ESPACO)) as usize);
        let linhas = (((lh - 70.0) / (TITULO + ALTO + 8.0 + ESPACO)) as usize).max(1);
        (n, n.min(c * linhas), c)
    }
    pub fn tamanho_previas(&self, chave: &str) -> (f32, f32) {
        let (n, k, c) = self.plano_previas(chave);
        let l = k.div_ceil(c).max(1) as f32;
        (2.0 * BORDA + (LARGO + ESPACO) * c as f32 - ESPACO, 2.0 * BORDA + (TITULO + ALTO + 8.0 + ESPACO) * l - ESPACO + if n > k { 24.0 } else { 0.0 })
    }
    pub fn registrar_previas(&mut self, chave: &str) {
        self.soltar_previas();
        let k = self.plano_previas(chave).1;
        let Some(g) = self.grupos.iter().find(|g| g.chave == chave) else { return };
        self.previas = g.janelas.iter().take(k).map(|h| unsafe {
            let mini = DwmRegisterThumbnail(self.troca.vitrine, *h).unwrap_or(0);
            let s = if mini == 0 { SIZE::default() } else { DwmQueryThumbnailSourceSize(mini).unwrap_or_default() };
            Previa { h: *h, mini, tam: (s.cx.max(1) as f32, s.cy.max(1) as f32) }
        }).collect();
    }
    pub fn soltar_previas(&mut self) {
        if self.previas.is_empty() { return; }
        for p in self.previas.drain(..) { if p.mini != 0 { unsafe { let _ = DwmUnregisterThumbnail(p.mini); } } }
        if !self.troca.aberto { unsafe { let _ = ShowWindow(self.troca.vitrine, SW_HIDE); } }
    }
    /// A vitrine das miniaturas acompanha o painel e fica por cima dele.
    pub fn mover_previas(&self, x: i32, y: i32, mostra: bool) {
        if self.previas.is_empty() || self.troca.aberto { return; }
        unsafe {
            if mostra { let _ = SetWindowPos(self.troca.vitrine, Some(HWND_TOPMOST), x, y, self.sup.w, self.sup.h, SWP_NOACTIVATE | SWP_SHOWWINDOW); }
            else { let _ = ShowWindow(self.troca.vitrine, SW_HIDE); }
        }
    }
    /// Uma janela abriu ou fechou enquanto as prévias estavam à vista.
    pub fn conferir_previas(&mut self) {
        let Some((chave, centro)) = self.painel.as_ref().filter(|p| p.fechando.is_none()).and_then(|p| if let Tipo::Previas(c) = &p.tipo { Some((c.clone(), p.centro)) } else { None }) else { return };
        let (n, k, _) = self.plano_previas(&chave);
        let mesmas = self.grupos.iter().find(|g| g.chave == chave).is_some_and(|g| self.previas.len() == k && self.previas.iter().all(|p| g.janelas.contains(&p.h)));
        if mesmas { return; }
        if n < 1 { return self.fechar_painel(); }
        // A que abriu com o mouse continua sendo dele.
        self.vem_do_mouse = self.por_mouse.is_some();
        self.painel = None;
        unsafe { let _ = ShowWindow(self.sup.hwnd, SW_HIDE); }
        self.abrir_painel(Tipo::Previas(chave), centro);
    }

    pub fn desenhar_previas(&mut self, t: &Tela, c: R, chave: &str) {
        let (n, k, col) = self.plano_previas(chave);
        let abrir = self.grupos.iter().find(|g| g.chave == chave).map(|g| g.abrir.clone()).unwrap_or_default();
        let icone = self.icone(chave, &abrir);
        let v: Vec<_> = self.previas.iter().map(|p| (p.h, p.mini, p.tam)).collect();
        for (i, (h, mini, tam)) in v.into_iter().enumerate() {
            let id = h.0 as isize;
            let r = R::new(c.x + BORDA + (LARGO + ESPACO) * (i % col) as f32, c.y + BORDA + (TITULO + ALTO + 8.0 + ESPACO) * (i / col) as f32, LARGO, TITULO + ALTO + 8.0);
            let em_uso = h == self.foco;
            if em_uso { t.contorno(r.folga(-0.5), 15.0, 1.5, REALCE); }
            self.botao(1, r, 15.0, CARTAO, cor(0xFFFFFF, 0.12), Acao::Janela(id));
            let mut b = [0u16; 200];
            let l = unsafe { GetWindowTextW(h, &mut b) } as usize;
            if let Some(i) = &icone { t.icone_app(i, R::new(r.x + 10.0, r.y + 9.0, 16.0, 16.0)); }
            t.texto(&String::from_utf16_lossy(&b[..l]), R::new(r.x + 34.0, r.y + 1.0, r.w - 66.0, TITULO - 2.0), Fonte::Forte, 12.0, Lado::Esq, BRANCO);
            let x = R::new(r.x + r.w - 30.0, r.y + 5.0, 24.0, 24.0);
            let e = self.botao(1, x, 12.0, cor(0, 0.0), cor(0xE5484D, 0.9), Acao::FecharJanela(id));
            t.icone("\u{E711}", x, 9.5 * e, BRANCO);
            // Uma janela minimizada pode não ter imagem: por baixo fica o ícone.
            let a = R::new(r.x + 8.0, r.y + TITULO, r.w - 16.0, ALTO);
            t.caixa(a, 8.0, cor(0, 0.22));
            if let Some(i) = &icone { t.icone_app(i, R::new(a.x + a.w / 2.0 - 18.0, a.y + a.h / 2.0 - 18.0, 36.0, 36.0)); }
            if mini != 0 && tam.0 > 1.0 {
                let (m, e) = (trocador::caber(tam, a), self.esc);
                animacao::miniatura(mini, RECT { left: (m.x * e) as i32, top: (m.y * e) as i32, right: ((m.x + m.w) * e) as i32, bottom: ((m.y + m.h) * e) as i32 }, 1.0);
            }
        }
        if n > k { t.texto(&f!("e mais {}", "and {} more", n - k), R::new(c.x, c.y + c.h - 30.0, c.w, 22.0), Fonte::Normal, 12.0, Lado::Centro, SUAVE); }
    }
}

#[cfg(test)]
mod testes {
    #[test]
    fn grade_das_previas() { assert_eq!([1, 2, 3, 4, 5, 9].map(|n| super::colunas(n, 4)), [1, 2, 3, 2, 3, 3]); assert_eq!(super::colunas(5, 2), 2); assert_eq!(super::colunas(0, 0), 1); }
}
