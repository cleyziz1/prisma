// Faz o gcc usar o nosso ld.exe (veja ferramentas/ld.rs).
fn main() {
    println!("cargo:rerun-if-env-changed=PRISMA_PONTES");
    if let Ok(p) = std::env::var("PRISMA_PONTES") {
        println!("cargo:rustc-link-arg-bins=-B{p}");
    }
}
