use std::collections::HashSet;
use std::time::Duration;
use zbus::blocking::{connection::Builder, Connection, Proxy};
use zbus::export::serde::Serialize;
use zbus::zvariant::{DynamicDeserialize, DynamicType, OwnedObjectPath, Structure, Value};
use zbus::Result;

const SERVICE: &str = "org.kde.kglobalaccel";
const COMPONENT: &str = "klaybou";
const PRESENT_NOT_SAVED: u32 = 2 | 4;
const LIMIT: Duration = Duration::from_secs(3);
const KEYPAD: i32 = 0x20000000;

const HELD: [(u32, i32); 4] = [(2, 0x04000000), (1, 0x08000000), (4, 0x02000000), (8, 0x10000000)];
const SPECIAL: [(u32, i32); 17] = [
    (45, 0x01000006), (46, 0x01000007), (19, 0x01000008), (36, 0x01000010), (35, 0x01000011), (37, 0x01000012), (38, 0x01000013), (39, 0x01000014), (40, 0x01000015), (33, 0x01000016), (34, 0x01000017),
    (145, 0x01000026), (32, 0x20), (107, KEYPAD | '+' as i32), (109, KEYPAD | '-' as i32), (106, KEYPAD | '*' as i32), (111, KEYPAD | '/' as i32),
];

pub fn code(held: u32, key: u32) -> Option<i32> {
    let base = match key {
        65..=90 => key as i32,
        112..=135 => 0x01000030 + key as i32 - 112,
        96..=105 => KEYPAD | ('0' as i32 + key as i32 - 96),
        _ => SPECIAL.iter().find(|s| s.0 == key)?.1,
    };
    Some(HELD.iter().filter(|h| held & h.0 != 0).fold(base, |all, h| all | h.1))
}

#[derive(Clone, PartialEq, Debug)]
pub struct Wish { pub name: String, pub label: String, pub code: i32, pub used: bool }

pub struct Kde { line: Connection }

impl Kde {
    pub fn reach(wishes: &[Wish], heard: impl Fn(&str) + Send + 'static) -> Result<Kde> { Kde::over(Builder::session()?.method_timeout(LIMIT).build()?, wishes, heard) }

    pub fn over(line: Connection, wishes: &[Wish], heard: impl Fn(&str) + Send + 'static) -> Result<Kde> {
        let kde = Kde { line };
        match kde.listen(wishes, heard) { Ok(()) => Ok(kde), Err(e) => { kde.close(); Err(e) } }
    }

    fn listen(&self, wishes: &[Wish], heard: impl Fn(&str) + Send + 'static) -> Result<()> {
        for wish in wishes { self.ask::<_, ()>("doRegister", &(action(wish),))?; }
        let path: OwnedObjectPath = self.ask("getComponent", &COMPONENT)?;
        let component = Proxy::new_owned(self.line.clone(), SERVICE, path, "org.kde.kglobalaccel.Component")?;
        let signals = component.receive_signal("globalShortcutPressed")?;
        std::thread::spawn(move || for signal in signals {
            let body = signal.body();
            let Ok(told) = body.deserialize::<Structure>() else { continue };
            if let [Value::Str(component), Value::Str(name), ..] = told.fields() { if component.as_str() == COMPONENT { heard(name.as_str()); } }
        });
        Ok(())
    }

    fn ask<B: Serialize + DynamicType, R: for<'d> DynamicDeserialize<'d>>(&self, method: &str, body: &B) -> Result<R> { self.line.call_method(Some(SERVICE), "/kglobalaccel", Some("org.kde.KGlobalAccel"), method, body)?.body().deserialize() }

    pub fn apply(&self, wishes: &[Wish]) -> Result<HashSet<String>> {
        for wish in wishes { self.bind(wish, 0)?; }
        let mut taken = HashSet::new();
        for wish in wishes.iter().filter(|w| w.code != 0) {
            let free: bool = self.ask("isGlobalShortcutAvailable", &(wish.code, COMPONENT))?;
            if !free || wish.used && self.bind(wish, wish.code)? != wish.code { taken.insert(wish.name.clone()); }
        }
        Ok(taken)
    }

    fn bind(&self, wish: &Wish, code: i32) -> Result<i32> {
        let codes: Vec<i32> = Some(code).filter(|c| *c != 0).into_iter().collect();
        let got: Vec<i32> = self.ask("setShortcut", &(action(wish), codes, PRESENT_NOT_SAVED))?;
        Ok(got.first().copied().unwrap_or(0))
    }

    pub fn free(self, wishes: &[Wish]) {
        for wish in wishes { if self.line.call_method(Some(SERVICE), "/kglobalaccel", Some("org.kde.KGlobalAccel"), "unRegister", &(action(wish),)).is_err() { break; } }
        self.close();
    }

    pub fn close(self) { let _ = self.line.close(); }
}

fn action(wish: &Wish) -> Vec<&str> { vec![COMPONENT, &wish.name, "Klaybou", &wish.label] }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_keys() {
        assert_eq!(code(3, 'K' as u32), Some(0x0400_0000 | 0x0800_0000 | 'K' as i32));
        assert_eq!(code(0, 112), Some(0x0100_0030));
        assert_eq!(code(4, 135), Some(0x0200_0000 | 0x0100_0047));
        assert_eq!(code(0, 97), Some(0x2000_0000 | '1' as i32));
        assert_eq!(code(8, 33), Some(0x1000_0000 | 0x0100_0016));
        assert_eq!(code(2, 107), Some(0x0400_0000 | 0x2000_0000 | '+' as i32));
        assert_eq!(code(2, 222), None);
        assert_eq!(code(2, 48), None);
    }
}
