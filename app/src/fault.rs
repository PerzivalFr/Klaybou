#[derive(Debug, Clone)]
pub struct Fault(pub String);

pub type Result<T> = std::result::Result<T, Fault>;

impl std::fmt::Display for Fault { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str(&self.0) } }

impl std::error::Error for Fault {}
