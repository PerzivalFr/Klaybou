include!(concat!(env!("OUT_DIR"), "/art.rs"));

use std::collections::HashMap;
use std::sync::OnceLock;

static NAMES: OnceLock<HashMap<&'static str, &'static [u8]>> = OnceLock::new();

pub fn find(name: &str) -> Option<&'static [u8]> { NAMES.get_or_init(|| ART.iter().copied().collect()).get(name).copied() }
