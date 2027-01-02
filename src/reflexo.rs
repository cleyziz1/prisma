//! Reflexo dos ícones na base da barra, como no Dock do macOS: cada um aparece espelhado logo abaixo dele,
//! sumindo aos poucos. Cresce, anda e sai do chão junto com o ícone.
use super::*;

/// Força do reflexo encostado no ícone, e quanto do ícone ele mostra.
const FORCA: f32 = 0.52;
pub const ALCANCE: f32 = 0.48;
/// Com reflexo os ícones sobem um pouco, para ele caber na cápsula.
pub const SOBE: f32 = 2.0;

impl App {
    pub fn com_reflexo(&self) -> bool { self.cfg.op(Op::Reflexo) == 1 }
    /// Desenha `faz` de cabeça para baixo a partir de `chao`; as cores dele saem do pincel que recebe.
    fn espelhado(t: &Tela, chao: f32, alto: f32, c: Cor, faz: impl Fn(&Tela, (f32, f32), (f32, f32), &[(f32, Cor)])) {
        let c = t.tom(c);
        t.espelhar(Some(chao));
        faz(t, (0.0, chao), (0.0, chao - alto), &[(0.0, com_alfa(c, c[3] * FORCA)), (1.0, com_alfa(c, 0.0))]);
        t.espelhar(None);
    }
    pub fn reflexo_caixas(t: &Tela, v: &[R], raio: f32, chao: f32, alto: f32, c: Cor) {
        Self::espelhado(t, chao, alto, c, |t, a, b, p| for r in v { t.caixa_faixa(*r, raio, a, b, p); });
    }
    pub fn reflexo_glifo(t: &Tela, g: &str, r: R, tam: f32, chao: f32, alto: f32, c: Cor) {
        Self::espelhado(t, chao, alto, c, |t, a, b, p| t.texto_em_faixa(g, r, Fonte::Icone, tam, Lado::Centro, a, b, p));
    }
    /// O reflexo do ícone da barra que está em `c`. `forca` cai quando ele sai do chão.
    pub fn reflexo_do_grupo(&mut self, t: &Tela, i: usize, c: R, chao: f32, forca: f32, vivo: bool) {
        let membros = self.grupos[i].membros.clone();
        if membros.is_empty() {
            let (k, a) = (self.grupos[i].chave.clone(), self.grupos[i].abrir.clone());
            return match self.icone(&k, &a) {
                Some(b) => t.icone_reflexo(&b, c, chao, FORCA * forca, vivo),
                None => Self::reflexo_glifo(t, "\u{ECAA}", c, c.w * 0.82, chao, c.h * ALCANCE, com_alfa(SUAVE, forca)),
            };
        }
        Self::reflexo_caixas(t, &[c.folga(1.0)], c.w * 0.3, chao, c.h * ALCANCE, cor(0xFFFFFF, 0.30 * forca));
        // Só a fileira de baixo do grupo chega perto do chão.
        let l = c.w * 0.4;
        let de_baixo = if membros.len() > 2 { 2 } else { 0 };
        for (n, k) in membros.iter().take(4).enumerate().skip(de_baixo) {
            let q = R::new(c.x + c.w * 0.07 + (n % 2) as f32 * c.w * 0.46, c.y + c.h * 0.07 + (n / 2) as f32 * c.h * 0.46, l, l);
            let abrir = self.grupos.iter().find(|g| g.chave == *k).map(|g| g.abrir.clone()).unwrap_or_default();
            if let Some(b) = self.icone(k, &abrir) { t.icone_reflexo(&b, q, chao, FORCA * forca * if de_baixo == 0 { 0.3 } else { 1.0 }, true); }
        }
    }
}
