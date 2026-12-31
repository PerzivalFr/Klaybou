use crate::win;
use std::ffi::c_void;
use windows::core::{Interface, IUnknown, Result, GUID, HRESULT, HSTRING, PCWSTR};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::WinRT::RoGetActivationFactory;

fn devices() -> Result<IMMDeviceEnumerator> { unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) } }

fn sessions(device: &IMMDevice, process: &str) -> Result<Vec<(bool, Option<IAudioMeterInformation>)>> {
    unsafe {
        let pids = win::pids(process);
        let list = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)?.GetSessionEnumerator()?;
        let mut found = Vec::new();
        for i in 0..list.GetCount()? {
            let Ok(control) = list.GetSession(i).and_then(|s| s.cast::<IAudioSessionControl2>()) else { continue };
            if !control.GetProcessId().is_ok_and(|p| pids.contains(&p)) { continue; }
            found.push((control.GetState().is_ok_and(|s| s == AudioSessionStateActive), control.cast().ok()));
        }
        Ok(found)
    }
}

fn captures() -> Result<Vec<IMMDevice>> { unsafe { let all = devices()?.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?; (0..all.GetCount()?).map(|i| all.Item(i)).collect() } }

pub fn mic_used(process: &str) -> bool { captures().unwrap_or_default().iter().any(|d| sessions(d, process).is_ok_and(|all| all.iter().any(|s| s.0))) }

unsafe fn id_of(device: &IMMDevice) -> Result<String> { let id = device.GetId()?; let text = id.to_string().unwrap_or_default(); CoTaskMemFree(Some(id.0 as *const c_void)); Ok(text) }

pub fn mics() -> Vec<(String, String)> {
    captures().unwrap_or_default().iter().filter_map(|d| unsafe {
        let name = d.OpenPropertyStore(STGM_READ).and_then(|s| s.GetValue(&PKEY_Device_FriendlyName)).map(|v| v.to_string()).unwrap_or_default();
        Some((id_of(d).ok()?, if name.is_empty() { "Micro".into() } else { name }))
    }).collect()
}

pub fn chosen(mic: &str) -> Option<String> { (!mic.is_empty() && captures().unwrap_or_default().iter().any(|d| unsafe { id_of(d) }.is_ok_and(|id| id == mic))).then(|| mic.into()) }

pub struct MicMeter { floor: f64, meter: Option<IAudioMeterInformation>, pub level: f32 }

impl MicMeter {
    pub fn new(mic: &str) -> MicMeter {
        let device = devices().and_then(|all| unsafe { match chosen(mic) { Some(id) => all.GetDevice(&HSTRING::from(id)), None => all.GetDefaultAudioEndpoint(eCapture, eConsole) } });
        MicMeter { floor: 0.02, meter: device.and_then(|d| unsafe { d.Activate(CLSCTX_ALL, None) }).ok(), level: 0.0 }
    }

    pub fn works(&self) -> bool { self.meter.is_some() }

    pub fn is_speech(&mut self) -> bool {
        let Some(peak) = self.meter.as_ref().and_then(|m| unsafe { m.GetPeakValue().ok() }) else { return true };
        self.level = (peak * 2.2).min(1.0);
        self.hear(peak as f64)
    }

    fn hear(&mut self, peak: f64) -> bool {
        self.floor = (self.floor + (peak - self.floor) * if peak < self.floor { 0.2 } else { 0.004 }).min(0.06);
        peak > (self.floor * 3.0).max(0.02)
    }
}

pub struct AppSpeaker { process: &'static str, meters: Vec<IAudioMeterInformation>, listed: Option<std::time::Instant> }

impl AppSpeaker {
    pub fn new(process: &'static str) -> AppSpeaker { AppSpeaker { process, meters: Vec::new(), listed: None } }

    pub fn peak(&mut self) -> f32 {
        if self.listed.is_none_or(|l| l.elapsed().as_secs_f32() > 3.0) {
            self.listed = Some(std::time::Instant::now());
            self.meters = devices().and_then(|d| unsafe { d.GetDefaultAudioEndpoint(eRender, eMultimedia) }).and_then(|d| sessions(&d, self.process)).unwrap_or_default().into_iter().filter_map(|s| s.1).collect();
        }
        self.meters.iter().filter_map(|m| unsafe { m.GetPeakValue().ok() }).fold(0.0, f32::max)
    }
}

#[repr(transparent)]
#[derive(Clone)]
struct Policy(IUnknown);

unsafe impl Interface for Policy {
    type Vtable = [*const c_void; 27];
    const IID: GUID = GUID::from_u128(0xab3d4648_e242_459f_b02f_541c70306324);
}

type SetEndpoint = unsafe extern "system" fn(*mut c_void, u32, i32, i32, *mut c_void) -> HRESULT;

fn route_one(pid: u32, id: &str) -> Result<()> {
    unsafe {
        let policy: Policy = RoGetActivationFactory(&HSTRING::from("Windows.Media.Internal.AudioPolicyConfig"))?;
        let device = if id.is_empty() { HSTRING::new() } else { HSTRING::from(format!(r"\\?\SWD#MMDEVAPI#{id}#{{2eef81be-33fa-4800-9670-1cd474972c3f}}")) };
        let set: SetEndpoint = std::mem::transmute(policy.vtable()[25]);
        let text: *mut c_void = std::mem::transmute_copy(&device);
        let (first, second) = (set(policy.as_raw(), pid, 1, 0, text), set(policy.as_raw(), pid, 1, 1, text));
        first.ok().and(second.ok())
    }
}

pub fn routed(process: &str) -> Vec<String> {
    type GetEndpoint = unsafe extern "system" fn(*mut c_void, u32, i32, i32, *mut *mut c_void) -> HRESULT;
    let Ok(policy) = (unsafe { RoGetActivationFactory::<Policy>(&HSTRING::from("Windows.Media.Internal.AudioPolicyConfig")) }) else { return vec!["pas d'accès".into()] };
    win::pids(process).into_iter().map(|pid| unsafe {
        let get: GetEndpoint = std::mem::transmute(policy.vtable()[26]);
        let mut text = std::ptr::null_mut();
        let code = get(policy.as_raw(), pid, 1, 0, &mut text);
        let id: HSTRING = std::mem::transmute(text);
        format!("{code:?} {} lettres", id.len())
    }).collect()
}

pub fn route(process: &str, id: &str) -> bool { win::pids(process).into_iter().fold(false, |any, pid| route_one(pid, id).is_ok() | any) }

pub fn release_mics() { let _com = crate::uia::Com::start(); for app in ["claude", crate::codex_app::PROCESS] { route(app, ""); } }

pub fn wave() -> Vec<u8> {
    const RATE: u32 = 22050;
    let notes = [(0.0, 659.3), (0.16, 987.8), (0.62, 659.3), (0.78, 987.8)];
    let count = (RATE as f64 * 1.7) as u32;
    let mut out = b"RIFF".to_vec();
    out.extend((36 + count * 2).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend([1, 0, 1, 0]);
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 2).to_le_bytes());
    out.extend([2, 0, 16, 0]);
    out.extend(b"data");
    out.extend((count * 2).to_le_bytes());
    for i in 0..count {
        let t = i as f64 / RATE as f64;
        let level: f64 = notes.iter().map(|(at, pitch)| (t - at, pitch * std::f64::consts::TAU)).filter(|n| n.0 > 0.0).map(|(s, w)| (s * 90.0).min(1.0) * (-s * 6.5).exp() * ((w * s).sin() + 0.25 * (2.0 * w * s).sin())).sum();
        out.extend(((level * 5200.0) as i16).to_le_bytes());
    }
    out
}

#[derive(Default)]
pub struct Bell { wave: Option<&'static [u8]>, rung: Option<std::time::Instant> }

impl Bell {
    pub fn ring(&mut self) {
        if win::tested() || self.rung.is_some_and(|r| r.elapsed().as_secs() < 6) { return; }
        self.rung = Some(std::time::Instant::now());
        let wave = self.wave.get_or_insert_with(|| Box::leak(wave().into_boxed_slice()));
        unsafe { let _ = PlaySoundW(PCWSTR(wave.as_ptr() as *const u16), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT); }
    }

    pub fn hush(&mut self) { if self.rung.take().is_some() { unsafe { let _ = PlaySoundW(PCWSTR::null(), None, SND_ASYNC); } } }
}

pub fn watch_music(wanted: impl Fn() -> bool + Send + 'static, tell: impl Fn(bool) + Send + 'static) {
    std::thread::spawn(move || {
        let _com = crate::uia::Com::start();
        let mut held = None;
        let mut before = false;
        loop {
            let plays = if !wanted() { Ok(false) } else { plays(&mut held) };
            if plays.is_err() { held = None; }
            let now = plays.as_ref().copied().unwrap_or(false);
            if now != before { before = now; tell(now); }
            std::thread::sleep(std::time::Duration::from_secs(if plays.is_err() { 30 } else { 2 }));
        }
    });
}

fn plays(held: &mut Option<windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager>) -> Result<bool> {
    use windows::Foundation::AsyncStatus;
    use windows::Media::Control::*;
    use windows::Media::MediaPlaybackType;
    if held.is_none() {
        let asked = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?;
        for _ in 0..60 { if asked.Status()? != AsyncStatus::Started { break; } std::thread::sleep(std::time::Duration::from_millis(50)); }
        if asked.Status()? != AsyncStatus::Completed { let _ = asked.Cancel(); return Err(windows::Win32::Foundation::E_ABORT.into()); }
        *held = Some(asked.GetResults()?);
    }
    for s in held.as_ref().unwrap().GetSessions()? {
        let info = s.GetPlaybackInfo()?;
        if info.PlaybackStatus()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing && info.PlaybackType().and_then(|t| t.Value()).is_ok_and(|t| t == MediaPlaybackType::Music) { return Ok(true); }
    }
    Ok(false)
}
