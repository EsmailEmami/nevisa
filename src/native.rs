use global_hotkey::{GlobalHotKeyManager, GlobalHotKeyEvent, HotKeyState, hotkey::HotKey};

// Feed registered hotkey callbacks into iced's event proxy even when Nevisa is
// occluded. The subscription lives for the whole app, across shortcut changes.
pub fn events() -> impl iced::futures::Stream<Item = (u32, bool)> {
    let (tx, rx) = iced::futures::channel::mpsc::unbounded();
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        let _ = tx.unbounded_send((event.id, event.state == HotKeyState::Pressed));
    }));
    rx
}

pub struct Keys {
    manager: GlobalHotKeyManager,
    hotkey: HotKey,
    held: bool,
}

impl Keys {
    pub fn open(name: &str) -> Result<Self, ()> {
        let hotkey = name.parse::<HotKey>().map_err(|_| ())?;
        let manager = GlobalHotKeyManager::new().map_err(|_| ())?;
        manager.register(hotkey).map_err(|_| ())?;
        Ok(Self { manager, hotkey, held:false })
    }

    pub fn accept(&mut self, id:u32, pressed:bool) -> bool {
        if self.hotkey.id() != id || self.held == pressed { return false; }
        self.held = pressed;
        true
    }

    pub fn focus(&self) -> Option<u32> { os::focus() }
    pub fn modifiers_down(&self) -> bool { os::modifiers() }
    pub fn stage(&mut self, text:String) -> bool {
        arboard::Clipboard::new().and_then(|mut clip| clip.set_text(text)).is_ok()
    }
    pub fn paste(&mut self, window:u32, expected:&str) -> Result<(),()> {
        let text = arboard::Clipboard::new().and_then(|mut clip| clip.get_text()).map_err(|_|())?;
        if text.replace("\r\n","\n") != expected.replace("\r\n","\n") ||
            self.modifiers_down() || self.focus()!=Some(window) { return Err(()); }
        os::paste()
    }
    pub fn hide(&mut self) {}
    pub fn meter(&mut self, _:f32, _:usize, _:bool, _: &str, _: &str, _: [u8;3]) -> Result<(),()> { Ok(()) }
}

impl Drop for Keys {
    fn drop(&mut self) { let _ = self.manager.unregister(self.hotkey); }
}

#[cfg(target_os="windows")]
mod os {
    use windows_sys::Win32::UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::GetForegroundWindow};
    pub fn focus() -> Option<u32> {
        let window = unsafe { GetForegroundWindow() };
        (!window.is_null()).then_some(window as usize as u32)
    }
    pub fn modifiers() -> bool {
        [VK_CONTROL,VK_MENU,VK_SHIFT,VK_LWIN,VK_RWIN].into_iter()
            .any(|key| unsafe { GetAsyncKeyState(key as i32) < 0 })
    }
    pub fn paste() -> Result<(),()> {
        let events = [(VK_CONTROL,0),(VK_V,0),(VK_V,KEYEVENTF_KEYUP),(VK_CONTROL,KEYEVENTF_KEYUP)]
            .map(|(wVk,dwFlags)| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 {
                ki: KEYBDINPUT { wVk,dwFlags, ..Default::default() }
            }});
        let count = unsafe { SendInput(4,events.as_ptr(),std::mem::size_of::<INPUT>() as i32) };
        (count==4).then_some(()).ok_or(())
    }
}

#[cfg(target_os="macos")]
mod os {
    use objc2_app_kit::NSWorkspace;
    use core_graphics::{event::{CGEvent,CGEventFlags,CGEventTapLocation},event_source::{CGEventSource,CGEventSourceStateID}};
    #[link(name="ApplicationServices",kind="framework")]
    unsafe extern "C" {
        fn CGPreflightPostEventAccess() -> bool;
        fn CGRequestPostEventAccess() -> bool;
        fn CGEventSourceFlagsState(state:i32) -> u64;
    }

    pub fn focus() -> Option<u32> {
        let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        Some(app.processIdentifier() as u32)
    }
    pub fn modifiers() -> bool {
        (unsafe { CGEventSourceFlagsState(0) } & 0x1e0000) != 0
    }
    pub fn paste() -> Result<(),()> {
        if !unsafe { CGPreflightPostEventAccess() } {
            unsafe { CGRequestPostEventAccess(); }
            return Err(());
        }
        let source = CGEventSource::new(CGEventSourceStateID::CombinedSessionState)?;
        let down = CGEvent::new_keyboard_event(source.clone(),9,true)?;
        let up = CGEvent::new_keyboard_event(source,9,false)?;
        for event in [down,up] {
            event.set_flags(CGEventFlags::CGEventFlagCommand);
            event.post(CGEventTapLocation::HID);
        }
        Ok(())
    }
}

#[test]
fn native_shortcut_names() {
    for key in ["F8","Ctrl+Shift+KeyK","Alt+Space","Super+Shift+Digit8"] {
        key.parse::<HotKey>().unwrap();
    }
}