use iced::keyboard::{Modifiers, key::{Code, Physical}};

pub fn capture(physical: Physical, mods: Modifiers) -> Option<String> {
    let Physical::Code(code) = physical else { return None };
    if matches!(code, Code::ControlLeft|Code::ControlRight|Code::AltLeft|Code::AltRight|
        Code::ShiftLeft|Code::ShiftRight|Code::SuperLeft|Code::SuperRight) { return None; }
    let mut combo = String::new();
    if mods.control() { combo.push_str("Ctrl+"); }
    if mods.alt() { combo.push_str("Alt+"); }
    if mods.shift() { combo.push_str("Shift+"); }
    if mods.logo() { combo.push_str("Super+"); }
    combo.push_str(&format!("{code:?}"));
    Some(combo)
}

pub fn display(combo: &str) -> String {
    let mut out = combo.replace("Key","").replace("Digit","");
    if cfg!(target_os="macos") { out = out.replace("Super","Cmd").replace("Alt","Option"); }
    else if cfg!(target_os="windows") { out = out.replace("Super","Win"); }
    out
}

pub fn valid(combo: &str) -> bool {
    let key = combo.rsplit('+').next().unwrap_or_default();
    let function = key.strip_prefix('F').and_then(|n| n.parse::<u8>().ok()).is_some_and(|n| (1..=24).contains(&n));
    (function || combo.contains('+')) && !matches!(combo,"Ctrl+KeyV"|"Super+KeyV"|"Alt+F4"|"Super+KeyQ")
}

#[cfg(target_os="linux")]
pub fn x11(combo: &str) -> Option<(u16,u32)> {
    let mut parts = combo.split('+');
    let key = parts.next_back()?;
    let mut mask = 0;
    for part in parts {
        mask |= match part { "Ctrl"=>4, "Alt"=>8, "Shift"=>1, "Super"=>64, _=>return None };
    }
    let sym = match key {
        "Space"=>32,"Tab"=>0xff09,"Enter"=>0xff0d,"Escape"=>0xff1b,"Backspace"=>0xff08,
        "ArrowLeft"=>0xff51,"ArrowUp"=>0xff52,"ArrowRight"=>0xff53,"ArrowDown"=>0xff54,
        "Home"=>0xff50,"End"=>0xff57,"PageUp"=>0xff55,"PageDown"=>0xff56,"Insert"=>0xff63,"Delete"=>0xffff,
        "Minus"=>45,"Equal"=>61,"Backquote"=>96,"BracketLeft"=>91,"BracketRight"=>93,
        "Backslash"=>92,"Semicolon"=>59,"Quote"=>39,"Comma"=>44,"Period"=>46,"Slash"=>47,
        "Pause"=>0xff13,"PrintScreen"=>0xff61,"ScrollLock"=>0xff14,
        "NumpadEnter"=>0xff8d,"NumpadAdd"=>0xffab,"NumpadSubtract"=>0xffad,"NumpadMultiply"=>0xffaa,
        "NumpadDivide"=>0xffaf,"NumpadDecimal"=>0xffae,
        _ if key.starts_with('F') => 0xffbd + key[1..].parse::<u32>().ok().filter(|n| (1..=24).contains(n))?,
        _ if key.starts_with("Numpad") => 0xffb0 + key[6..].parse::<u32>().ok().filter(|n| *n<10)?,
        _ => {
            let s = key.strip_prefix("Key").or_else(|| key.strip_prefix("Digit"))?;
            if s.len()!=1 || !s.is_ascii() { return None; }
            s.as_bytes()[0].to_ascii_lowercase() as u32
        }
    };
    Some((mask,sym))
}

#[test]
fn shortcuts() {
    let chord = capture(Physical::Code(Code::KeyK), Modifiers::CTRL | Modifiers::SHIFT).unwrap();
    assert_eq!(chord,"Ctrl+Shift+KeyK");
    assert!(valid(&chord) && valid("F9"));
    assert!(!valid("KeyA") && !valid("Ctrl+KeyV"));
    assert!(capture(Physical::Code(Code::ShiftLeft),Modifiers::SHIFT).is_none());
    #[cfg(target_os="linux")] {
        assert_eq!(x11(&chord),Some((5,107)));
        assert_eq!(x11("Alt+Space"),Some((8,32)));
        assert_eq!(x11("F8"),Some((0,0xffc5)));
    }
}