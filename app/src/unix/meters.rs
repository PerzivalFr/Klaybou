use crate::limits::Gauge;

pub struct Eyes;

impl Eyes {
    pub fn new() -> Eyes { Eyes }
    pub fn rest(&mut self) {}
    pub fn claude(&mut self) -> Option<Gauge> { None }
    pub fn vibe(&mut self) -> Option<f64> { None }
}
