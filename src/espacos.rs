//! Espaços: conjuntos de programas e páginas que abrem juntos, cada um no seu lugar, e a volta ao
//! ponto em que você parou depois de reiniciar o PC.
use super::*;
use correio::{Carta, enviar};
use sistema::{Janelas, Programa};
use windows::Win32::Security::*;
use windows::Win32::System::SystemInformation::{GetSystemTimeAsFileTime, GetTickCount64};

#[derive(Clone, PartialEq, Debug)]
pub struct Peca { pub abrir: String, pub chave: String, pub nome: String, pub lugar: Option<[i32; 4]>, pub max: bool }
impl Peca {
    pub fn pagina(&self) -> bool { self.abrir.starts_with("http://") || self.abrir.starts_with("https://") }
}
#[derive(Clone, PartialEq, Debug)]
pub struct Espaco { pub nome: String, pub sozinho: bool, pub pecas: Vec<Peca> }

/// Conjuntos prontos: usam o que estiver instalado.
pub const PRONTOS: [(&str, &str, &[&str]); 8] = [
    ("\u{E821}", "Trabalho", &["outlook", "teams", "slack", "word", "excel", "notion", "google agenda"]),
    ("\u{E7FC}", "Jogos", &["steam", "epic games", "xbox", "battle.net", "riot", "discord", "gog galaxy"]),
    ("\u{E943}", "Código", &["visual studio code", "cursor", "terminal", "github desktop", "android studio", "docker"]),
    ("\u{E790}", "Criar", &["photoshop", "figma", "canva", "blender", "obs studio", "davinci", "capcut", "gimp", "paint"]),
    ("\u{E7BE}", "Estudo", &["notion", "obsidian", "onenote", "anki", "word", "bloco de notas"]),
    ("\u{E8D6}", "Música", &["spotify", "youtube music", "deezer", "apple music", "fl studio"]),
    ("\u{E774}", "Web", &["brave", "google chrome", "firefox", "microsoft edge", "opera"]),
    ("\u{E708}", "Noite", &["netflix", "prime video", "spotify", "vlc", "stremio", "disney"]),
];

fn arquivo(nome: &str) -> Option<std::path::PathBuf> { crate::loja::dado(nome) }
fn limpo(s: &str) -> String { s.replace(['\t', '\n', '\r'], " ") }
fn escrever(v: &[Espaco]) -> String {
    let mut s = String::new();
    for e in v {
        s += &format!("#{}\t{}\n", limpo(&e.nome), e.sozinho as u8);
        for p in &e.pecas { s += &format!("{}\t{}\t{}\t{}\t{}\n", limpo(&p.nome), limpo(&p.abrir), limpo(&p.chave), p.lugar.map(|l| l.map(|x| x.to_string()).join(" ")).unwrap_or_default(), p.max as u8); }
    }
    s
}
pub fn nome_padrao(n: usize) -> String { f!("Espaço {n}", "Space {n}") }
/// O formato anterior: uma linha por janela, com o número do espaço, e "ontem" para a última sessão.
fn entender_antigo(s: &str) -> (Vec<Espaco>, Vec<Peca>) {
    let (mut v, mut ontem): (Vec<Espaco>, Vec<Peca>) = (vec![], vec![]);
    for l in s.lines() {
        let [n, abrir, chave, modo, r] = l.split('\t').collect::<Vec<_>>()[..] else { continue };
        let r: Vec<i32> = r.split(' ').filter_map(|x| x.parse().ok()).collect();
        let [a, b, c, d] = r[..] else { continue };
        let base = std::path::Path::new(abrir).file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let p = Peca { nome: base, abrir: abrir.into(), chave: chave.into(), lugar: Some([a, b, c - a, d - b]), max: modo == "3" };
        match n.parse::<usize>() {
            Ok(n @ 1..=9) => { while v.len() < n { v.push(Espaco { nome: nome_padrao(v.len() + 1), sozinho: false, pecas: vec![] }); } v[n - 1].pecas.push(p); }
            _ if n == "ontem" => ontem.push(p),
            _ => {}
        }
    }
    (v, ontem)
}
fn entender(s: &str) -> Vec<Espaco> {
    let mut v: Vec<Espaco> = vec![];
    for l in s.lines() {
        if let Some(c) = l.strip_prefix('#') { let (n, so) = c.split_once('\t').unwrap_or((c, "0")); v.push(Espaco { nome: n.into(), sozinho: so == "1", pecas: vec![] }); continue; }
        let p: Vec<&str> = l.split('\t').collect();
        if let ([nome, abrir, chave, lugar, max], Some(e)) = (p.as_slice(), v.last_mut()) {
            let n: Vec<i32> = lugar.split(' ').filter_map(|x| x.parse().ok()).collect();
            e.pecas.push(Peca { nome: nome.to_string(), abrir: abrir.to_string(), chave: chave.to_string(), lugar: n.try_into().ok(), max: *max == "1" });
        }
    }
    v
}
fn gravar(nome: &str, v: &[Espaco]) { if let Some(a) = arquivo(nome) { let n = a.with_extension("novo"); if std::fs::write(&n, escrever(v)).is_ok() { let _ = std::fs::rename(n, a); } } }
fn carregar(nome: &str) -> Vec<Espaco> { arquivo(nome).and_then(|a| std::fs::read_to_string(a).ok()).map(|t| entender(&t)).unwrap_or_default() }

pub struct Espacos { pub v: Vec<Espaco>, pub ontem: Option<Espaco>, pub sel: usize, sessao: String, gravada: Vec<Peca>, vez: u32, pub fim: bool, pub renomeando: bool, pub apagar: Option<Instant> }
impl Espacos {
    pub fn ler() -> Espacos {
        let sessao = sessao_atual();
        // O que estava aberto antes de reiniciar vira o "ontem", que só é trocado no próximo reinício.
        if let Some(e) = carregar("prisma-sessao.txt").pop() && !mesma_sessao(&e.nome, &sessao) && !e.pecas.is_empty() { gravar("prisma-ontem.txt", &[e]); if let Some(a) = arquivo("prisma-sessao.txt") { let _ = std::fs::remove_file(a); } }
        let mut ontem = carregar("prisma-ontem.txt").pop();
        let mut v = carregar("prisma-espacos.txt");
        if v.is_empty() && let Some(t) = arquivo("prisma-espacos.txt").and_then(|a| std::fs::read_to_string(a).ok()).filter(|t| t.starts_with("sessao\t")) {
            let (novos, o) = entender_antigo(&t);
            v = novos;
            if ontem.is_none() && !o.is_empty() { ontem = Some(Espaco { nome: "antes".into(), sozinho: false, pecas: o }); if let Some(e) = &ontem { gravar("prisma-ontem.txt", std::slice::from_ref(e)); } }
            if v.is_empty() { if let Some(a) = arquivo("prisma-espacos.txt") { let _ = std::fs::remove_file(a); } } else { gravar("prisma-espacos.txt", &v); }
        }
        Espacos { v, ontem, sel: 0, sessao, gravada: vec![], vez: 0, fim: false, renomeando: false, apagar: None }
    }
    /// Verdadeiro uma vez por reinício: quando ainda não se perguntou sobre o que ficou aberto.
    pub fn perguntar(&self, p: &mut pessoal::Pessoal) -> bool {
        let Some(o) = &self.ontem else { return false };
        if p.s("ontem_visto") == o.nome { return false; }
        p.por("ontem_visto", &o.nome);
        true
    }
    pub fn salvar(&self) { gravar("prisma-espacos.txt", &self.v); }
    /// O que há no espaço `n`; o zero é a última sessão.
    pub fn itens(&self, n: usize) -> &[Peca] { if n == 0 { self.ontem.as_ref() } else { self.v.get(n - 1) }.map_or(&[], |e| &e.pecas) }
    pub fn algum(&self) -> bool { (0..10).any(|n| !self.itens(n).is_empty()) }
}

/// Identifica esta entrada no Windows: muda ao reiniciar, desligar ou sair da conta.
fn sessao_atual() -> String {
    unsafe {
        let mut luid = 0u64;
        let mut tk = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut tk).is_ok() {
            let (mut s, mut n) = (TOKEN_STATISTICS::default(), 0);
            if GetTokenInformation(tk, TokenStatistics, Some(&mut s as *mut _ as _), size_of::<TOKEN_STATISTICS>() as u32, &mut n).is_ok() { luid = (s.AuthenticationId.HighPart as u32 as u64) << 32 | s.AuthenticationId.LowPart as u64; }
            let _ = CloseHandle(tk);
        }
        let f = GetSystemTimeAsFileTime();
        let minutos = (((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) / 10_000).saturating_sub(GetTickCount64()) / 60_000;
        format!("{luid} {minutos}")
    }
}
fn mesma_sessao(a: &str, b: &str) -> bool {
    let p = |s: &str| s.split_once(' ').and_then(|(l, m)| Some((l.parse::<u64>().ok()?, m.parse::<i64>().ok()?)));
    match (p(a), p(b)) { (Some(a), Some(b)) => a.0 == b.0 && (a.1 - b.1).abs() <= 10, _ => false }
}

/// Instaladores e o próprio Prisma não voltam.
fn volta(p: &Programa) -> bool {
    let e = p.exe.to_lowercase();
    let n = e.rsplit('\\').next().unwrap_or("").to_string();
    !e.is_empty() && !e.contains(r"\appdata\local\temp\") && !["prisma", "setup", "install", "unins", "update", "msiexec", "taskmgr", "consent", "credentialui"].iter().any(|x| n.contains(x))
}
pub fn fotografar(janelas: &[(HWND, Programa)]) -> Vec<Peca> {
    janelas.iter().filter(|(_, p)| volta(p)).take(24).map(|(h, p)| {
        let mut w = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        let mut r = RECT::default();
        let max = unsafe {
            let _ = GetWindowPlacement(*h, &mut w);
            let _ = GetWindowRect(*h, &mut r);
            IsZoomed(*h).as_bool() || (IsIconic(*h).as_bool() && w.flags.contains(WPF_RESTORETOMAXIMIZED))
        };
        // Encaixada na lateral, a posição "normal" não é a que você vê; vale a da tela.
        let r = if max || unsafe { IsIconic(*h).as_bool() } { w.rcNormalPosition } else { r };
        let base = std::path::Path::new(&p.exe).file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let mut l = base.chars();
        Peca {
            nome: l.next().map(|c| c.to_uppercase().collect::<String>() + l.as_str()).unwrap_or_default(),
            abrir: if p.pacote { format!(r"shell:AppsFolder\{}", p.chave) } else { p.exe.clone() },
            chave: p.chave.clone(), lugar: Some([r.left, r.top, r.right - r.left, r.bottom - r.top]), max,
        }
    }).collect()
}

fn por_no_lugar(h: HWND, p: &Peca) {
    let Some([x, y, w, a]) = p.lugar.filter(|l| l[2] > 60 && l[3] > 40) else { return };
    unsafe {
        // Um monitor que não está mais ligado: melhor deixar a janela onde o programa a abriu.
        let m = RECT { left: x, top: y, right: x + w, bottom: y + a };
        if windows::Win32::Graphics::Gdi::MonitorFromRect(&m, windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTONULL).is_invalid() { return; }
        if IsIconic(h).as_bool() || (IsZoomed(h).as_bool() && !p.max) { let _ = ShowWindowAsync(h, SW_RESTORE); std::thread::sleep(Duration::from_millis(120)); }
        if !IsZoomed(h).as_bool() { let _ = SetWindowPos(h, None, x, y, w, a, SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS); }
        if p.max { let _ = ShowWindowAsync(h, SW_SHOWMAXIMIZED); }
    }
}
/// Abre tudo, um programa por vez, e avisa no fim. Fica em outra linha de execução.
pub fn montar(e: Espaco, fim: String) {
    std::thread::spawn(move || {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        let mut j = Janelas::default();
        let mut usadas: Vec<isize> = vec![];
        if e.sozinho {
            for (h, p) in j.listar() { if !e.pecas.iter().any(|x| x.chave == p.chave) { unsafe { let _ = ShowWindowAsync(h, SW_MINIMIZE); } } }
        }
        let mut faltou = 0;
        // De trás para a frente: a última a abrir é a que estava em uso.
        for p in e.pecas.iter().rev() {
            if p.pagina() { sistema::abrir(&p.abrir); std::thread::sleep(Duration::from_millis(500)); continue; }
            let antes: Vec<isize> = j.listar().iter().map(|x| x.0.0 as isize).collect();
            let mut achar = |nova: bool| j.listar().into_iter().find(|(h, q)| {
                let k = h.0 as isize;
                !usadas.contains(&k) && if p.chave.is_empty() { nova && !antes.contains(&k) } else { q.chave == p.chave }
            });
            let mut achada = achar(false);
            if achada.is_none() {
                sistema::abrir(&p.abrir);
                let t = Instant::now();
                while achada.is_none() && t.elapsed() < Duration::from_secs(if p.chave.is_empty() { 8 } else { 15 }) { std::thread::sleep(Duration::from_millis(200)); achada = achar(true); }
            }
            let Some((h, q)) = achada else { faltou += 1; continue };
            usadas.push(h.0 as isize);
            if p.chave.is_empty() && !q.chave.is_empty() { enviar(Carta::Aprendi(p.abrir.clone(), q.chave)); }
            por_no_lugar(h, p);
            unsafe { if IsIconic(h).as_bool() { let _ = ShowWindowAsync(h, SW_RESTORE); } else { let _ = SetWindowPos(h, Some(HWND_TOP), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS); } }
            // Alguns programas se reposicionam sozinhos logo depois de abrir.
            std::thread::sleep(Duration::from_millis(350));
            por_no_lugar(h, p);
        }
        if let Some(h) = usadas.last() { sistema::frente(HWND(*h as *mut _)); }
        enviar(Carta::Recado("\u{E73E}", match faltou { 0 => fim, 1 => tr("1 programa não abriu").into(), n => f!("{n} programas não abriram", "{n} programs didn't open") }));
    });
}

impl App {
    /// Chamado a cada leitura das janelas; grava de tempos em tempos, e só se mudou.
    pub fn guardar_sessao(&mut self, abertas: &[(HWND, Programa)]) {
        self.esp.vez += 1;
        if self.esp.fim || self.cfg.op(Op::Retomar) == 0 || !self.esp.vez.is_multiple_of(40) { return; }
        let v = fotografar(abertas);
        // Tudo fechado não apaga: costuma ser o PC desligando.
        if v.is_empty() || v == self.esp.gravada { return; }
        gravar("prisma-sessao.txt", &[Espaco { nome: self.esp.sessao.clone(), sozinho: false, pecas: v.clone() }]);
        self.esp.gravada = v;
    }
    pub fn retomar_ontem(&mut self) {
        match self.esp.ontem.clone() {
            Some(e) => { self.recado("\u{E777}", &f!("Abrindo {} {}", "Opening {} {}", e.pecas.len(), if e.pecas.len() == 1 { tr("programa") } else { tr("programas") }), false); montar(e, tr("Tudo de volta").into()); }
            None => self.recado("\u{E777}", "Ainda não há uma sessão guardada", false),
        }
    }
    pub fn abrir_espaco(&mut self, i: usize) {
        self.fechar_lancador();
        self.fechar_painel();
        match self.esp.v.get(i).cloned() {
            Some(e) if !e.pecas.is_empty() => { self.recado("\u{E8A9}", &e.nome, false); let n = f!("{} pronto", "{} ready", e.nome); montar(e, n); }
            Some(_) => self.recado("\u{E8A9}", "Este espaço está vazio", false),
            None => self.recado("\u{E8A9}", &f!("O espaço {} ainda não existe", "Space {} doesn't exist yet", i + 1), false),
        }
    }
    /// Guarda o que está aberto no espaço `n`, de 1 a 9.
    pub fn guardar_espaco(&mut self, n: usize) {
        let pecas = fotografar(&self.enumera.listar());
        if pecas.is_empty() || !(1..=9).contains(&n) { return; }
        while self.esp.v.len() < n { let nome = nome_padrao(self.esp.v.len() + 1); self.esp.v.push(Espaco { nome, sozinho: false, pecas: vec![] }); }
        self.esp.v[n - 1].pecas = pecas;
        self.esp.salvar();
        self.ligar_teclado();
    }
    /// Esvazia sem mudar o número dos outros.
    pub fn esquecer_espaco(&mut self, n: usize) {
        if let Some(e) = n.checked_sub(1).and_then(|i| self.esp.v.get_mut(i)) { *e = Espaco { nome: nome_padrao(n), sozinho: false, pecas: vec![] }; }
        while self.esp.v.last().is_some_and(|e| e.pecas.is_empty()) { self.esp.v.pop(); }
        self.esp.salvar();
        self.ligar_teclado();
    }
    pub fn ligar_teclado(&self) { teclado::configurar(self.cfg.op(Op::AltTab) > 0, self.cfg.op(Op::TeclaWin) == 1, self.cfg.op(Op::Atalhos) == 1, self.cfg.op(Op::Pesquisa) == 0, self.esp.algum()); }
    fn itens_de(&self, nomes: &[&str]) -> Vec<Peca> {
        let l = self.apps.lista.lock().unwrap();
        let mut v: Vec<Peca> = vec![];
        for n in nomes {
            let n = &tr(n);
            if let Some(a) = l.iter().find(|a| a.busca == *n).or_else(|| l.iter().find(|a| a.busca.starts_with(n))) && !v.iter().any(|x| x.abrir == a.caminho) { v.push(Peca { nome: a.nome.clone(), abrir: a.caminho.clone(), chave: String::new(), lugar: None, max: false }); }
        }
        v.truncate(4);
        v
    }
    /// Endereço vira página; o resto é procurado entre os aplicativos.
    fn peca_do_texto(&self, s: &str) -> Option<Peca> {
        let s = s.trim();
        let host = s.trim_start_matches("https://").trim_start_matches("http://");
        let nome = host.split('/').next().unwrap_or("").trim_start_matches("www.").to_string();
        if !s.contains(' ') && nome.contains('.') && nome.len() > 3 && !nome.starts_with('.') && !nome.ends_with('.') && !nome.contains(['\\', ':', '"']) {
            return Some(Peca { nome, abrir: if s.starts_with("http") && s.contains("://") { s.into() } else { format!("https://{s}") }, chave: String::new(), lugar: None, max: false });
        }
        let q = simples(s);
        let l = self.apps.lista.lock().unwrap();
        l.iter().find(|a| a.busca.starts_with(&q)).or_else(|| l.iter().find(|a| a.busca.contains(&q))).map(|a| Peca { nome: a.nome.clone(), abrir: a.caminho.clone(), chave: String::new(), lugar: None, max: false })
    }
    pub fn aprender(&mut self, abrir: &str, chave: &str) {
        for p in self.esp.v.iter_mut().flat_map(|e| &mut e.pecas).filter(|p| p.abrir == abrir && p.chave.is_empty()) { p.chave = chave.into(); }
        self.esp.salvar();
    }

    pub fn fazer_espaco(&mut self, cmd: &str, n: i32) {
        let k = n.max(0) as usize;
        match cmd {
            "esp_abrir" => return self.abrir_espaco(k),
            "esp_ontem" => { self.fechar_lancador(); self.fechar_painel(); return self.retomar_ontem(); }
            "esp_ver" => { self.esp.sel = k; self.esp.renomeando = false; self.esp.apagar = None; self.lanc.busca.clear(); return; }
            "esp_novo" | "esp_aberto" | "esp_pronto" if self.esp.v.len() < 9 => {
                let (nome, pecas) = match cmd {
                    "esp_aberto" => (nome_padrao(self.esp.v.len() + 1), fotografar(&self.enumera.listar())),
                    "esp_pronto" => (tr(PRONTOS[k % 8].1).to_string(), self.itens_de(PRONTOS[k % 8].2)),
                    _ => (nome_padrao(self.esp.v.len() + 1), vec![]),
                };
                self.esp.v.push(Espaco { nome, sozinho: false, pecas });
                self.esp.sel = self.esp.v.len() - 1;
                self.esp.renomeando = cmd != "esp_pronto";
                self.lanc.busca.clear();
            }
            "esp_nome" => { self.esp.renomeando = !self.esp.renomeando; self.lanc.busca.clear(); return; }
            "esp_x" => {
                if self.esp.apagar.is_none_or(|t| t.elapsed() > Duration::from_secs(4)) { self.esp.apagar = Some(Instant::now()); return; }
                self.esp.apagar = None;
                // O último sai da lista; um do meio só esvazia, e os atalhos dos outros continuam iguais.
                let n = self.esp.sel + 1;
                self.esquecer_espaco(n);
                self.esp.sel = self.esp.sel.min(self.esp.v.len().saturating_sub(1));
            }
            _ => {
                let abertas = if cmd == "esp_refaz" { fotografar(&self.enumera.listar()) } else { vec![] };
                let Some(e) = self.esp.v.get_mut(self.esp.sel) else { return };
                match cmd {
                    "esp_so" => e.sozinho = !e.sozinho,
                    "esp_tira" if k < e.pecas.len() => { e.pecas.remove(k); }
                    // As páginas não estão entre as janelas: continuam.
                    "esp_refaz" => { let mut v = abertas; v.extend(e.pecas.iter().filter(|p| p.pagina()).cloned()); e.pecas = v; }
                    _ => return,
                }
            }
        }
        self.esp.salvar();
    }
    pub fn espaco_enter(&mut self) {
        let s = self.lanc.busca.trim().to_string();
        if s.is_empty() { self.esp.renomeando = false; return; }
        if self.esp.renomeando {
            if let Some(e) = self.esp.v.get_mut(self.esp.sel) { e.nome = s.chars().take(24).collect(); }
            self.esp.renomeando = false;
        } else {
            let Some(p) = self.peca_do_texto(&s) else { return self.recado("\u{E721}", "Nenhum aplicativo com esse nome", false) };
            if let Some(e) = self.esp.v.get_mut(self.esp.sel) { e.pecas.push(p); }
        }
        self.lanc.busca.clear();
        self.esp.salvar();
    }

    pub fn aba_espacos(&mut self, t: &Tela, c: R) {
        const NADA: Cor = cor(0, 0.0);
        const LEVE: Cor = cor(0xFFFFFF, 0.10);
        let n = self.esp.v.len();
        let mut y = c.y + 64.0;
        for i in 0..n {
            let r = R::new(c.x + 20.0, y, 190.0, 38.0);
            let sel = i == self.esp.sel;
            self.botao(3, r, 13.0, if sel { cor(0xFFFFFF, 0.13) } else { NADA }, LEVE, Acao::Faz("esp_ver", i as i32));
            t.caixa(R::new(r.x + 9.0, r.y + 8.0, 22.0, 22.0), 7.0, if sel { REALCE } else { cor(0xFFFFFF, 0.14) });
            t.texto(&(i + 1).to_string(), R::new(r.x + 9.0, r.y + 8.0, 22.0, 22.0), Fonte::Forte, 12.0, Lado::Centro, if sel { ESCURO } else { BRANCO });
            t.texto(&self.esp.v[i].nome.clone(), R::new(r.x + 42.0, r.y, r.w - 50.0, r.h), Fonte::Forte, 13.0, Lado::Esq, BRANCO);
            y += 41.0;
        }
        if n < 9 {
            let r = R::new(c.x + 20.0, y, 190.0, 38.0);
            let sel = self.esp.sel >= n;
            self.botao(3, r, 13.0, if sel { cor(0xFFFFFF, 0.13) } else { NADA }, LEVE, Acao::Faz("esp_ver", n as i32));
            t.icone("\u{E710}", R::new(r.x + 9.0, r.y, 22.0, r.h), 12.0, SUAVE);
            t.texto("Novo espaço", R::new(r.x + 42.0, r.y, r.w - 50.0, r.h), Fonte::Forte, 13.0, Lado::Esq, SUAVE);
        }
        // Sessão de ontem, sempre à mão.
        let yo = c.y + c.h - 62.0;
        let tem = self.esp.ontem.as_ref().map(|e| e.pecas.len());
        let r = R::new(c.x + 20.0, yo, 190.0, 44.0);
        self.botao(3, r, 14.0, CARTAO, LEVE, Acao::Faz("esp_ontem", 0));
        t.icone("\u{E777}", R::new(r.x + 8.0, r.y, 26.0, r.h), 14.0, REALCE);
        t.texto("Retomar a última sessão", R::new(r.x + 40.0, r.y + 6.0, r.w - 46.0, 17.0), Fonte::Forte, 11.5, Lado::Esq, BRANCO);
        t.texto(&tem.map_or(tr("aparece depois de reiniciar").into(), |k| format!("{k} {} · Win+Ctrl+Alt+0", if k == 1 { tr("programa") } else { tr("programas") })), R::new(r.x + 40.0, r.y + 22.0, r.w - 46.0, 16.0), Fonte::Normal, 10.5, Lado::Esq, SUAVE);

        let d = R::new(c.x + 226.0, c.y + 64.0, c.w - 246.0, c.h - 82.0);
        t.caixa(d, 18.0, CARTAO);
        let r = d.folga(-16.0);
        let botao = |a: &mut App, x: f32, y: f32, w: f32, nome: &str, forte: bool, acao: Acao| {
            let b = R::new(x, y, w, 34.0);
            a.botao(3, b, 17.0, if forte { REALCE } else { cor(0xFFFFFF, 0.12) }, LEVE, acao);
            t.texto(nome, b, Fonte::Forte, 12.5, Lado::Centro, if forte { ESCURO } else { BRANCO });
        };
        let Some(e) = self.esp.v.get(self.esp.sel).cloned() else {
            t.texto("Novo espaço", R::new(r.x, r.y, r.w, 26.0), Fonte::Forte, 17.0, Lado::Esq, BRANCO);
            t.texto("Programas e páginas que abrem juntos, cada um no seu lugar.", R::new(r.x, r.y + 26.0, r.w, 20.0), Fonte::Normal, 12.5, Lado::Esq, SUAVE);
            botao(self, r.x, r.y + 62.0, 200.0, "Guardar o que está aberto", true, Acao::Faz("esp_aberto", 0));
            botao(self, r.x + 208.0, r.y + 62.0, 130.0, "Começar vazio", false, Acao::Faz("esp_novo", 0));
            t.texto("Ou comece por um pronto, com o que você tem instalado:", R::new(r.x, r.y + 116.0, r.w, 20.0), Fonte::Normal, 12.5, Lado::Esq, SUAVE);
            let l = (r.w - 24.0) / 4.0;
            for (i, (g, nome, _)) in PRONTOS.into_iter().enumerate() {
                let q = R::new(r.x + (l + 8.0) * (i % 4) as f32, r.y + 146.0 + 92.0 * (i / 4) as f32, l, 84.0);
                let m = self.cor_h([210.0, 285.0, 185.0, 330.0, 45.0, 135.0, 225.0, 255.0][i]);
                let z = self.botao(3, q, 18.0, com_alfa(m, 0.18), LEVE, Acao::Faz("esp_pronto", i as i32));
                t.icone(g, R::new(q.x, q.y + 12.0, q.w, 32.0), 22.0 * z, m);
                t.texto(nome, R::new(q.x, q.y + 50.0, q.w, 20.0), Fonte::Forte, 12.5, Lado::Centro, BRANCO);
            }
            return;
        };
        let ren = self.esp.renomeando;
        t.texto(&e.nome, R::new(r.x, r.y, r.w - 200.0, 28.0), Fonte::Forte, 18.0, Lado::Esq, BRANCO);
        let ln = t.medir(&e.nome, Fonte::Forte, 18.0, r.w - 200.0).0;
        let b = R::new(r.x + ln + 6.0, r.y, 28.0, 28.0);
        let z = self.botao(3, b, 14.0, NADA, LEVE, Acao::Faz("esp_nome", 0));
        t.icone("\u{E70F}", b, 12.0 * z, if ren { REALCE } else { SUAVE });
        botao(self, r.x + r.w - 180.0, r.y - 2.0, 180.0, &f!("Abrir · Win+Ctrl+Alt+{}", "Open · Win+Ctrl+Alt+{}", self.esp.sel + 1), true, Acao::Faz("esp_abrir", self.esp.sel as i32));
        let cabem = 7;
        for (i, p) in e.pecas.iter().take(cabem).enumerate() {
            let q = R::new(r.x, r.y + 42.0 + 38.0 * i as f32, r.w, 34.0);
            t.caixa(q, 11.0, cor(0xFFFFFF, 0.06));
            let z = R::new(q.x + 9.0, q.y + 6.0, 22.0, 22.0);
            let chave = if p.chave.is_empty() { p.abrir.clone() } else { p.chave.clone() };
            if p.pagina() { t.icone("\u{E774}", z, 15.0, SUAVE); } else { match self.icone(&chave, &p.abrir) { Some(b) => t.icone_app(&b, z), None => t.icone("\u{ECAA}", z, 16.0, SUAVE) } }
            t.texto(&p.nome, R::new(q.x + 42.0, q.y, q.w - 190.0, q.h), Fonte::Forte, 12.5, Lado::Esq, BRANCO);
            let onde = if p.pagina() { "página" } else if p.max { "tela cheia" } else if p.lugar.is_some() { "lugar guardado" } else { "onde abrir" };
            t.texto(onde, R::new(q.x, q.y, q.w - 40.0, q.h), Fonte::Normal, 11.0, Lado::Dir, SUAVE);
            let x = R::new(q.x + q.w - 32.0, q.y + 3.0, 28.0, 28.0);
            let k = self.botao(3, x, 14.0, NADA, LEVE, Acao::Faz("esp_tira", i as i32));
            t.icone("\u{E711}", x, 10.0 * k, SUAVE);
        }
        if e.pecas.is_empty() { t.texto("Vazio. Escreva abaixo o nome de um aplicativo ou o endereço de um site.", R::new(r.x, r.y + 90.0, r.w, 24.0), Fonte::Normal, 12.5, Lado::Centro, SUAVE); }
        if e.pecas.len() > cabem { t.texto(&f!("e mais {}", "and {} more", e.pecas.len() - cabem), R::new(r.x + 4.0, r.y + 42.0 + 38.0 * cabem as f32 - 4.0, 200.0, 16.0), Fonte::Normal, 11.0, Lado::Esq, SUAVE); }
        let campo = R::new(r.x, r.y + r.h - 84.0, r.w, 36.0);
        t.caixa(campo, 12.0, if ren { com_alfa(REALCE, 0.18) } else { cor(0xFFFFFF, 0.09) });
        let q = self.lanc.busca.clone();
        let a = R::new(campo.x + 14.0, campo.y, campo.w - 28.0, campo.h);
        t.texto(if q.is_empty() { if ren { "Novo nome e Enter" } else { "Adicionar: nome do aplicativo ou endereço do site, e Enter" } } else { &q }, a, Fonte::Normal, 13.0, Lado::Esq, if q.is_empty() { SUAVE } else { BRANCO });
        let lq = if q.is_empty() { -3.0 } else { t.medir(&q, Fonte::Normal, 13.0, a.w).0 };
        t.caixa(R::new(a.x + lq + 1.0, a.y + 10.0, 1.5, 16.0), 0.0, REALCE);
        let yb = r.y + r.h - 36.0;
        botao(self, r.x, yb, 168.0, "Trocar pelo que está aberto", false, Acao::Faz("esp_refaz", 0));
        botao(self, r.x + 176.0, yb, 176.0, if e.sozinho { "Minimiza o resto: sim" } else { "Minimiza o resto: não" }, false, Acao::Faz("esp_so", 0));
        let conf = self.esp.apagar.is_some_and(|t| t.elapsed() < Duration::from_secs(4));
        let b = R::new(r.x + r.w - 90.0, yb, 90.0, 34.0);
        self.botao(3, b, 17.0, if conf { cor(0xE5484D, 0.9) } else { cor(0xFFFFFF, 0.12) }, LEVE, Acao::Faz("esp_x", 0));
        t.texto(if conf { "Excluir?" } else { "Excluir" }, b, Fonte::Forte, 12.5, Lado::Centro, BRANCO);
    }
}
use apps::simples;

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn ida_e_volta() {
        let v = vec![Espaco { nome: "Código".into(), sozinho: true, pecas: vec![
            Peca { abrir: r"C:\a\b.exe".into(), chave: r"c:\a\b.exe".into(), nome: "B".into(), lugar: Some([-8, 0, 700, 500]), max: true },
            Peca { abrir: "https://kick.com".into(), chave: String::new(), nome: "kick.com".into(), lugar: None, max: false }] },
            Espaco { nome: "Vazio".into(), sozinho: false, pecas: vec![] }];
        assert_eq!(entender(&escrever(&v)), v);
        let (a, o) = entender_antigo("sessao\tab-1\n2\tC:\\a b.exe\tc:\\a b.exe\t3\t0 -5 100 200\nruim\n2\tx\ty\tz\t1 2 3\nontem\tshell:x\tx\t1\t10 10 50 60\natual\tq\tq\t1\t0 0 1 1\n");
        assert_eq!((a.len(), a[0].pecas.len(), a[1].pecas[0].lugar, a[1].pecas[0].max), (2, 0, Some([0, -5, 100, 205]), true));
        assert_eq!((o.len(), o[0].lugar), (1, Some([10, 10, 40, 50])));
        assert!(mesma_sessao("5 100", "5 103") && !mesma_sessao("5 100", "6 100") && !mesma_sessao("5 100", "5 900"));
        assert!(mesma_sessao(&sessao_atual(), &sessao_atual()));
        let p = |e: &str| Programa { exe: e.into(), chave: "x".into(), pacote: false };
        assert!(volta(&p(r"C:\Windows\notepad.exe")) && !volta(&p(r"C:\Users\a\Downloads\BraveSetup.exe")) && !volta(&p("")));
    }
}
