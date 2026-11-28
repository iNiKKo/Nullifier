//! The Tools page (`Tab::Debug`): hardware, the benchmark, the installation and
//! screenshots.

use std::path::PathBuf;

use eframe::egui;

use super::{App, Pick};
use crate::hardware::vram_label;
use crate::os::home_dir;
use crate::profiles::auto_profile;
use crate::widgets::{card, page_header};

impl App {
    pub(super) fn debug(&mut self, ui: &mut egui::Ui) {
        page_header(
            ui,
            "Tools",
            "Hardware, benchmark, installation and screenshots.",
        );
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.spacing_mut().interact_size.y = 28.0;
            card(ui, |ui| {
                ui.strong("This computer");
                ui.horizontal(|ui| {
                    ui.label(if self.hardware.vendor.is_empty() {
                        "Not checked yet".to_string()
                    } else {
                        format!(
                            "{} · {} of graphics memory",
                            self.hardware.vendor.to_uppercase(),
                            vram_label(self.hardware.vram_mb)
                        )
                    });
                    if ui
                        .button("Scan hardware")
                        .on_hover_text("Checks your graphics card and picks the right profile.")
                        .clicked()
                    {
                        self.detect_now();
                        let auto = auto_profile(&self.profiles, &self.hardware);
                        self.load_profile(&auto);
                    }
                });
                egui::CollapsingHeader::new("Details")
                    .default_open(false)
                    .show(ui, |ui| {
                        if self.detect_output.is_empty() {
                            ui.label(egui::RichText::new("Scan to see the details.").small());
                        } else {
                            ui.monospace(&self.detect_output);
                        }
                    });
            });

            ui.add_space(4.0);
            card(ui, |ui| {
                ui.strong("Measure a run");
                ui.add(
                    egui::Label::new(
                        egui::RichText::new("The useful measurement is the one you share: play into the world, then press Share last run on Community. It sends the same frame lines to GitHub, with your settings. The 20 second check below is only local and publishes nothing.")
                            .small()
                            .color(egui::Color32::GRAY),
                    )
                    .wrap(),
                );
                ui.horizontal(|ui| {
                    if ui.add(crate::widgets::secondary("Open Community", 130.0, 28.0)).clicked() {
                        self.tab = super::Tab::Community;
                    }
                    if ui.add(crate::widgets::primary("Share last run", 130.0, 28.0)).clicked() {
                        if let Some(markdown) = self.share_run() {
                            ui.ctx().copy_text(markdown);
                        }
                    }
                });
                if !self.community_status.is_empty() {
                    ui.label(
                        egui::RichText::new(&self.community_status)
                            .small()
                            .color(egui::Color32::from_rgb(160, 166, 178)),
                    );
                }
                ui.horizontal(|ui| {
                    let busy = self.bench_running();
                    let playing = self.running();
                    if ui
                        .add_enabled(!busy && !playing, egui::Button::new("Run benchmark"))
                        .clicked()
                    {
                        self.bench_now();
                    }
                    if busy {
                        ui.label(egui::RichText::new("Running…").small());
                    } else if playing {
                        ui.label(egui::RichText::new("Close the game first.").small().color(egui::Color32::GRAY));
                    }
                });
                if self.bench_progress > 0.0 {
                    ui.add(
                        egui::ProgressBar::new(self.bench_progress)
                            .text(&self.bench_phase)
                            .animate(self.bench_running()),
                    );
                }
                if !self.bench_result.is_empty() {
                    ui.label(
                        egui::RichText::new(&self.bench_result)
                            .small()
                            .color(egui::Color32::from_rgb(87, 199, 133)),
                    );
                }
            });

            ui.add_space(4.0);
            card(ui, |ui| {
                ui.strong("Overlay and profilers");
                let mut overlay = self.settings.overlay;
                if ui
                    .checkbox(&mut overlay, "In-game overlay (MangoHud)")
                    .on_hover_text("FPS, frame-time graph, GPU/CPU load, VRAM and temperatures. Shift+F12 hides or shows it. Linux only.")
                    .changed()
                {
                    self.settings.overlay = overlay;
                    self.settings.save();
                }
                let mut detail = self.settings.overlay_debug;
                if ui
                    .checkbox(&mut detail, "More detail (frame counters, fan, power limit)")
                    .on_hover_text("The debug profile adds the engine version, frame count, process VRAM, the busiest core and the GPU fan; noisier for ordinary play.")
                    .changed()
                {
                    self.settings.overlay_debug = detail;
                    self.settings.save();
                }
                ui.add_space(4.0);
                let sss = "e3730d3d043e0d90,49460c1d1b5fafa0,139e01b0f71621d9";
                let mut skip_sss = self
                    .settings
                    .sets
                    .get("VICTORY_SKIP_PIPELINES")
                    .is_some_and(|v| v.contains("e3730d3d043e0d90"));
                if ui
                    .checkbox(&mut skip_sss, "Skip skin subsurface scattering (diagnostic)")
                    .on_hover_text("Drops the three SSS compute passes. If the waxy, glossy face becomes normal, the SSS path is the cause; the faces keep rendering. This is for one comparison run, not a default.")
                    .changed()
                {
                    if skip_sss {
                        self.settings
                            .sets
                            .insert("VICTORY_SKIP_PIPELINES".into(), sss.into());
                    } else {
                        self.settings.sets.remove("VICTORY_SKIP_PIPELINES");
                    }
                    self.settings.save();
                }
                ui.add(
                    egui::Label::new(
                        egui::RichText::new("MangoHud is installed under ~/.local; RenderDoc 1.47 is in ~/.local/renderdoc. tools/profile.sh runs either one around the launcher.")
                            .small()
                            .color(egui::Color32::GRAY),
                    )
                    .wrap(),
                );
            });

            ui.add_space(4.0);
            self.runtime_card(ui);

            ui.add_space(4.0);
            ui.add_space(4.0);
            card(ui, |ui| {
                ui.strong("Screenshots");
                let mut save = !self.settings.capture_dir.trim().is_empty();
                if ui.checkbox(&mut save, "Take screenshots").changed() {
                    if save {
                        if self.settings.capture_dir.trim().is_empty() {
                            self.settings.capture_dir = home_dir()
                                .map(|h| h.join("Pictures/nullifier").display().to_string())
                                .unwrap_or_default();
                        }
                    } else {
                        self.settings.capture_dir.clear();
                    }
                }
                if save {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new("A still picture at each frame number below — one PNG each, not a video.")
                                .small()
                                .color(egui::Color32::GRAY),
                        )
                        .wrap(),
                    );
                    ui.horizontal(|ui| {
                        ui.label("Folder");
                        ui.text_edit_singleline(&mut self.settings.capture_dir);
                        if ui.button("Choose…").clicked() {
                            self.pick_for = Pick::Capture;
                            self.pick_dir = PathBuf::from(&self.settings.capture_dir);
                            if !self.pick_dir.is_dir() {
                                self.pick_dir = home_dir().unwrap_or_else(|| PathBuf::from("/"));
                            }
                            self.picking = true;
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Frame numbers");
                        ui.add_sized(
                            [140.0, 22.0],
                            egui::TextEdit::singleline(&mut self.settings.capture_frames),
                        )
                        .on_hover_text("Counted from the first frame the game draws. 1024 is about a minute in.");
                    });
                }
            });

            ui.add_space(4.0);
        });
    }
}
