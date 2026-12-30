use crate::i18n::Lang;
use crate::keymap::format_hid_shortcut;
use crate::sensor::{dpi_to_sensor, sensor_to_dpi};
use hidapi::{HidApi, HidDevice};
use serde::{Deserialize, Serialize};
use std::{thread, time::Duration};

pub const VID: u16 = 0x25A7;
pub const PIDS: [u16; 2] = [0xFAB1, 0xFA07];
pub const CONTROL_INTERFACE: i32 = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum PollingRate {
    Hz125 = 0x08,
    Hz250 = 0x04,
    Hz500 = 0x02,
    Hz1000 = 0x01,
}

impl PollingRate {
    pub fn from_byte(b: u8) -> Self {
        match b {
            0x01 => Self::Hz1000,
            0x02 => Self::Hz500,
            0x08 => Self::Hz125,
            _ => Self::Hz250,
        }
    }

    pub fn from_hz(hz: u16) -> Option<Self> {
        match hz {
            125 => Some(Self::Hz125),
            250 => Some(Self::Hz250),
            500 => Some(Self::Hz500),
            1000 => Some(Self::Hz1000),
            _ => None,
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Hz125, Lang::Ru) => "125 Гц",
            (Self::Hz250, Lang::Ru) => "250 Гц",
            (Self::Hz500, Lang::Ru) => "500 Гц",
            (Self::Hz1000, Lang::Ru) => "1000 Гц",
            (Self::Hz125, Lang::En) => "125 Hz",
            (Self::Hz250, Lang::En) => "250 Hz",
            (Self::Hz500, Lang::En) => "500 Hz",
            (Self::Hz1000, Lang::En) => "1000 Hz",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum LightMode {
    Off = 0x00,
    Steady = 0x01,
    Breathing = 0x02,
    Neon = 0x03,
    Rainbow = 0x04,
}

impl LightMode {
    pub fn from_byte(b: u8) -> Self {
        match b {
            0x00 => Self::Off,
            0x02 => Self::Breathing,
            0x03 => Self::Neon,
            0x04 => Self::Rainbow,
            _ => Self::Steady,
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Off, Lang::Ru) => "Выключена",
            (Self::Steady, Lang::Ru) => "Постоянный свет",
            (Self::Breathing, Lang::Ru) => "Дыхание",
            (Self::Neon, Lang::Ru) => "Неон (смена цветов)",
            (Self::Rainbow, Lang::Ru) => "Волна / Радуга",
            (Self::Off, Lang::En) => "Off",
            (Self::Steady, Lang::En) => "Steady",
            (Self::Breathing, Lang::En) => "Breathing",
            (Self::Neon, Lang::En) => "Neon Cycle",
            (Self::Rainbow, Lang::En) => "Rainbow Wave",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ButtonAction {
    LeftClick,
    RightClick,
    MiddleClick,
    Forward,
    Back,
    DpiCycle,
    DpiPlus,
    DpiMinus,
    TripleFire,
    VolumeUp,
    VolumeDown,
    PlayPause,
    KeyCtrlC,
    KeyCtrlV,
    KeyCtrlZ,
    KeyAltTab,
    KeyWinD,
    KeySpace,
    KeyEnter,
    KeyEsc,
    KeyF5,
    KeyF11,
    CustomKey { mods: u8, key: u8 },
    Disabled,
    CustomRaw([u8; 3]),
}
impl ButtonAction {
    pub fn to_bytes(self) -> [u8; 3] {
        match self {
            Self::LeftClick => [0x01, 0x01, 0x00],
            Self::RightClick => [0x01, 0x02, 0x00],
            Self::MiddleClick => [0x01, 0x04, 0x00],
            Self::Back => [0x01, 0x08, 0x00],
            Self::Forward => [0x01, 0x10, 0x00],
            Self::DpiCycle => [0x09, 0x00, 0x00],
            Self::DpiPlus => [0x04, 0x01, 0x00],
            Self::DpiMinus => [0x04, 0x02, 0x00],
            Self::TripleFire => [0x04, 0x28, 0x03],
            Self::VolumeUp => [0x02, 0x02, 0x00],
            Self::VolumeDown => [0x02, 0x03, 0x00],
            Self::PlayPause => [0x02, 0x01, 0x00],
            Self::KeyCtrlC => [0x05, 0x01, 0x06],
            Self::KeyCtrlV => [0x05, 0x01, 0x19],
            Self::KeyCtrlZ => [0x05, 0x01, 0x1D],
            Self::KeyAltTab => [0x05, 0x04, 0x2B],
            Self::KeyWinD => [0x05, 0x08, 0x07],
            Self::KeySpace => [0x05, 0x00, 0x2C],
            Self::KeyEnter => [0x05, 0x00, 0x28],
            Self::KeyEsc => [0x05, 0x00, 0x29],
            Self::KeyF5 => [0x05, 0x00, 0x3E],
            Self::KeyF11 => [0x05, 0x00, 0x44],
            Self::CustomKey { mods, key } => [0x05, mods, key],
            Self::Disabled => [0x00, 0x00, 0x00],
            Self::CustomRaw(raw) => raw,
        }
    }

    pub fn from_bytes(b: [u8; 3]) -> Self {
        match b {
            [0x01, 0x01, 0x00] => Self::LeftClick,
            [0x01, 0x02, 0x00] => Self::RightClick,
            [0x01, 0x04, 0x00] => Self::MiddleClick,
            [0x01, 0x08, 0x00] => Self::Back,
            [0x01, 0x10, 0x00] => Self::Forward,
            [0x09, 0x00, 0x00] | [0x04, 0x00, 0x00] => Self::DpiCycle,
            [0x04, 0x01, 0x00] => Self::DpiPlus,
            [0x04, 0x02, 0x00] => Self::DpiMinus,
            [0x04, 0x28, 0x03] => Self::TripleFire,
            [0x02, 0x02, 0x00] => Self::VolumeUp,
            [0x02, 0x03, 0x00] => Self::VolumeDown,
            [0x02, 0x01, 0x00] => Self::PlayPause,
            [0x05, 0x01, 0x06] => Self::KeyCtrlC,
            [0x05, 0x01, 0x19] => Self::KeyCtrlV,
            [0x05, 0x01, 0x1D] => Self::KeyCtrlZ,
            [0x05, 0x04, 0x2B] => Self::KeyAltTab,
            [0x05, 0x08, 0x07] => Self::KeyWinD,
            [0x05, 0x00, 0x2C] => Self::KeySpace,
            [0x05, 0x00, 0x28] => Self::KeyEnter,
            [0x05, 0x00, 0x29] => Self::KeyEsc,
            [0x05, 0x00, 0x3E] => Self::KeyF5,
            [0x05, 0x00, 0x44] => Self::KeyF11,
            [0x05, mods, key] => Self::CustomKey { mods, key },
            [0x00, 0x00, 0x00] => Self::Disabled,
            other => Self::CustomRaw(other),
        }
    }

    pub fn display_label(self, lang: Lang) -> String {
        match (self, lang) {
            (Self::CustomKey { mods, key }, Lang::Ru) => {
                format!("Клавиша: {}", format_hid_shortcut(mods, key))
            }
            (Self::CustomKey { mods, key }, Lang::En) => {
                format!("Key: {}", format_hid_shortcut(mods, key))
            }
            (Self::LeftClick, Lang::Ru) => "ЛКМ (Левый клик)".into(),
            (Self::RightClick, Lang::Ru) => "ПКМ (Правый клик)".into(),
            (Self::MiddleClick, Lang::Ru) => "СКМ (Колесо)".into(),
            (Self::Forward, Lang::Ru) => "Вперёд (Боковая 1)".into(),
            (Self::Back, Lang::Ru) => "Назад (Боковая 2)".into(),
            (Self::DpiCycle, Lang::Ru) => "Переключение DPI".into(),
            (Self::DpiPlus, Lang::Ru) => "DPI +".into(),
            (Self::DpiMinus, Lang::Ru) => "DPI -".into(),
            (Self::TripleFire, Lang::Ru) => "Тройной клик (Fire)".into(),
            (Self::VolumeUp, Lang::Ru) => "Громкость +".into(),
            (Self::VolumeDown, Lang::Ru) => "Громкость -".into(),
            (Self::PlayPause, Lang::Ru) => "Пауза / Воспр.".into(),
            (Self::KeyCtrlC, _) => "Клавиша: Ctrl + C".into(),
            (Self::KeyCtrlV, _) => "Клавиша: Ctrl + V".into(),
            (Self::KeyCtrlZ, _) => "Клавиша: Ctrl + Z".into(),
            (Self::KeyAltTab, _) => "Клавиша: Alt + Tab".into(),
            (Self::KeyWinD, _) => "Клавиша: Super + D".into(),
            (Self::KeySpace, Lang::Ru) => "Клавиша: Пробел".into(),
            (Self::KeyEnter, _) => "Клавиша: Enter".into(),
            (Self::KeyEsc, _) => "Клавиша: Esc".into(),
            (Self::KeyF5, _) => "Клавиша: F5".into(),
            (Self::KeyF11, _) => "Клавиша: F11".into(),
            (Self::Disabled, Lang::Ru) => "Отключена".into(),
            (Self::CustomRaw(_), Lang::Ru) => "Режим подсветки / Профиль".into(),
            (Self::LeftClick, Lang::En) => "Left Click".into(),
            (Self::RightClick, Lang::En) => "Right Click".into(),
            (Self::MiddleClick, Lang::En) => "Middle Click".into(),
            (Self::Forward, Lang::En) => "Forward (Side 1)".into(),
            (Self::Back, Lang::En) => "Back (Side 2)".into(),
            (Self::DpiCycle, Lang::En) => "DPI Cycle".into(),
            (Self::DpiPlus, Lang::En) => "DPI +".into(),
            (Self::DpiMinus, Lang::En) => "DPI -".into(),
            (Self::TripleFire, Lang::En) => "Triple Click (Fire)".into(),
            (Self::VolumeUp, Lang::En) => "Volume Up".into(),
            (Self::VolumeDown, Lang::En) => "Volume Down".into(),
            (Self::PlayPause, Lang::En) => "Play / Pause".into(),
            (Self::KeySpace, Lang::En) => "Key: Space".into(),
            (Self::Disabled, Lang::En) => "Disabled".into(),
            (Self::CustomRaw(_), Lang::En) => "LED Mode / Profile".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DpiStage {
    pub dpi: u16,
    pub color: [u8; 3],
}

fn default_eeprom() -> [u8; 160] {
    [0u8; 160]
}

fn default_debounce() -> u8 {
    8
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MouseConfig {
    pub polling_rate: PollingRate,
    pub active_dpi_idx: usize,
    pub active_dpi_count: usize,
    #[serde(default = "default_debounce")]
    pub debounce_ms: u8,
    pub stages: [DpiStage; 8],
    pub light_mode: LightMode,
    pub light_brightness: u8,
    pub light_speed: u8,
    pub light_color: [u8; 3],
    pub buttons: [ButtonAction; 10],
    #[serde(skip, default = "default_eeprom")]
    pub raw_eeprom: [u8; 160],
}

impl Default for MouseConfig {
    fn default() -> Self {
        Self {
            polling_rate: PollingRate::Hz250,
            active_dpi_idx: 0,
            active_dpi_count: 6,
            debounce_ms: 8,
            stages: [
                DpiStage { dpi: 800, color: [255, 0, 0] },
                DpiStage { dpi: 1700, color: [0, 0, 255] },
                DpiStage { dpi: 2600, color: [0, 255, 0] },
                DpiStage { dpi: 3500, color: [255, 255, 0] },
                DpiStage { dpi: 4400, color: [255, 128, 0] },
                DpiStage { dpi: 8000, color: [255, 0, 255] },
                DpiStage { dpi: 8000, color: [255, 255, 255] },
                DpiStage { dpi: 8000, color: [0, 255, 255] },
            ],
            light_mode: LightMode::Breathing,
            light_brightness: 3,
            light_speed: 3,
            light_color: [255, 0, 0],
            buttons: [
                ButtonAction::LeftClick,
                ButtonAction::RightClick,
                ButtonAction::MiddleClick,
                ButtonAction::Back,
                ButtonAction::Forward,
                ButtonAction::Disabled,
                ButtonAction::DpiCycle,
                ButtonAction::PlayPause,
                ButtonAction::TripleFire,
                ButtonAction::VolumeUp,
            ],
            raw_eeprom: [0u8; 160],
        }
    }
}
pub fn packet_checksum(buf: &[u8; 17]) -> u8 {
    let sum: u8 = buf[..16].iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
    0x55u8.wrapping_sub(sum)
}

pub fn block_checksum(bytes: &[u8]) -> u8 {
    let sum: u8 = bytes.iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
    0x55u8.wrapping_sub(sum)
}

pub struct MouseConnection {
    device: HidDevice,
    pub is_wireless: bool,
}

impl MouseConnection {
    pub fn open() -> Result<Self, String> {
        let api = HidApi::new().map_err(|e| format!("HID API error: {e}"))?;
        let dev_info = api
            .device_list()
            .find(|d| {
                d.vendor_id() == VID
                    && PIDS.contains(&d.product_id())
                    && d.interface_number() == CONTROL_INTERFACE
            })
            .ok_or_else(|| "E-YOOSO X-11 not found (check connection / udev rules).".to_string())?;

        let is_wireless = dev_info.product_id() == 0xFA07;
        let device = dev_info
            .open_device(&api)
            .map_err(|e| format!("Failed to open device: {e}"))?;

        let mut dummy = [0u8; 64];
        while device.read_timeout(&mut dummy, 5).unwrap_or(0) > 0 {}

        Ok(Self { device, is_wireless })
    }

    /// Быстрый опрос телеметрии (Report ID 0x06): возвращает (активный_слот_DPI, процент_заряда)
    pub fn read_live_status(&self) -> Result<(usize, u8), String> {
        let mut buf = [0u8; 16];
        buf[0] = 0x06;
        let n = self
            .device
            .get_feature_report(&mut buf)
            .map_err(|e| format!("Telemetry read error: {e}"))?;

        if n < 8 {
            return Err("Incomplete telemetry report".into());
        }
        let active_dpi = (buf[5] as usize).min(7);
        let battery_pct = buf[6].min(100);
        Ok((active_dpi, battery_pct))
    }

    fn read_flash_chunk(&self, addr: u16, len: u8) -> Result<[u8; 10], String> {
        let mut cmd = [0u8; 17];
        cmd[0] = 0x08;
        cmd[1] = 0x08;
        cmd[3] = (addr >> 8) as u8;
        cmd[4] = (addr & 0xFF) as u8;
        cmd[5] = len;
        cmd[16] = packet_checksum(&cmd);

        self.device
            .send_feature_report(&cmd)
            .map_err(|e| format!("Read request error: {e}"))?;

        let _ = self.device.send_feature_report(&cmd);
        thread::sleep(Duration::from_millis(15));
        let mut resp = [0u8; 17];
        let n = self
            .device
            .read_timeout(&mut resp, 250)
            .map_err(|e| format!("HID read error: {e}"))?;

        if n < 17 || resp[0] != 0x09 {
            return Err(format!("Timeout at address 0x{addr:04X}"));
        }

        let mut out = [0u8; 10];
        out.copy_from_slice(&resp[6..16]);
        Ok(out)
    }

    fn write_flash_chunk(&self, addr: u16, data: &[u8]) -> Result<(), String> {
        let len = data.len().min(10);
        let mut cmd = [0u8; 17];
        cmd[0] = 0x08;
        cmd[1] = 0x07;
        cmd[3] = (addr >> 8) as u8;
        cmd[4] = (addr & 0xFF) as u8;
        cmd[5] = len as u8;
        cmd[6..6 + len].copy_from_slice(&data[..len]);
        cmd[16] = packet_checksum(&cmd);

        self.device
            .send_feature_report(&cmd)
            .map_err(|e| format!("Write error at 0x{addr:04X}: {e}"))?;

        thread::sleep(Duration::from_millis(12));
        Ok(())
    }

    pub fn load_config(&self) -> Result<MouseConfig, String> {
        let mut eeprom = [0u8; 160];
        for offset in (0..160).step_by(10) {
            let chunk = self.read_flash_chunk(offset as u16, 10)?;
            eeprom[offset..offset + 10].copy_from_slice(&chunk);
        }

        let mut cfg = MouseConfig::default();
        cfg.raw_eeprom = eeprom;
        cfg.polling_rate = PollingRate::from_byte(eeprom[0x00]);
        cfg.active_dpi_count = (eeprom[0x02] as usize).clamp(1, 8);
        cfg.active_dpi_idx = (eeprom[0x04] as usize).min(cfg.active_dpi_count - 1);
        cfg.debounce_ms = if eeprom[0x06] >= 2 && eeprom[0x06] <= 25 {
            eeprom[0x06]
        } else {
            8
        };

        for i in 0..8 {
            let base = 0x0C + i * 4;
            cfg.stages[i].dpi = sensor_to_dpi(eeprom[base], eeprom[base + 2] != 0);
            let cbase = 0x2C + i * 4;
            cfg.stages[i].color = [eeprom[cbase], eeprom[cbase + 1], eeprom[cbase + 2]];
        }

        cfg.light_mode = LightMode::from_byte(eeprom[0x4C]);
        cfg.light_speed = eeprom[0x4E].clamp(1, 5);
        cfg.light_brightness = eeprom[0x50].min(4);
        cfg.light_color = [eeprom[0x52], eeprom[0x53], eeprom[0x54]];

        for i in 0..10 {
            let bbase = 0x60 + i * 4;
            cfg.buttons[i] =
                ButtonAction::from_bytes([eeprom[bbase], eeprom[bbase + 1], eeprom[bbase + 2]]);
        }

        Ok(cfg)
    }

    pub fn save_config(&self, cfg: &MouseConfig) -> Result<(), String> {
        let mut eeprom = cfg.raw_eeprom;

        let pr = cfg.polling_rate as u8;
        eeprom[0x00] = pr;
        eeprom[0x01] = block_checksum(&[pr]);

        let count = (cfg.active_dpi_count as u8).clamp(1, 8);
        eeprom[0x02] = count;
        eeprom[0x03] = block_checksum(&[count]);

        let active_idx = (cfg.active_dpi_idx as u8).min(count - 1);
        eeprom[0x04] = active_idx;
        eeprom[0x05] = block_checksum(&[active_idx]);

        let deb = cfg.debounce_ms.clamp(2, 20);
        eeprom[0x06] = deb;
        eeprom[0x07] = block_checksum(&[deb]);

        for i in 0..8 {
            let (reg, x2) = dpi_to_sensor(cfg.stages[i].dpi);
            let x2_byte = u8::from(x2);
            let base = 0x0C + i * 4;
            eeprom[base] = reg;
            eeprom[base + 1] = reg;
            eeprom[base + 2] = x2_byte;
            eeprom[base + 3] = block_checksum(&[reg, reg, x2_byte]);

            let [r, g, b] = cfg.stages[i].color;
            let cbase = 0x2C + i * 4;
            eeprom[cbase] = r;
            eeprom[cbase + 1] = g;
            eeprom[cbase + 2] = b;
            eeprom[cbase + 3] = block_checksum(&[r, g, b]);
        }

        let mode = cfg.light_mode as u8;
        eeprom[0x4C] = mode;
        eeprom[0x4D] = block_checksum(&[mode]);

        let speed = cfg.light_speed.clamp(1, 5);
        eeprom[0x4E] = speed;
        eeprom[0x4F] = block_checksum(&[speed]);

        let bright = cfg.light_brightness.min(4);
        eeprom[0x50] = bright;
        eeprom[0x51] = block_checksum(&[bright]);

        let [lr, lg, lb] = cfg.light_color;
        eeprom[0x52] = lr;
        eeprom[0x53] = lg;
        eeprom[0x54] = lb;
        eeprom[0x55] = block_checksum(&[lr, lg, lb]);

        for i in 0..10 {
            let bytes = cfg.buttons[i].to_bytes();
            let bbase = 0x60 + i * 4;
            eeprom[bbase..bbase + 3].copy_from_slice(&bytes);
            eeprom[bbase + 3] = block_checksum(&bytes);
        }

        for offset in (0..140).step_by(10) {
            self.write_flash_chunk(offset as u16, &eeprom[offset..offset + 10])?;
        }

        let mut apply_cmd = [0u8; 17];
        apply_cmd[0] = 0x08;
        apply_cmd[1] = 0x04;
        apply_cmd[16] = packet_checksum(&apply_cmd);
        let _ = self.device.send_feature_report(&apply_cmd);

        Ok(())
    }
}
