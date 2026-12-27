//! Medidor de tempo para desenvolvimento. Só funciona com a variável PRISMA_MEDIR apontando para
//! um arquivo; sem ela, não faz nada.
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

static ARQ: OnceLock<Option<String>> = OnceLock::new();
static DADOS: Mutex<BTreeMap<&'static str, Vec<f32>>> = Mutex::new(BTreeMap::new());

fn arq() -> &'static Option<String> { ARQ.get_or_init(|| std::env::var("PRISMA_MEDIR").ok()) }

/// Mede do ponto em que é criado até sair do escopo.
pub struct Medida(Option<(&'static str, Instant)>);
pub fn medir(nome: &'static str) -> Medida { Medida(arq().as_ref().map(|_| (nome, Instant::now()))) }
impl Drop for Medida {
    fn drop(&mut self) {
        if let Some((n, i)) = self.0 { DADOS.lock().unwrap().entry(n).or_default().push(i.elapsed().as_secs_f32() * 1000.0); }
    }
}
pub fn gravar() {
    let Some(a) = arq() else { return };
    let mut s = format!("{:<22}{:>7}{:>9}{:>9}{:>9}\n", "etapa", "vezes", "mediana", "p95", "pior ms");
    for (n, v) in DADOS.lock().unwrap().iter_mut() {
        v.sort_by(f32::total_cmp);
        let p = |q: f32| v[((v.len() - 1) as f32 * q) as usize];
        s += &format!("{n:<22}{:>7}{:>9.2}{:>9.2}{:>9.2}\n", v.len(), p(0.5), p(0.95), p(1.0));
    }
    let _ = std::fs::write(a, s);
}
