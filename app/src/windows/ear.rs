use crate::audio::{chosen, MicMeter};
use crate::phrases::{is_request, spoken, Phrases};
use std::time::Instant;
use windows::core::{w, Interface, Result, GUID, HSTRING, PCWSTR};
use windows::Win32::Foundation::{E_FAIL, WAIT_OBJECT_0};
use windows::Win32::Globalization::{LCIDToLocaleName, LocaleNameToLCID};
use windows::Win32::Media::Audio::WAVEFORMATEX;
use windows::Win32::Media::Speech::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::WaitForSingleObject;

pub struct Heard { pub text: String, pub confidence: f32 }

pub struct Listener { recognizer: ISpRecognizer, context: ISpRecoContext, commands: ISpRecoGrammar, _dictation: ISpRecoGrammar, free: bool, pub level: f32, pub speech: bool, pub over: bool }

fn recognizer_for(language: &str) -> Result<(ISpObjectToken, u16)> {
    unsafe {
        let category: ISpObjectTokenCategory = CoCreateInstance(&SpObjectTokenCategory, None, CLSCTX_ALL)?;
        category.SetId(w!("HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Speech\\Recognizers"), false)?;
        let all = category.EnumTokens(PCWSTR::null(), PCWSTR::null())?;
        let mut count = 0;
        all.GetCount(&mut count)?;
        for i in 0..count {
            let token = all.Item(i)?;
            let tongues = token.OpenKey(w!("Attributes")).and_then(|k| k.GetStringValue(w!("Language"))).map(|t| { let s = t.to_string().unwrap_or_default(); CoTaskMemFree(Some(t.0 as *const _)); s }).unwrap_or_default();
            let own = LocaleNameToLCID(&HSTRING::from(language), 0) & 0x3FF;
            let code = tongues.split(';').filter_map(|c| u32::from_str_radix(c.trim(), 16).ok()).find(|id| id & 0x3FF == own);
            if let Some(code) = code { return Ok((token, code as u16)); }
        }
        Err(E_FAIL.into())
    }
}

fn written(phrases: &Phrases, wanted: &[&[&str]], language: u16) -> String {
    let mut name = [0u16; 85];
    let length = unsafe { LCIDToLocaleName(language as u32, Some(&mut name), 0) };
    let tongue = String::from_utf16_lossy(&name[..(length.max(1) - 1) as usize]);
    let list = |all: &mut dyn Iterator<Item = &&str>| all.map(|p| format!("<item>{p}</item>")).collect::<String>();
    format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><grammar version=\"1.0\" xml:lang=\"{tongue}\" root=\"r\" xmlns=\"http://www.w3.org/2001/06/grammar\"><rule id=\"r\" scope=\"public\"><item repeat=\"0-2\"><one-of>{}</one-of></item><one-of>{}</one-of></rule></grammar>", list(&mut phrases.fillers.iter()), list(&mut wanted.iter().flat_map(|w| w.iter())))
}

impl Listener {
    pub fn open(phrases: &Phrases, wanted: &[&[&str]], silence: i32, mic: &str, file: Option<&str>) -> Result<Listener> {
        unsafe {
            let recognizer: ISpRecognizer = CoCreateInstance(&SpInprocRecognizer, None, CLSCTX_ALL)?;
            let (token, language) = recognizer_for(phrases.language)?;
            recognizer.SetRecognizer(&token)?;
            if let Some(file) = file {
                let stream: ISpStream = CoCreateInstance(&SpStream, None, CLSCTX_ALL)?;
                stream.BindToFile(&HSTRING::from(file), SPFM_OPEN_READONLY, None, None, 0)?;
                recognizer.SetInput(&stream, true)?;
            } else if let Some(id) = chosen(mic) {
                let token: ISpObjectToken = CoCreateInstance(&SpObjectToken, None, CLSCTX_ALL)?;
                token.SetId(PCWSTR::null(), &HSTRING::from(format!(r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech\AudioInput\TokenEnums\MMAudioIn\{id}")), false)?;
                recognizer.SetInput(&token, true)?;
            } else {
                let input: ISpAudio = CoCreateInstance(&SpMMAudioIn, None, CLSCTX_ALL)?;
                let pcm = WAVEFORMATEX { wFormatTag: 1, nChannels: 1, nSamplesPerSec: 16000, nAvgBytesPerSec: 32000, nBlockAlign: 2, wBitsPerSample: 16, cbSize: 0 };
                const WAVE: GUID = GUID::from_u128(0xC31ADBAE_527F_4FF5_A230_F62BB61FF70C);
                input.SetFormat(&WAVE, &pcm)?;
                recognizer.SetInput(&input, true)?;
            }
            let _ = recognizer.SetPropertyNum(w!("ResponseSpeed"), silence);
            let context = recognizer.CreateRecoContext()?;
            context.SetNotifyWin32Event()?;
            let event = |id: SPEVENTENUM| 1u64 << id.0;
            let interest = event(SPEI_RECOGNITION) | event(SPEI_SR_AUDIO_LEVEL) | event(SPEI_SOUND_START) | event(SPEI_SOUND_END) | event(SPEI_END_SR_STREAM) | event(SPEVENTENUM(30)) | event(SPEVENTENUM(33));
            context.SetInterest(interest, interest)?;
            let commands = context.CreateGrammar(1)?;
            let file = std::env::temp_dir().join(format!("klaybou-{}-{:?}.xml", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
            std::fs::write(&file, written(phrases, wanted, language)).map_err(|_| windows::core::Error::from(E_FAIL))?;
            let loaded = commands.LoadCmdFromFile(&HSTRING::from(file.as_path()), SPLO_STATIC);
            let _ = std::fs::remove_file(&file);
            loaded?;
            commands.SetRuleState(PCWSTR::null(), std::ptr::null_mut(), SPRS_ACTIVE)?;
            let dictation = context.CreateGrammar(2)?;
            dictation.LoadDictation(PCWSTR::null(), SPLO_STATIC)?;
            dictation.SetDictationState(SPRS_ACTIVE)?;
            if crate::option("--muet").is_none() { recognizer.SetRecoState(SPRST_ACTIVE_ALWAYS)?; }
            Ok(Listener { recognizer, context, commands, _dictation: dictation, free: false, level: 0.0, speech: false, over: false })
        }
    }

    pub fn set_free(&mut self, free: bool) {
        if self.free == free { return; }
        self.free = free;
        unsafe { let _ = self.commands.SetRuleState(PCWSTR::null(), std::ptr::null_mut(), if free { SPRS_INACTIVE } else { SPRS_ACTIVE }); }
    }

    pub fn wait(&self, ms: u32) -> bool { unsafe { WaitForSingleObject(self.context.GetNotifyEventHandle(), ms) == WAIT_OBJECT_0 } }

    pub fn poll(&mut self) -> Vec<Heard> {
        let mut heard = Vec::new();
        unsafe {
            loop {
                let mut event = SPEVENT::default();
                let mut got = 0;
                if self.context.GetEvents(1, &mut event, &mut got).is_err() || got == 0 { return heard; }
                let (id, kind) = (SPEVENTENUM(event._bitfield & 0xFFFF), event._bitfield >> 16 & 0xFFFF);
                match id {
                    SPEI_SR_AUDIO_LEVEL => self.level = (event.wParam.0 as f32 / 45.0).min(1.0),
                    SPEI_SOUND_START => self.speech = true,
                    SPEI_SOUND_END => self.speech = false,
                    SPEI_END_SR_STREAM => self.over = true,
                    _ => {}
                }
                if kind == SPET_LPARAM_IS_OBJECT.0 as i32 && event.lParam.0 != 0 {
                    let object = windows::core::IUnknown::from_raw(event.lParam.0 as *mut _);
                    if id == SPEI_RECOGNITION { if let Ok(result) = object.cast::<ISpRecoResult>() { heard.extend(read(&result)); } }
                } else if (kind == SPET_LPARAM_IS_POINTER.0 as i32 || kind == SPET_LPARAM_IS_STRING.0 as i32) && event.lParam.0 != 0 { CoTaskMemFree(Some(event.lParam.0 as *const _)); }
            }
        }
    }
}

unsafe fn read(result: &ISpRecoResult) -> Option<Heard> {
    let mut text = windows::core::PWSTR::null();
    result.GetText(u32::MAX, u32::MAX, true, &mut text, None).ok()?;
    let said = text.to_string().unwrap_or_default();
    CoTaskMemFree(Some(text.0 as *const _));
    let phrase = result.GetPhrase().ok()?;
    let confidence = (*phrase).Base.Rule.SREngineConfidence;
    CoTaskMemFree(Some(phrase as *const _));
    Some(Heard { text: said, confidence })
}

impl Drop for Listener { fn drop(&mut self) { unsafe { let _ = self.recognizer.SetRecoState(SPRST_INACTIVE_WITH_PURGE); } } }

pub fn understands(tongue: &str) -> bool { recognizer_for(spoken(tongue).language).is_ok() }

pub struct Ear { phrases: &'static Phrases, meter: MicMeter, listener: Option<Listener>, pub goodbye: Option<Instant>, pub item_ok: Option<Instant>, pub talked: Option<Instant> }

impl Ear {
    pub fn open(tongue: &str, mic: &str) -> Ear {
        let phrases = spoken(tongue);
        Ear { phrases, meter: MicMeter::new(mic), listener: Listener::open(phrases, &[phrases.goodbyes, phrases.hang_ups, phrases.item_oks], 600, mic, None).ok(), goodbye: None, item_ok: None, talked: None }
    }

    pub fn hears(&self) -> bool { self.understands() || self.meter.works() }
    pub fn understands(&self) -> bool { self.listener.is_some() }
    pub fn level(&self) -> f32 { self.listener.as_ref().map(|l| l.level).unwrap_or(self.meter.level) }
    pub fn is_speech(&mut self) -> bool { match &self.listener { Some(l) => l.speech, None => self.meter.is_speech() } }
    pub fn forget(&mut self) { self.goodbye = None; self.item_ok = None; if let Some(l) = &mut self.listener { l.set_free(false); } }

    pub fn poll(&mut self) {
        let Some(l) = &mut self.listener else { return };
        for h in l.poll() {
            let (bye, item) = judge(self.phrases, &h);
            if bye { self.goodbye = Some(Instant::now()); }
            if item { self.item_ok = Some(Instant::now()); }
            if !bye && !item && h.confidence >= 0.4 && is_request(&h.text) { self.talked = Some(Instant::now()); }
        }
        l.set_free(self.goodbye.is_some());
    }
}

fn judge(phrases: &Phrases, h: &Heard) -> (bool, bool) { (h.confidence >= 0.55 && phrases.is_goodbye(&h.text), h.confidence >= 0.55 && phrases.is_item_ok(&h.text)) }

pub fn hear_file(tongue: &str, file: &str, door: bool) -> Vec<String> {
    let phrases = spoken(tongue);
    let wanted: &[&[&str]] = if door { &[phrases.pick_ups, phrases.hang_ups] } else { &[phrases.goodbyes, phrases.hang_ups, phrases.item_oks] };
    let mut listener = match Listener::open(phrases, wanted, if door { 400 } else { 600 }, "", Some(file)) { Ok(l) => l, Err(e) => return vec![format!("erreur {e}")] };
    listener.set_free(crate::option("--dictee").is_some());
    let mut all = Vec::new();
    let since = Instant::now();
    let mut late = 0;
    while late < 8 && since.elapsed().as_secs() < 20 {
        listener.wait(200);
        late += listener.over as u32;
        for h in listener.poll() {
            let (bye, item) = judge(phrases, &h);
            let told = if door { if h.confidence >= 0.6 && phrases.is_pick_up(&h.text) { " => DECROCHE" } else { "" } } else { match (bye, item) { (true, true) => " => FIN => IMAGE", (true, _) => " => FIN", (_, true) => " => IMAGE", _ => "" } };
            all.push(format!("{} ({:.2}){told}", h.text, h.confidence));
        }
    }
    all
}

pub struct Door(std::sync::Arc<std::sync::atomic::AtomicBool>);

impl Door {
    pub fn open(tongue: &str, mic: &str, picked: impl Fn() + Send + 'static) -> Door {
        let closed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (over, tongue, mic) = (closed.clone(), tongue.to_string(), mic.to_string());
        std::thread::spawn(move || {
            let _com = crate::uia::Com::start();
            let phrases = spoken(&tongue);
            let mut listener = match Listener::open(phrases, &[phrases.pick_ups, phrases.hang_ups], 400, &mic, None) { Ok(l) => l, Err(e) => { crate::log::log(&format!("cannot listen while ringing: {e}")); return; } };
            while !over.load(std::sync::atomic::Ordering::SeqCst) {
                listener.wait(150);
                if listener.poll().iter().any(|h| h.confidence >= 0.6 && phrases.is_pick_up(&h.text)) { picked(); return; }
            }
        });
        Door(closed)
    }
}

impl Drop for Door { fn drop(&mut self) { self.0.store(true, std::sync::atomic::Ordering::SeqCst); } }
