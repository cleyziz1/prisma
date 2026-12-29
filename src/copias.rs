//! O que você copiou, para usar de novo. Desligado de fábrica. Fica só na memória, só guarda texto e
//! respeita os programas que pedem para não aparecer em históricos (gerenciadores de senha).
use super::*;
use widgets::copiar;

pub struct Copia { pub texto: String, pub fixa: bool }
const MAX: usize = 40;
const ITEM: f32 = 48.0;

/// O mais novo vem primeiro; repetido só muda de lugar. As fixas não contam no limite.
pub fn guardar(v: &mut Vec<Copia>, texto: String) {
    if texto.trim().is_empty() { return; }
    let fixa = v.iter().position(|c| c.texto == texto).is_some_and(|i| v.remove(i).fixa);
    v.insert(0, Copia { texto, fixa });
    while v.iter().filter(|c| !c.fixa).count() > MAX { if let Some(i) = v.iter().rposition(|c| !c.fixa) { v.remove(i); } }
}
/// Índices na ordem em que aparecem: fixas primeiro, só as que têm o texto procurado.
fn ordem(v: &[Copia], busca: &str) -> Vec<usize> {
    let q = busca.trim().to_lowercase();
    let mut o: Vec<usize> = (0..v.len()).filter(|i| q.is_empty() || v[*i].texto.to_lowercase().contains(&q)).collect();
    o.sort_by_key(|i| !v[*i].fixa);
    o
}

impl App {
    pub fn copia_nova(&mut self, s: String) { guardar(&mut self.wd.x.copias, s); if matches!(self.cartao_aberto(), Some(cartoes::Cartao::Copias | cartoes::Cartao::Midia)) { self.pedir(1); } }

    pub fn c_copias(&mut self, t: &Tela, r: R) {
        self.titulo(t, r, "Copiados");
        if self.cfg.op(Op::Copias) == 0 {
            t.icone("\u{E77F}", R::new(r.x, r.y + 96.0, r.w, 40.0), 30.0, REALCE);
            self.aviso(t, R::new(r.x, r.y + 150.0, r.w, 22.0), "Guarda os últimos 40 textos que você copiar.");
            self.aviso(t, R::new(r.x, r.y + 172.0, r.w, 22.0), "Ficam só na memória e somem ao fechar.");
            self.faz(t, R::new(r.x + r.w / 2.0 - 90.0, r.y + 212.0, 180.0, 38.0), "Ligar", true, "copia_liga", 1);
            self.faz(t, R::new(r.x + r.w / 2.0 - 90.0, r.y + 258.0, 180.0, 38.0), "Abrir a do Windows", false, "copia_windows", 0);
            return;
        }
        if !self.wd.x.copias.is_empty() { self.faz(t, R::new(r.x + r.w - 68.0, r.y - 1.0, 68.0, 26.0), "Limpar", false, "copia_limpa", 0); }
        self.campo(t, R::new(r.x, r.y + 34.0, r.w, 36.0), "Procurar no que foi copiado");
        let area = R::new(r.x - 6.0, r.y + 80.0, r.w + 12.0, r.h - 108.0);
        let o = ordem(&self.wd.x.copias, &self.wd.campo);
        if o.is_empty() { self.aviso(t, area, if self.wd.x.copias.is_empty() { "Copie um texto e ele aparece aqui" } else { "Nada com esse texto" }); }
        self.wd.x.rola_copias = self.wd.x.rola_copias.clamp(0.0, (o.len() as f32 * ITEM - area.h).max(0.0));
        let rola = self.wd.x.rola_copias;
        t.recortar(area, 14.0);
        for (k, i) in o.into_iter().enumerate() {
            let q = R::new(area.x, area.y + ITEM * k as f32 - rola, area.w, ITEM - 4.0);
            if q.y + q.h < area.y || q.y > area.y + area.h { continue; }
            // Só a parte visível responde ao clique.
            let (y0, y1) = (q.y.max(area.y), (q.y + q.h).min(area.y + area.h));
            self.botao(1, R::new(q.x, y0, q.w, (y1 - y0).max(0.0)), 13.0, CARTAO, cor(0xFFFFFF, 0.10), Acao::Faz("copia_usar", i as i32));
            let (texto, fixa) = { let c = &self.wd.x.copias[i]; (c.texto.split_whitespace().take(40).collect::<Vec<_>>().join(" "), c.fixa) };
            t.texto(&texto.chars().take(120).collect::<String>(), R::new(q.x + 14.0, q.y, q.w - 116.0, q.h), Fonte::Normal, 13.0, Lado::Esq, BRANCO);
            for (dx, g, c, cmd) in [(94.0, "\u{E8D2}", SUAVE, "copia_arruma"), (64.0, if fixa { "\u{E841}" } else { "\u{E718}" }, if fixa { REALCE } else { SUAVE }, "copia_fixa"), (34.0, "\u{E711}", SUAVE, "copia_x")] {
                let b = R::new(q.x + q.w - dx, q.y + 8.0, 28.0, 28.0);
                if b.y >= area.y && b.y + b.h <= area.y + area.h { self.glifo(t, b, g, c, cmd, i as i32); }
            }
        }
        t.soltar();
        self.aviso(t, R::new(r.x, r.y + r.h - 22.0, r.w, 22.0), "Clique para colar onde você estava");
    }
    pub fn copia_enter(&mut self) { if let Some(i) = ordem(&self.wd.x.copias, &self.wd.campo).first() { self.fazer_copia("copia_usar", *i as i32); } }
    pub fn fazer_copia(&mut self, cmd: &str, n: i32) {
        let i = n as usize;
        match cmd {
            "copia_liga" => { self.cfg.mudar(Op::Copias, 1); self.cfg.salvar(); self.wd.copia_n = widgets::numero_copia(); }
            "copia_windows" => { self.fechar_painel(); sistema::tecla_win(Some(VK_V)); }
            "copia_limpa" => self.wd.x.copias.retain(|c| c.fixa),
            // Mostra só os jeitos que mudam este texto.
            "copia_arruma" => if let Some(s) = self.wd.x.copias.get(i).map(|c| c.texto.clone()) {
                let v = texto::servem(&s).into_iter().map(|k| Item { icone: "\u{E8D2}", nome: tr(texto::JEITOS[k].0).into(), atalho: "".into(), acao: Acao::Faz("copia_jeito", k as i32) }).collect();
                self.wd.x.arruma = s;
                let c = self.painel.as_ref().map_or(self.meio_barra(), |p| p.centro);
                self.abrir_painel(Tipo::Menu(v), c);
            },
            "copia_jeito" => {
                let s = std::mem::take(&mut self.wd.x.arruma);
                self.fechar_painel();
                if let Some(n) = texto::JEITOS.get(i).and_then(|j| j.1(&s)) { let ok = copiar(&n); self.recado_curto("\u{E8C8}", if ok { "Arrumado e copiado" } else { "Não deu para copiar" }); }
            }
            "copia_x" => if i < self.wd.x.copias.len() { self.wd.x.copias.remove(i); },
            "copia_fixa" => if let Some(c) = self.wd.x.copias.get_mut(i) { c.fixa = !c.fixa; },
            _ => {
                let Some(s) = self.wd.x.copias.get(i).map(|c| c.texto.clone()) else { return };
                if !copiar(&s) { return self.recado_curto("\u{E783}", "Não deu para copiar"); }
                self.fechar_painel();
                // Volta para onde você estava e cola lá, só se essa janela tiver mesmo voltado à frente.
                let alvo = self.foco.0 as isize;
                sistema::frente(self.foco);
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(160));
                    let f = unsafe { GetAncestor(GetForegroundWindow(), GA_ROOTOWNER) };
                    if alvo != 0 && f.0 as isize == alvo { teclado::enviar(&[(VK_CONTROL, false), (VK_V, false), (VK_V, true), (VK_CONTROL, true)]); }
                });
            }
        }
        self.pedir_quadro();
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn historico_de_copias() {
        let mut v = vec![];
        for i in 0..50 { guardar(&mut v, format!("texto {i}")); if i == 3 { v[0].fixa = true; } }
        assert_eq!((v.len(), v[0].texto.as_str()), (MAX + 1, "texto 49"));
        assert_eq!(v[ordem(&v, "")[0]].texto, "texto 3");
        guardar(&mut v, "texto 3".into());
        guardar(&mut v, "  \n".into());
        assert_eq!((v.len(), v[0].texto.as_str(), v[0].fixa), (MAX + 1, "texto 3", true));
        assert_eq!(ordem(&v, "TEXTO 49").len(), 1);
    }
}
