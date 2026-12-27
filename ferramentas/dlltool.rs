// Substitui o dlltool: o do Rust GNU precisa do montador "as", que nao vem junto.
// Recebe os mesmos argumentos e gera a biblioteca de importacao com o lld do proprio Rust.
use std::{env, fs, process::{exit, Command}};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let valor = |n: &str| {
        args.iter().position(|a| a == n).and_then(|i| args.get(i + 1)).cloned().unwrap_or_else(|| {
            eprintln!("dlltool: faltou {n}");
            exit(2)
        })
    };
    // O nome da DLL vem em -D; o lld so o aceita dentro do arquivo .def.
    let def = valor("-d");
    let novo = format!("{def}.lld.def");
    let texto = fs::read_to_string(&def).expect("ler .def");
    let corpo: Vec<&str> = texto.lines().filter(|l| !l.trim_start().starts_with("LIBRARY")).collect();
    fs::write(&novo, format!("LIBRARY \"{}\"\n{}\n", valor("-D"), corpo.join("\n"))).expect("gravar .def");

    let raiz = env::var("PRISMA_RUST").expect("PRISMA_RUST: pasta do Rust");
    let st = Command::new(format!(r"{raiz}\lib\rustlib\x86_64-pc-windows-gnu\bin\rust-lld.exe"))
        .args(["-flavor", "link", "/lib", "/machine:x64"])
        .arg(format!("/def:{novo}"))
        .arg(format!("/out:{}", valor("-l")))
        .status();
    exit(st.ok().and_then(|s| s.code()).unwrap_or(1));
}
