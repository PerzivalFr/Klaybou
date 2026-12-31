use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq)]
enum System { Windows, Linux, Mac }

fn system() -> System {
    static ONE: OnceLock<System> = OnceLock::new();
    *ONE.get_or_init(|| match crate::option("--comme").filter(|_| crate::win::tested()).as_deref().unwrap_or(std::env::consts::OS) { "linux" => System::Linux, "mac" | "macos" => System::Mac, _ => System::Windows })
}

pub fn talks() -> bool { system() == System::Windows }

pub fn answers() -> bool { system() != System::Mac }

pub fn key(name: &str) -> bool { match system() { System::Windows => true, System::Linux => matches!(name, "list" | "yes" | "no" | "close"), System::Mac => false } }

pub fn keys() -> bool { system() != System::Mac }
