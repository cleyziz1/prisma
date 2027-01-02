//! A fila de ícones da barra: cada um pode ser levado sozinho para outro lugar, e a ordem fica guardada.
use super::*;

/// Lugar de um programa na ordem guardada. Um grupo novo fica onde estava o primeiro dos programas dele;
/// o que ainda não está na ordem vai para o fim.
fn posto(ordem: &[String], chave: &str, membros: &[String]) -> usize {
    let p = |k: &str| ordem.iter().position(|o| o == k);
    p(chave).or_else(|| membros.iter().filter_map(|m| p(m)).min()).unwrap_or(usize::MAX)
}
/// Leva o ícone `de` para o lugar do `para`. Os que estão fechados agora continuam na ordem, no lugar deles.
fn levar(ordem: &[String], vista: &[String], de: usize, para: usize) -> Vec<String> {
    let mut v = ordem.to_vec();
    for (i, k) in vista.iter().enumerate() {
        if v.contains(k) { continue; }
        // Quem ainda não estava entra logo depois do vizinho da esquerda.
        let depois = i.checked_sub(1).and_then(|a| v.iter().position(|x| *x == vista[a])).map_or(0, |p| p + 1);
        v.insert(depois, k.clone());
    }
    let (Some(quem), Some(alvo)) = (vista.get(de), vista.get(para)) else { return v };
    if de == para { return v; }
    v.retain(|x| x != quem);
    let p = v.iter().position(|x| x == alvo).unwrap_or(v.len());
    v.insert((p + (para > de) as usize).min(v.len()), quem.clone());
    if v.len() > 200 { v.retain(|x| vista.contains(x)); }
    v
}

impl App {
    pub fn ordenar(&self, v: &mut [usize]) {
        if !self.ordem_icones.is_empty() { v.sort_by_key(|i| posto(&self.ordem_icones, &self.grupos[*i].chave, &self.grupos[*i].membros)); }
    }
    /// O ícone que está na mão.
    fn na_mao(&self) -> Option<&str> { self.arr.as_ref().filter(|a| a.ativo).and_then(|a| a.icone.as_deref()) }
    /// Ordem de desenho: o que está na mão passa por cima dos outros.
    pub fn por_cima(&self, vista: &[usize]) -> Vec<(usize, usize)> {
        let mut v: Vec<_> = vista.iter().copied().enumerate().collect();
        if let Some(m) = self.na_mao() { v.sort_by_key(|(_, i)| self.grupos[*i].chave == m); }
        v
    }
    /// Em que casa da fila o ícone está agora, com fração enquanto anda, e quanto ele está levantado (de 0 a 1).
    pub fn casa_do(&mut self, chave: &str, k: usize) -> (f32, f32) {
        let mao = self.na_mao() == Some(chave);
        let (c, l) = (format!("fila{chave}"), format!("leva{chave}"));
        let casa = if mao { let p = self.arr.as_ref().map_or(k as f32, |a| a.casa); self.anim.insert(c, p); p }
            else if self.mudou_fila.elapsed() < Duration::from_millis(600) { self.animando = true; self.suave(c, k as f32) }
            else { self.anim.insert(c, k as f32); k as f32 };
        if !mao && !self.anim.contains_key(&l) { return (casa, 0.0); }
        self.anim.entry(l.clone()).or_insert(0.0);
        let alto = self.suave(l.clone(), if mao { 1.0 } else { 0.0 });
        if !mao && alto <= 0.0 { self.anim.remove(&l); }
        (casa, alto)
    }
    /// O ícone segue o mouse e os outros abrem espaço para ele.
    pub fn arrastar_icone(&mut self, q: f32) {
        let (de, passo) = self.fila;
        let Some(a) = &mut self.arr else { return };
        let Some(chave) = a.icone.clone() else { return };
        let vista = self.grupos.iter().map(|g| g.chave.clone()).collect::<Vec<_>>();
        let vista: Vec<String> = self.a_vista().into_iter().map(|i| vista[i].clone()).collect();
        let Some(k) = vista.iter().position(|c| *c == chave) else { return };
        let casa = ((q - self.arr.as_ref().map_or(0.0, |a| a.pega) - de) / passo.max(1.0) - 0.5).clamp(-0.3, vista.len() as f32 - 0.7);
        if let Some(a) = &mut self.arr { a.casa = casa; }
        let alvo = (casa.round().max(0.0) as usize).min(vista.len() - 1);
        if alvo != k {
            self.ordem_icones = levar(&self.ordem_icones, &vista, k, alvo);
            self.wd.p.por("ordem_icones", self.ordem_icones.join("\n"));
            self.mudou_fila = Instant::now();
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    fn v(s: &str) -> Vec<String> { s.split_whitespace().map(String::from).collect() }
    #[test]
    fn leva_um_icone_sozinho() {
        assert_eq!(levar(&[], &v("a b c d"), 0, 2), v("b c a d"));
        assert_eq!(levar(&[], &v("a b c d"), 3, 0), v("d a b c"));
        assert_eq!(levar(&v("b c a d"), &v("b c a d"), 1, 1), v("b c a d"));
        // `x` está fechado e guarda o lugar; `n` é novo e fica depois do vizinho.
        assert_eq!(levar(&v("a x b"), &v("a b n"), 1, 0), v("b a x n"));
        assert_eq!(levar(&v("a b"), &v("a b"), 5, 0), v("a b"));
    }
    #[test]
    fn lugar_guardado() {
        let o = v("c a b");
        assert_eq!((posto(&o, "a", &[]), posto(&o, "z", &[])), (1, usize::MAX));
        assert_eq!(posto(&o, "grupo:G", &v("b a")), 1);
    }
}
