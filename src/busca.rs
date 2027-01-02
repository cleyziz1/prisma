//! O que a busca do launcher acha além dos aplicativos: arquivos das suas pastas e páginas de ajuste.
use crate::idioma::tr;
use crate::apps::{AppInst, simples};

/// Nome, outras palavras que levam a ela e endereço.
pub const AJUSTES: [(&str, &str, &str); 56] = [
    ("Tela e brilho", "resolucao monitor escala", "ms-settings:display"), ("Luz noturna", "azul noite tela", "ms-settings:nightlight"), ("Som", "audio volume alto-falante fone microfone", "ms-settings:sound"),
    ("Notificações", "avisos nao perturbe foco", "ms-settings:notifications"), ("Energia e bateria", "suspender economia", "ms-settings:powersleep"), ("Armazenamento", "disco espaco limpar", "ms-settings:storagesense"),
    ("Área de transferência", "copiar colar historico", "ms-settings:clipboard"), ("Sobre este computador", "nome do pc versao especificacoes", "ms-settings:about"), ("Bluetooth e dispositivos", "fone mouse parear", "ms-settings:bluetooth"),
    ("Impressoras e scanners", "imprimir", "ms-settings:printers"), ("Mouse", "ponteiro cursor velocidade", "ms-settings:mousetouchpad"), ("Touchpad", "gestos", "ms-settings:devices-touchpad"), ("Teclado", "digitacao atalhos", "ms-settings:easeofaccess-keyboard"),
    ("Wi-Fi", "rede internet sem fio", "ms-settings:network-wifi"), ("Rede e internet", "conexao ethernet cabo", "ms-settings:network-status"), ("VPN", "rede privada", "ms-settings:network-vpn"), ("Ponto de acesso móvel", "hotspot compartilhar internet", "ms-settings:network-mobilehotspot"), ("Proxy", "rede", "ms-settings:network-proxy"),
    ("Papel de parede", "fundo plano imagem personalizar", "ms-settings:personalization-background"), ("Cores", "tema escuro claro destaque", "ms-settings:personalization-colors"), ("Temas", "personalizar", "ms-settings:themes"), ("Tela de bloqueio", "senha imagem", "ms-settings:lockscreen"), ("Fontes", "letras tipografia", "ms-settings:fonts"),
    ("Aplicativos instalados", "desinstalar remover programa", "ms-settings:appsfeatures"), ("Aplicativos padrão", "navegador abrir com", "ms-settings:defaultapps"), ("Inicialização", "iniciar com o windows ligar", "ms-settings:startupapps"),
    ("Opções de entrada", "senha pin digital rosto hello", "ms-settings:signinoptions"), ("Contas", "usuario email", "ms-settings:yourinfo"), ("Data e hora", "relogio fuso", "ms-settings:dateandtime"), ("Idioma e região", "lingua portugues teclado", "ms-settings:regionlanguage"),
    ("Modo de jogo", "jogos fps", "ms-settings:gaming-gamemode"), ("Acessibilidade", "lupa narrador contraste", "ms-settings:easeofaccess"), ("Tamanho do texto", "letra maior", "ms-settings:easeofaccess-display"), ("Privacidade e segurança", "permissoes", "ms-settings:privacy"),
    ("Permissão do microfone", "privacidade", "ms-settings:privacy-microphone"), ("Permissão da câmera", "privacidade webcam", "ms-settings:privacy-webcam"), ("Segurança do Windows", "antivirus defender firewall virus", "windowsdefender:"),
    ("Windows Update", "atualizacao atualizar", "ms-settings:windowsupdate"), ("Recuperação", "restaurar formatar", "ms-settings:recovery"), ("Painel de Controle", "classico", "control.exe"),
    ("Gerenciador de Dispositivos", "drivers hardware", "devmgmt.msc"), ("Gerenciamento de Disco", "particao formatar", "diskmgmt.msc"), ("Serviços do Windows", "services", "services.msc"), ("Editor do Registro", "regedit registro", "regedit.exe"),
    ("Visualizador de Eventos", "erros logs", "eventvwr.msc"), ("Agendador de Tarefas", "agendadas", "taskschd.msc"), ("Monitor de Recursos", "desempenho uso", "resmon.exe"), ("Informações do Sistema", "msinfo", "msinfo32.exe"),
    ("Configuração do Sistema", "msconfig modo seguro", "msconfig.exe"), ("Limpeza de Disco", "espaco temporarios", "cleanmgr.exe"), ("Desfragmentar e Otimizar", "disco trim", "dfrgui.exe"), ("Variáveis de Ambiente", "path", "SystemPropertiesAdvanced.exe"),
    ("Conexões de Rede", "adaptador placa ncpa", "ncpa.cpl"), ("Teclado na tela", "virtual osk", "osk.exe"), ("Mapa de Caracteres", "simbolos", "charmap.exe"), ("Gerenciador de Tarefas", "processos", "taskmgr.exe"),
];

/// Arquivos que executam algo ao abrir: a busca só mostra onde estão, porque podem ter vindo da internet.
pub fn executa(caminho: &str) -> bool {
    const TIPOS: [&str; 55] = ["msp", "mst", "msu", "appref-ms", "jnlp", "pyz", "pyzw", "diagcab", "settingcontent-ms", "xll", "wsc", "sct", "ws", "iso", "img", "vhd", "vhdx", "library-ms", "search-ms", "searchconnector-ms", "website", "inf", "gadget", "exe", "msi", "msix", "msixbundle", "appx", "appxbundle", "appinstaller", "com", "scr", "pif", "cpl", "msc", "bat", "cmd", "ps1", "psm1", "vbs", "vbe", "js", "jse", "wsf", "wsh", "hta", "reg", "jar", "lnk", "url", "chm", "application", "py", "pyw", "scf"];
    // O Windows ignora pontos e espaços no fim do nome.
    let nome = caminho.trim_end_matches(['.', ' ']);
    std::path::Path::new(nome).extension().is_some_and(|e| {
        let e = e.to_string_lossy().to_lowercase();
        // O Windows também tem a sua lista, que cresce com as atualizações.
        TIPOS.contains(&e.as_str()) || unsafe { windows::Win32::UI::Shell::AssocIsDangerous(&windows::core::HSTRING::from(format!(".{e}"))).as_bool() }
    })
}

/// Quanto menor, melhor: começo do nome, começo de palavra, qualquer lugar.
pub fn nota(nome: &str, q: &str) -> Option<u8> {
    if nome.starts_with(q) { return Some(0); }
    let i = nome.find(q)?;
    Some(if nome[..i].ends_with(|c: char| !c.is_alphanumeric()) { 1 } else { 2 })
}
pub fn arquivos<'a>(l: &'a [AppInst], q: &str, max: usize) -> Vec<&'a AppInst> {
    let palavras: Vec<&str> = q.split(' ').filter(|p| !p.is_empty()).collect();
    if q.chars().count() < 2 || palavras.is_empty() { return vec![]; }
    let mut v: Vec<_> = l.iter().filter(|a| palavras.iter().all(|p| a.busca.contains(p))).map(|a| ((nota(&a.busca, q).unwrap_or(3), a.busca.len()), a)).collect();
    v.sort_by_key(|x| x.0);
    v.into_iter().take(max).map(|x| x.1).collect()
}
pub fn ajustes(q: &str) -> Vec<(&'static str, &'static str)> {
    if q.chars().count() < 2 { return vec![]; }
    let mut v: Vec<_> = AJUSTES.iter().filter_map(|(n, p, u)| nota(&simples(tr(n)), q).or_else(|| nota(tr(p), q).filter(|x| *x < 2).map(|x| x + 3)).map(|k| (k, (*n, *u)))).collect();
    v.sort_by_key(|x| x.0);
    v.into_iter().take(4).map(|x| x.1).collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn acha() {
        assert_eq!(ajustes("papel")[0].1, "ms-settings:personalization-background");
        assert_eq!(ajustes("desinstalar")[0].0, "Aplicativos instalados");
        assert!(ajustes("x").is_empty());
        for s in [r"C:\a\instala.EXE", r"C:\a\foto.png.scr", r"C:\a\x.bat.", r"C:\a\disco.iso", r"C:\a\x.jnlp"] { assert!(executa(s), "{s}"); }
        for s in [r"C:\a\foto.png", r"C:\pasta.exe\nota.txt", r"C:\a\Fotos", r"C:\a\conta.pdf", r"C:\a\texto.docx", r"C:\a\filme.mp4", r"C:\a\pacote.zip"] { assert!(!executa(s), "{s}"); }
        let l: Vec<_> = ["meu relatorio.docx", "relatorio.pdf", "foto.png", "preco relatorio final.xlsx"].iter().map(|n| AppInst { nome: n.to_string(), caminho: n.to_string(), busca: n.to_string() }).collect();
        assert_eq!(arquivos(&l, "relatorio", 9)[0].nome, "relatorio.pdf");
        assert_eq!(arquivos(&l, "final relatorio", 9).len(), 1);
    }
}
