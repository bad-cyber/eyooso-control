#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Ru,
    En,
}

impl Lang {
    pub fn toggle(self) -> Self {
        match self {
            Self::Ru => Self::En,
            Self::En => Self::Ru,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Ru => "RU",
            Self::En => "EN",
        }
    }
}

pub struct Texts {
    pub read_btn: &'static str,
    pub save_btn: &'static str,
    pub tab_dpi: &'static str,
    pub tab_light: &'static str,
    pub tab_buttons: &'static str,
    pub tab_system: &'static str,
    pub scheme_hint: &'static str,
    pub wired: &'static str,
    pub wireless: &'static str,
    pub disconnected: &'static str,
    pub dpi_title: &'static str,
    pub active_stages: &'static str,
    pub profile: &'static str,
    pub light_title: &'static str,
    pub effect_mode: &'static str,
    pub brightness: &'static str,
    pub speed: &'static str,
    pub color: &'static str,
    pub buttons_title: &'static str,
    pub record_key: &'static str,
    pub recording_wait: &'static str,
    pub system_title: &'static str,
    pub polling_rate: &'static str,
    pub debounce_label: &'static str,
    pub eeprom_dump: &'static str,
    pub export_btn: &'static str,
    pub import_btn: &'static str,
}

pub fn tr(lang: Lang) -> Texts {
    match lang {
        Lang::Ru => Texts {
            read_btn: "🔄 Прочитать",
            save_btn: "💾 Записать в мышь",
            tab_dpi: "🎯 Ступени DPI",
            tab_light: "🌈 Подсветка RGB",
            tab_buttons: "🖱 Кнопки",
            tab_system: "⚙ Система и дамп",
            scheme_hint: "Выбери кнопку на схеме",
            wired: "Кабель USB",
            wireless: "2.4 ГГц",
            disconnected: "Отключена",
            dpi_title: "Ступени чувствительности (PAW3104)",
            active_stages: "Активных ступеней:",
            profile: "Профиль",
            light_title: "Подсветка корпуса RGB",
            effect_mode: "Режим эффекта:",
            brightness: "Яркость (0–4):",
            speed: "Скорость (1–5):",
            color: "Цвет подсветки:",
            buttons_title: "Назначение 9 кнопок и шорткатов",
            record_key: "⌨ Записать клавишу",
            recording_wait: "Нажмите любую клавишу на клавиатуре (Esc — отмена)...",
            system_title: "Частота опроса, антидребезг и профили",
            polling_rate: "Частота опроса (Polling Rate):",
            debounce_label: "Задержка антидребезга (Debounce Time):",
            eeprom_dump: "Сырой дамп памяти мыши (0x0000..0x009F):",
            export_btn: "📤 Сохранить профиль",
            import_btn: "📥 Загрузить профиль",
        },
        Lang::En => Texts {
            read_btn: "🔄 Read",
            save_btn: "💾 Apply to Mouse",
            tab_dpi: "🎯 DPI Stages",
            tab_light: "🌈 RGB Lighting",
            tab_buttons: "🖱 Buttons",
            tab_system: "⚙ System & Dump",
            scheme_hint: "Click a button to remap",
            wired: "USB Wired",
            wireless: "2.4 GHz",
            disconnected: "Disconnected",
            dpi_title: "Sensitivity Stages (PAW3104)",
            active_stages: "Active stages:",
            profile: "Stage",
            light_title: "RGB Body Lighting",
            effect_mode: "Lighting mode:",
            brightness: "Brightness (0–4):",
            speed: "Speed (1–5):",
            color: "Lighting color:",
            buttons_title: "9-Button & Shortcut Mapping",
            record_key: "⌨ Record Key",
            recording_wait: "Press any key combination on your keyboard...",
            system_title: "Polling Rate, Debounce & Profiles",
            polling_rate: "Polling Rate:",
            debounce_label: "Click Debounce Time:",
            eeprom_dump: "Raw Mouse EEPROM Dump (0x0000..0x009F):",
            export_btn: "📤 Save Profile",
            import_btn: "📥 Load Profile",
        },
    }
}
