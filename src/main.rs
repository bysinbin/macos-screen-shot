#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod annotation;
mod capture;
mod config;
mod export;
mod magnifier;
mod overlay;
mod pin;
mod platform;
mod settings;
mod tray;

use capture::CapturedScreen;
use config::AppConfig;
use export::{copy_to_clipboard, default_desktop_filename, save_to_file};
use overlay::OverlayApp;
use pin::PinApp;
use platform::NativeWindow;
use settings::SettingsApp;
use tray::{create_camera_icon, create_window_icon};

use eframe::egui::{self, ViewportCommand};
use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use std::env;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tray_icon::{TrayIcon, TrayIconBuilder, TrayIconEvent};

enum AppState {
    Idle,
    Overlay(OverlayApp),
    Settings(SettingsApp),
    Pin(PinApp),
}

fn build_tray_menu(config: &AppConfig) -> Menu {
    let menu = Menu::new();
    let area_label = format!(
        "📸 Ekran Alıntısı ({})",
        AppConfig::hotkey_full_label(&config.area_hotkey_modifier, &config.area_hotkey_key)
    );
    let fs_label = format!(
        "🖥️ Tüm Ekranı Yakala ({})",
        AppConfig::hotkey_full_label(
            &config.fullscreen_hotkey_modifier,
            &config.fullscreen_hotkey_key
        )
    );
    let pin_label = format!(
        "📌 Görsel Sabitle ({})",
        AppConfig::hotkey_full_label(&config.pin_hotkey_modifier, &config.pin_hotkey_key)
    );

    let item_area = MenuItem::with_id("area", area_label, true, None);
    let item_fs = MenuItem::with_id("fullscreen", fs_label, true, None);
    let item_pin = MenuItem::with_id("pin", pin_label, true, None);
    let item_settings = MenuItem::with_id("settings", "⚙️ Ayarlar & Kısayollar...", true, None);
    let item_quit = MenuItem::with_id("quit", "❌ Çıkış", true, None);

    let _ = menu.append(&item_area);
    let _ = menu.append(&item_fs);
    let _ = menu.append(&item_pin);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&item_settings);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&item_quit);

    menu
}

fn register_hotkey_logged(manager: &GlobalHotKeyManager, label: &str, hotkey: HotKey) {
    if let Err(e) = manager.register(hotkey) {
        eprintln!("❌ {label} kısayolu kaydedilemedi ({hotkey:?}): {e}");
    } else {
        println!("✓ {label} kısayolu kaydedildi: {hotkey:?}");
    }
}

struct MainApp {
    config: AppConfig,
    native_window: NativeWindow,
    tray: TrayIcon,
    _menu: Menu,
    hotkey_manager: GlobalHotKeyManager,
    area_hotkey: HotKey,
    fs_hotkey: HotKey,
    pin_hotkey: HotKey,
    menu_rx: Receiver<MenuEvent>,
    hotkey_rx: Receiver<GlobalHotKeyEvent>,
    state: AppState,
    settings_save_flag: Option<Arc<Mutex<bool>>>,
    should_quit: bool,
}

impl MainApp {
    fn reload_config(&mut self) {
        let _ = self.hotkey_manager.unregister(self.area_hotkey);
        let _ = self.hotkey_manager.unregister(self.fs_hotkey);
        let _ = self.hotkey_manager.unregister(self.pin_hotkey);

        self.config = AppConfig::load();
        self.area_hotkey = self.config.to_area_hotkey();
        self.fs_hotkey = self.config.to_fullscreen_hotkey();
        self.pin_hotkey = self.config.to_pin_hotkey();

        register_hotkey_logged(&self.hotkey_manager, "Bölge Alıntısı", self.area_hotkey);
        register_hotkey_logged(&self.hotkey_manager, "Tam Ekran", self.fs_hotkey);
        register_hotkey_logged(&self.hotkey_manager, "Sabitle", self.pin_hotkey);

        let new_menu = build_tray_menu(&self.config);
        self.tray.set_menu(Some(Box::new(new_menu.clone())));
        self._menu = new_menu;
        println!("✓ Hotkeys and tray menu updated from config!");
    }

    fn trigger_area_capture(&mut self, ctx: &egui::Context, from_menu: bool) {
        self.native_window.prepare_for_capture(ctx);

        if from_menu {
            std::thread::sleep(Duration::from_millis(160));
        } else {
            std::thread::sleep(Duration::from_millis(45));
        }

        println!("📸 Ekran alıntısı başlatılıyor...");
        match CapturedScreen::capture_primary() {
            Ok(captured) => {
                let monitor_x = captured.monitor_x;
                let monitor_y = captured.monitor_y;
                let phys_w = captured.physical_width;
                let phys_h = captured.physical_height;
                let mon_scale = captured.scale_factor;

                println!(
                    "✓ Ekran başarıyla yakalandı: {}x{} piksel (scale: {:.2}, origin: {}, {})",
                    phys_w, phys_h, mon_scale, monitor_x, monitor_y
                );

                self.state = AppState::Overlay(OverlayApp::new(
                    captured,
                    self.native_window,
                    self.config.show_magnifier,
                ));

                self.native_window
                    .enter_overlay(ctx, monitor_x, monitor_y, phys_w, phys_h, mon_scale);
            }
            Err(e) => {
                eprintln!("❌ Ekran yakalama hatası: {e}");
                self.state = AppState::Idle;
                self.native_window.hide_to_tray(ctx);
                platform::show_error_dialog("ScreenShot - Ekran Yakalama Hatası", &e);
            }
        }
    }

    fn trigger_fullscreen_capture(&self, ctx: &egui::Context, from_menu: bool) {
        if !matches!(self.state, AppState::Idle) {
            self.native_window.prepare_for_capture(ctx);
        }
        if from_menu {
            std::thread::sleep(Duration::from_millis(160));
        } else {
            std::thread::sleep(Duration::from_millis(40));
        }

        println!("🖥️ Tam ekran yakalanıyor...");
        match CapturedScreen::capture_primary() {
            Ok(captured) => {
                if self.config.auto_copy_to_clipboard {
                    let _ = copy_to_clipboard(&captured.image);
                    println!("✓ Tam ekran panoya kopyalandı.");
                }
                if self.config.auto_save_to_folder {
                    let dir = PathBuf::from(&self.config.save_directory);
                    let now = chrono::Local::now();
                    let ext = self.config.file_extension();
                    let filename = format!("Tam Ekran {}.{}", now.format("%Y-%m-%d %H.%M.%S"), ext);
                    let path = dir.join(filename);
                    if let Ok(()) = save_to_file(&captured.image, &path) {
                        println!("✓ Kaydedildi: {}", path.display());
                    }
                } else {
                    let path = default_desktop_filename();
                    let _ = save_to_file(&captured.image, &path);
                    println!("✓ Masaüstüne kaydedildi: {}", path.display());
                }
            }
            Err(e) => {
                eprintln!("❌ Tam ekran hatası: {e}");
                platform::show_error_dialog("ScreenShot - Tam Ekran Hatası", &e);
            }
        }
    }

    fn open_settings(&mut self, ctx: &egui::Context) {
        let flag = Arc::new(Mutex::new(false));
        self.settings_save_flag = Some(flag.clone());
        self.state = AppState::Settings(SettingsApp::new(self.config.clone(), Some(flag)));
        self.native_window.enter_settings(ctx, 560.0, 560.0);
    }

    fn open_pin_image(&mut self, ctx: &egui::Context, rgba: image::RgbaImage) {
        let scale = ctx.pixels_per_point().max(1.0);
        let pw = (rgba.width() as f32 / scale).clamp(200.0, 1400.0);
        let ph = (rgba.height() as f32 / scale).clamp(150.0, 1000.0);
        self.state = AppState::Pin(PinApp::new(rgba));
        self.native_window.enter_pin(ctx, pw, ph);
    }

    fn process_events(&mut self, ctx: &egui::Context) {
        // 1. Process Tray Menu Events from reactive channel
        while let Ok(event) = self.menu_rx.try_recv() {
            println!("🔥 MENU EVENT: {:?}", event.id);
            match event.id.as_ref() {
                "area" => {
                    self.trigger_area_capture(ctx, true);
                }
                "fullscreen" => {
                    self.trigger_fullscreen_capture(ctx, true);
                }
                "pin" => {
                    self.native_window.activate_app();
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                        .pick_file()
                    {
                        if let Ok(img) = image::open(&path) {
                            self.open_pin_image(ctx, img.to_rgba8());
                        }
                    }
                }
                "settings" => {
                    self.open_settings(ctx);
                }
                "quit" => {
                    println!("👋 Menüden çıkış yapıldı.");
                    self.should_quit = true;
                    std::process::exit(0);
                }
                other => {
                    eprintln!("⚠️ Bilinmeyen menü id: {other}");
                }
            }
        }

        // 2. Process Global Hotkeys from reactive channel
        while let Ok(event) = self.hotkey_rx.try_recv() {
            if event.state == HotKeyState::Pressed {
                if event.id == self.area_hotkey.id() {
                    self.trigger_area_capture(ctx, false);
                } else if event.id == self.fs_hotkey.id() {
                    self.trigger_fullscreen_capture(ctx, false);
                } else if event.id == self.pin_hotkey.id() {
                    self.trigger_area_capture(ctx, false);
                }
            }
        }
    }
}

impl eframe::App for MainApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::TRANSPARENT.to_array()
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.process_events(ctx);

        let poll_ms = if matches!(self.state, AppState::Idle) {
            if cfg!(target_os = "windows") { 200 } else { 50 }
        } else {
            40
        };
        ctx.request_repaint_after(Duration::from_millis(poll_ms));
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.process_events(&ctx);

        // Handle window close request (hide back to tray instead of exiting)
        if ctx.input(|i| i.viewport().close_requested()) {
            if !self.should_quit {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                if matches!(self.state, AppState::Overlay(_)) {
                    self.native_window.exit_overlay();
                }
                self.state = AppState::Idle;
                self.native_window.hide_to_tray(&ctx);
            }
        }

        // 3. Render state
        let mut should_reload_config = false;
        match &mut self.state {
            AppState::Idle => {
                #[cfg(target_os = "macos")]
                {
                    ctx.send_viewport_cmd(ViewportCommand::OuterPosition(egui::pos2(
                        -10000.0, -10000.0,
                    )));
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(1.0, 1.0)));
                }
            }
            AppState::Overlay(overlay) => {
                overlay.ui(ui, frame);

                if overlay.is_finished {
                    println!("✓ Overlay kapandı.");
                    self.native_window.exit_overlay();
                    if let Some(pin_img) = overlay.pin_requested.take() {
                        self.open_pin_image(&ctx, pin_img);
                    } else {
                        self.state = AppState::Idle;
                        self.native_window.hide_to_tray(&ctx);
                    }
                }
            }
            AppState::Settings(settings) => {
                settings.ui(ui, frame);

                if let Some(flag) = &self.settings_save_flag {
                    let mut guard = flag.lock().unwrap();
                    if *guard {
                        *guard = false;
                        should_reload_config = true;
                    }
                }

                if settings.is_closed {
                    self.state = AppState::Idle;
                    self.native_window.hide_to_tray(&ctx);
                }
            }
            AppState::Pin(pin) => {
                pin.ui(ui, frame);

                if pin.is_closed {
                    self.state = AppState::Idle;
                    self.native_window.hide_to_tray(&ctx);
                }
            }
        }

        if should_reload_config {
            self.reload_config();
        }

        let poll_ms = if matches!(self.state, AppState::Idle) {
            if cfg!(target_os = "windows") { 200 } else { 40 }
        } else {
            40
        };
        ctx.request_repaint_after(Duration::from_millis(poll_ms));
    }
}

fn main() -> eframe::Result {
    let args: Vec<String> = env::args().collect();

    let start_mode_capture = args.iter().any(|a| a == "--capture");
    let start_mode_settings = args.iter().any(|a| a == "--settings");
    let start_mode_pin_path: Option<PathBuf> = args
        .iter()
        .position(|a| a == "--pin")
        .and_then(|idx| args.get(idx + 1))
        .map(PathBuf::from);
    let start_mode_pin = start_mode_pin_path.is_some();

    let (init_w, init_h) = platform::primary_monitor_logical_size();
    let (settings_x, settings_y) = platform::primary_monitor_centered_pos(560.0, 560.0, 1.0);

    // On macOS, keep window visible offscreen so the AppKit run loop stays active.
    // On Windows, start hidden in tray mode (zero taskbar/Alt+Tab flash).
    let initial_visible = if cfg!(target_os = "windows") {
        start_mode_settings || start_mode_capture || start_mode_pin
    } else {
        true
    };

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_visible(initial_visible)
            .with_taskbar(start_mode_settings)
            .with_decorations(start_mode_settings)
            .with_has_shadow(!start_mode_capture)
            .with_inner_size(if start_mode_settings {
                [560.0, 560.0]
            } else if start_mode_capture {
                [init_w, init_h]
            } else {
                [1.0, 1.0]
            })
            .with_position(if start_mode_settings {
                [settings_x, settings_y]
            } else if start_mode_capture {
                [0.0, 0.0]
            } else {
                [-10000.0, -10000.0]
            })
            .with_transparent(true)
            .with_icon(create_window_icon())
            .with_title("ScreenShot"),
        ..Default::default()
    };

    eframe::run_native(
        "ScreenShot",
        native_options,
        Box::new(move |cc| {
            let native_window = NativeWindow::from_creation_context(cc);
            native_window.init_app();

            platform::load_system_fonts(&cc.egui_ctx);

            let config = AppConfig::load();
            let icon = create_camera_icon();

            // Set up reactive channels that wake up eframe immediately on any event!
            let (menu_tx, menu_rx) = std::sync::mpsc::channel();
            let ctx_m = cc.egui_ctx.clone();
            MenuEvent::set_event_handler(Some(move |event| {
                let _ = menu_tx.send(event);
                ctx_m.request_repaint();
            }));

            let (hotkey_tx, hotkey_rx) = std::sync::mpsc::channel();
            let ctx_h = cc.egui_ctx.clone();
            GlobalHotKeyEvent::set_event_handler(Some(move |event| {
                let _ = hotkey_tx.send(event);
                ctx_h.request_repaint();
            }));

            let ctx_t = cc.egui_ctx.clone();
            TrayIconEvent::set_event_handler(Some(move |_event| {
                ctx_t.request_repaint();
            }));

            let menu = build_tray_menu(&config);

            let tray = TrayIconBuilder::new()
                .with_menu(Box::new(menu.clone()))
                .with_tooltip("ScreenShot - Ekran Alıntısı")
                .with_icon(icon)
                .build()
                .expect("Failed to build tray icon");

            let hotkeys = GlobalHotKeyManager::new().expect("Failed to init hotkeys");
            let area_hotkey = config.to_area_hotkey();
            let fs_hotkey = config.to_fullscreen_hotkey();
            let pin_hotkey = config.to_pin_hotkey();

            register_hotkey_logged(&hotkeys, "Bölge Alıntısı", area_hotkey);
            register_hotkey_logged(&hotkeys, "Tam Ekran", fs_hotkey);
            register_hotkey_logged(&hotkeys, "Sabitle", pin_hotkey);

            #[cfg(target_os = "macos")]
            capture::request_screen_capture_permission();

            let mut initial_state = AppState::Idle;
            let mut settings_save_flag = None;

            if start_mode_capture {
                native_window.prepare_for_capture(&cc.egui_ctx);
                match CapturedScreen::capture_primary() {
                    Ok(captured) => {
                        let mx = captured.monitor_x;
                        let my = captured.monitor_y;
                        let pw = captured.physical_width;
                        let ph = captured.physical_height;
                        let scale = captured.scale_factor;
                        println!("✓ CLI --capture: Ekran yakalandı ({}x{})", pw, ph);
                        initial_state = AppState::Overlay(OverlayApp::new(
                            captured,
                            native_window,
                            config.show_magnifier,
                        ));
                        native_window.enter_overlay(&cc.egui_ctx, mx, my, pw, ph, scale);
                    }
                    Err(e) => {
                        eprintln!("❌ CLI --capture hatası: {e}");
                        platform::show_error_dialog("ScreenShot - Ekran Yakalama Hatası", &e);
                    }
                }
            } else if start_mode_settings {
                let flag = Arc::new(Mutex::new(false));
                settings_save_flag = Some(flag.clone());
                initial_state = AppState::Settings(SettingsApp::new(config.clone(), Some(flag)));
                native_window.enter_settings(&cc.egui_ctx, 560.0, 560.0);
            } else if let Some(pin_path) = start_mode_pin_path {
                match image::open(&pin_path) {
                    Ok(img) => {
                        let rgba = img.to_rgba8();
                        let scale = cc.egui_ctx.pixels_per_point().max(1.0);
                        let pw = (rgba.width() as f32 / scale).clamp(200.0, 1400.0);
                        let ph = (rgba.height() as f32 / scale).clamp(150.0, 1000.0);
                        initial_state = AppState::Pin(PinApp::new(rgba));
                        native_window.enter_pin(&cc.egui_ctx, pw, ph);
                    }
                    Err(e) => {
                        eprintln!("❌ CLI --pin görsel açılamadı ({}): {e}", pin_path.display());
                        native_window.hide_to_tray(&cc.egui_ctx);
                    }
                }
            } else {
                native_window.hide_to_tray(&cc.egui_ctx);
            }

            println!("══════════════════════════════════════════════════");
            println!(
                "  📸 ScreenShot - {} Servisi Aktif!",
                platform::tray_location_label()
            );
            println!("══════════════════════════════════════════════════");

            Ok(Box::new(MainApp {
                config,
                native_window,
                tray,
                _menu: menu,
                hotkey_manager: hotkeys,
                area_hotkey,
                fs_hotkey,
                pin_hotkey,
                menu_rx,
                hotkey_rx,
                state: initial_state,
                settings_save_flag,
                should_quit: false,
            }))
        }),
    )
}
