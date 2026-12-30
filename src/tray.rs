use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, TrayIcon, TrayIconBuilder,
};

pub enum TrayAction {
    ShowWindow,
    SetDpi(u16),
    Quit,
}

pub struct AppTray {
    _tray: TrayIcon,
    id_show: tray_icon::menu::MenuId,
    id_dpi_800: tray_icon::menu::MenuId,
    id_dpi_1600: tray_icon::menu::MenuId,
    id_dpi_3200: tray_icon::menu::MenuId,
    id_quit: tray_icon::menu::MenuId,
    item_status: MenuItem,
}

impl AppTray {
    pub fn new() -> Result<Self, String> {
        #[cfg(target_os = "linux")]
        gtk::init().map_err(|e| format!("GTK init error: {e}"))?;
        let menu = Menu::new();
        let item_status = MenuItem::new("E-YOOSO X-11", false, None);
        let item_show = MenuItem::new("Открыть окно / Show", true, None);
        let item_800 = MenuItem::new("DPI: 800 (Office)", true, None);
        let item_1600 = MenuItem::new("DPI: 1600 (Gaming)", true, None);
        let item_3200 = MenuItem::new("DPI: 3200 (Fast)", true, None);
        let item_quit = MenuItem::new("Выход / Quit", true, None);

        let id_show = item_show.id().clone();
        let id_dpi_800 = item_800.id().clone();
        let id_dpi_1600 = item_1600.id().clone();
        let id_dpi_3200 = item_3200.id().clone();
        let id_quit = item_quit.id().clone();

        let _ = menu.append(&item_status);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&item_show);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&item_800);
        let _ = menu.append(&item_1600);
        let _ = menu.append(&item_3200);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&item_quit);

        // Генерируем неоновую иконку 32x32 RGBA для системного лотка
        let mut rgba = vec![0u8; 32 * 32 * 4];
        for y in 0..32 {
            for x in 0..32 {
                let idx = (y * 32 + x) * 4;
                let in_body = (8..=23).contains(&x) && (3..=28).contains(&y);
                let is_border = in_body && (x == 8 || x == 23 || y == 3 || y == 28);
                let is_wheel = (15..=16).contains(&x) && (7..=13).contains(&y);
                if is_border || is_wheel {
                    rgba[idx] = 0;
                    rgba[idx + 1] = 220;
                    rgba[idx + 2] = 255;
                    rgba[idx + 3] = 255;
                } else if in_body {
                    rgba[idx] = 22;
                    rgba[idx + 1] = 26;
                    rgba[idx + 2] = 36;
                    rgba[idx + 3] = 255;
                }
            }
        }

        let icon = Icon::from_rgba(rgba, 32, 32).map_err(|e| format!("Tray icon error: {e}"))?;
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("E-YOOSO X-11 Control")
            .with_icon(icon)
            .build()
            .map_err(|e| format!("Tray build error: {e}"))?;

        Ok(Self {
            _tray: tray,
            id_show,
            id_dpi_800,
            id_dpi_1600,
            id_dpi_3200,
            id_quit,
            item_status,
        })
    }

    pub fn update_status(&self, battery: Option<u8>, dpi: u16) {
        let text = match battery {
            Some(pct) => format!("E-YOOSO X-11 | {pct}% | {dpi} DPI"),
            None => format!("E-YOOSO X-11 | {dpi} DPI"),
        };
        self.item_status.set_text(text);
    }

    pub fn poll_event(&self) -> Option<TrayAction> {
        if let Ok(event) = MenuEvent::receiver().try_recv() {
            if event.id == self.id_show {
                return Some(TrayAction::ShowWindow);
            } else if event.id == self.id_dpi_800 {
                return Some(TrayAction::SetDpi(800));
            } else if event.id == self.id_dpi_1600 {
                return Some(TrayAction::SetDpi(1600));
            } else if event.id == self.id_dpi_3200 {
                return Some(TrayAction::SetDpi(3200));
            } else if event.id == self.id_quit {
                return Some(TrayAction::Quit);
            }
        }
        None
    }
}
