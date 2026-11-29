//! The Graphics page: the title's own graphics settings, read from and written to
//! its `settings.xml`.

use eframe::egui;

use super::App;
use crate::game_settings::{
    apply_game, choices, float_key, float_range, int_slider, is_curated, label_of, limits,
    load_game_settings, no_effect, section_title, GameSetting, GameSettings, DISPLAY_KEYS,
    GRAPHICS_KEYS, SHADOW_KEYS,
};
use crate::switches::{effective_limit, example, warnings};
use crate::widgets::warnings_card;
use crate::widgets::{
    card, help_button, page_header, primary, secondary, section_header, status_badge,
};

impl App {
    pub(super) fn game_page(&mut self, ui: &mut egui::Ui) {
        page_header(
            ui,
            "Graphics",
            "The game's own graphics settings, from its settings.xml. Close the game before changing them.",
        );
        let warn = warnings(&self.settings, &self.hardware);
        warnings_card(ui, &warn);
        let running = self.running();
        let mut reload = false;
        let mut advanced_open = self.game_advanced_open;
        // The game may have started (or written settings) since the window
        // opened: look again every few seconds, not just at startup.
        if self.game.is_none()
            && self
                .game_checked_at
                .is_none_or(|at| at.elapsed() >= std::time::Duration::from_secs(3))
        {
            self.game_checked_at = Some(std::time::Instant::now());
            self.game = load_game_settings();
        }
        let Some(game) = self.game.as_mut() else {
            card(ui, |ui| {
                ui.label("settings.xml has not been written yet. Start the game once, change one graphics setting there (or press Refresh), and it will appear here.");
                ui.label(egui::RichText::new("The page also accepts settings.xml.bak or .reset when settings.xml is missing; Apply recreates settings.xml.").small().color(egui::Color32::GRAY));
                if ui.button("Refresh").clicked() {
                    reload = true;
                }
            });
            if reload {
                self.game = load_game_settings();
            }
            return;
        };
        let limit_line = format!("Effective limit: {}", effective_limit(&self.settings));
        let mut info: Option<String> = None;
        let mut planned_changed = false;
        let planned = &mut self.settings.planned;
        let mut reset = false;
        let mut confirm_reset = self.confirm_reset;
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!running, primary("Apply", 80.0, 30.0))
                .on_hover_text("Write settings.xml, keeping settings.xml.bak")
                .clicked()
            {
                match apply_game(game) {
                    Ok(()) => {
                        game.note = "Saved (backup in settings.xml.bak)".into();
                        game.dirty = false;
                    }
                    Err(e) => game.note = format!("Could not save: {e}"),
                }
            }
            if game.dirty {
                if ui
                    .add_enabled(!running, secondary("Discard", 90.0, 30.0))
                    .on_hover_text(
                        "Read settings.xml again and throw away what was not applied.",
                    )
                    .clicked()
                {
                    reload = true;
                    game.dirty = false;
                }
                ui.label(
                    egui::RichText::new("unsaved changes")
                        .small()
                        .color(egui::Color32::from_rgb(232, 179, 74)),
                );
            }
            if running {
                ui.label(
                    egui::RichText::new("The game is running.")
                        .small()
                        .color(egui::Color32::from_rgb(232, 106, 106)),
                );
            }
            // The destructive action sits away from Apply, on the right.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if confirm_reset {
                    if ui
                        .add_enabled(
                            !running,
                            egui::Button::new(
                                egui::RichText::new("Yes, reset").color(egui::Color32::WHITE),
                            )
                            .fill(egui::Color32::from_rgb(122, 48, 54))
                            .stroke(egui::Stroke::new(
                                1.0_f32,
                                egui::Color32::from_rgb(168, 70, 76),
                            ))
                            .min_size(egui::vec2(96.0, 30.0))
                            .corner_radius(6),
                        )
                        .on_hover_text(
                            "Move settings.xml aside; the game writes fresh defaults next start.",
                        )
                        .clicked()
                    {
                        let aside = game.path.with_file_name("settings.xml.reset");
                        match std::fs::copy(&game.path, &aside)
                            .and_then(|_| std::fs::remove_file(&game.path))
                        {
                            Ok(()) => reset = true,
                            Err(e) => game.note = format!("Could not reset: {e}"),
                        }
                        confirm_reset = false;
                    }
                    if ui.add(secondary("Cancel", 70.0, 30.0)).clicked() {
                        confirm_reset = false;
                    }
                } else if ui
                    .add_enabled(
                        !running,
                        egui::Button::new(
                            egui::RichText::new("Reset to defaults")
                                .color(egui::Color32::from_rgb(240, 126, 126)),
                        )
                        .fill(egui::Color32::from_rgb(43, 27, 29))
                        .stroke(egui::Stroke::new(
                            1.0_f32,
                            egui::Color32::from_rgb(126, 62, 62),
                        ))
                        .min_size(egui::vec2(150.0, 30.0))
                        .corner_radius(6),
                    )
                    .on_hover_text(
                        "Move settings.xml aside (settings.xml.reset keeps a copy). The game writes fresh defaults the next time it starts.",
                    )
                    .clicked()
                {
                    confirm_reset = true;
                }
            });
        });
        self.confirm_reset = confirm_reset;
        ui.label(
            egui::RichText::new(&game.note)
                .small()
                .color(egui::Color32::GRAY),
        );
        // Display output, V-Sync and the frame cap are Nullifier's, because the
        // title ignores its own settings.xml values for them.
        let mut output = self.settings.output.clone();
        let mut vsync = self.settings.sets.get("VICTORY_VSYNC").cloned();
        let mut cap = self
            .settings
            .sets
            .get("VICTORY_FPS_CAP")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0);
        let mut layer_changed = false;
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.spacing_mut().interact_size.y = 28.0;
            card(ui, |ui| {
                section_header(ui, "Display");
                ui.horizontal(|ui| {
                    ui.label("Resolution");
                    status_badge(ui, "resolution");
                    ui.label(
                        egui::RichText::new("· applied by Nullifier")
                            .small()
                            .color(egui::Color32::from_rgb(120, 126, 138)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let current = match output.as_str() {
                            "1280x720" => "720p".to_string(),
                            "1920x1080" => "1080p".to_string(),
                            "2560x1440" => "1440p".to_string(),
                            "2560x1080" => "Ultrawide 1080p (21:9)".to_string(),
                            "3440x1440" => "Ultrawide 1440p (21:9)".to_string(),
                            "3840x1080" => "Super ultrawide 1080p (32:9)".to_string(),
                            "5120x1440" => "Super ultrawide 1440p (32:9)".to_string(),
                            "" => "4K (default)".to_string(),
                            other => format!("Custom ({other})"),
                        };
                        let mut chosen: Option<String> = None;
                        egui::ComboBox::from_id_salt("graphics output")
                            .selected_text(current)
                            .width(150.0)
                            .show_ui(ui, |ui| {
                                for (label, value) in [
                                    ("720p", "1280x720"),
                                    ("1080p", "1920x1080"),
                                    ("1440p", "2560x1440"),
                                    ("Ultrawide 1080p (21:9)", "2560x1080"),
                                    ("Ultrawide 1440p (21:9)", "3440x1440"),
                                    ("Super ultrawide 1080p (32:9)", "3840x1080"),
                                    ("Super ultrawide 1440p (32:9)", "5120x1440"),
                                    ("4K (default)", ""),
                                ] {
                                    if ui
                                        .selectable_label(output == value, label)
                                        .clicked()
                                    {
                                        chosen = Some(value.to_string());
                                    }
                                }
                            });
                        if let Some(value) = chosen {
                            output = value;
                            layer_changed = true;
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.label("V-Sync");
                    status_badge(ui, "VICTORY_VSYNC");
                    ui.label(
                        egui::RichText::new("· applied by Nullifier")
                            .small()
                            .color(egui::Color32::from_rgb(120, 126, 138)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let current = match vsync.as_deref() {
                            Some("2") => "Adaptive",
                            Some(value)
                                if value != "0" && !value.eq_ignore_ascii_case("off") =>
                            {
                                "On"
                            }
                            _ => "Off",
                        };
                        let mut chosen: Option<Option<String>> = None;
                        egui::ComboBox::from_id_salt("graphics vsync")
                            .selected_text(current)
                            .width(150.0)
                            .show_ui(ui, |ui| {
                                for (label, value) in [
                                    ("Off", ""),
                                    ("On", "1"),
                                    ("Adaptive (same as on)", "2"),
                                ] {
                                    let is = match (vsync.as_deref(), value) {
                                        (None, "") => true,
                                        (Some("0"), "") => true,
                                        (Some(v), "") => v.eq_ignore_ascii_case("off"),
                                        (Some(v), want) => v == want,
                                        _ => false,
                                    };
                                    if ui.selectable_label(is, label).clicked() {
                                        chosen = Some(
                                            (!value.is_empty()).then(|| value.to_string()),
                                        );
                                    }
                                }
                            });
                        if let Some(value) = chosen {
                            vsync = value;
                            layer_changed = true;
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.label("Frame Rate Limit");
                    status_badge(ui, "VICTORY_FPS_CAP");
                    ui.label(
                        egui::RichText::new("· applied by Nullifier")
                            .small()
                            .color(egui::Color32::from_rgb(120, 126, 138)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let current = match cap {
                            0 => "Unlimited".to_string(),
                            30 | 60 | 120 | 144 | 240 => format!("{cap} fps"),
                            other => format!("Custom ({other} fps)"),
                        };
                        let mut chosen: Option<u32> = None;
                        egui::ComboBox::from_id_salt("graphics frame cap")
                            .selected_text(current)
                            .width(150.0)
                            .show_ui(ui, |ui| {
                                for (label, value) in [
                                    ("Unlimited", 0),
                                    ("30 fps", 30),
                                    ("60 fps", 60),
                                    ("120 fps", 120),
                                    ("144 fps", 144),
                                    ("240 fps", 240),
                                ] {
                                    if ui.selectable_label(cap == value, label).clicked() {
                                        chosen = Some(value);
                                    }
                                }
                            });
                        if let Some(value) = chosen {
                            cap = value;
                            layer_changed = true;
                        }
                    });
                });
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(&limit_line)
                        .small()
                        .color(egui::Color32::from_rgb(120, 126, 138)),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut planned.fsr, "FSR upscaling").changed() {
                        planned_changed = true;
                    }
                    status_badge(ui, "fsr");
                    if help_button(ui).clicked() {
                        info = Some("fsr".to_string());
                    }
                });
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(
                            "FSR is not wired to the engine yet; the title's own upscaler files are separate.",
                        )
                        .small()
                        .color(egui::Color32::from_rgb(120, 126, 138)),
                    )
                    .wrap(),
                );
                ui.add_space(4.0);
                render_pairs(ui, game, DISPLAY_KEYS);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(
                            "These three are saved as soon as you pick them; the title ignores its own values for them.",
                        )
                        .small()
                        .color(egui::Color32::from_rgb(120, 126, 138)),
                    )
                    .wrap(),
                );
            });
            ui.add_space(6.0);
            card(ui, |ui| {
                section_header(ui, "Graphics");
                render_pairs(ui, game, GRAPHICS_KEYS);
            });
            ui.add_space(6.0);
            card(ui, |ui| {
                section_header(ui, "Shadows and water");
                render_pairs(ui, game, SHADOW_KEYS);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut planned.ray_tracing, "Ray-traced light").changed() {
                        planned_changed = true;
                    }
                    status_badge(ui, "ray_tracing");
                    if help_button(ui).clicked() {
                        info = Some("ray_tracing".to_string());
                    }
                });
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(
                            "The structure builder now runs without the first-second crash, but at about 1 fps; ray-traced light is not playable yet.",
                        )
                        .small()
                        .color(egui::Color32::from_rgb(120, 126, 138)),
                    )
                    .wrap(),
                );
            });

            // Everything the game writes that is not in the short lists above.
            let rest: Vec<usize> = game
                .settings
                .iter()
                .enumerate()
                .filter(|(_, s)| {
                    !s.key.starts_with("version")
                        && !is_curated(&s.section, &s.key)
                        && !s.key.is_empty()
                })
                .map(|(i, _)| i)
                .collect();
            ui.add_space(14.0);
            let arrow = if advanced_open { "\u{25be}" } else { "\u{25b8}" };
            let button = egui::Button::new(
                egui::RichText::new(format!(
                    "{arrow}  Advanced graphics settings  ({})",
                    rest.len()
                ))
                .strong(),
            )
            .fill(egui::Color32::from_rgb(32, 35, 42))
            .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(55, 60, 70)))
            .min_size(egui::vec2(ui.available_width(), 36.0));
            if ui.add(button).clicked() {
                advanced_open = !advanced_open;
            }
            if advanced_open {
                ui.add_space(4.0);
                card(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(
                                "Less common values, mostly for troubleshooting. The defaults are a good starting point.",
                            )
                            .small()
                            .color(egui::Color32::GRAY),
                        )
                        .wrap(),
                    );
                    let mut current = String::new();
                    for index in rest {
                        let section = game.settings[index].section.clone();
                        if section != current {
                            if !current.is_empty() {
                                ui.add_space(8.0);
                            }
                            current = section.clone();
                            section_header(ui, section_title(&section));
                        }
                        render_index(ui, game, index);
                    }
                });
            }

        });
        if planned_changed {
            self.settings.save();
        }
        if let Some(key) = info {
            self.info = Some(key);
        }
        if layer_changed {
            self.settings.output = output;
            match vsync.as_deref() {
                Some("1") | Some("2") => {
                    self.settings
                        .sets
                        .insert("VICTORY_VSYNC".into(), vsync.clone().unwrap_or_default());
                }
                _ => {
                    self.settings.sets.remove("VICTORY_VSYNC");
                }
            }
            if cap == 0 {
                self.settings.sets.remove("VICTORY_FPS_CAP");
            } else {
                self.settings
                    .sets
                    .insert("VICTORY_FPS_CAP".into(), cap.to_string());
            }
            self.settings.save();
        }
        self.game_advanced_open = advanced_open;
        self.confirm_reset = confirm_reset;
        if reset {
            self.game = None;
            self.status =
                "graphics reset - the game writes fresh defaults on its next start".into();
        } else if reload {
            self.game = load_game_settings();
        }
    }
}

fn render_index(ui: &mut egui::Ui, game: &mut GameSettings, index: usize) {
    let changed = {
        let setting = &mut game.settings[index];
        game_row(ui, setting)
    };
    if changed {
        let setting = &game.settings[index];
        let line = format!(
            "{}<{} value=\"{}\" />",
            setting.indent, setting.key, setting.value
        );
        game.lines[setting.line] = line;
        game.dirty = true;
    }
}

fn render_pairs(ui: &mut egui::Ui, game: &mut GameSettings, pairs: &[(&str, &str)]) {
    for (section, key) in pairs {
        if let Some(index) = game
            .settings
            .iter()
            .position(|s| s.section == *section && s.key == *key)
        {
            render_index(ui, game, index);
        }
    }
}

fn game_row(ui: &mut egui::Ui, setting: &mut GameSetting) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(label_of(setting));
        status_badge(ui, &setting.key);
        if let Some(eg) = example(&setting.key) {
            ui.label(
                egui::RichText::new(format!("· {eg}"))
                    .small()
                    .color(egui::Color32::from_rgb(120, 126, 138)),
            );
        }
        if no_effect(&setting.key) {
            ui.label(
                egui::RichText::new("· no effect")
                    .small()
                    .color(egui::Color32::from_rgb(232, 179, 74)),
            )
            .on_hover_text(
                "In the 2026-11-27 measurements this changed neither frame rate, draws nor copy-back. Only gamma is confirmed to change the picture.",
            );
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(options) = choices(&setting.key) {
                let number = setting.value.parse::<f32>().ok();
                let selected = options.iter().find(|(_, value)| {
                    number.is_some_and(|n| {
                        (n - value.parse::<f32>().unwrap_or(f32::NAN)).abs() < 0.001
                    })
                });
                let current = selected
                    .map(|(label, _)| (*label).to_string())
                    .unwrap_or_else(|| format!("Custom ({})", setting.value));
                let mut chosen: Option<String> = None;
                egui::ComboBox::from_id_salt(format!("choice {}", setting.key))
                    .selected_text(current)
                    .width(150.0)
                    .show_ui(ui, |ui| {
                        for (label, value) in options {
                            let is = selected.is_some_and(|(_, v)| v == value);
                            if ui.selectable_label(is, *label).clicked() && !is {
                                chosen = Some((*value).to_string());
                            }
                        }
                    });
                if let Some(value) = chosen {
                    setting.value = value;
                    changed = true;
                }
            } else if setting.value == "true" || setting.value == "false" {
                let mut on = setting.value == "true";
                if ui.checkbox(&mut on, "").changed() {
                    setting.value = if on { "true".into() } else { "false".into() };
                    changed = true;
                }
            } else if float_key(&setting.key) || setting.value.contains('.') {
                let before = setting.value.parse::<f32>().unwrap_or(0.0);
                let mut v = before;
                let (min, max, step) = float_range(&setting.key);
                let shown = if (min, max) == (0.0, 1.0) {
                    format!("{:.0}%", v * 100.0)
                } else if setting.key.contains("lod") || setting.key.contains("Lod") {
                    format!("{v:.2}×")
                } else {
                    format!("{v:.2}")
                };
                ui.label(egui::RichText::new(shown).small());
                let slider = egui::Slider::new(&mut v, min..=max)
                    .step_by(f64::from(step))
                    .show_value(false);
                ui.add_sized([150.0, 20.0], slider);
                if (v - before).abs() > f32::EPSILON {
                    setting.value = format!("{v:.6}");
                    changed = true;
                }
            } else if let Ok(mut v) = setting.value.parse::<i64>() {
                if let Some((min, max, suffix)) = int_slider(&setting.key) {
                    let before = v;
                    let slider = egui::Slider::new(&mut v, min..=max)
                        .step_by(1.0)
                        .suffix(suffix);
                    ui.add_sized([170.0, 20.0], slider);
                    if v != before {
                        setting.value = v.to_string();
                        changed = true;
                    }
                } else {
                    let before = v;
                    let mut drag = egui::DragValue::new(&mut v);
                    if let Some((min, max, _)) = limits(&setting.key) {
                        drag = drag.range(min as i64..=max as i64);
                    }
                    if ui.add_sized([96.0, 28.0], drag).changed() && v != before {
                        setting.value = v.to_string();
                        changed = true;
                    }
                }
            } else if ui
                .add_sized([180.0, 24.0], egui::TextEdit::singleline(&mut setting.value))
                .changed()
            {
                changed = true;
            }
        });
    });
    changed
}
