use crate::ui::Picture;
use std::path::Path;
use std::sync::Arc;

pub struct Film;

impl Film {
    pub fn open(_path: &Path, _ring: impl Fn() + Send + 'static) -> Option<Arc<Film>> { None }
    pub fn now(&self) -> Option<Arc<Picture>> { None }
    pub fn version(&self) -> u64 { 0 }
}
