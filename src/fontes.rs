//! De onde vêm os números dos widgets: o próprio Windows e alguns serviços públicos, sem cadastro.
//! Só é lido o que algum widget visível pediu, sempre fora da linha de execução do desenho.
use crate::baixando::{Baixa, Vigia};
use crate::idioma::ingles;
use crate::sistema;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::NetworkManagement::IpHelper::*;
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Networking::NetworkListManager::*;
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Performance::*;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::SystemInformation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::core::{HSTRING, PCWSTR, w};

/// O que cada widget precisa, em bits.
pub const NADA: u32 = 0;
pub const CPU: u32 = 1; // e a memória
pub const GPU: u32 = 2;
pub const REDE: u32 = 4;
pub const PROCS: u32 = 8;
pub const DISCOS: u32 = 16;
pub const PING: u32 = 32;
pub const LIGACAO: u32 = 64;
pub const LIXO: u32 = 128;
pub const BRILHO: u32 = 256;
pub const ARQUIVOS: u32 = 512;
pub const CLIMA: u32 = 1024;
pub const BAIXANDO: u32 = 2048;
pub const GASTO: u32 = 4096;

#[derive(Clone, Default, PartialEq)]
pub struct Pedido {
    pub bits: u32,
    pub lugar: Option<(f64, f64)>,
    /// Símbolos do Yahoo Finanças.
    pub cotas: Vec<String>,
    /// Editorias de `EDITORIAS`.
    pub noticias: Vec<usize>,
    /// Perfil do GitHub a acompanhar; vazio quando não há.
    pub github: String,
}
/// O que um perfil público do GitHub mostra a qualquer um.
#[derive(Clone, Default, PartialEq)]
pub struct Perfil { pub nome: String, pub seguidores: u64, pub repos: u64, pub estrelas: u64, pub achou: bool }

#[derive(Clone, Default)]
pub struct Dia { pub data: String, pub codigo: i32, pub max: f32, pub min: f32, pub nasce: u32, pub poe: u32, pub uv: f32 }
#[derive(Clone, Default)]
pub struct Hora { pub hora: u32, pub temp: f32, pub codigo: i32, pub chuva: f32, pub dia: bool }
#[derive(Clone, Default)]
pub struct Clima {
    pub temp: f32, pub sensacao: f32, pub umidade: f32, pub vento: f32, pub direcao: f32, pub codigo: i32, pub dia: bool,
    pub horas: Vec<Hora>, pub dias: Vec<Dia>, pub ar: Option<(f32, f32, f32)>, // índice, PM2,5 e PM10
}
#[derive(Clone, Default)]
pub struct Cota { pub preco: f64, pub antes: f64, pub serie: Vec<f32> }
impl Cota { pub fn variacao(&self) -> f64 { if self.antes > 0.0 { (self.preco / self.antes - 1.0) * 100.0 } else { 0.0 } } }

#[derive(Clone, Default)]
pub struct Leitura {
    pub cpu: f32, pub hist: Vec<f32>, pub ram: (u64, u64), pub gpu: Option<f32>, pub discos: Vec<(char, u64, u64)>, // livre e total
    pub rede: (f64, f64), pub hist_rede: Vec<f32>, pub ip: String, pub nome_rede: String, pub ping: Option<u32>,
    pub gasto: Vec<(String, f32)>, pub github: Option<Perfil>,
    pub procs: Vec<(String, u64)>, pub n_procs: usize, pub lixo: u64, pub brilho: Option<u8>,
    pub recentes: Vec<(String, PathBuf)>, pub baixados: Vec<(String, PathBuf)>,
    /// Downloads em andamento e o último que terminou, numerado.
    pub baixando: Vec<Baixa>, pub chegou: (u32, String),
    pub clima: Option<Clima>, pub cotas: HashMap<String, Cota>, pub noticias: HashMap<usize, Vec<(String, String)>>, pub falhou: bool,
}

pub struct Fontes { pub pedido: Arc<Mutex<Pedido>>, pub leitura: Arc<Mutex<Leitura>>, pub achada: Arc<Mutex<Option<Option<(String, f64, f64)>>>>, avisar: Arc<dyn Fn() + Send + Sync> }

impl Fontes {
    pub fn iniciar(avisar: impl Fn() + Send + Sync + 'static) -> Fontes {
        let f = Fontes { pedido: Default::default(), leitura: Default::default(), achada: Default::default(), avisar: Arc::new(avisar) };
        let (p, l, a) = (f.pedido.clone(), f.leitura.clone(), f.avisar.clone());
        std::thread::spawn(move || do_sistema(&p, &l, &*a));
        let (p, l, a) = (f.pedido.clone(), f.leitura.clone(), f.avisar.clone());
        std::thread::spawn(move || da_internet(&p, &l, &*a));
        f
    }
    /// Procura uma cidade pelo nome; o resultado aparece em `achada`.
    pub fn procurar_cidade(&self, nome: &str) {
        let (saida, avisar, nome) = (self.achada.clone(), self.avisar.clone(), nome.to_string());
        std::thread::spawn(move || { *saida.lock().unwrap() = Some(cidade(&nome)); avisar(); });
    }
}

// ---------- Windows ----------

fn do_sistema(pedido: &Mutex<Pedido>, saida: &Mutex<Leitura>, avisar: &dyn Fn()) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    }
    let (mut tempos, mut bytes, mut gpu) = (None, None, None);
    let mut gastos = Gastos::default();
    let mut antes = 0;
    let mut vigia = Vigia::default();
    for n in 0u32.. {
        let bits = pedido.lock().unwrap().bits;
        // Um widget recém-ligado é lido na hora; depois cada fonte tem o seu ritmo.
        let vez = |b: u32, cada: u32| bits & b != 0 && (n.is_multiple_of(cada) || antes & b == 0);
        let mut mudou = false;
        let mut por = |f: &mut dyn FnMut(&mut Leitura)| { f(&mut saida.lock().unwrap()); mudou = true; };
        if vez(CPU, 2) {
            let (c, m) = (uso_cpu(&mut tempos), memoria());
            por(&mut |l| { l.ram = m; if let Some(c) = c { l.cpu = c; l.hist.push(c); if l.hist.len() > 40 { l.hist.remove(0); } } });
        }
        if vez(REDE, 2) && let Some((d, u)) = velocidade(&mut bytes) {
            por(&mut |l| { l.rede = (d, u); l.hist_rede.push(d as f32); if l.hist_rede.len() > 40 { l.hist_rede.remove(0); } });
        }
        if vez(BAIXANDO, 4) {
            let v = vigia.ler(pasta_downloads());
            let velhos = saida.lock().unwrap().baixando.clone();
            if v != velhos {
                // Cancelado também some da pasta: só conta se um arquivo acabou de aparecer.
                let fim = if v.len() < velhos.len() { baixados().into_iter().next().filter(|x| recente(&x.1, 20)) } else { None };
                por(&mut |l| { l.baixando = v.clone(); if let Some(f) = &fim { l.chegou = (l.chegou.0 + 1, f.0.clone()); } });
            }
        } else if bits & BAIXANDO == 0 && antes & BAIXANDO != 0 { por(&mut |l| l.baixando.clear()); }
        if vez(GPU, 3) { let g = uso_gpu(&mut gpu); por(&mut |l| l.gpu = g); }
        if vez(PROCS, 6) { let p = processos(); por(&mut |l| (l.n_procs, l.procs) = p.clone()); }
        if vez(GASTO, 4) && let Some(g) = gastos.ler() { por(&mut |l| l.gasto = g.clone()); }
        if bits & GASTO == 0 { gastos = Gastos::default(); }
        if vez(DISCOS, 30) { let d = discos(); por(&mut |l| l.discos = d.clone()); }
        if vez(PING, 6) { let p = ping(); por(&mut |l| l.ping = p); }
        if vez(LIGACAO, 10) { let (i, r) = (ip_local(), nome_rede()); por(&mut |l| (l.ip, l.nome_rede) = (i.clone(), r.clone())); }
        if vez(LIXO, 10) { let x = lixeira(); por(&mut |l| l.lixo = x); }
        if vez(BRILHO, 4) { let b = brilho(); por(&mut |l| l.brilho = b); }
        if vez(ARQUIVOS, 8) { let (r, b) = (recentes(), baixados()); por(&mut |l| (l.recentes, l.baixados) = (r.clone(), b.clone())); }
        if bits & GPU == 0 && let Some((q, _)) = gpu.take() { unsafe { PdhCloseQuery(q); } }
        if bits & CPU == 0 { tempos = None; }
        if bits & REDE == 0 { bytes = None; }
        antes = bits;
        if mudou { avisar(); }
        std::thread::sleep(Duration::from_millis(1000));
    }
}

fn uso_cpu(antes: &mut Option<(u64, u64)>) -> Option<f32> {
    let v = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
    let (mut o, mut k, mut u) = Default::default();
    unsafe { GetSystemTimes(Some(&mut o), Some(&mut k), Some(&mut u)).ok()? };
    let agora = (v(o), v(k) + v(u)); // o tempo do núcleo já inclui o ocioso
    let (ocioso, total) = antes.replace(agora)?;
    let t = agora.1.saturating_sub(total).max(1) as f32;
    Some((1.0 - agora.0.saturating_sub(ocioso) as f32 / t).clamp(0.0, 1.0))
}
fn memoria() -> (u64, u64) {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    unsafe { let _ = GlobalMemoryStatusEx(&mut m); }
    (m.ullTotalPhys - m.ullAvailPhys, m.ullTotalPhys)
}
fn velocidade(antes: &mut Option<(u64, u64, Instant)>) -> Option<(f64, f64)> {
    let (mut d, mut u) = (0, 0);
    unsafe {
        let mut t: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut t) != NO_ERROR || t.is_null() { return None; }
        for i in std::slice::from_raw_parts((*t).Table.as_ptr(), (*t).NumEntries as usize) {
            // Só placas de verdade; os filtros do Windows repetem o mesmo tráfego.
            let marcas = i.InterfaceAndOperStatusFlags._bitfield;
            if marcas & 1 == 1 && marcas & 2 == 0 && i.OperStatus == IfOperStatusUp { d += i.InOctets; u += i.OutOctets; }
        }
        FreeMibTable(t as _);
    }
    let agora = Instant::now();
    let (d0, u0, t0) = antes.replace((d, u, agora))?;
    let s = (agora - t0).as_secs_f64().max(0.2);
    Some((d.saturating_sub(d0) as f64 / s, u.saturating_sub(u0) as f64 / s))
}
fn uso_gpu(q: &mut Option<(PDH_HQUERY, PDH_HCOUNTER)>) -> Option<f32> {
    unsafe {
        if q.is_none() {
            let (mut h, mut c) = (PDH_HQUERY::default(), PDH_HCOUNTER::default());
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut h) != 0 { return None; }
            if PdhAddEnglishCounterW(h, w!(r"\GPU Engine(*engtype_3D)\Utilization Percentage"), 0, &mut c) != 0 { PdhCloseQuery(h); return None; }
            PdhCollectQueryData(h);
            *q = Some((h, c));
            std::thread::sleep(Duration::from_millis(300));
        }
        let (h, c) = (*q)?;
        PdhCollectQueryData(h);
        let (mut tam, mut n) = (0, 0);
        PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut tam, &mut n, None);
        if tam == 0 { return None; }
        // u64 para o endereço ficar alinhado como a estrutura exige.
        let mut b = vec![0u64; tam as usize / 8 + 1];
        if PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut tam, &mut n, Some(b.as_mut_ptr() as _)) != 0 { return None; }
        let itens = std::slice::from_raw_parts(b.as_ptr() as *const PDH_FMT_COUNTERVALUE_ITEM_W, n as usize);
        Some((itens.iter().map(|i| i.FmtValue.Anonymous.doubleValue).sum::<f64>() as f32 / 100.0).clamp(0.0, 1.0))
    }
}
/// Quanto do processador cada programa usou desde a leitura anterior.
#[derive(Default)]
struct Gastos { antes: HashMap<u32, u64>, quando: Option<Instant> }
impl Gastos {
    fn ler(&mut self) -> Option<Vec<(String, f32)>> {
        let (mut agora, mut soma) = (HashMap::new(), HashMap::<String, u64>::new());
        unsafe {
            let s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
            let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut ok = Process32FirstW(s, &mut e).is_ok();
            while ok {
                // O 0 é o tempo ocioso.
                if e.th32ProcessID != 0 && let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, e.th32ProcessID) {
                    let (mut c, mut f, mut k, mut u) = Default::default();
                    if GetProcessTimes(p, &mut c, &mut f, &mut k, &mut u).is_ok() {
                        let v = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
                        let t = v(k) + v(u);
                        // Um número de processo pode ser reaproveitado: aí o tempo anda para trás.
                        if let Some(d) = self.antes.get(&e.th32ProcessID).and_then(|a| t.checked_sub(*a)).filter(|d| *d > 0) {
                            let fim = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(0);
                            *soma.entry(String::from_utf16_lossy(&e.szExeFile[..fim]).trim_end_matches(".exe").to_string()).or_default() += d;
                        }
                        agora.insert(e.th32ProcessID, t);
                    }
                    let _ = CloseHandle(p);
                }
                ok = Process32NextW(s, &mut e).is_ok();
            }
            let _ = CloseHandle(s);
        }
        self.antes = agora;
        let t = self.quando.replace(Instant::now())?.elapsed().as_secs_f32().max(0.2);
        let nucleos = std::thread::available_parallelism().map_or(1, |n| n.get()) as f32;
        let mut v: Vec<_> = soma.into_iter().map(|(n, d)| (n, (d as f32 / 1e7 / t / nucleos).min(1.0))).collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v.truncate(8);
        Some(v)
    }
}
fn processos() -> (usize, Vec<(String, u64)>) {
    let mut soma: HashMap<String, u64> = HashMap::new();
    let mut n = 0;
    unsafe {
        let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return (0, vec![]) };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut ok = Process32FirstW(s, &mut e).is_ok();
        while ok {
            n += 1;
            if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, e.th32ProcessID) {
                let mut m = PROCESS_MEMORY_COUNTERS::default();
                if K32GetProcessMemoryInfo(p, &mut m, size_of::<PROCESS_MEMORY_COUNTERS>() as u32).as_bool() {
                    let fim = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(0);
                    let nome = String::from_utf16_lossy(&e.szExeFile[..fim]);
                    *soma.entry(nome.trim_end_matches(".exe").to_string()).or_default() += m.WorkingSetSize as u64;
                }
                let _ = CloseHandle(p);
            }
            ok = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s);
    }
    let mut v: Vec<_> = soma.into_iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    v.truncate(8);
    (n, v)
}
fn discos() -> Vec<(char, u64, u64)> {
    let mapa = unsafe { GetLogicalDrives() };
    (0..26).filter(|i| mapa >> i & 1 == 1).filter_map(|i| {
        let letra = (b'A' + i) as char;
        let raiz = HSTRING::from(format!(r"{letra}:\"));
        let (mut livre, mut total) = (0, 0);
        unsafe {
            if GetDriveTypeW(&raiz) != 3 { return None; }
            GetDiskFreeSpaceExW(&raiz, Some(&mut livre), Some(&mut total), None).ok()?;
        }
        Some((letra, livre, total))
    }).collect()
}
fn ping() -> Option<u32> {
    unsafe {
        let h = IcmpCreateFile().ok()?;
        let mut r = [0u32; 32]; // endereço, situação, tempo...
        let n = IcmpSendEcho(h, u32::from_ne_bytes([1, 1, 1, 1]), b"prisma".as_ptr() as _, 6, None, r.as_mut_ptr() as _, 128, 1500);
        let _ = IcmpCloseHandle(h);
        (n > 0 && r[1] == 0).then_some(r[2])
    }
}
/// O endereço usado para sair à internet. Nada é enviado: ligar um socket UDP só escolhe a rota.
fn ip_local() -> String {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").and_then(|s| { s.connect("1.1.1.1:80")?; s.local_addr() });
    s.map(|a| a.ip().to_string()).unwrap_or_default()
}
fn nome_rede() -> String {
    unsafe {
        let r = || -> windows::core::Result<String> {
            let g: INetworkListManager = CoCreateInstance(&NetworkListManager, None, CLSCTX_ALL)?;
            let mut um = [None];
            g.GetNetworks(NLM_ENUM_NETWORK_CONNECTED)?.Next(&mut um, None)?;
            Ok(String::from_utf16_lossy(&um[0].take().ok_or_else(windows::core::Error::empty)?.GetName()?))
        };
        r().unwrap_or_default()
    }
}
fn lixeira() -> u64 {
    let mut i = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    unsafe { let _ = SHQueryRecycleBinW(PCWSTR::null(), &mut i); }
    i.i64NumItems.max(0) as u64
}

/// Brilho da tela do notebook. Monitores externos não respondem a isto.
fn com_a_tela<T>(f: impl FnOnce(HANDLE) -> Option<T>) -> Option<T> {
    unsafe {
        let h = CreateFileW(w!(r"\\.\LCD"), GENERIC_READ.0 | GENERIC_WRITE.0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, Default::default(), None).ok()?;
        let r = f(h);
        let _ = CloseHandle(h);
        r
    }
}
pub fn brilho() -> Option<u8> {
    com_a_tela(|h| {
        let (mut b, mut n) = ([0u8; 3], 0); // política, na tomada, na bateria
        unsafe { DeviceIoControl(h, 0x23_0498, None, 0, Some(b.as_mut_ptr() as _), 3, Some(&mut n), None).ok()? };
        Some(if sistema::bateria().is_none_or(|b| b.1) { b[1] } else { b[2] })
    })
}
pub fn mudar_brilho(v: u8) {
    com_a_tela(|h| { let b = [3u8, v, v]; unsafe { DeviceIoControl(h, 0x23_049C, Some(b.as_ptr() as _), 3, None, 0, None, None).ok() } });
}

fn mais_novos(pasta: PathBuf, serve: impl Fn(&std::path::Path) -> bool) -> Vec<(String, PathBuf)> {
    let mut v: Vec<_> = std::fs::read_dir(pasta).into_iter().flatten().flatten().filter_map(|e| {
        let p = e.path();
        let m = e.metadata().ok()?;
        (m.is_file() && serve(&p)).then_some((m.modified().ok()?, p))
    }).collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.0));
    v.into_iter().take(8).map(|(_, p)| (p.file_name().unwrap_or_default().to_string_lossy().trim_end_matches(".lnk").to_string(), p)).collect()
}
fn extensao(p: &std::path::Path) -> String { p.extension().unwrap_or_default().to_string_lossy().to_lowercase() }
fn recentes() -> Vec<(String, PathBuf)> {
    // Só arquivos: o nome do atalho de um arquivo traz a extensão dele.
    mais_novos(PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join(r"Microsoft\Windows\Recent"),
        |p| extensao(p) == "lnk" && p.file_stem().is_some_and(|n| (2..=5).contains(&extensao(std::path::Path::new(n)).len())))
}
/// O programa que abre este tipo de arquivo: o caminho dele ou, nos da Store, a identificação.
fn quem_abre(ext: &str) -> Vec<String> {
    use windows::Win32::UI::Shell::*;
    let ext = HSTRING::from(format!(".{ext}"));
    [ASSOCSTR_EXECUTABLE, ASSOCSTR_APPID].into_iter().filter_map(|q| {
        let mut b = [0u16; 512];
        let mut n = b.len() as u32;
        unsafe { AssocQueryStringW(ASSOCF_INIT_IGNOREUNKNOWN, q, &ext, w!("open"), Some(windows::core::PWSTR(b.as_mut_ptr())), &mut n) }.is_ok().then(|| String::from_utf16_lossy(&b[..(n as usize).saturating_sub(1)]).to_lowercase())
    }).collect()
}
/// Os últimos arquivos que você abriu e que este programa abre: nome e atalho.
pub fn recentes_do(chave: &str) -> Vec<(String, String)> { recentes_em(PathBuf::from(std::env::var("APPDATA").unwrap_or_default()).join(r"Microsoft\Windows\Recent"), chave) }
fn recentes_em(pasta: PathBuf, chave: &str) -> Vec<(String, String)> {
    let chave = chave.to_lowercase();
    let mut v: Vec<_> = std::fs::read_dir(pasta).into_iter().flatten().flatten().filter_map(|e| { let p = e.path(); (extensao(&p) == "lnk").then_some((e.metadata().ok()?.modified().ok()?, p)) }).collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut tipos: HashMap<String, bool> = HashMap::new();
    v.into_iter().take(80).filter_map(|(_, p)| {
        let nome = p.file_stem()?.to_string_lossy().into_owned();
        let ext = extensao(std::path::Path::new(&nome));
        if !(2..=5).contains(&ext.len()) { return None; }
        let dele = *tipos.entry(ext.clone()).or_insert_with(|| quem_abre(&ext).contains(&chave));
        dele.then(|| (nome, p.to_string_lossy().into_owned()))
    }).take(5).collect()
}
pub fn pasta_downloads() -> Option<PathBuf> {
    unsafe { SHGetKnownFolderPath(&FOLDERID_Downloads, KF_FLAG_DEFAULT, None).map(|p| { let s = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as _)); s.into() }).ok() }
}
fn recente(p: &std::path::Path, segundos: u64) -> bool { std::fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|d| d.as_secs() < segundos)) }
fn baixados() -> Vec<(String, PathBuf)> {
    pasta_downloads().map(|p| mais_novos(p, |p| !matches!(extensao(p).as_str(), "ini" | "tmp" | "crdownload" | "part" | "opdownload"))).unwrap_or_default()
}

// ---------- Internet ----------

pub const EDITORIAS: [(&str, &str); 7] = [("Notícias", "https://g1.globo.com/rss/g1"), ("Mundo", "https://g1.globo.com/rss/g1/mundo"), ("Economia", "https://g1.globo.com/rss/g1/economia"),
    ("Tecnologia", "https://g1.globo.com/rss/g1/tecnologia"), ("Esporte", "https://ge.globo.com/rss/ge"), ("Saúde", "https://g1.globo.com/rss/g1/saude"), ("Cultura", "https://g1.globo.com/rss/g1/pop-arte")];

fn da_internet(pedido: &Mutex<Pedido>, saida: &Mutex<Leitura>, avisar: &dyn Fn()) {
    unsafe { let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL); }
    let mut proxima: HashMap<String, Instant> = HashMap::new();
    loop {
        let p = pedido.lock().unwrap().clone();
        let mut fazer = |chave: String, minutos: u64, f: &mut dyn FnMut() -> Option<()>| {
            if proxima.get(&chave).is_some_and(|t| Instant::now() < *t) { return; }
            let ok = f().is_some();
            saida.lock().unwrap().falhou = !ok;
            // Se falhou, tenta de novo em um minuto.
            proxima.insert(chave, Instant::now() + Duration::from_secs(60 * if ok { minutos } else { 1 }));
            avisar();
        };
        if p.bits & CLIMA != 0 && let Some((la, lo)) = p.lugar {
            fazer(format!("clima{la}{lo}"), 20, &mut || { let c = clima(la, lo)?; saida.lock().unwrap().clima = Some(c); Some(()) });
        }
        for s in &p.cotas { fazer(format!("cota{s}"), 3, &mut || { let c = cota(s)?; saida.lock().unwrap().cotas.insert(s.clone(), c); Some(()) }); }
        for n in &p.noticias { fazer(format!("noticia{n}"), 15, &mut || { let v = noticias(EDITORIAS[*n].1)?; saida.lock().unwrap().noticias.insert(*n, v); Some(()) }); }
        if !p.github.is_empty() {
            fazer(format!("github{}", p.github), 30, &mut || {
                let g = perfil(&p.github);
                // Nome errado não é falha da internet: diz que não achou e espera.
                let ok = g.is_some();
                saida.lock().unwrap().github = Some(g.unwrap_or(Perfil { nome: p.github.clone(), ..Default::default() }));
                ok.then_some(())
            });
        }
        std::thread::sleep(Duration::from_millis(1000));
    }
}
/// Dados públicos do perfil; as estrelas são as dos 100 repositórios mais recentes.
fn perfil(nome: &str) -> Option<Perfil> {
    let j = json(&format!("https://api.github.com/users/{}", codificar(nome)))?;
    let n = |k: &str| j.em(k).num().map(|n| n as u64);
    let (seguidores, repos) = (n("followers")?, n("public_repos")?);
    let l = if repos > 0 { json(&format!("https://api.github.com/users/{}/repos?per_page=100&sort=updated", codificar(nome)))? } else { J::Lista(vec![]) };
    Some(Perfil { nome: nome.into(), seguidores, repos, estrelas: l.lista().iter().filter_map(|r| r.em("stargazers_count").num()).sum::<f64>() as u64, achou: true })
}

/// Baixa um endereço https inteiro, até 4 MB.
pub fn baixar(url: &str) -> Option<Vec<u8>> { baixar_ate(url, 4 << 20) }
fn baixar_ate(url: &str, maximo: usize) -> Option<Vec<u8>> { baixar_vendo(url, maximo, &|_| {}) }
/// `andou` recebe quantos bytes já chegaram.
pub fn baixar_vendo(url: &str, maximo: usize, andou: &dyn Fn(usize)) -> Option<Vec<u8>> {
    let (host, resto) = url.strip_prefix("https://")?.split_once('/')?;
    let caminho = HSTRING::from(format!("/{resto}"));
    unsafe {
        let s = WinHttpOpen(w!("Mozilla/5.0 Prisma"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0);
        if s.is_null() { return None; }
        let _ = WinHttpSetTimeouts(s, 6000, 6000, 6000, 8000);
        // Só gzip: com deflate o Windows não consegue ler a resposta do Open-Meteo.
        let _ = WinHttpSetOption(Some(s), WINHTTP_OPTION_DECOMPRESSION, Some(&1u32.to_ne_bytes()));
        let c = WinHttpConnect(s, &HSTRING::from(host), 443, 0);
        let r = if c.is_null() { c } else { WinHttpOpenRequest(c, w!("GET"), &caminho, PCWSTR::null(), PCWSTR::null(), std::ptr::null(), WINHTTP_FLAG_SECURE) };
        let mut b = None;
        if !r.is_null() && WinHttpSendRequest(r, None, None, 0, 0, 0).is_ok() && WinHttpReceiveResponse(r, std::ptr::null_mut()).is_ok() {
            let (mut cod, mut n) = (0u32, 4u32);
            let _ = WinHttpQueryHeaders(r, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut cod as *mut _ as _), &mut n, std::ptr::null_mut());
            if cod == 200 {
                let (mut v, mut p) = (vec![], [0u8; 16384]);
                loop {
                    let mut n = 0;
                    if WinHttpReadData(r, p.as_mut_ptr() as _, p.len() as u32, &mut n).is_err() { v.clear(); break; }
                    if n == 0 || v.len() > maximo { break; }
                    v.extend_from_slice(&p[..n as usize]);
                    andou(v.len());
                }
                if !v.is_empty() { b = Some(v); }
            }
        }
        for h in [r, c, s] { if !h.is_null() { let _ = WinHttpCloseHandle(h); } }
        b
    }
}
/// Letra com os tempos de cada linha. Tenta o par exato e depois a busca.
pub fn letra(titulo: &str, artista: &str, dur: f64) -> Option<String> {
    let q = format!("track_name={}&artist_name={}", codificar(titulo), codificar(artista));
    if let Some(s) = json(&format!("https://lrclib.net/api/get?{q}&duration={}", dur.round() as i64)).and_then(|j| j.em("syncedLyrics").txt()) { return Some(s); }
    let j = json(&format!("https://lrclib.net/api/search?{q}"))?;
    // Outra versão da mesma música teria os tempos trocados: só vale com quase a mesma duração.
    j.lista().iter().filter(|x| x.em("duration").num().is_some_and(|d| (d - dur).abs() < 4.0)).find_map(|x| x.em("syncedLyrics").txt())
}
pub fn json(url: &str) -> Option<J> { ler_json(&baixar(url)?) }
pub fn pagina(url: &str) -> Option<String> { String::from_utf8(baixar(url)?).ok() }
/// Para onde o endereço manda, sem ir até lá.
pub fn destino(url: &str) -> Option<String> {
    let (host, resto) = url.strip_prefix("https://")?.split_once('/')?;
    let caminho = HSTRING::from(format!("/{resto}"));
    unsafe {
        let s = WinHttpOpen(w!("Mozilla/5.0 Prisma"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0);
        if s.is_null() { return None; }
        let _ = WinHttpSetTimeouts(s, 6000, 6000, 6000, 8000);
        let c = WinHttpConnect(s, &HSTRING::from(host), 443, 0);
        let r = if c.is_null() { c } else { WinHttpOpenRequest(c, w!("GET"), &caminho, PCWSTR::null(), PCWSTR::null(), std::ptr::null(), WINHTTP_FLAG_SECURE) };
        let mut b = None;
        if !r.is_null() && WinHttpSetOption(Some(r), WINHTTP_OPTION_DISABLE_FEATURE, Some(&WINHTTP_DISABLE_REDIRECTS.to_ne_bytes())).is_ok()
            && WinHttpSendRequest(r, None, None, 0, 0, 0).is_ok() && WinHttpReceiveResponse(r, std::ptr::null_mut()).is_ok() {
            let mut t = [0u16; 512];
            let mut n = size_of_val(&t) as u32;
            if WinHttpQueryHeaders(r, WINHTTP_QUERY_LOCATION, PCWSTR::null(), Some(t.as_mut_ptr() as _), &mut n, std::ptr::null_mut()).is_ok() { b = Some(String::from_utf16_lossy(&t[..n as usize / 2])); }
        }
        for h in [r, c, s] { if !h.is_null() { let _ = WinHttpCloseHandle(h); } }
        b
    }
}
pub fn ler_json(b: &[u8]) -> Option<J> { Leitor { b, i: 0 }.valor(0) }
/// O texto inteiro é um JSON, sem nada sobrando no fim.
pub fn e_json(s: &str) -> bool { let mut l = Leitor { b: s.as_bytes(), i: 0 }; l.valor(0).is_some() && l.ve().is_none() }

/// Texto seguro para entrar em um endereço.
pub fn codificar(s: &str) -> String { s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }

fn cidade(nome: &str) -> Option<(String, f64, f64)> {
    let j = json(&format!("https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language={}&format=json", codificar(nome.trim()), if ingles() { "en" } else { "pt" }))?;
    let c = j.em("results").item(0);
    Some((c.em("name").txt()?, c.em("latitude").num()?, c.em("longitude").num()?))
}

/// "2026-12-27T07:53" em minutos do dia.
fn minutos(s: &str) -> u32 { s.get(11..16).and_then(|h| Some(h[..2].parse::<u32>().ok()? * 60 + h[3..].parse::<u32>().ok()?)).unwrap_or(0) }

fn clima(la: f64, lo: f64) -> Option<Clima> {
    let j = json(&format!("https://api.open-meteo.com/v1/forecast?latitude={la:.3}&longitude={lo:.3}&current=temperature_2m,apparent_temperature,relative_humidity_2m,is_day,weather_code,wind_speed_10m,wind_direction_10m&hourly=temperature_2m,weather_code,precipitation_probability,is_day&daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset,uv_index_max&timezone=auto&forecast_days=6&forecast_hours=12"))?;
    let (a, h, d) = (j.em("current"), j.em("hourly"), j.em("daily"));
    let f = |x: &J| x.num().unwrap_or(0.0) as f32;
    let mut c = Clima { temp: a.em("temperature_2m").num()? as f32, sensacao: f(a.em("apparent_temperature")), umidade: f(a.em("relative_humidity_2m")), vento: f(a.em("wind_speed_10m")),
        direcao: f(a.em("wind_direction_10m")), codigo: f(a.em("weather_code")) as i32, dia: f(a.em("is_day")) > 0.0, ..Default::default() };
    c.horas = (0..h.em("time").lista().len()).map(|i| Hora { hora: minutos(&h.em("time").item(i).txt().unwrap_or_default()) / 60, temp: f(h.em("temperature_2m").item(i)),
        codigo: f(h.em("weather_code").item(i)) as i32, chuva: f(h.em("precipitation_probability").item(i)), dia: f(h.em("is_day").item(i)) > 0.0 }).collect();
    c.dias = (0..d.em("time").lista().len()).map(|i| Dia { data: d.em("time").item(i).txt().unwrap_or_default(), codigo: f(d.em("weather_code").item(i)) as i32, max: f(d.em("temperature_2m_max").item(i)),
        min: f(d.em("temperature_2m_min").item(i)), nasce: minutos(&d.em("sunrise").item(i).txt().unwrap_or_default()), poe: minutos(&d.em("sunset").item(i).txt().unwrap_or_default()), uv: f(d.em("uv_index_max").item(i)) }).collect();
    c.ar = json(&format!("https://air-quality-api.open-meteo.com/v1/air-quality?latitude={la:.3}&longitude={lo:.3}&current=european_aqi,pm2_5,pm10"))
        .and_then(|j| { let a = j.em("current"); Some((a.em("european_aqi").num()? as f32, f(a.em("pm2_5")), f(a.em("pm10")))) });
    Some(c)
}

fn cota(simbolo: &str) -> Option<Cota> {
    let j = json(&format!("https://query1.finance.yahoo.com/v8/finance/chart/{}?range=1d&interval=15m", codificar(simbolo)))?;
    let r = j.em("chart").em("result").item(0);
    let m = r.em("meta");
    let preco = m.em("regularMarketPrice").num()?;
    let serie = r.em("indicators").em("quote").item(0).em("close").lista().iter().filter_map(|x| x.num()).map(|x| x as f32).collect();
    Some(Cota { preco, antes: m.em("chartPreviousClose").num().or(m.em("previousClose").num()).unwrap_or(preco), serie })
}

fn noticias(url: &str) -> Option<Vec<(String, String)>> {
    let s = String::from_utf8_lossy(&baixar(url)?).into_owned();
    let campo = |t: &str, nome: &str| {
        let (a, f) = (format!("<{nome}>"), format!("</{nome}>"));
        let i = t.find(&a)? + a.len();
        let x = t[i..i + t[i..].find(&f)?].trim();
        Some(sem_codigos(x.strip_prefix("<![CDATA[").and_then(|x| x.strip_suffix("]]>")).unwrap_or(x).trim()))
    };
    // Só links https entram: é o que o clique abre.
    let v: Vec<_> = s.split("<item>").skip(1).filter_map(|i| Some((campo(i, "title")?, campo(i, "link").filter(|l| l.starts_with("https://"))?))).take(12).collect();
    (!v.is_empty()).then_some(v)
}
fn sem_codigos(s: &str) -> String {
    [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&#34;", "\""), ("&apos;", "'"), ("&#39;", "'"), ("&#8217;", "’"), ("&nbsp;", " "), ("&amp;", "&")].iter().fold(s.to_string(), |s, (a, b)| s.replace(a, b))
}

// ---------- JSON ----------

pub enum J { Nulo, Num(f64), Txt(String), Lista(Vec<J>), Obj(Vec<(String, J)>) }
static NULO: J = J::Nulo;
impl J {
    pub fn em(&self, k: &str) -> &J { if let J::Obj(v) = self { v.iter().find(|x| x.0 == k).map_or(&NULO, |x| &x.1) } else { &NULO } }
    pub fn item(&self, i: usize) -> &J { self.lista().get(i).unwrap_or(&NULO) }
    pub fn lista(&self) -> &[J] { if let J::Lista(v) = self { v } else { &[] } }
    pub fn num(&self) -> Option<f64> { if let J::Num(n) = self { Some(*n) } else { None } }
    pub fn txt(&self) -> Option<String> { if let J::Txt(s) = self { Some(s.clone()) } else { None } }
}
struct Leitor<'a> { b: &'a [u8], i: usize }
impl Leitor<'_> {
    fn ve(&mut self) -> Option<u8> { while self.b.get(self.i).is_some_and(|c| c.is_ascii_whitespace()) { self.i += 1; } self.b.get(self.i).copied() }
    fn come(&mut self, c: u8) -> Option<()> { if self.ve()? == c { self.i += 1; Some(()) } else { None } }
    fn valor(&mut self, fundo: u8) -> Option<J> {
        if fundo > 40 { return None; }
        match self.ve()? {
            b'{' => {
                self.i += 1;
                let mut v = vec![];
                if self.ve()? == b'}' { self.i += 1; return Some(J::Obj(v)); }
                loop {
                    let k = self.texto()?;
                    self.come(b':')?;
                    v.push((k, self.valor(fundo + 1)?));
                    if self.ve()? == b',' { self.i += 1; } else { self.come(b'}')?; return Some(J::Obj(v)); }
                }
            }
            b'[' => {
                self.i += 1;
                let mut v = vec![];
                if self.ve()? == b']' { self.i += 1; return Some(J::Lista(v)); }
                loop {
                    v.push(self.valor(fundo + 1)?);
                    if self.ve()? == b',' { self.i += 1; } else { self.come(b']')?; return Some(J::Lista(v)); }
                }
            }
            b'"' => self.texto().map(J::Txt),
            _ => {
                let de = self.i;
                while self.b.get(self.i).is_some_and(|c| c.is_ascii_alphanumeric() || b"+-.".contains(c)) { self.i += 1; }
                match std::str::from_utf8(&self.b[de..self.i]).ok()? { "" => None, "null" | "true" | "false" => Some(J::Nulo), n => n.parse().ok().map(J::Num) }
            }
        }
    }
    fn texto(&mut self) -> Option<String> {
        self.come(b'"')?;
        let mut v = vec![];
        loop {
            let c = *self.b.get(self.i)?;
            self.i += 1;
            match c {
                b'"' => return Some(String::from_utf8_lossy(&v).into_owned()),
                b'\\' => {
                    let e = *self.b.get(self.i)?;
                    self.i += 1;
                    match e {
                        b'n' => v.push(b'\n'), b't' => v.push(b'\t'), b'r' | b'b' | b'f' => {}
                        b'u' => {
                            let n = u32::from_str_radix(std::str::from_utf8(self.b.get(self.i..self.i + 4)?).ok()?, 16).ok()?;
                            self.i += 4;
                            v.extend(char::from_u32(n).unwrap_or(' ').to_string().bytes());
                        }
                        e => v.push(e),
                    }
                }
                c => v.push(c),
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    /// Precisa de internet: cargo test -- --nocapture
    #[test]
    fn recentes_por_programa() {
        let pasta = std::env::temp_dir().join("prisma-teste-recentes");
        std::fs::create_dir_all(&pasta).unwrap();
        for n in ["a.txt", "b.txt", "c.png", "pasta", "d.txt", "e.txt", "f.txt", "g.txt"] { std::fs::write(pasta.join(format!("{n}.lnk")), "x").unwrap(); }
        let dono = quem_abre("txt").first().cloned().unwrap();
        let v = recentes_em(pasta.clone(), &dono.to_uppercase());
        assert!(v.len() == 5 && v.iter().all(|x| x.0.ends_with(".txt") && x.1.ends_with(".txt.lnk")), "{v:?}");
        assert!(recentes_em(pasta.clone(), "c:\\nada.exe").is_empty());
        let _ = std::fs::remove_dir_all(pasta);
    }
    #[test]
    fn fontes_respondem() {
        let mut v: Vec<(String, std::thread::JoinHandle<String>)> = vec![];
        v.push(("cidade".into(), std::thread::spawn(|| format!("{:?}", cidade("São Paulo")))));
        v.push(("tempo".into(), std::thread::spawn(|| { let b = baixar("https://api.open-meteo.com/v1/forecast?latitude=-23.548&longitude=-46.636&current=temperature_2m"); format!("{:?}", b.map(|b| String::from_utf8_lossy(&b).into_owned())) })));
        v.push(("clima".into(), std::thread::spawn(|| clima(-23.5475, -46.6361).map_or("FALHOU".into(), |c| format!("{}° horas {} dias {} ar {:?}", c.temp, c.horas.len(), c.dias.len(), c.ar)))));
        for (nome, url) in EDITORIAS { v.push((nome.into(), std::thread::spawn(move || noticias(url).map_or("FALHOU".into(), |n| format!("{} itens, {}", n.len(), n[0].0))))); }
        let r: Vec<_> = v.into_iter().map(|(n, t)| (n, t.join().unwrap())).collect();
        for (n, s) in &r { println!("{n}: {s}"); }
        assert!(r.iter().all(|x| x.1 != "FALHOU" && x.1 != "None"));
    }
}
