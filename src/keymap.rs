use eframe::egui::{Key, Modifiers};

/// Преобразует клавишу egui::Key в стандартный USB HID Keyboard Usage ID
pub fn egui_key_to_hid(key: Key) -> Option<u8> {
    let code = match key {
        Key::A => 0x04, Key::B => 0x05, Key::C => 0x06, Key::D => 0x07,
        Key::E => 0x08, Key::F => 0x09, Key::G => 0x0A, Key::H => 0x0B,
        Key::I => 0x0C, Key::J => 0x0D, Key::K => 0x0E, Key::L => 0x0F,
        Key::M => 0x10, Key::N => 0x11, Key::O => 0x12, Key::P => 0x13,
        Key::Q => 0x14, Key::R => 0x15, Key::S => 0x16, Key::T => 0x17,
        Key::U => 0x18, Key::V => 0x19, Key::W => 0x1A, Key::X => 0x1B,
        Key::Y => 0x1C, Key::Z => 0x1D,
        Key::Num1 => 0x1E, Key::Num2 => 0x1F, Key::Num3 => 0x20, Key::Num4 => 0x21,
        Key::Num5 => 0x22, Key::Num6 => 0x23, Key::Num7 => 0x24, Key::Num8 => 0x25,
        Key::Num9 => 0x26, Key::Num0 => 0x27,
        Key::Enter => 0x28, Key::Escape => 0x29, Key::Backspace => 0x2A, Key::Tab => 0x2B,
        Key::Space => 0x2C, Key::Minus => 0x2D, Key::Equals => 0x2E,
        Key::OpenBracket => 0x2F, Key::CloseBracket => 0x30, Key::Backslash => 0x31,
        Key::Semicolon => 0x33, Key::Quote => 0x34, Key::Backtick => 0x35,
        Key::Comma => 0x36, Key::Period => 0x37, Key::Slash => 0x38,
        Key::F1 => 0x3A, Key::F2 => 0x3B, Key::F3 => 0x3C, Key::F4 => 0x3D,
        Key::F5 => 0x3E, Key::F6 => 0x3F, Key::F7 => 0x40, Key::F8 => 0x41,
        Key::F9 => 0x42, Key::F10 => 0x43, Key::F11 => 0x44, Key::F12 => 0x45,
        Key::Insert => 0x49, Key::Home => 0x4A, Key::PageUp => 0x4B,
        Key::Delete => 0x4C, Key::End => 0x4D, Key::PageDown => 0x4E,
        Key::ArrowRight => 0x4F, Key::ArrowLeft => 0x50,
        Key::ArrowDown => 0x51, Key::ArrowUp => 0x52,
        _ => return None,
    };
    Some(code)
}

/// Преобразует модификаторы egui в маску байта HID (0x01=Ctrl, 0x02=Shift, 0x04=Alt, 0x08=Win)
pub fn egui_mods_to_hid(m: Modifiers) -> u8 {
    let mut mask = 0u8;
    if m.ctrl || m.command {
        mask |= 0x01;
    }
    if m.shift {
        mask |= 0x02;
    }
    if m.alt {
        mask |= 0x04;
    }
    mask
}

/// Форматирует HID-комбинацию в читаемую строку (например, "Ctrl + Shift + S")
pub fn format_hid_shortcut(mods: u8, key: u8) -> String {
    let mut parts = Vec::new();
    if mods & 0x01 != 0 {
        parts.push("Ctrl");
    }
    if mods & 0x02 != 0 {
        parts.push("Shift");
    }
    if mods & 0x04 != 0 {
        parts.push("Alt");
    }
    if mods & 0x08 != 0 {
        parts.push("Super");
    }

    let key_name = match key {
        0x04..=0x1D => {
            let ch = (b'A' + (key - 0x04)) as char;
            return if parts.is_empty() {
                ch.to_string()
            } else {
                format!("{} + {}", parts.join(" + "), ch)
            };
        }
        0x1E..=0x26 => {
            let ch = (b'1' + (key - 0x1E)) as char;
            return if parts.is_empty() {
                ch.to_string()
            } else {
                format!("{} + {}", parts.join(" + "), ch)
            };
        }
        0x27 => "0",
        0x28 => "Enter",
        0x29 => "Esc",
        0x2A => "Backspace",
        0x2B => "Tab",
        0x2C => "Space",
        0x3A..=0x45 => {
            let fnum = key - 0x3A + 1;
            return if parts.is_empty() {
                format!("F{fnum}")
            } else {
                format!("{} + F{fnum}", parts.join(" + "))
            };
        }
        0x4C => "Delete",
        0x4F => "Right",
        0x50 => "Left",
        0x51 => "Down",
        0x52 => "Up",
        _ => "Key",
    };

    if parts.is_empty() {
        key_name.to_string()
    } else {
        format!("{} + {}", parts.join(" + "), key_name)
    }
}
