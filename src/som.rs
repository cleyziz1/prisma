//! Microfones, saídas de som e detecção de chamada (algum app usando o microfone).
//! Só lê o medidor que o Windows já mantém; nunca abre nem grava o microfone.
use crate::sistema;
use std::ffi::c_void;
use std::time::Instant;
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::Endpoints::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::StructuredStorage::*;
use windows::Win32::System::Com::*;
use windows::core::{GUID, HRESULT, HSTRING, IUnknown, Interface, PCWSTR, PWSTR, Result};

#[derive(Clone, PartialEq, Debug)]
pub struct Dispositivo { pub id: String, pub nome: String, pub padrao: bool }

#[derive(Clone, Debug)]
pub struct Chamada { pub nome: String, pub chave: String, pub caminho: String, pub desde: Instant }

#[derive(Clone, Default, Debug)]
pub struct Som { pub chamada: Option<Chamada>, pub mics: Vec<Dispositivo>, pub saidas: Vec<Dispositivo>, pub mic_mudo: bool }

impl Som {
    pub fn igual(&self, o: &Som) -> bool {
        self.mics == o.mics && self.saidas == o.saidas && self.mic_mudo == o.mic_mudo
            && self.chamada.as_ref().map(|c| &c.chave) == o.chamada.as_ref().map(|c| &c.chave)
    }
}

fn texto(p: PWSTR) -> String {
    unsafe {
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as *const c_void));
        s
    }
}
fn enumerador() -> Result<IMMDeviceEnumerator> { unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER) } }

fn listar(fluxo: EDataFlow) -> Result<Vec<Dispositivo>> {
    const NOME: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0), pid: 14 };
    unsafe {
        let e = enumerador()?;
        let padrao = e.GetDefaultAudioEndpoint(fluxo, eMultimedia).and_then(|d| d.GetId()).map(texto).unwrap_or_default();
        let c = e.EnumAudioEndpoints(fluxo, DEVICE_STATE_ACTIVE)?;
        let mut v = vec![];
        for i in 0..c.GetCount()? {
            let d = c.Item(i)?;
            let id = texto(d.GetId()?);
            let mut pv = d.OpenPropertyStore(STGM_READ)?.GetValue(&NOME)?;
            let nome = PropVariantToStringAlloc(&pv).map(texto).unwrap_or_default();
            let _ = PropVariantClear(&mut pv);
            v.push(Dispositivo { padrao: id == padrao, id, nome });
        }
        Ok(v)
    }
}

/// Primeiro app com o microfone aberto agora.
fn em_chamada() -> Option<Chamada> {
    unsafe {
        // Só para testes: enquanto o arquivo indicado existir, trata o programa escrito nele como se estivesse em chamada ao tocar som, sem abrir o microfone.
        let teste = std::env::var_os("PRISMA_TESTE_CHAMADA").and_then(|a| std::fs::read_to_string(a).ok()).map(|s| s.trim().to_lowercase());
        let fluxo = if teste.is_some() { eRender } else { eCapture };
        let c = enumerador().ok()?.EnumAudioEndpoints(fluxo, DEVICE_STATE_ACTIVE).ok()?;
        for i in 0..c.GetCount().ok()? {
            let Ok(s) = c.Item(i).and_then(|d| d.Activate::<IAudioSessionManager2>(CLSCTX_INPROC_SERVER, None)).and_then(|m| m.GetSessionEnumerator()) else { continue };
            for k in 0..s.GetCount().unwrap_or(0) {
                let Ok(x) = s.GetSession(k) else { continue };
                if x.GetState() != Ok(AudioSessionStateActive) { continue; }
                let pid = x.cast::<IAudioSessionControl2>().and_then(|y| y.GetProcessId()).unwrap_or(0);
                if pid == 0 { continue; }
                let p = sistema::identificar(pid);
                if p.chave.is_empty() || teste.as_ref().is_some_and(|t| !p.chave.to_lowercase().contains(t)) { continue; }
                let base = std::path::Path::new(&p.exe).file_stem().unwrap_or_default().to_string_lossy().into_owned();
                let mut l = base.chars();
                let nome = l.next().map(|c| c.to_uppercase().collect::<String>() + l.as_str()).unwrap_or_default();
                let caminho = if p.pacote { format!(r"shell:AppsFolder\{}", p.chave) } else { p.exe.clone() };
                return Some(Chamada { nome, chave: p.chave, caminho, desde: Instant::now() });
            }
        }
        None
    }
}

fn microfone() -> Result<IAudioEndpointVolume> {
    unsafe { enumerador()?.GetDefaultAudioEndpoint(eCapture, eMultimedia)?.Activate(CLSCTX_INPROC_SERVER, None) }
}

pub fn ler(antes: &Som) -> Som {
    let mut chamada = em_chamada();
    if let (Some(n), Some(v)) = (&mut chamada, &antes.chamada) && n.chave == v.chave { n.desde = v.desde; }
    Som {
        chamada,
        mics: listar(eCapture).unwrap_or_default(),
        saidas: listar(eRender).unwrap_or_default(),
        mic_mudo: unsafe { microfone().and_then(|m| m.GetMute()).is_ok_and(|m| m.as_bool()) },
    }
}

pub fn alternar_microfone() {
    unsafe {
        if let Ok(m) = microfone() {
            let mudo = m.GetMute().is_ok_and(|x| x.as_bool());
            let _ = m.SetMute(!mudo, std::ptr::null());
        }
    }
}

pub type Medidor = Option<IAudioMeterInformation>;
pub type Medidores = [Option<IAudioMeterInformation>; 2];
/// Medidores do microfone e da saída em uso.
pub fn medidores() -> Medidores {
    [eCapture, eRender].map(|f| unsafe { enumerador().ok()?.GetDefaultAudioEndpoint(f, eMultimedia).ok()?.Activate(CLSCTX_INPROC_SERVER, None).ok() })
}
/// Só a saída, para as barrinhas acompanharem o som.
pub fn medidor_da_saida() -> Option<IAudioMeterInformation> { unsafe { enumerador().ok()?.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?.Activate(CLSCTX_INPROC_SERVER, None).ok() } }
pub fn pico(m: &Option<IAudioMeterInformation>) -> f32 {
    m.as_ref().and_then(|m| unsafe { m.GetPeakValue().ok() }).unwrap_or(0.0).clamp(0.0, 1.0).sqrt()
}

/// Troca o dispositivo padrão. O Windows não oferece uma função pública para isso; esta é a
/// interface interna que os programas de troca de som usam (IPolicyConfig).
pub fn definir_padrao(id: &str) -> Result<()> {
    const CLASSE: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
    const INTERFACE: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);
    const SET_DEFAULT_ENDPOINT: usize = 13; // posição na tabela de funções
    type Definir = unsafe extern "system" fn(*mut c_void, PCWSTR, i32) -> HRESULT;
    type Soltar = unsafe extern "system" fn(*mut c_void) -> u32;
    let id = HSTRING::from(id);
    unsafe {
        let u: IUnknown = CoCreateInstance(&CLASSE, None, CLSCTX_ALL)?;
        let mut p: *mut c_void = std::ptr::null_mut();
        u.query(&INTERFACE, &mut p).ok()?;
        let tabela = *(p as *const *const *const c_void);
        let definir: Definir = std::mem::transmute(*tabela.add(SET_DEFAULT_ENDPOINT));
        let soltar: Soltar = std::mem::transmute(*tabela.add(2));
        // 0 = geral, 1 = mídia, 2 = comunicação
        let r = (0..3).map(|papel| definir(p, PCWSTR(id.as_ptr()), papel).ok()).collect::<Result<Vec<_>>>();
        soltar(p);
        r.map(|_| ())
    }
}

/// Volume de um programa só: recebe a chave dele, o nome e o quanto mudar. Fica em outra linha de
/// execução porque percorrer os sons abertos leva alguns milissegundos.
pub fn volume_dos_apps() -> std::sync::mpsc::Sender<(String, String, f32)> {
    use crate::correio::{Carta, enviar};
    let (tx, rx) = std::sync::mpsc::channel::<(String, String, f32)>();
    std::thread::spawn(move || {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        while let Ok((chave, nome, mut d)) = rx.recv() {
            // Junta os giros que chegaram enquanto o anterior era feito.
            let mut outro = None;
            for (c, n, x) in rx.try_iter() { if c == chave { d += x; } else { outro = Some((c, n, x)); } }
            for (c, n, x) in std::iter::once((chave, nome, d)).chain(outro) {
                match mudar_app(&c, x) { Ok(Some(v)) => enviar(Carta::VolumeApp(c, n, v)), _ => enviar(Carta::SemVolume(x)) }
            }
        }
    });
    tx
}
fn mudar_app(chave: &str, d: f32) -> Result<Option<f32>> {
    let mut novo = None;
    unsafe {
        let c = enumerador()?.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for i in 0..c.GetCount()? {
            let Ok(s) = c.Item(i).and_then(|d| d.Activate::<IAudioSessionManager2>(CLSCTX_INPROC_SERVER, None)).and_then(|m| m.GetSessionEnumerator()) else { continue };
            for k in 0..s.GetCount().unwrap_or(0) {
                let Ok(x) = s.GetSession(k) else { continue };
                let pid = x.cast::<IAudioSessionControl2>().and_then(|y| y.GetProcessId()).unwrap_or(0);
                if pid == 0 || sistema::identificar(pid).chave != chave { continue; }
                let Ok(v) = x.cast::<ISimpleAudioVolume>() else { continue };
                // As várias partes do mesmo programa andam juntas.
                let alvo = match novo { Some(n) => n, None => (v.GetMasterVolume()? + d).clamp(0.0, 1.0) };
                v.SetMasterVolume(alvo, std::ptr::null())?;
                if alvo > 0.0 { let _ = v.SetMute(false, std::ptr::null()); }
                novo = Some(alvo);
            }
        }
    }
    Ok(novo)
}
