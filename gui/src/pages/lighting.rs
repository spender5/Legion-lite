//! Lighting page: keyboard backlight and chassis LED brightness, with a live
//! preview that reflects the real sysfs brightness values.

use crate::app::App;
use crate::backend::Job;
use crate::theme::*;
use crate::widgets::*;
use eframe::egui::{self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};
use legion_core::Led;

impl App {
    pub(crate) fn page_lighting(&mut self, ui: &mut Ui) {
        page_title(ui, "Keyboard", "Brightness control for the LEDs exposed by the driver");
        ui.add_space(8.0);
        let leds = self.snap.leds.clone();

        if leds.is_empty() {
            card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 21.0, alpha(ac(), 22));
                    draw_icon(ui.painter(), Icon::Light, rect.center(), 10.0, ac());
                    ui.vertical(|ui| {
                        ui.add(egui::Label::new(
                            RichText::new("No controllable LEDs").font(font_semibold(15.0)).color(TEXT),
                        ));
                        label_wrapped(
                            ui,
                            "The driver does not expose keyboard or chassis LEDs on this model.",
                            11.5,
                            MUTED,
                        );
                    });
                });
            });
            ui.add_space(14.0);
            self.lighting_about(ui);
            return;
        }

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "Keyboard preview", Some("single-zone white backlight"));
            ui.add_space(8.0);
            // LOQVerse-style full keyboard deck, lit by the real keyboard
            // brightness fraction (no RGB colours are available on Linux).
            let kbd_frac = led_fraction(&leds, &["kbd", "keyboard"]).unwrap_or(0.0);
            let (brett, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 300.0), Sense::hover());
            paint_keyboard_board(
                ui.painter(),
                brett,
                kbd_frac,
                Color32::from_rgb(232, 236, 245),
            );
            ui.add_space(6.0);
            label_wrapped(
                ui,
                "Preview only reflects brightness. Per-key RGB effects and colours are not exposed by the Linux driver.",
                10.5,
                FAINT,
            );
            ui.add_space(10.0);
            divider(ui);
            ui.add_space(10.0);
            section_header(ui, "Lighting preview", Some("reflects live brightness values"));
            ui.add_space(8.0);
            lighting_preview(ui, &leds);
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                for led in &leds {
                    let pct = if led.max > 0 {
                        (led.brightness as f32 / led.max as f32 * 100.0).round() as u32
                    } else {
                        0
                    };
                    let color = if led.brightness == 0 { MUTED } else { ac() };
                    chip(ui, format!("{} {}%", led.label, pct), color, Some(Icon::Light));
                }
            });
        });

        ui.add_space(14.0);
        ui.columns(2, |cols| {
            for (i, led) in leds.iter().enumerate() {
                self.led_card(&mut cols[i % 2], led);
            }
        });

        ui.add_space(14.0);
        self.lighting_about(ui);
    }

    fn lighting_about(&mut self, ui: &mut Ui) {
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, "About lighting support", None);
            ui.add_space(6.0);
            label_wrapped(
                ui,
                "The legion_laptop driver exposes brightness for the keyboard backlight, lid \
                 logo and rear I/O light where the firmware provides them. Brightness is written \
                 through the privileged helper, so the first change may ask for authentication. \
                 Per-key RGB effects and colour control are not part of this sysfs interface.",
                11.2,
                TEXT_SOFT,
            );
        });
    }

    fn led_card(&mut self, ui: &mut Ui, led: &Led) {
        let id = led.id.clone();
        let max = led.max.max(1) as u32;
        // When no write is in flight, follow the hardware value. This picks up
        // external changes and reverts the slider after a failed write.
        if !self.writer.busy() {
            self.led_draft.insert(id.clone(), led.brightness);
        }
        let mut draft = *self.led_draft.get(&id).unwrap_or(&led.brightness) as u32;
        let mut send: Option<u8> = None;
        let accent = ac();

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                let p = ui.painter();
                p.circle_filled(rect.center(), 17.0, alpha(accent, 24));
                p.circle_stroke(rect.center(), 17.0, Stroke::new(1.0_f32, alpha(accent, 120)));
                draw_icon(p, Icon::Light, rect.center(), 8.0, accent);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.add(egui::Label::new(
                        RichText::new(&led.label).font(font_semibold(13.5)).color(TEXT),
                    ));
                    label(ui, &led.id, 9.2, FAINT);
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    chip(
                        ui,
                        format!("{draft} / {max}"),
                        if draft == 0 { MUTED } else { accent },
                        Some(Icon::Light),
                    );
                });
            });
            ui.add_space(12.0);
            let slider_color = if draft == 0 { MUTED } else { accent };
            let (resp, changed) = hex_slider(ui, &mut draft, max, slider_color);
            if changed && !resp.dragged() {
                send = Some(draft as u8);
            }
            if resp.drag_stopped() {
                send = Some(draft as u8);
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                // Deduplicate for LEDs with very few hardware levels (e.g.
                // max 1 or 2) so only one preset can ever look selected.
                let mut presets: Vec<(&str, u32)> = vec![("Off", 0)];
                if max == 1 {
                    presets.push(("High", 1));
                } else if max == 2 {
                    presets.push(("Low", 1));
                    presets.push(("High", 2));
                } else {
                    presets.push(("Low", (max as f32 * 0.25).round() as u32));
                    presets.push(("Mid", (max as f32 * 0.5).round() as u32));
                    presets.push(("High", max));
                }
                for (name, value) in presets {
                    if preset_button(ui, name, draft == value).clicked() {
                        draft = value;
                        send = Some(value as u8);
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    label(
                        ui,
                        if draft == 0 {
                            "Off".to_string()
                        } else if draft == max {
                            "Maximum".to_string()
                        } else {
                            format!("{:.0}%", draft as f32 / max as f32 * 100.0)
                        },
                        10.5,
                        MUTED,
                    );
                });
            });
        });

        self.led_draft.insert(id.clone(), draft as u8);
        if let Some(value) = send {
            self.send(Job::Led { id, value });
        }
    }
}

fn led_fraction(leds: &[Led], keys: &[&str]) -> Option<f32> {
    leds.iter().find_map(|led| {
        let lower = led.id.to_ascii_lowercase();
        if keys.iter().any(|k| lower.contains(k)) {
            let max = led.max.max(1) as f32;
            Some((led.brightness as f32 / max).clamp(0.0, 1.0))
        } else {
            None
        }
    })
}

/// Stylised laptop drawn with the real LED brightness values: lid logo, key
/// backlight deck and rear I/O strip.
fn lighting_preview(ui: &mut Ui, leds: &[Led]) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 238.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, rad(RADIUS), BG_2);
    p.rect_stroke(rect, rad(RADIUS), Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
    p.text(
        Pos2::new(rect.left() + 16.0, rect.top() + 12.0),
        Align2::LEFT_TOP,
        "DEVICE PREVIEW",
        font_semibold(9.0),
        FAINT,
    );
    p.text(
        Pos2::new(rect.right() - 16.0, rect.top() + 12.0),
        Align2::RIGHT_TOP,
        "Colour indicates brightness only",
        FontId::proportional(9.2),
        FAINT,
    );

    let s = ((rect.width() - 48.0) / 470.0).clamp(0.55, 1.02);
    let cx = rect.center().x;
    let top = rect.top() + 32.0;

    // Lid with the Legion logo (driven by the logo LED when present).
    let lid_w = 250.0 * s;
    let lid_h = 66.0 * s;
    let lid = Rect::from_center_size(Pos2::new(cx, top + lid_h * 0.5), Vec2::new(lid_w, lid_h));
    p.rect_filled(lid, rad(4), mix(BG, CARD, 0.7));
    p.rect_stroke(lid, rad(4), Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);
    let logo = led_fraction(leds, &["ylogo", "logo"]);
    let logo_frac = logo.unwrap_or(0.0);
    let logo_col = if logo_frac > 0.0 {
        mix(FAINT, Color32::from_rgb(150, 215, 255), 0.25 + 0.75 * logo_frac)
    } else {
        FAINT
    };
    if logo_frac > 0.0 {
        radial_glow(
            p,
            lid.center(),
            34.0 * s,
            alpha(Color32::from_rgb(110, 190, 255), (30.0 * logo_frac) as u8),
            alpha(Color32::from_rgb(110, 190, 255), 0),
        );
    }
    draw_legion_mark(p, lid.center(), 22.0 * s, logo_col);

    // Hinge.
    p.line_segment(
        [
            Pos2::new(cx - 86.0 * s, lid.bottom() + 4.0 * s),
            Pos2::new(cx + 86.0 * s, lid.bottom() + 4.0 * s),
        ],
        Stroke::new(2.0_f32, BORDER_STRONG),
    );

    // Keyboard deck.
    let deck_w = 430.0 * s;
    let deck_h = 96.0 * s;
    let deck = Rect::from_center_size(
        Pos2::new(cx, lid.bottom() + 12.0 * s + deck_h * 0.5),
        Vec2::new(deck_w, deck_h),
    );
    p.rect_filled(deck, rad(6), mix(BG, CARD, 0.9));
    p.rect_stroke(deck, rad(6), Stroke::new(1.0_f32, BORDER), StrokeKind::Inside);

    let kbd = led_fraction(leds, &["kbd", "keyboard"]).unwrap_or(0.0);
    let lit = ACCENT_2;
    let base_key = mix(CARD, BORDER, 0.35);
    let key_col = if kbd > 0.0 {
        mix(base_key, lit, 0.10 + 0.74 * kbd)
    } else {
        base_key
    };
    let cols = 12usize;
    let rows = 4usize;
    let pad_x = 16.0 * s;
    let pad_y = 13.0 * s;
    let gapx = 4.5 * s;
    let gapy = 4.5 * s;
    let kw = ((deck.width() - pad_x * 2.0 - gapx * (cols as f32 - 1.0)) / cols as f32).max(3.0);
    let kh = ((deck.height() - pad_y * 2.0 - gapy * (rows as f32 - 1.0)) / rows as f32).max(2.0);
    let key_rect = |r: usize, c: usize| {
        let x = deck.left() + pad_x + c as f32 * (kw + gapx);
        let y = deck.top() + pad_y + r as f32 * (kh + gapy);
        Rect::from_min_size(Pos2::new(x, y), Vec2::new(kw, kh))
    };
    for r in 0..rows {
        for c in 0..cols {
            if r == rows - 1 && (4..=7).contains(&c) {
                continue;
            }
            let key = key_rect(r, c);
            p.rect_filled(key, rad(1), key_col);
            p.rect_stroke(
                key,
                rad(1),
                Stroke::new(
                    1.0_f32,
                    if kbd > 0.0 {
                        alpha(lit, (60.0 * kbd) as u8)
                    } else {
                        alpha(BORDER, 110)
                    },
                ),
                StrokeKind::Inside,
            );
        }
    }
    // Space bar.
    let space_a = key_rect(rows - 1, 4);
    let space_b = key_rect(rows - 1, 7);
    let space = Rect::from_min_max(space_a.min, space_b.max);
    p.rect_filled(space, rad(1), key_col);
    p.rect_stroke(
        space,
        rad(1),
        Stroke::new(
            1.0_f32,
            if kbd > 0.0 {
                alpha(lit, (60.0 * kbd) as u8)
            } else {
                alpha(BORDER, 110)
            },
        ),
        StrokeKind::Inside,
    );
    if kbd > 0.0 {
        let glow = Rect::from_min_max(
            Pos2::new(deck.left() + 30.0 * s, deck.bottom() - 5.0 * s),
            Pos2::new(deck.right() - 30.0 * s, deck.bottom() - 2.0 * s),
        );
        p.rect_filled(glow, rad(1), alpha(lit, (40.0 + 180.0 * kbd) as u8));
    }

    // Rear I/O light strip.
    let io = led_fraction(leds, &["ioport", "io"]);
    let io_y = deck.bottom() + 13.0 * s;
    if let Some(f) = io {
        if f > 0.0 {
            p.rect_filled(
                Rect::from_center_size(Pos2::new(cx, io_y), Vec2::new(122.0 * s, 14.0 * s)),
                rad(3),
                alpha(ac(), (26.0 * f) as u8),
            );
        }
    }
    let io_col = match io {
        Some(f) if f > 0.0 => mix(FAINT, ACCENT_BRIGHT, 0.3 + 0.7 * f),
        _ => alpha(FAINT, 150),
    };
    p.rect_filled(
        Rect::from_center_size(Pos2::new(cx, io_y), Vec2::new(96.0 * s, 4.0 * s)),
        rad(2),
        io_col,
    );
}
