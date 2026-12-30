#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod i18n;
mod keymap;
mod mouse_view;
mod protocol;
mod sensor;
mod tray;

use clap::Parser;
use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, Rounding, Stroke};
use i18n::{tr, Lang};
use keymap::{egui_key_to_hid, egui_mods_to_hid};
use mouse_view::{draw_battery_icon, draw_connection_icon, draw_interactive_mouse};
use protocol::{ButtonAction, LightMode, MouseConfig, MouseConnection, PollingRate};
use std::{fs, path::PathBuf, time::{Duration, Instant}};
use tray::{AppTray, TrayAction};

#[derive(Parser, Debug)]
#[command(name = "eyooso-control", version, about = "E-YOOSO X-11 Control (GUI + CLI)")]
struct CliArgs {
    /// Применить профиль из JSON-файла без запуска GUI
    #[arg(long, value_name = "FILE")]
    profile: Option<PathBuf>,

    /// Сохранить текущие настройки мыши в JSON-файл и выйти
    #[arg(long, value_name = "FILE")]
    export: Option<PathBuf>,

    /// Быстро задать DPI активного профиля (200..8000) без запуска GUI
    #[arg(long)]
    dpi: Option<u16>,

    /// Быстро задать частоту опроса (125, 250, 500, 1000) без запуска GUI
    #[arg(long)]
    rate: Option<u16>,

    /// Режим подсветки (off, steady, breathing, neon, rainbow) без запуска GUI
    #[arg(long)]
    light: Option<String>,
}

#[derive(PartialEq, Eq)]
enum Tab {
    Dpi,
    Lighting,
    Buttons,
    System,
}

struct EyoosoApp {
    lang: Lang,
    tab: Tab,
    config: MouseConfig,
    status_msg: String,
    is_connected: bool,
    is_wireless: bool,
    battery: Option<u8>,
    selected_btn: Option<usize>,
    recording_btn: Option<usize>,
    profile_path: String,
    last_poll: Instant,
    tray: Option<AppTray>,
}

fn setup_custom_fonts(ctx: &egui::Context) {
    let candidates = [
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "C:\\Windows\\Fonts\\arial.ttf",
    ];

    for path in candidates {
        if let Ok(bytes) = fs::read(path) {
            let mut fonts = FontDefinitions::default();
            fonts
                .font_data
                .insert("custom_sans".to_owned(), FontData::from_owned(bytes));
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "custom_sans".to_owned());
            ctx.set_fonts(fonts);
            break;
        }
    }
}

fn apply_neon_theme(ctx: &egui::Context) {
    setup_custom_fonts(ctx);
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = Color32::from_rgb(15, 17, 23);
    visuals.window_fill = Color32::from_rgb(19, 22, 30);
    visuals.extreme_bg_color = Color32::from_rgb(11, 13, 18);

    visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(23, 26, 36);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(42, 47, 64));
    visuals.widgets.noninteractive.rounding = Rounding::same(8.0);

    visuals.widgets.inactive.bg_fill = Color32::from_rgb(29, 33, 46);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(48, 54, 74));
    visuals.widgets.inactive.rounding = Rounding::same(8.0);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(38, 44, 62);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, Color32::from_rgb(0, 210, 255));
    visuals.widgets.hovered.rounding = Rounding::same(8.0);

    visuals.widgets.active.bg_fill = Color32::from_rgb(0, 145, 190);
    visuals.widgets.active.rounding = Rounding::same(8.0);

    visuals.selection.bg_fill = Color32::from_rgb(0, 165, 215);
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::from_rgb(120, 235, 255));

    ctx.set_visuals(visuals);
}
impl EyoosoApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_neon_theme(&cc.egui_ctx);
        let default_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("eyooso-control");
        let _ = fs::create_dir_all(&default_dir);
        let default_profile = default_dir.join("default.json").to_string_lossy().into_owned();

        let mut app = Self {
            lang: Lang::Ru,
            tab: Tab::Dpi,
            config: MouseConfig::default(),
            status_msg: "Ready".into(),
            is_connected: false,
            is_wireless: false,
            battery: None,
            selected_btn: Some(0),
            recording_btn: None,
            profile_path: default_profile,
            last_poll: Instant::now(),
            tray: AppTray::new().ok(),
        };
        app.refresh_from_mouse();
        app
    }

    fn refresh_from_mouse(&mut self) {
        match MouseConnection::open() {
            Ok(conn) => {
                self.is_connected = true;
                self.is_wireless = conn.is_wireless;
                if let Ok((dpi_idx, pct)) = conn.read_live_status() {
                    self.battery = Some(pct);
                    self.config.active_dpi_idx = dpi_idx;
                }
                match conn.load_config() {
                    Ok(cfg) => {
                        self.config = cfg;
                        self.status_msg = match self.lang {
                            Lang::Ru => "Профиль загружен из памяти E-YOOSO X-11".into(),
                            Lang::En => "Profile loaded from E-YOOSO X-11 flash".into(),
                        };
                    }
                    Err(e) => self.status_msg = format!("Read error: {e}"),
                }
            }
            Err(e) => {
                self.is_connected = false;
                self.status_msg = e;
            }
        }
    }

    fn apply_to_mouse(&mut self) {
        match MouseConnection::open() {
            Ok(conn) => match conn.save_config(&self.config) {
                Ok(()) => {
                    self.status_msg = match self.lang {
                        Lang::Ru => "Настройки сохранены в память мыши!".into(),
                        Lang::En => "Settings saved to mouse flash!".into(),
                    };
                    if let Ok((_, pct)) = conn.read_live_status() {
                        self.battery = Some(pct);
                    }
                }
                Err(e) => self.status_msg = format!("Write error: {e}"),
            },
            Err(e) => self.status_msg = e,
        }
    }

    fn poll_hardware_and_tray(&mut self, ctx: &egui::Context) {
        // Обработка событий системного трея
        let action = self.tray.as_ref().and_then(|t| t.poll_event());
        if let Some(act) = action {
            match act {
                TrayAction::ShowWindow => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                TrayAction::SetDpi(new_dpi) => {
                    let idx = self.config.active_dpi_idx.min(7);
                    self.config.stages[idx].dpi = new_dpi;
                    self.apply_to_mouse();
                }
                TrayAction::Quit => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }

        // Живое отслеживание нажатий кнопки DPI на корпусе мыши раз в 500 мс
        if self.last_poll.elapsed() >= Duration::from_millis(500) {
            self.last_poll = Instant::now();
            if let Ok(conn) = MouseConnection::open() {
                self.is_connected = true;
                self.is_wireless = conn.is_wireless;
                if let Ok((dpi_idx, pct)) = conn.read_live_status() {
                    if dpi_idx < self.config.active_dpi_count {
                        self.config.active_dpi_idx = dpi_idx;
                    }
                    self.battery = Some(pct);
                    if let Some(tray) = &self.tray {
                        let cur_dpi = self.config.stages[self.config.active_dpi_idx.min(7)].dpi;
                        tray.update_status(Some(pct), cur_dpi);
                    }
                }
            }
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }
}

impl eframe::App for EyoosoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_hardware_and_tray(ctx);
        let t = tr(self.lang);

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("⚡ E-YOOSO X-11")
                        .size(18.0)
                        .strong()
                        .color(Color32::from_rgb(0, 220, 255)),
                );
                ui.separator();

                if self.is_connected {
                    let conn_color = Color32::from_rgb(70, 235, 140);
                    let mode = if self.is_wireless { t.wireless } else { t.wired };
                    draw_connection_icon(ui, self.is_wireless, conn_color);
                    ui.colored_label(conn_color, mode);
                    if let Some(pct) = self.battery {
                        ui.separator();
                        draw_battery_icon(ui, pct);
                        ui.label(format!("{pct}%"));
                    }
                } else {
                    ui.colored_label(Color32::from_rgb(255, 95, 95), format!("● {}", t.disconnected));
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let save_btn = egui::Button::new(
                        egui::RichText::new(t.save_btn)
                            .strong()
                            .color(Color32::WHITE),
                    )
                    .fill(Color32::from_rgb(0, 145, 195));

                    if ui.add(save_btn).clicked() {
                        self.apply_to_mouse();
                    }
                    if ui.button(t.read_btn).clicked() {
                        self.refresh_from_mouse();
                    }
                    if ui.button(format!("🌐 {}", self.lang.code())).clicked() {
                        self.lang = self.lang.toggle();
                    }
                });
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.tab, Tab::Dpi, t.tab_dpi);
                ui.selectable_value(&mut self.tab, Tab::Lighting, t.tab_light);
                ui.selectable_value(&mut self.tab, Tab::Buttons, t.tab_buttons);
                ui.selectable_value(&mut self.tab, Tab::System, t.tab_system);
            });
            ui.add_space(6.0);
        });

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.colored_label(Color32::from_rgb(150, 160, 185), &self.status_msg);
            });
            ui.add_space(4.0);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal_top(|ui| {
                egui::Frame::group(ui.style())
                    .fill(Color32::from_rgb(18, 21, 29))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(38, 43, 58)))
                    .rounding(Rounding::same(12.0))
                    .inner_margin(egui::Margin::symmetric(6.0, 10.0))
                    .show(ui, |ui| {
                        ui.set_width(224.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new("X-11 PRO")
                                    .strong()
                                    .color(Color32::from_rgb(0, 210, 255)),
                            );
                            ui.label(
                                egui::RichText::new(t.scheme_hint)
                                    .size(10.5)
                                    .color(Color32::from_rgb(120, 130, 155)),
                            );
                        });
                        ui.add_space(4.0);
                        if let Some(btn_idx) = draw_interactive_mouse(ui, &self.config, self.selected_btn, self.lang) {
                            self.selected_btn = Some(btn_idx);
                            self.tab = Tab::Buttons;
                        }
                    });

                ui.add_space(8.0);

                egui::Frame::group(ui.style())
                    .fill(Color32::from_rgb(18, 21, 29))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(38, 43, 58)))
                    .rounding(Rounding::same(12.0))
                    .inner_margin(egui::Margin::same(14.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.set_min_height(456.0);
                        ui.vertical(|ui| {
                            egui::ScrollArea::vertical().show(ui, |ui| match self.tab {
                                Tab::Dpi => self.ui_dpi(ui),
                                Tab::Lighting => self.ui_lighting(ui),
                                Tab::Buttons => self.ui_buttons(ui),
                                Tab::System => self.ui_system(ui),
                            });
                        });
                    });
            });
        });
    }
}
impl EyoosoApp {
    fn ui_dpi(&mut self, ui: &mut egui::Ui) {
        let t = tr(self.lang);
        ui.label(egui::RichText::new(t.dpi_title).size(17.0).strong());
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(t.active_stages);
            ui.add(egui::Slider::new(&mut self.config.active_dpi_count, 1..=8));
        });
        ui.add_space(10.0);

        if self.config.active_dpi_idx >= self.config.active_dpi_count {
            self.config.active_dpi_idx = self.config.active_dpi_count - 1;
        }

        for i in 0..self.config.active_dpi_count {
            let is_active = self.config.active_dpi_idx == i;
            let c = self.config.stages[i].color;
            let accent = Color32::from_rgb(c[0], c[1], c[2]);

            let frame = egui::Frame::group(ui.style())
                .fill(if is_active {
                    Color32::from_rgb(28, 34, 49)
                } else {
                    Color32::from_rgb(21, 24, 34)
                })
                .stroke(Stroke::new(
                    if is_active { 1.5_f32 } else { 1.0_f32 },
                    if is_active { accent } else { Color32::from_rgb(42, 47, 64) },
                ))
                .inner_margin(egui::Margin::symmetric(12.0, 8.0));

            frame.show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.radio_value(
                        &mut self.config.active_dpi_idx,
                        i,
                        egui::RichText::new(format!("{} {}", t.profile, i + 1)).strong(),
                    );
                    ui.add_space(8.0);

                    let stage = &mut self.config.stages[i];
                    let step = if stage.dpi <= 4000 { 100 } else { 200 };

                    if ui.button("−").clicked() && stage.dpi > 200 {
                        stage.dpi = stage.dpi.saturating_sub(step).max(200);
                    }

                    let slider_w = (ui.available_width() - 145.0).max(160.0);
                    ui.spacing_mut().slider_width = slider_w;
                    ui.add(
                        egui::Slider::new(&mut stage.dpi, 200..=8000)
                            .step_by(step as f64)
                            .suffix(" DPI"),
                    );

                    if ui.button("+").clicked() && stage.dpi < 8000 {
                        stage.dpi = (stage.dpi + step).min(8000);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.color_edit_button_srgb(&mut stage.color);
                    });
                });
            });
            ui.add_space(5.0);
        }
    }

    fn ui_lighting(&mut self, ui: &mut egui::Ui) {
        let t = tr(self.lang);
        ui.label(egui::RichText::new(t.light_title).size(17.0).strong());
        ui.add_space(10.0);

        egui::Frame::group(ui.style())
            .inner_margin(egui::Margin::same(14.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::Grid::new("lighting_grid")
                    .num_columns(2)
                    .spacing([20.0, 14.0])
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(t.effect_mode).strong());
                        egui::ComboBox::from_id_salt("light_mode_combo")
                            .width(240.0)
                            .selected_text(self.config.light_mode.label(self.lang))
                            .show_ui(ui, |ui| {
                                for mode in [
                                    LightMode::Off,
                                    LightMode::Steady,
                                    LightMode::Breathing,
                                    LightMode::Neon,
                                    LightMode::Rainbow,
                                ] {
                                    ui.selectable_value(
                                        &mut self.config.light_mode,
                                        mode,
                                        mode.label(self.lang),
                                    );
                                }
                            });
                        ui.end_row();

                        ui.label(egui::RichText::new(t.brightness).strong());
                        ui.spacing_mut().slider_width = 240.0;
                        ui.add(egui::Slider::new(&mut self.config.light_brightness, 0..=4));
                        ui.end_row();

                        ui.label(egui::RichText::new(t.speed).strong());
                        ui.spacing_mut().slider_width = 240.0;
                        ui.add(egui::Slider::new(&mut self.config.light_speed, 1..=5));
                        ui.end_row();

                        ui.label(egui::RichText::new(t.color).strong());
                        ui.horizontal(|ui| {
                            ui.color_edit_button_srgb(&mut self.config.light_color);
                            let [r, g, b] = self.config.light_color;
                            ui.monospace(format!("#{r:02X}{g:02X}{b:02X}"));
                        });
                        ui.end_row();
                    });
            });
    }
    fn ui_buttons(&mut self, ui: &mut egui::Ui) {
        let t = tr(self.lang);
        ui.label(egui::RichText::new(t.buttons_title).size(17.0).strong());
        ui.add_space(6.0);

        if let Some(target_idx) = self.recording_btn {
            egui::Frame::group(ui.style())
                .fill(Color32::from_rgb(45, 36, 18))
                .stroke(Stroke::new(1.2_f32, Color32::from_rgb(255, 195, 50)))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.colored_label(Color32::from_rgb(255, 215, 90), t.recording_wait);
                });
            ui.add_space(6.0);

            let captured = ui.input(|i| {
                let mods = egui_mods_to_hid(i.modifiers);
                for event in &i.events {
                    if let egui::Event::Key { key, pressed: true, .. } = event {
                        if let Some(hid_key) = egui_key_to_hid(*key) {
                            return Some((mods, hid_key));
                        }
                    }
                }
                None
            });

            if let Some((mods, hid_key)) = captured {
                self.config.buttons[target_idx] = ButtonAction::CustomKey { mods, key: hid_key };
                self.recording_btn = None;
            }
        }

        let button_slots: [(usize, &str, &str); 9] = [
            (0, "1. Левая кнопка (ЛКМ)", "1. Left Click"),
            (1, "2. Правая кнопка (ПКМ)", "2. Right Click"),
            (2, "3. Колесо (СКМ)", "3. Middle Click"),
            (4, "4. Боковая (Вперёд)", "4. Side Forward"),
            (3, "5. Боковая (Назад)", "5. Side Back"),
            (8, "6. Кнопка Fire (у ЛКМ)", "6. Fire Button"),
            (6, "7. Кнопка DPI+", "7. DPI+ Button"),
            (7, "8. Кнопка DPI-", "8. DPI- Button"),
            (9, "9. Нижняя кнопка (Доп)", "9. Bottom Extra"),
        ];

        let presets = [
            ButtonAction::LeftClick,
            ButtonAction::RightClick,
            ButtonAction::MiddleClick,
            ButtonAction::Forward,
            ButtonAction::Back,
            ButtonAction::DpiCycle,
            ButtonAction::DpiPlus,
            ButtonAction::DpiMinus,
            ButtonAction::TripleFire,
            ButtonAction::VolumeUp,
            ButtonAction::VolumeDown,
            ButtonAction::PlayPause,
            ButtonAction::KeyCtrlC,
            ButtonAction::KeyCtrlV,
            ButtonAction::KeyCtrlZ,
            ButtonAction::KeyAltTab,
            ButtonAction::KeyWinD,
            ButtonAction::KeySpace,
            ButtonAction::KeyEnter,
            ButtonAction::KeyEsc,
            ButtonAction::KeyF5,
            ButtonAction::KeyF11,
            ButtonAction::Disabled,
        ];

        egui::Grid::new("buttons_mapping_grid")
            .num_columns(3)
            .spacing([12.0, 6.0])
            .striped(true)
            .show(ui, |ui| {
                for &(idx, name_ru, name_en) in &button_slots {
                    let name = if self.lang == Lang::Ru { name_ru } else { name_en };
                    let is_sel = self.selected_btn == Some(idx);
                    let is_rec = self.recording_btn == Some(idx);

                    let lbl = ui.add_sized(
                        [210.0, 26.0],
                        egui::SelectableLabel::new(is_sel, egui::RichText::new(name).strong()),
                    );
                    if lbl.clicked() {
                        self.selected_btn = Some(idx);
                    }

                    egui::ComboBox::from_id_salt(format!("btn_combo_{idx}"))
                        .width(230.0)
                        .selected_text(self.config.buttons[idx].display_label(self.lang))
                        .show_ui(ui, |ui| {
                            for &preset in &presets {
                                ui.selectable_value(
                                    &mut self.config.buttons[idx],
                                    preset,
                                    preset.display_label(self.lang),
                                );
                            }
                        });

                    let rec_text = if is_rec { "⏺ ..." } else { t.record_key };
                    let rec_btn = egui::Button::new(rec_text).min_size(egui::vec2(145.0, 26.0));
                    if ui.add(rec_btn).clicked() {
                        self.selected_btn = Some(idx);
                        self.recording_btn = if is_rec { None } else { Some(idx) };
                    }

                    ui.end_row();
                }
            });
    }
    fn ui_system(&mut self, ui: &mut egui::Ui) {
        let t = tr(self.lang);
        ui.label(egui::RichText::new(t.system_title).size(17.0).strong());
        ui.add_space(10.0);

        egui::Frame::group(ui.style())
            .inner_margin(egui::Margin::same(12.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new(t.polling_rate).strong());
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    for rate in [
                        PollingRate::Hz125,
                        PollingRate::Hz250,
                        PollingRate::Hz500,
                        PollingRate::Hz1000,
                    ] {
                        ui.selectable_value(&mut self.config.polling_rate, rate, rate.label(self.lang));
                        ui.add_space(8.0);
                    }
                });

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(t.debounce_label).strong());
                    ui.spacing_mut().slider_width = 220.0;
                    ui.add(egui::Slider::new(&mut self.config.debounce_ms, 2..=20).suffix(" ms"));
                });
            });

        ui.add_space(10.0);

        egui::Frame::group(ui.style())
            .inner_margin(egui::Margin::same(12.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new("JSON Профиль / Profile File:").strong());
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.profile_path)
                        .desired_width(ui.available_width()),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(t.export_btn).clicked() {
                        match serde_json::to_string_pretty(&self.config) {
                            Ok(json) => match fs::write(&self.profile_path, json) {
                                Ok(()) => self.status_msg = format!("Saved to {}", self.profile_path),
                                Err(e) => self.status_msg = format!("File error: {e}"),
                            },
                            Err(e) => self.status_msg = format!("JSON error: {e}"),
                        }
                    }
                    if ui.button(t.import_btn).clicked() {
                        match fs::read_to_string(&self.profile_path) {
                            Ok(json) => match serde_json::from_str::<MouseConfig>(&json) {
                                Ok(mut loaded) => {
                                    loaded.raw_eeprom = self.config.raw_eeprom;
                                    self.config = loaded;
                                    self.status_msg = format!("Loaded from {}", self.profile_path);
                                }
                                Err(e) => self.status_msg = format!("JSON parse error: {e}"),
                            },
                            Err(e) => self.status_msg = format!("Read file error: {e}"),
                        }
                    }
                });
            });

        ui.add_space(10.0);

        egui::CollapsingHeader::new(t.eeprom_dump)
            .default_open(false)
            .show(ui, |ui| {
                let mut dump_text = String::new();
                for (row, chunk) in self.config.raw_eeprom.chunks(16).enumerate() {
                    dump_text.push_str(&format!("0x{:04X}: ", row * 16));
                    for b in chunk {
                        dump_text.push_str(&format!("{b:02X} "));
                    }
                    dump_text.push('\n');
                }

                ui.add(
                    egui::TextEdit::multiline(&mut dump_text)
                        .font(egui::TextStyle::Monospace)
                        .desired_width(f32::INFINITY)
                        .desired_rows(8),
                );
            });
    }
}
fn run_cli(args: &CliArgs) -> Result<bool, String> {
    if args.profile.is_none()
        && args.export.is_none()
        && args.dpi.is_none()
        && args.rate.is_none()
        && args.light.is_none()
    {
        return Ok(false);
    }

    let conn = MouseConnection::open()?;
    let mut cfg = conn.load_config()?;

    if let Some(export_path) = &args.export {
        let json = serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?;
        fs::write(export_path, json).map_err(|e| e.to_string())?;
        println!("Exported profile to {:?}", export_path);
        return Ok(true);
    }

    if let Some(profile_path) = &args.profile {
        let json = fs::read_to_string(profile_path).map_err(|e| e.to_string())?;
        let mut loaded: MouseConfig = serde_json::from_str(&json).map_err(|e| e.to_string())?;
        loaded.raw_eeprom = cfg.raw_eeprom;
        cfg = loaded;
    }

    if let Some(dpi) = args.dpi {
        let idx = cfg.active_dpi_idx.min(7);
        cfg.stages[idx].dpi = dpi.clamp(200, 8000);
    }

    if let Some(rate) = args.rate {
        cfg.polling_rate = PollingRate::from_hz(rate)
            .ok_or_else(|| "Unsupported polling rate (use 125, 250, 500, or 1000)".to_string())?;
    }

    if let Some(light) = &args.light {
        cfg.light_mode = match light.to_lowercase().as_str() {
            "off" => LightMode::Off,
            "steady" => LightMode::Steady,
            "breathing" => LightMode::Breathing,
            "neon" => LightMode::Neon,
            "rainbow" => LightMode::Rainbow,
            _ => return Err("Unknown light mode (use off, steady, breathing, neon, rainbow)".into()),
        };
    }

    conn.save_config(&cfg)?;
    println!("Applied settings to E-YOOSO X-11!");
    Ok(true)
}

fn main() -> eframe::Result<()> {
    let args = CliArgs::parse();
    match run_cli(&args) {
        Ok(true) => return Ok(()),
        Ok(false) => {}
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1040.0, 600.0])
            .with_min_inner_size([960.0, 540.0]),
        ..Default::default()
    };

    eframe::run_native(
        "E-YOOSO X-11 Control",
        options,
        Box::new(|cc| Ok(Box::new(EyoosoApp::new(cc)))),
    )
}
