// O gcc reduzido do Rust GNU sempre chama "ld.exe". O ld dele monta mal a tabela de DLLs
// quando varias bibliotecas usam a mesma DLL, entao este repassa tudo para o lld do proprio Rust.
use std::{env, process::{exit, Command}};

fn main() {
    let raiz = env::var("PRISMA_RUST").expect("PRISMA_RUST: pasta do Rust");
    let st = Command::new(format!(r"{raiz}\lib\rustlib\x86_64-pc-windows-gnu\bin\rust-lld.exe"))
        .args(["-flavor", "gnu"])
        .args(env::args().skip(1))
        .status();
    exit(st.ok().and_then(|s| s.code()).unwrap_or(1));
}
