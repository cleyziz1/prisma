//! O que está tocando em qualquer app (Spotify, navegador...), lido em uma thread própria.
use crate::desenho::{Cor, Imagem, cor};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Sessao, GlobalSystemMediaTransportControlsSessionManager as Gerente,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Situacao,
};
use windows::Media::MediaPlaybackAutoRepeatMode as Repeticao;
use windows::Storage::Streams::{DataReader, IRandomAccessStreamReference};
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::core::{Interface, Result};

pub const CORAL: Cor = cor(0xFF7A59, 1.0);

#[derive(Clone)]
pub struct Estado {
    pub ativa: bool, pub tocando: bool, pub aleatorio: bool, pub repetir: bool,
    pub titulo: String, pub artista: String,
    /// Como o Windows chama o programa que está tocando.
    pub app: String,
    pub capa: Option<Arc<Imagem>>, pub cor: Cor,
    pub pos: f64, pub dur: f64, pub lido: Instant,
}
impl Default for Estado {
    fn default() -> Self {
        Estado { ativa: false, tocando: false, aleatorio: false, repetir: false, titulo: String::new(), artista: String::new(), app: String::new(),
            capa: None, cor: CORAL, pos: 0.0, dur: 0.0, lido: Instant::now() }
    }
}
impl Estado {
    pub fn agora(&self) -> f64 {
        let p = if self.tocando { self.pos + self.lido.elapsed().as_secs_f64() } else { self.pos };
        p.clamp(0.0, self.dur.max(0.0))
    }
}

pub enum Cmd { PlayPause, Proxima, Anterior, Aleatorio, Repetir, Ir(f64) }

pub struct Midia { pub estado: Arc<Mutex<Estado>>, pub cmd: Sender<Cmd> }

impl Midia {
    /// `avisar` é chamado na thread de mídia sempre que há uma leitura nova.
    pub fn iniciar(avisar: impl Fn() + Send + 'static) -> Midia {
        let (tx, rx) = channel();
        let estado = Arc::new(Mutex::new(Estado::default()));
        let saida = estado.clone();
        std::thread::spawn(move || laco(rx, saida, avisar));
        Midia { estado, cmd: tx }
    }
}

fn laco(rx: Receiver<Cmd>, saida: Arc<Mutex<Estado>>, avisar: impl Fn()) {
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    let mut gerente: Option<Gerente> = None;
    let mut tentativas = 0;
    loop {
        let velho = saida.lock().unwrap().clone();
        let novo = ler(&mut gerente, &velho, &mut tentativas).unwrap_or_default();
        *saida.lock().unwrap() = novo.clone();
        avisar();
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(c) => {
                if let Some(s) = gerente.as_ref().and_then(|g| g.GetCurrentSession().ok()) { let _ = executar(&s, c, &novo); }
                std::thread::sleep(Duration::from_millis(120)); // o app leva um instante para refletir o comando
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn executar(s: &Sessao, c: Cmd, e: &Estado) -> Result<bool> {
    match c {
        Cmd::PlayPause => s.TryTogglePlayPauseAsync()?.join(),
        Cmd::Proxima => s.TrySkipNextAsync()?.join(),
        Cmd::Anterior => s.TrySkipPreviousAsync()?.join(),
        Cmd::Aleatorio => s.TryChangeShuffleActiveAsync(!e.aleatorio)?.join(),
        Cmd::Repetir => s.TryChangeAutoRepeatModeAsync(if e.repetir { Repeticao::None } else { Repeticao::List })?.join(),
        Cmd::Ir(f) => s.TryChangePlaybackPositionAsync((e.dur * f * 1e7) as i64)?.join(),
    }
}

fn ler(ger: &mut Option<Gerente>, velho: &Estado, tentativas: &mut u32) -> Result<Estado> {
    if ger.is_none() { *ger = Some(Gerente::RequestAsync()?.join()?); }
    let s = ger.as_ref().unwrap().GetCurrentSession()?;
    let info = s.GetPlaybackInfo()?;
    let t = s.GetTimelineProperties()?;
    let p = s.TryGetMediaPropertiesAsync()?.join()?;
    let mut e = Estado { titulo: p.Title()?.to_string_lossy(), artista: p.Artist()?.to_string_lossy(), app: s.SourceAppUserModelId().map(|a| a.to_string_lossy().to_lowercase()).unwrap_or_default(), ..Default::default() };
    e.ativa = !e.titulo.is_empty();
    e.tocando = info.PlaybackStatus()? == Situacao::Playing;
    e.aleatorio = info.IsShuffleActive().and_then(|x| x.Value()).unwrap_or(false);
    e.repetir = info.AutoRepeatMode().and_then(|x| x.Value()).is_ok_and(|m| m != Repeticao::None);
    let ini = t.StartTime()?.duration;
    e.dur = (t.EndTime()?.duration - ini) as f64 / 1e7;
    e.pos = (t.Position()?.duration - ini) as f64 / 1e7;
    // O app só informa a posição de vez em quando; soma o tempo desde o último aviso.
    let lido = t.LastUpdatedTime()?.universal_time;
    if e.tocando && lido > 0 {
        let agora = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64() + 11_644_473_600.0;
        e.pos += (agora - lido as f64 / 1e7).max(0.0);
    }
    e.pos = e.pos.clamp(0.0, e.dur.max(0.0));

    if e.titulo == velho.titulo && e.artista == velho.artista {
        e.capa = velho.capa.clone();
        e.cor = velho.cor;
    } else {
        *tentativas = 0;
    }
    // A capa costuma chegar um pouco depois do título.
    if e.capa.is_none() && *tentativas < 6 {
        *tentativas += 1;
        // Sem capa do site, o Windows entrega o ícone do navegador: melhor nenhuma do que ele.
        if let Ok(img) = p.Thumbnail().and_then(|r| capa(&r)) && !so_icone(&img) {
            e.cor = cor_da_capa(&img);
            e.capa = Some(Arc::new(img));
        }
    }
    Ok(e)
}

fn capa(r: &IRandomAccessStreamReference) -> Result<Imagem> {
    let s = r.OpenReadAsync()?.join()?;
    let n = s.Size()? as u32;
    let leitor = DataReader::CreateDataReader(&s)?;
    leitor.LoadAsync(n)?.join()?;
    let mut bytes = vec![0u8; n as usize];
    leitor.ReadBytes(&mut bytes)?;
    unsafe {
        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let mem = SHCreateMemStream(Some(&bytes)).ok_or_else(windows::core::Error::empty)?;
        let quadro = f.CreateDecoderFromStream(&mem, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
        let (mut w, mut h) = (0, 0);
        quadro.GetSize(&mut w, &mut h)?;
        let k = (360.0 / w.min(h).max(1) as f32).min(1.0);
        let (w, h) = (((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1));
        let menor = f.CreateBitmapScaler()?;
        menor.Initialize(&quadro, w, h, WICBitmapInterpolationModeFant)?;
        let conv = f.CreateFormatConverter()?;
        conv.Initialize(&menor, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let mut px = vec![0u8; (w * h * 4) as usize];
        conv.cast::<IWICBitmapSource>()?.CopyPixels(std::ptr::null(), w * 4, &mut px)?;
        Ok(Imagem { w, h, px })
    }
}

/// Capas são retângulos cheios; ícones de programa têm os quatro cantos transparentes.
fn so_icone(i: &Imagem) -> bool {
    let (w, h) = (i.w as usize, i.h as usize);
    [0, w - 1, (h - 1) * w, h * w - 1].iter().all(|p| i.px[p * 4 + 3] < 40)
}

/// Média que valoriza as cores vivas, clareada para o texto preto continuar legível.
pub fn cor_da_capa(i: &Imagem) -> Cor {
    let (mut c, mut soma) = ([0f32; 3], 0f32);
    for p in i.px.chunks_exact(4).step_by(23) {
        let v = [p[2] as f32 / 255.0, p[1] as f32 / 255.0, p[0] as f32 / 255.0];
        let sat = v.iter().cloned().fold(0.0, f32::max) - v.iter().cloned().fold(1.0, f32::min);
        let peso = sat * sat + 0.002;
        for k in 0..3 { c[k] += v[k] * peso; }
        soma += peso;
    }
    let maior = (c.iter().cloned().fold(0.0, f32::max) / soma.max(1e-6)).max(0.01);
    let mut c = c.map(|x| x / soma.max(1e-6) * 0.94 / maior);
    let luz = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
    if luz < 0.55 {
        let m = (0.55 - luz) / (1.0 - luz);
        c = c.map(|x| x + (1.0 - x) * m);
    }
    [c[0], c[1], c[2], 1.0]
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn icone_nao_e_capa() {
        let img = |f: fn(i32, i32) -> bool| Imagem { w: 40, h: 40, px: (0..1600).flat_map(|p| if f(p % 40, p / 40) { [30, 60, 250, 255] } else { [0; 4] }).collect() };
        assert!(so_icone(&img(|x, y| (x - 20).pow(2) + (y - 20).pow(2) < 380)));
        assert!(!so_icone(&img(|_, _| true)));
    }
}
