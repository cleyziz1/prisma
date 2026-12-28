//! Onda dos ícones da barra: o que está embaixo do mouse cresce, os vizinhos crescem menos e abrem espaço.

/// Quantos botões para cada lado a onda alcança.
const ALCANCE: f32 = 2.6;

pub struct Onda { pub escala: Vec<f32>, pub sobra: Vec<f32>, /// Quanto o começo da fileira anda.
    pub desvio: f32 }
impl Onda { pub fn total(&self) -> f32 { self.sobra.iter().sum() } }

/// `casas` é onde cada botão começa em repouso, `passo` a largura deles, `forca` quanto o maior cresce
/// (0 é nada) e `icone` o tamanho do desenho. `livre` é o espaço de cada lado até a borda da tela.
pub fn onda(casas: &[f32], passo: f32, icone: f32, forca: f32, mouse: f32, livre: (f32, f32)) -> Onda {
    let fazer = |m: f32| {
        let escala: Vec<f32> = casas.iter().map(|c| {
            let d = ((m - c - passo / 2.0) / (passo * ALCANCE)).clamp(-1.0, 1.0);
            1.0 + forca * ((d * std::f32::consts::PI).cos() + 1.0) / 2.0
        }).collect();
        let sobra: Vec<f32> = escala.iter().map(|s| (s - 1.0) * icone).collect();
        // A parte da sobra que fica à esquerda do mouse empurra para a esquerda; o resto, para a direita.
        let antes: f32 = casas.iter().zip(&sobra).map(|(c, e)| e * ((m - c) / passo).clamp(0.0, 1.0)).sum();
        let desvio = (-antes).min(livre.1 - sobra.iter().sum::<f32>()).max(-livre.0);
        (Onda { escala, sobra, desvio }, m + antes + desvio)
    };
    let (o, onde) = fazer(mouse);
    if forca <= 0.0 || (onde - mouse).abs() < 0.01 { return o; }
    // Encostada na borda a fileira só cresce para um lado: acha o ponto que fica embaixo do mouse.
    let (mut a, mut b) = (mouse - passo * 8.0, mouse + passo * 8.0);
    for _ in 0..18 { let m = (a + b) / 2.0; if fazer(m).1 < mouse { a = m; } else { b = m; } }
    fazer((a + b) / 2.0).0
}

#[cfg(test)]
mod testes {
    use super::*;
    fn casas() -> Vec<f32> { (0..10).map(|i| 100.0 + 34.0 * i as f32).collect() }
    /// O botão desenhado embaixo do mouse.
    fn embaixo(o: &Onda, c: &[f32], m: f32) -> usize {
        let mut x = c[0] + o.desvio;
        for (i, e) in o.sobra.iter().enumerate() { x += 34.0 + e; if m < x { return i; } }
        usize::MAX
    }
    #[test]
    fn o_maior_fica_embaixo_do_mouse() {
        for livre in [(90.0, 90.0), (0.0, 200.0), (200.0, 0.0)] { for i in 0..10 {
            let c = casas();
            let m = c[i] + 17.0;
            let o = onda(&c, 34.0, 22.0, 0.8, m, livre);
            let maior = (0..10).max_by(|a, b| o.escala[*a].total_cmp(&o.escala[*b])).unwrap();
            assert_eq!(embaixo(&o, &c, m), maior, "{livre:?} {i}");
            assert!(o.escala[maior] > 1.5 && o.desvio >= -livre.0 && o.desvio + o.total() <= livre.1 + 0.01);
        } }
    }
    #[test]
    fn parada_nao_muda_nada() {
        let o = onda(&casas(), 34.0, 22.0, 0.0, 150.0, (0.0, 0.0));
        assert!(o.total() == 0.0 && o.desvio == 0.0 && o.escala.iter().all(|s| *s == 1.0));
    }
}
