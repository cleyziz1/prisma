// Faz o gcc usar o nosso ld.exe (veja ferramentas/ld.rs) e dá ao programa o ícone, o nome e a versão.
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-env-changed=PRISMA_PONTES");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=loja/prisma.ico");
    if let Ok(p) = std::env::var("PRISMA_PONTES") {
        println!("cargo:rustc-link-arg-bins=-B{p}");
    }
    let res = Path::new(&std::env::var("OUT_DIR").unwrap()).join("prisma.res");
    std::fs::write(&res, recursos()).unwrap();
    println!("cargo:rustc-link-arg-bins={}", res.display());
}

fn letras(s: &str) -> Vec<u8> { s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect() }
fn alinhar(b: &mut Vec<u8>) { while b.len() % 4 != 0 { b.push(0); } }
/// Um recurso do formato .res do Windows, que o lld entende direto.
fn recurso(sai: &mut Vec<u8>, tipo: u16, id: u16, dado: &[u8]) {
    alinhar(sai);
    sai.extend((dado.len() as u32).to_le_bytes());
    sai.extend(32u32.to_le_bytes());
    for n in [0xFFFF, tipo, 0xFFFF, id] { sai.extend(n.to_le_bytes()); }
    sai.extend(0u32.to_le_bytes());
    // Só o vazio do começo fica sem idioma; os outros são em português do Brasil.
    for n in [0x1030u16, if tipo == 0 { 0 } else { 0x0416 }] { sai.extend(n.to_le_bytes()); }
    sai.extend([0; 8]);
    sai.extend(dado);
}
/// Bloco da informação de versão: tamanho, tamanho do valor, tipo, nome, valor e o que vai dentro.
fn bloco(nome: &str, texto: bool, n: usize, valor: &[u8], dentro: &[Vec<u8>]) -> Vec<u8> {
    let mut b = vec![0, 0];
    b.extend((n as u16).to_le_bytes());
    b.extend((texto as u16).to_le_bytes());
    b.extend(letras(nome));
    alinhar(&mut b);
    b.extend(valor);
    for d in dentro { alinhar(&mut b); b.extend(d); }
    let t = (b.len() as u16).to_le_bytes();
    b[..2].copy_from_slice(&t);
    b
}
fn recursos() -> Vec<u8> {
    let mut sai = vec![];
    recurso(&mut sai, 0, 0, &[]);
    // Ícone: cada imagem é um recurso, e o grupo diz qual é qual.
    let ico = std::fs::read("loja/prisma.ico").unwrap_or_default();
    if ico.len() > 6 {
        let n = ico[4] as usize;
        let mut grupo = ico[..6].to_vec();
        for i in 0..n {
            let e = &ico[6 + 16 * i..][..16];
            let num = |k: usize| u32::from_le_bytes(e[k..k + 4].try_into().unwrap()) as usize;
            recurso(&mut sai, 3, i as u16 + 1, &ico[num(12)..][..num(8)]);
            grupo.extend(&e[..12]);
            grupo.extend((i as u16 + 1).to_le_bytes());
        }
        recurso(&mut sai, 14, 1, &grupo);
    }
    let v = std::env::var("CARGO_PKG_VERSION").unwrap();
    let p: Vec<u32> = v.split('.').map(|x| x.parse().unwrap_or(0)).collect();
    let (alto, baixo) = (p[0] << 16 | p[1], p[2] << 16);
    let fixo: Vec<u8> = [0xFEEF04BD, 0x10000, alto, baixo, alto, baixo, 0x3F, 0, 0x40004, 1, 0, 0, 0].iter().flat_map(|x: &u32| x.to_le_bytes()).collect();
    let textos: Vec<_> = [("CompanyName", "cleyziz1"), ("FileDescription", "Prisma"), ("FileVersion", v.as_str()), ("InternalName", "prisma"), ("LegalCopyright", "cleyziz1"),
        ("OriginalFilename", "prisma.exe"), ("ProductName", "Prisma"), ("ProductVersion", v.as_str())].iter().map(|(k, v)| bloco(k, true, v.encode_utf16().count() + 1, &letras(v), &[])).collect();
    let info = bloco("VS_VERSION_INFO", false, 52, &fixo, &[
        bloco("StringFileInfo", true, 0, &[], &[bloco("041604B0", true, 0, &[], &textos)]),
        bloco("VarFileInfo", true, 0, &[], &[bloco("Translation", false, 4, &[0x16, 0x04, 0xB0, 0x04], &[])]),
    ]);
    recurso(&mut sai, 16, 1, &info);
    // Diz ao Windows que o Prisma nunca pede permissão de administrador.
    recurso(&mut sai, 24, 1, br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"><trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security></trustInfo></assembly>"#);
    alinhar(&mut sai);
    sai
}
