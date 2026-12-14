#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod discord_ipc;
mod presence;
mod runtime;

use std::{
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

use eframe::egui;
use runtime::{AppPaths, ConsoleProfile, Gpu, Settings, UiEvent};
use tracing::{error, info, warn};
use tracing_appender::non_blocking::WorkerGuard;

fn main() -> eframe::Result<()> {
    let paths = AppPaths::discover().expect("cannot create LocalAppData launcher folders");
    let _guard = init_logging(&paths);
    info!(
        version = env!("CARGO_PKG_VERSION"),
        nvidia = runtime::NVIDIA_TAG,
        amd = runtime::AMD_TAG,
        intel = runtime::INTEL_TAG,
        "Six-Seven Launcher starting"
    );
    let mut settings = runtime::load_settings(&paths);
    runtime::hydrate_profile_configs(&paths, &mut settings);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 820.0])
            .with_min_inner_size([760.0, 650.0])
            .with_icon(load_icon()),
        ..Default::default()
    };
    eframe::run_native(
        "Six-Seven Launcher",
        options,
        Box::new(move |_cc| Ok(Box::new(LauncherApp::new(paths, settings)))),
    )
}

fn init_logging(paths: &AppPaths) -> WorkerGuard {
    let file_appender = tracing_appender::rolling::daily(&paths.logs, "launcher.log");
    let (writer, guard) = tracing_appender::non_blocking(file_appender);
    let _ = tracing_subscriber::fmt()
        .with_writer(writer)
        .with_ansi(false)
        .with_env_filter("info")
        .try_init();
    guard
}

fn load_icon() -> egui::IconData {
    match image::load_from_memory(include_bytes!("../icon.ico")) {
        Ok(image) => {
            let image = image.into_rgba8();
            let (width, height) = image.dimensions();
            egui::IconData {
                rgba: image.into_raw(),
                width,
                height,
            }
        }
        Err(_) => egui::IconData::default(),
    }
}

struct LauncherApp {
    paths: AppPaths,
    settings: Settings,
    events_rx: Receiver<UiEvent>,
    events_tx: mpsc::Sender<UiEvent>,
    selected_gpu: Gpu,
    busy: bool,
    status: String,
    log_lines: Vec<String>,
    log_file: String,
    presence: presence::Presence,
}

impl LauncherApp {
    fn new(paths: AppPaths, settings: Settings) -> Self {
        let (events_tx, events_rx) = mpsc::channel();
        let selected_gpu = settings.last_gpu.unwrap_or(Gpu::Nvidia);
        let game = settings
            .game_exe
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "Choose your game executable to get started".into());
        Self {
            log_file: paths.logs.display().to_string(),
            paths,
            settings,
            events_rx,
            events_tx,
            selected_gpu,
            busy: false,
            status: format!("Ready · {game}"),
            log_lines: Vec::new(),
            presence: presence::Presence::new(),
        }
    }

    fn choose_game(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Windows executable", &["exe"])
            .pick_file()
        {
            self.settings.game_exe = Some(path.clone());
            self.status = format!("Game path saved: {}", path.display());
            if let Err(e) = runtime::save_settings(&self.paths, &self.settings) {
                error!(%e, "save game path failed");
                self.status = format!("Could not save game path: {e:#}");
            }
        }
    }

    fn start(&mut self, gpu: Gpu) {
        let game = self.settings.game_exe.clone().or_else(|| {
            self.choose_game();
            self.settings.game_exe.clone()
        });
        let Some(game) = game else { return };
        self.settings.last_gpu = Some(gpu);
        if let Err(e) = runtime::save_settings(&self.paths, &self.settings) {
            warn!(%e, "could not persist selected GPU setting");
        }
        let (tx, rx) = mpsc::channel();
        self.events_tx = tx;
        self.events_rx = rx;
        self.selected_gpu = gpu;
        self.busy = true;
        self.status = format!("Preparing {}…", gpu.label());
        self.log_lines.clear();
        let paths = self.paths.clone();
        let console = self.settings.console;
        let settings = self.settings.clone();
        let sender = self.events_tx.clone();
        thread::spawn(move || {
            let result = runtime::launch(paths, game, gpu, console, settings, sender.clone())
                .map_err(|e| format!("{e:#}"));
            let _ = sender.send(UiEvent::Finished { gpu, result });
        });
    }

    fn handle_events(&mut self) {
        while let Ok(event) = self.events_rx.try_recv() {
            match event {
                UiEvent::Status(value) => self.status = value,
                UiEvent::Started { gpu, console } => {
                    self.presence.game(gpu.label(), gpu.tag(), console.as_arg());
                }
                UiEvent::Log(value) => {
                    self.log_lines.push(value);
                    if self.log_lines.len() > 300 {
                        self.log_lines.remove(0);
                    }
                }
                UiEvent::Finished { gpu, result } => {
                    self.presence.idle();
                    self.busy = false;
                    match result {
                        Ok(()) => self.status = format!("{} finished.", gpu.label()),
                        Err(error_text) => {
                            error!(gpu = gpu.label(), error = %error_text, "launcher operation failed");
                            self.status = format!("Launch failed: {error_text}");
                            self.log_lines.push(format!("ERROR: {error_text}"));
                        }
                    }
                }
            }
        }
    }
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_events();
        ctx.request_repaint_after(Duration::from_millis(100));
        let bg = egui::Color32::from_rgb(12, 16, 25);
        let panel = egui::Color32::from_rgb(21, 28, 41);
        let accent = egui::Color32::from_rgb(107, 124, 255);
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = bg;
        visuals.window_fill = panel;
        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(31, 40, 58);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(49, 61, 87);
        ctx.set_visuals(visuals);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(bg)
                    .inner_margin(egui::Margin::same(30)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("SIX-SEVEN")
                                .size(13.0)
                                .strong()
                                .color(accent),
                        );
                        ui.heading(egui::RichText::new("Launcher").size(34.0).strong());
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new("v4.32")
                                .color(egui::Color32::from_rgb(160, 174, 197)),
                        );
                    });
                });
                ui.add_space(7.0);
                ui.label(
                    egui::RichText::new("Choose a graphics backend and launch your game.")
                        .color(egui::Color32::from_rgb(166, 179, 201)),
                );
                ui.add_space(23.0);

                egui::Frame::new()
                    .fill(panel)
                    .corner_radius(14)
                    .inner_margin(egui::Margin::same(18))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new("GAME EXECUTABLE")
                                        .size(11.0)
                                        .strong()
                                        .color(accent),
                                );
                                let label = self
                                    .settings
                                    .game_exe
                                    .as_ref()
                                    .map(|p| p.display().to_string())
                                    .unwrap_or_else(|| {
                                        "No game selected · first launch asks for its .exe".into()
                                    });
                                ui.add_space(5.0);
                                ui.label(egui::RichText::new(label).size(13.0));
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .add_enabled(!self.busy, egui::Button::new("Browse…"))
                                        .clicked()
                                    {
                                        self.choose_game();
                                    }
                                },
                            );
                        });
                    });
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("RUN WITH")
                            .size(11.0)
                            .strong()
                            .color(egui::Color32::from_rgb(149, 163, 187)),
                    );
                    ui.add_space(15.0);
                    ui.selectable_value(
                        &mut self.settings.console,
                        ConsoleProfile::SeriesS,
                        "Series S",
                    );
                    ui.selectable_value(
                        &mut self.settings.console,
                        ConsoleProfile::SeriesX,
                        "Series X",
                    );
                    if ui.button("Save").clicked() {
                        let _ = runtime::save_settings(&self.paths, &self.settings);
                    }
                });
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(5.0);
                        ui.label(
                            egui::RichText::new(format!(
                                "© TyuTheSavage  ·  Logs: {}",
                                self.log_file
                            ))
                            .size(11.0)
                            .color(egui::Color32::from_rgb(112, 126, 149)),
                        );
                        ui.add_space(6.0);
                        let mut launch_requested = None;
                        let mut settings_changed = false;
                        let response = ui
                            .checkbox(&mut self.settings.vi_radio_enabled, "Enable Spotify Radio")
                            .on_hover_text("Uses the bundled VI Radio mod in the selected runtime's mods folder. This global setting applies to NVIDIA, AMD, Intel, and MiniXS.");
                        settings_changed |= response.changed();
                        ui.add_space(8.0);
                        ui.columns(2, |columns| {
                            gpu_card(
                                &mut columns[0],
                                Gpu::Nvidia,
                                "NVIDIA",
                                "LARP",
                                runtime::NVIDIA_TAG,
                                self.busy,
                                self.selected_gpu == Gpu::Nvidia,
                                accent,
                                &mut self.settings,
                                &mut settings_changed,
                                |g| launch_requested = Some(g),
                            );
                            gpu_card(
                                &mut columns[1],
                                Gpu::Amd,
                                "AMD",
                                "LARP-AMD",
                                runtime::AMD_TAG,
                                self.busy,
                                self.selected_gpu == Gpu::Amd,
                                egui::Color32::from_rgb(255, 116, 105),
                                &mut self.settings,
                                &mut settings_changed,
                                |g| launch_requested = Some(g),
                            );
                        });
                        ui.add_space(12.0);
                        ui.columns(2, |columns| {
                            gpu_card(
                                &mut columns[0],
                                Gpu::MiniXS,
                                "MiniXS",
                                "Unified D3D12 runtime",
                                runtime::MINIXS_TAG,
                                self.busy,
                                self.selected_gpu == Gpu::MiniXS,
                                egui::Color32::from_rgb(112, 199, 170),
                                &mut self.settings,
                                &mut settings_changed,
                                |g| launch_requested = Some(g),
                            );
                            gpu_card(
                                &mut columns[1],
                                Gpu::Intel,
                                "Intel",
                                "LARP-Intel",
                                runtime::INTEL_TAG,
                                self.busy,
                                self.selected_gpu == Gpu::Intel,
                                egui::Color32::from_rgb(107, 168, 255),
                                &mut self.settings,
                                &mut settings_changed,
                                |g| launch_requested = Some(g),
                            );
                        });
                        if settings_changed {
                            if let Err(error) = runtime::save_settings(&self.paths, &self.settings)
                            {
                                warn!(%error, "could not save GPU launch option");
                            }
                            if let Err(error) =
                                runtime::save_profile_configs(&self.paths, &self.settings)
                            {
                                warn!(%error, "could not save AMD profile config");
                            }
                        }
                        if let Some(gpu) = launch_requested {
                            self.start(gpu);
                        }
                        ui.add_space(14.0);
                        egui::Frame::new()
                            .fill(panel)
                            .corner_radius(12)
                            .inner_margin(egui::Margin::same(14))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(if self.busy {
                                            "● WORKING"
                                        } else {
                                            "● STATUS"
                                        })
                                        .size(11.0)
                                        .strong()
                                        .color(
                                            if self.busy {
                                                accent
                                            } else {
                                                egui::Color32::from_rgb(97, 213, 160)
                                            },
                                        ),
                                    );
                                    ui.label(&self.status);
                                });
                                if self.busy {
                                    ui.add_space(8.0);
                                    ui.spinner();
                                }
                                if !self.log_lines.is_empty() {
                                    ui.add_space(8.0);
                                    egui::ScrollArea::vertical()
                                        .max_height(105.0)
                                        .stick_to_bottom(true)
                                        .show(ui, |ui| {
                                            for line in self.log_lines.iter().rev().take(7).rev() {
                                                ui.label(
                                                    egui::RichText::new(line)
                                                        .monospace()
                                                        .size(11.0)
                                                        .color(egui::Color32::from_rgb(
                                                            167, 182, 203,
                                                        )),
                                                );
                                            }
                                        });
                                }
                            });
                    });
            });
    }
}

fn gpu_card(
    ui: &mut egui::Ui,
    gpu: Gpu,
    vendor: &str,
    engine: &str,
    tag: &str,
    busy: bool,
    selected: bool,
    accent: egui::Color32,
    settings: &mut Settings,
    settings_changed: &mut bool,
    mut launch: impl FnMut(Gpu),
) {
    let frame = egui::Frame::new()
        .fill(egui::Color32::from_rgb(21, 28, 41))
        .stroke(egui::Stroke::new(
            if selected { 1.5_f32 } else { 1.0_f32 },
            if selected {
                accent
            } else {
                egui::Color32::from_rgb(39, 49, 68)
            },
        ))
        .corner_radius(14)
        .inner_margin(egui::Margin::same(18));
    frame.show(ui, |ui| {
        const CARD_HEIGHT: f32 = 252.0;
        ui.set_min_height(CARD_HEIGHT);
        ui.set_max_height(CARD_HEIGHT);
        ui.vertical(|ui| {
            egui::ScrollArea::vertical()
                .id_salt(("gpu-card-content", vendor))
                .auto_shrink([false, false])
                .max_height(CARD_HEIGHT - 84.0)
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(vendor).size(20.0).strong());
                    ui.label(egui::RichText::new(engine).size(14.0).color(accent));
                    ui.add_space(7.0);
                    ui.label(
                        egui::RichText::new(format!("Source: {tag}"))
                            .size(10.0)
                            .color(egui::Color32::from_rgb(142, 157, 181)),
                    );
                    ui.add_space(10.0);
                    if gpu == Gpu::Nvidia {
                        egui::ComboBox::from_label("Frame-rate cap")
                            .selected_text(format!("{} FPS", settings.nvidia_frame_rate))
                            .show_ui(ui, |ui| {
                                for rate in ["30", "40", "60"] {
                                    if ui.selectable_value(&mut settings.nvidia_frame_rate, rate.into(), format!("{rate} FPS")).changed() {
                                        *settings_changed = true;
                                    }
                                }
                            });
                        ui.horizontal(|ui| {
                            ui.label("Stream budget (MB)");
                            if ui.text_edit_singleline(&mut settings.nvidia_stream_budget).changed() {
                                *settings_changed = true;
                            }
                        });
                    } else if gpu == Gpu::Amd {
                        ui.collapsing("AMD runtime options.ini", |ui| {
                            ui.label("Full AMD release controls. Changes are saved into the Larp-AMD AppData profile.");
                            if ui.add(egui::TextEdit::multiline(&mut settings.amd_options_ini).desired_rows(9).desired_width(f32::INFINITY)).changed() {
                                *settings_changed = true;
                            }
                        });
                    } else if gpu == Gpu::MiniXS {
                        ui.label("Uses the bundled Agility SDK, DLSS/Streamline and FSR runtimes.");
                        ui.label("MFG Unlocker is bundled offline and loaded from the MiniXS AppData profile when enabled.");
                    } else {
                        ui.label("Uses the Intel LARP build with Intel-specific shader replacements.");
                        ui.label("Runtime files are installed from the launcher's offline bundle.");
                    }
                    if gpu == Gpu::Nvidia {
                        let response = ui.checkbox(&mut settings.nvidia_heap_fix, "Set NVIDIA shader heap profile")
                            .on_hover_text("Uses LARP's built-in nv-profile command to set the per-app shader heap to 1024 or 2048 MiB. Windows asks for administrator approval once; the setting persists in the dedicated LARP profile for LARP and the selected game.");
                        *settings_changed |= response.changed();
                        if settings.nvidia_heap_fix {
                            egui::ComboBox::from_label("Shader heap size")
                                .selected_text(format!("{} MiB", settings.nvidia_heap_mb))
                                .show_ui(ui, |ui| {
                                    for value in [1024u32, 2048] {
                                        if ui.selectable_value(&mut settings.nvidia_heap_mb, value, format!("{value} MiB")).changed() {
                                            *settings_changed = true;
                                        }
                                    }
                                });
                        }
                    } else if gpu == Gpu::Amd {
                        let response = ui.checkbox(&mut settings.amd_rx6000_fix, "RX 6000 crash fix (Auto)")
                            .on_hover_text("Leaves LARP's automatic detection enabled: the workaround is used on supported RX 6000 cards only.");
                        *settings_changed |= response.changed();
                    } else if gpu == Gpu::MiniXS {
                        let response = ui.checkbox(
                            &mut settings.minixs_nvidia_heap_fix,
                            "Apply NVIDIA 1024 MiB shader heap fix",
                        )
                        .on_hover_text("Uses MiniXS nv-profile for the selected game. Windows will ask for administrator approval; the profile applies on the next game start.");
                        *settings_changed |= response.changed();
                        let response = ui.checkbox(
                            &mut settings.minixs_mfg_unlocker,
                            "Enable MFG Unlocker",
                        )
                        .on_hover_text("Loads the bundled MFG Unlocker from the MiniXS AppData profile. No download is needed.");
                        *settings_changed |= response.changed();
                    }
                });
            ui.add_space(6.0);
            if ui
                .add_enabled(
                    !busy,
                    egui::Button::new(egui::RichText::new(format!("Launch {vendor}")).strong())
                        .min_size(egui::vec2(ui.available_width(), 37.0)),
                )
                .clicked()
            {
                launch(gpu);
            }
        });
    });
}
