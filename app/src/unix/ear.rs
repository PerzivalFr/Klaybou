use crate::phrases::Phrases;
use std::time::Instant;

pub struct Listener;

impl Listener { pub fn open(_phrases: &Phrases, _wanted: &[&[&str]], _silence: i32, _mic: &str, _file: Option<&str>) -> crate::fault::Result<Listener> { Err(crate::fault::Fault("pas de reconnaissance vocale".into())) } }

pub fn understands(_tongue: &str) -> bool { false }

pub struct Ear { pub goodbye: Option<Instant>, pub item_ok: Option<Instant>, pub talked: Option<Instant> }

impl Ear {
    pub fn open(_tongue: &str, _mic: &str) -> Ear { Ear { goodbye: None, item_ok: None, talked: None } }
    pub fn hears(&self) -> bool { false }
    pub fn understands(&self) -> bool { false }
    pub fn level(&self) -> f32 { 0.0 }
    pub fn is_speech(&mut self) -> bool { false }
    pub fn forget(&mut self) { self.goodbye = None; self.item_ok = None; }
    pub fn poll(&mut self) {}
}

pub fn hear_file(_tongue: &str, _file: &str, _door: bool) -> Vec<String> { Vec::new() }

pub struct Door;

impl Door { pub fn open(_tongue: &str, _mic: &str, _picked: impl Fn() + Send + 'static) -> Door { Door } }
