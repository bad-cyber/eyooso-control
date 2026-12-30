use crate::i18n::Lang;
use crate::protocol::{LightMode, MouseConfig};
use eframe::egui::{self, Color32, Pos2, Rect, Rounding, Sense, Stroke, Vec2};
use std::time::Duration;

pub fn draw_connection_icon(ui: &mut egui::Ui, is_wireless: bool, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(18.0, 16.0), Sense::hover());
    let p = ui.painter_at(rect);
    let c = rect.center();

    if is_wireless {
        p.circle_filled(Pos2::new(c.x, c.y + 4.0), 2.0, color);
        for r in [5.5_f32, 9.5_f32] {
            let pts: Vec<Pos2> = (-50..=50)
                .step_by(10)
                .map(|deg| {
                    let rad = (deg as f32 - 90.0).to_radians();
                    Pos2::new(c.x + r * rad.cos(), c.y + 4.0 + r * rad.sin())
                })
                .collect();
            p.add(egui::Shape::line(pts, Stroke::new(1.5_f32, color)));
        }
    } else {
        let plug = Rect::from_center_size(Pos2::new(c.x, c.y + 1.0), Vec2::new(10.0, 8.0));
        p.rect_stroke(plug, Rounding::same(1.5), Stroke::new(1.4_f32, color));
        p.line_segment(
            [Pos2::new(c.x - 2.5, plug.top()), Pos2::new(c.x - 2.5, plug.top() - 3.5)],
            Stroke::new(1.4_f32, color),
        );
        p.line_segment(
            [Pos2::new(c.x + 2.5, plug.top()), Pos2::new(c.x + 2.5, plug.top() - 3.5)],
            Stroke::new(1.4_f32, color),
        );
        p.line_segment(
            [Pos2::new(c.x, plug.bottom()), Pos2::new(c.x, plug.bottom() + 3.5)],
            Stroke::new(1.4_f32, color),
        );
    }
}

pub fn draw_battery_icon(ui: &mut egui::Ui, pct: u8) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(26.0, 14.0), Sense::hover());
    let p = ui.painter_at(rect);

    let fill_color = if pct > 50 {
        Color32::from_rgb(75, 230, 135)
    } else if pct > 20 {
        Color32::from_rgb(245, 195, 65)
    } else {
        Color32::from_rgb(255, 85, 85)
    };

    let body = Rect::from_min_size(Pos2::new(rect.left() + 1.0, rect.top() + 2.0), Vec2::new(21.0, 10.0));
    p.rect_stroke(body, Rounding::same(2.0), Stroke::new(1.3_f32, Color32::from_rgb(170, 180, 200)));

    let cap = Rect::from_min_size(Pos2::new(body.right() + 1.0, rect.top() + 4.5), Vec2::new(2.2, 5.0));
    p.rect_filled(cap, Rounding::same(1.0), Color32::from_rgb(170, 180, 200));

    let inner_max_w = body.width() - 4.0;
    let fill_w = (inner_max_w * (pct.min(100) as f32 / 100.0)).max(2.0);
    let fill_rect = Rect::from_min_size(
        Pos2::new(body.left() + 2.0, body.top() + 2.0),
        Vec2::new(fill_w, body.height() - 4.0),
    );
    p.rect_filled(fill_rect, Rounding::same(1.0), fill_color);
}

pub fn compute_live_rgb(cfg: &MouseConfig, time: f64) -> Color32 {
    if cfg.light_mode == LightMode::Off {
        return Color32::from_rgb(48, 55, 72);
    }

    let bright_factor = if cfg.light_brightness == 0 {
        0.65
    } else {
        (cfg.light_brightness as f32 / 4.0).clamp(0.4, 1.0)
    };
    let speed = (cfg.light_speed.max(1) as f64) * 0.25;

    let [r, g, b] = match cfg.light_mode {
        LightMode::Off => [0, 0, 0],
        LightMode::Steady => cfg.light_color,
        LightMode::Breathing => {
            let pulse = (((time * speed * 1.5).sin() + 1.0) * 0.5) as f32;
            let k = 0.35 + 0.65 * pulse;
            [
                (cfg.light_color[0] as f32 * k) as u8,
                (cfg.light_color[1] as f32 * k) as u8,
                (cfg.light_color[2] as f32 * k) as u8,
            ]
        }
        LightMode::Neon | LightMode::Rainbow => {
            let hue = ((time * speed * 0.15) % 1.0) as f32;
            hsv_to_rgb(hue, 0.85, 1.0)
        }
    };

    Color32::from_rgb(
        (r as f32 * bright_factor) as u8,
        (g as f32 * bright_factor) as u8,
        (b as f32 * bright_factor) as u8,
    )
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let i = (h * 6.0).floor() as i32;
    let f = h * 6.0 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);

    let (r, g, b) = match i.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    [(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8]
}
struct PolyButton {
    eeprom_idx: usize,
    short_label: &'static str,
    full_name: &'static str,
    pts: Vec<Pos2>,
    label_pos: Pos2,
}

pub fn draw_interactive_mouse(
    ui: &mut egui::Ui,
    cfg: &MouseConfig,
    selected_btn: Option<usize>,
    lang: Lang,
) -> Option<usize> {
    let desired_size = Vec2::new(178.0, 405.0);
    let (rect, _) = ui.allocate_exact_size(desired_size, Sense::hover());
    let p = ui.painter_at(rect);

    let time = ui.input(|i| i.time);
    if matches!(cfg.light_mode, LightMode::Breathing | LightMode::Neon | LightMode::Rainbow) {
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    }

    let rgb_color = compute_live_rgb(cfg, time);
    let dpi_c = cfg.stages[cfg.active_dpi_idx.min(7)].color;
    let dpi_color = Color32::from_rgb(dpi_c[0], dpi_c[1], dpi_c[2]);

    let cx = rect.center().x + 3.0;
    let top = rect.top() + 8.0;

    let outer_pts = vec![
        Pos2::new(cx - 58.0, top + 12.0),
        Pos2::new(cx, top + 5.0),
        Pos2::new(cx + 60.0, top + 12.0),
        Pos2::new(cx + 79.0, top + 78.0),
        Pos2::new(cx + 77.0, top + 168.0),
        Pos2::new(cx + 85.0, top + 258.0),
        Pos2::new(cx + 64.0, top + 326.0),
        Pos2::new(cx, top + 345.0),
        Pos2::new(cx - 66.0, top + 324.0),
        Pos2::new(cx - 81.0, top + 246.0),
        Pos2::new(cx - 69.0, top + 165.0),
        Pos2::new(cx - 78.0, top + 84.0),
    ];
    p.add(egui::Shape::convex_polygon(
        outer_pts,
        rgb_color.gamma_multiply(0.10),
        Stroke::new(1.5_f32, rgb_color.gamma_multiply(0.45)),
    ));

    let shell_pts = vec![
        Pos2::new(cx - 55.0, top + 15.0),
        Pos2::new(cx, top + 9.0),
        Pos2::new(cx + 57.0, top + 15.0),
        Pos2::new(cx + 75.0, top + 78.0),
        Pos2::new(cx + 73.0, top + 168.0),
        Pos2::new(cx + 81.0, top + 256.0),
        Pos2::new(cx + 61.0, top + 321.0),
        Pos2::new(cx, top + 339.0),
        Pos2::new(cx - 63.0, top + 319.0),
        Pos2::new(cx - 77.0, top + 245.0),
        Pos2::new(cx - 65.0, top + 165.0),
        Pos2::new(cx - 74.0, top + 84.0),
    ];
    p.add(egui::Shape::convex_polygon(
        shell_pts,
        Color32::from_rgb(24, 28, 38),
        Stroke::new(1.5_f32, Color32::from_rgb(60, 68, 90)),
    ));

    let palm_pts = vec![
        Pos2::new(cx - 56.0, top + 114.0),
        Pos2::new(cx - 16.0, top + 178.0),
        Pos2::new(cx + 16.0, top + 178.0),
        Pos2::new(cx + 64.0, top + 114.0),
        Pos2::new(cx + 72.0, top + 248.0),
        Pos2::new(cx + 52.0, top + 310.0),
        Pos2::new(cx, top + 326.0),
        Pos2::new(cx - 54.0, top + 308.0),
        Pos2::new(cx - 68.0, top + 242.0),
    ];
    p.add(egui::Shape::convex_polygon(
        palm_pts,
        Color32::from_rgb(29, 34, 46),
        Stroke::new(1.0_f32, Color32::from_rgb(44, 50, 68)),
    ));

    let left_led = vec![
        Pos2::new(cx - 67.0, top + 88.0),
        Pos2::new(cx - 61.0, top + 165.0),
        Pos2::new(cx - 72.0, top + 245.0),
        Pos2::new(cx - 57.0, top + 312.0),
    ];
    let right_led = vec![
        Pos2::new(cx + 69.0, top + 86.0),
        Pos2::new(cx + 67.0, top + 168.0),
        Pos2::new(cx + 75.0, top + 252.0),
        Pos2::new(cx + 56.0, top + 312.0),
    ];
    p.add(egui::Shape::line(left_led, Stroke::new(2.2_f32, rgb_color)));
    p.add(egui::Shape::line(right_led, Stroke::new(2.2_f32, rgb_color)));

    let island = vec![
        Pos2::new(cx - 16.0, top + 14.0),
        Pos2::new(cx + 16.0, top + 14.0),
        Pos2::new(cx + 14.0, top + 174.0),
        Pos2::new(cx - 14.0, top + 174.0),
    ];
    p.add(egui::Shape::convex_polygon(
        island,
        Color32::from_rgb(14, 16, 23),
        Stroke::new(1.0_f32, Color32::from_rgb(48, 55, 74)),
    ));
    let buttons = vec![
        PolyButton {
            eeprom_idx: 0,
            short_label: "ЛКМ",
            full_name: "1. Левая кнопка (ЛКМ)",
            pts: vec![
                Pos2::new(cx - 50.0, top + 19.0),
                Pos2::new(cx - 18.0, top + 15.0),
                Pos2::new(cx - 17.0, top + 114.0),
                Pos2::new(cx - 56.0, top + 106.0),
                Pos2::new(cx - 54.0, top + 76.0),
            ],
            label_pos: Pos2::new(cx - 36.0, top + 65.0),
        },
        PolyButton {
            eeprom_idx: 1,
            short_label: "ПКМ",
            full_name: "2. Правая кнопка (ПКМ)",
            pts: vec![
                Pos2::new(cx + 18.0, top + 15.0),
                Pos2::new(cx + 53.0, top + 19.0),
                Pos2::new(cx + 69.0, top + 78.0),
                Pos2::new(cx + 65.0, top + 106.0),
                Pos2::new(cx + 17.0, top + 114.0),
            ],
            label_pos: Pos2::new(cx + 42.0, top + 65.0),
        },
        PolyButton {
            eeprom_idx: 2,
            short_label: "СКМ",
            full_name: "3. Колесо прокрутки (СКМ)",
            pts: vec![
                Pos2::new(cx - 9.0, top + 24.0),
                Pos2::new(cx + 9.0, top + 24.0),
                Pos2::new(cx + 9.0, top + 68.0),
                Pos2::new(cx - 9.0, top + 68.0),
            ],
            label_pos: Pos2::new(cx, top + 46.0),
        },
        PolyButton {
            eeprom_idx: 6,
            short_label: "DPI+",
            full_name: "7. Кнопка DPI+",
            pts: vec![
                Pos2::new(cx - 11.0, top + 76.0),
                Pos2::new(cx + 11.0, top + 76.0),
                Pos2::new(cx + 11.0, top + 101.0),
                Pos2::new(cx - 11.0, top + 101.0),
            ],
            label_pos: Pos2::new(cx, top + 88.5),
        },
        PolyButton {
            eeprom_idx: 7,
            short_label: "DPI-",
            full_name: "8. Кнопка DPI-",
            pts: vec![
                Pos2::new(cx - 11.0, top + 107.0),
                Pos2::new(cx + 11.0, top + 107.0),
                Pos2::new(cx + 11.0, top + 132.0),
                Pos2::new(cx - 11.0, top + 132.0),
            ],
            label_pos: Pos2::new(cx, top + 119.5),
        },
        PolyButton {
            eeprom_idx: 9,
            short_label: "Доп",
            full_name: "9. Нижняя кнопка (за DPI-)",
            pts: vec![
                Pos2::new(cx - 10.0, top + 138.0),
                Pos2::new(cx + 10.0, top + 138.0),
                Pos2::new(cx + 10.0, top + 163.0),
                Pos2::new(cx - 10.0, top + 163.0),
            ],
            label_pos: Pos2::new(cx, top + 150.5),
        },
        PolyButton {
            eeprom_idx: 8,
            short_label: "Fire",
            full_name: "6. Кнопка тройного клика (у ЛКМ)",
            pts: vec![
                Pos2::new(cx - 63.0, top + 24.0),
                Pos2::new(cx - 53.0, top + 21.0),
                Pos2::new(cx - 57.0, top + 74.0),
                Pos2::new(cx - 70.0, top + 76.0),
            ],
            label_pos: Pos2::new(cx - 61.0, top + 49.0),
        },
        PolyButton {
            eeprom_idx: 4,
            short_label: "Бок 1",
            full_name: "4. Боковая с пупырками (Вперёд)",
            pts: vec![
                Pos2::new(cx - 70.0, top + 116.0),
                Pos2::new(cx - 57.0, top + 119.0),
                Pos2::new(cx - 54.0, top + 166.0),
                Pos2::new(cx - 64.0, top + 166.0),
            ],
            label_pos: Pos2::new(cx - 62.0, top + 142.0),
        },
        PolyButton {
            eeprom_idx: 3,
            short_label: "Бок 2",
            full_name: "5. Боковая гладкая (Назад)",
            pts: vec![
                Pos2::new(cx - 64.0, top + 172.0),
                Pos2::new(cx - 54.0, top + 172.0),
                Pos2::new(cx - 58.0, top + 220.0),
                Pos2::new(cx - 70.0, top + 222.0),
            ],
            label_pos: Pos2::new(cx - 62.0, top + 197.0),
        },
    ];
    let mut clicked = None;

    for btn in buttons {
        let bbox = Rect::from_points(&btn.pts);
        let resp = ui.interact(bbox, ui.id().with(("poly_btn", btn.eeprom_idx)), Sense::click());
        let is_selected = selected_btn == Some(btn.eeprom_idx);
        let is_hovered = resp.hovered();

        if resp.clicked() {
            clicked = Some(btn.eeprom_idx);
        }

        let fill = if btn.eeprom_idx == 2 {
            dpi_color.gamma_multiply(0.8)
        } else if is_selected {
            Color32::from_rgb(0, 185, 245).gamma_multiply(0.35)
        } else if is_hovered {
            Color32::from_rgb(56, 65, 88)
        } else {
            Color32::from_rgb(34, 39, 54)
        };

        let border = if is_selected {
            Stroke::new(1.8_f32, Color32::from_rgb(0, 225, 255))
        } else if is_hovered {
            Stroke::new(1.5_f32, rgb_color)
        } else {
            Stroke::new(1.0_f32, Color32::from_rgb(68, 77, 98))
        };

        p.add(egui::Shape::convex_polygon(btn.pts, fill, border));

        if btn.eeprom_idx == 2 {
            for dy in [-13.0_f32, -6.5, 0.0, 6.5, 13.0] {
                p.line_segment(
                    [
                        Pos2::new(cx - 6.0, btn.label_pos.y + dy),
                        Pos2::new(cx + 6.0, btn.label_pos.y + dy),
                    ],
                    Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 160)),
                );
            }
        } else if btn.eeprom_idx == 4 {
            for row in [-10.0_f32, 0.0, 10.0] {
                for col in [-2.5_f32, 2.5] {
                    p.circle_filled(
                        Pos2::new(btn.label_pos.x + col, btn.label_pos.y + row),
                        1.1,
                        Color32::from_rgb(175, 185, 210),
                    );
                }
            }
        } else {
            let font_size = if btn.short_label.len() > 3 { 8.5 } else { 9.5 };
            p.text(
                btn.label_pos,
                egui::Align2::CENTER_CENTER,
                btn.short_label,
                egui::FontId::proportional(font_size),
                Color32::from_rgb(230, 236, 248),
            );
        }

        resp.on_hover_text(format!("{}: {}", btn.full_name, cfg.buttons[btn.eeprom_idx].label(lang)));
    }

    p.text(
        Pos2::new(cx, top + 275.0),
        egui::Align2::CENTER_CENTER,
        "E-YOOSO",
        egui::FontId::proportional(11.0),
        rgb_color.gamma_multiply(0.9),
    );

    let active_dpi = cfg.stages[cfg.active_dpi_idx.min(7)].dpi;
    let badge_rect = Rect::from_center_size(Pos2::new(cx - 2.0, rect.bottom() - 16.0), Vec2::new(150.0, 24.0));
    p.rect_filled(badge_rect, Rounding::same(8.0), Color32::from_rgb(22, 26, 36));
    p.rect_stroke(badge_rect, Rounding::same(8.0), Stroke::new(1.2_f32, dpi_color));
    p.text(
        badge_rect.center(),
        egui::Align2::CENTER_CENTER,
        format!("DPI: {active_dpi}"),
        egui::FontId::proportional(13.0),
        Color32::WHITE,
    );

    clicked
}
