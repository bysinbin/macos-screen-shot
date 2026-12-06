use eframe::egui::{self, ViewportCommand};

/// Handle to the native OS window so platform-specific operations (window level,
/// taskbar visibility, foreground focus, DWM corner preference, etc.) work
/// seamlessly on both macOS and Windows.
#[derive(Clone, Copy, Default)]
pub struct NativeWindow {
    #[cfg(target_os = "windows")]
    hwnd: isize,
}

impl NativeWindow {
    pub fn from_creation_context(cc: &eframe::CreationContext<'_>) -> Self {
        #[cfg(target_os = "windows")]
        {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            let hwnd = cc
                .window_handle()
                .ok()
                .and_then(|handle| match handle.as_raw() {
                    RawWindowHandle::Win32(win32) => Some(win32.hwnd.get()),
                    _ => None,
                })
                .unwrap_or(0);
            Self { hwnd }
        }

        #[cfg(not(target_os = "windows"))]
        {
            let _ = cc;
            Self {}
        }
    }

    pub fn init_app(&self) {
        #[cfg(target_os = "macos")]
        {
            use objc2_app_kit::{NSApp, NSApplicationActivationPolicy, NSWindowCollectionBehavior};
            use objc2_foundation::MainThreadMarker;

            if let Some(mtm) = MainThreadMarker::new() {
                let app = NSApp(mtm);
                let _ = app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
                app.finishLaunching();
                for window in app.windows() {
                    window.setCollectionBehavior(
                        NSWindowCollectionBehavior::CanJoinAllSpaces
                            | NSWindowCollectionBehavior::FullScreenAuxiliary
                            | NSWindowCollectionBehavior::Stationary,
                    );
                }
            }
        }

        #[cfg(target_os = "windows")]
        {
            // Keep initial background tray window out of Alt+Tab/Taskbar until shown.
            self.set_tool_window(true);
        }
    }

    #[allow(deprecated)]
    pub fn activate_app(&self) {
        #[cfg(target_os = "macos")]
        {
            use objc2_app_kit::NSApp;
            use objc2_foundation::MainThreadMarker;

            if let Some(mtm) = MainThreadMarker::new() {
                let app = NSApp(mtm);
                app.activateIgnoringOtherApps(true);
                app.activate();
            }
        }

        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::Foundation::HWND;
            use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId,
                SetForegroundWindow, SetWindowPos, ShowWindow, SWP_NOMOVE, SWP_NOSIZE, SW_SHOW,
            };

            if self.hwnd == 0 {
                return;
            }
            let hwnd = self.hwnd as HWND;
            unsafe {
                let fg = GetForegroundWindow();
                let current_tid = GetCurrentThreadId();
                let fg_tid = if !fg.is_null() {
                    GetWindowThreadProcessId(fg, std::ptr::null_mut())
                } else {
                    0
                };
                let attached = fg_tid != 0
                    && fg_tid != current_tid
                    && AttachThreadInput(current_tid, fg_tid, 1) != 0;

                ShowWindow(hwnd, SW_SHOW);
                let _ = BringWindowToTop(hwnd);
                let _ = SetForegroundWindow(hwnd);
                let _ = SetWindowPos(hwnd, std::ptr::null_mut(), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);

                if attached {
                    AttachThreadInput(current_tid, fg_tid, 0);
                }
            }
        }
    }

    /// Hide the window cleanly before taking a screenshot so it never appears in the capture.
    pub fn prepare_for_capture(&self, ctx: &egui::Context) {
        self.hide_to_tray(ctx);
    }

    /// Hide the app back to the menu bar / system tray while keeping the event loop responsive.
    pub fn hide_to_tray(&self, ctx: &egui::Context) {
        #[cfg(target_os = "macos")]
        {
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(egui::WindowLevel::Normal));
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(egui::pos2(-10000.0, -10000.0)));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(1.0, 1.0)));
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
        }

        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::Foundation::HWND;
            use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};

            self.set_topmost(false);
            self.set_tool_window(true);
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(egui::WindowLevel::Normal));
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            if self.hwnd != 0 {
                unsafe {
                    ShowWindow(self.hwnd as HWND, SW_HIDE);
                }
            }
        }

        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
    }

    /// Show the borderless fullscreen capture overlay covering the entire target monitor
    /// (including macOS menu bar/dock or Windows taskbar).
    pub fn enter_overlay(
        &self,
        ctx: &egui::Context,
        monitor_x: i32,
        monitor_y: i32,
        phys_w: u32,
        phys_h: u32,
        monitor_scale: f32,
    ) {
        let scale = monitor_scale.max(1.0);
        let logical_w = phys_w as f32 / scale;
        let logical_h = phys_h as f32 / scale;

        #[cfg(target_os = "macos")]
        {
            use objc2_app_kit::{NSApp, NSScreenSaverWindowLevel, NSWindowCollectionBehavior};
            use objc2_foundation::MainThreadMarker;

            if let Some(mtm) = MainThreadMarker::new() {
                let app = NSApp(mtm);
                for w in app.windows() {
                    w.setCollectionBehavior(
                        NSWindowCollectionBehavior::CanJoinAllSpaces
                            | NSWindowCollectionBehavior::FullScreenAuxiliary
                            | NSWindowCollectionBehavior::Stationary,
                    );
                    w.setLevel(NSScreenSaverWindowLevel);
                }
            }

            self.activate_app();

            ctx.send_viewport_cmd(ViewportCommand::Decorations(false));
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop));
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(egui::pos2(
                monitor_x as f32,
                monitor_y as f32,
            )));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(logical_w, logical_h)));
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }

        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::Foundation::HWND;
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                SetWindowPos, HWND_TOPMOST, SWP_FRAMECHANGED, SWP_SHOWWINDOW,
            };

            self.set_tool_window(true);
            self.set_rounded_corners(false);

            let ctx_scale = ctx.pixels_per_point().max(1.0);
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
            ctx.send_viewport_cmd(ViewportCommand::Decorations(false));
            ctx.send_viewport_cmd(ViewportCommand::Resizable(false));
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop));
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(egui::pos2(
                monitor_x as f32 / ctx_scale,
                monitor_y as f32 / ctx_scale,
            )));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(
                phys_w as f32 / ctx_scale,
                phys_h as f32 / ctx_scale,
            )));
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(ViewportCommand::Focus);

            if self.hwnd != 0 {
                unsafe {
                    SetWindowPos(
                        self.hwnd as HWND,
                        HWND_TOPMOST,
                        monitor_x,
                        monitor_y,
                        phys_w as i32,
                        phys_h as i32,
                        SWP_SHOWWINDOW | SWP_FRAMECHANGED,
                    );
                }
            }
            self.activate_app();
            let _ = (logical_w, logical_h);
        }

        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            ctx.send_viewport_cmd(ViewportCommand::Decorations(false));
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop));
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(egui::pos2(
                monitor_x as f32 / scale,
                monitor_y as f32 / scale,
            )));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(logical_w, logical_h)));
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }
    }

    /// Re-enforce exact physical monitor bounds for the overlay (handles DPI changes across monitors).
    #[cfg(target_os = "windows")]
    pub fn enforce_overlay_bounds(
        &self,
        monitor_x: i32,
        monitor_y: i32,
        phys_w: u32,
        phys_h: u32,
    ) {
        use windows_sys::Win32::Foundation::HWND;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetWindowRect, SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_SHOWWINDOW,
        };
        use windows_sys::Win32::Foundation::RECT;

        if self.hwnd == 0 {
            return;
        }
        let hwnd = self.hwnd as HWND;
        unsafe {
            let mut r = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            if GetWindowRect(hwnd, &mut r) != 0 {
                let cur_w = r.right - r.left;
                let cur_h = r.bottom - r.top;
                if r.left != monitor_x
                    || r.top != monitor_y
                    || cur_w != phys_w as i32
                    || cur_h != phys_h as i32
                {
                    SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        monitor_x,
                        monitor_y,
                        phys_w as i32,
                        phys_h as i32,
                        SWP_SHOWWINDOW | SWP_NOACTIVATE,
                    );
                }
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    pub fn enforce_overlay_bounds(
        &self,
        _monitor_x: i32,
        _monitor_y: i32,
        _phys_w: u32,
        _phys_h: u32,
    ) {
    }

    /// Restore normal window level when leaving overlay mode.
    pub fn exit_overlay(&self) {
        #[cfg(target_os = "macos")]
        {
            use objc2_app_kit::{NSApp, NSNormalWindowLevel};
            use objc2_foundation::MainThreadMarker;

            if let Some(mtm) = MainThreadMarker::new() {
                let app = NSApp(mtm);
                for w in app.windows() {
                    w.setLevel(NSNormalWindowLevel);
                }
            }
        }

        #[cfg(target_os = "windows")]
        {
            self.set_topmost(false);
            self.set_rounded_corners(true);
        }
    }

    /// Temporarily drop/restore always-on-top so native modal dialogs (like Save As)
    /// are never trapped behind the fullscreen overlay on Windows.
    pub fn set_topmost(&self, topmost: bool) {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::Foundation::HWND;
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                SetWindowPos, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
            };

            if self.hwnd == 0 {
                return;
            }
            let z = if topmost { HWND_TOPMOST } else { HWND_NOTOPMOST };
            unsafe {
                SetWindowPos(
                    self.hwnd as HWND,
                    z,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            let _ = topmost;
        }
    }

    /// Show the decorated Settings window centered on the primary monitor.
    pub fn enter_settings(&self, ctx: &egui::Context, win_w: f32, win_h: f32) {
        #[cfg(target_os = "windows")]
        {
            self.set_tool_window(false);
            self.set_rounded_corners(true);
            self.set_topmost(false);
        }

        let (x, y) = primary_monitor_centered_pos(win_w, win_h, ctx.pixels_per_point().max(1.0));

        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(egui::WindowLevel::Normal));
        ctx.send_viewport_cmd(ViewportCommand::Decorations(true));
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(win_w, win_h)));
        ctx.send_viewport_cmd(ViewportCommand::OuterPosition(egui::pos2(x, y)));
        ctx.send_viewport_cmd(ViewportCommand::Resizable(false));
        ctx.send_viewport_cmd(ViewportCommand::Title("Ekran Alıntısı Ayarları".into()));
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Focus);

        self.activate_app();
    }

    /// Show the floating always-on-top Pin window.
    pub fn enter_pin(&self, ctx: &egui::Context, pw: f32, ph: f32) {
        #[cfg(target_os = "windows")]
        {
            self.set_tool_window(true);
            self.set_rounded_corners(false);
        }

        let (x, y) = primary_monitor_centered_pos(pw, ph, ctx.pixels_per_point().max(1.0));

        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
        ctx.send_viewport_cmd(ViewportCommand::Decorations(false));
        ctx.send_viewport_cmd(ViewportCommand::Resizable(false));
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(pw, ph)));
        ctx.send_viewport_cmd(ViewportCommand::OuterPosition(egui::pos2(x, y)));
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop));
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Focus);

        self.set_topmost(true);
        self.activate_app();
    }

    #[cfg(target_os = "windows")]
    fn set_tool_window(&self, is_tool: bool) {
        use windows_sys::Win32::Foundation::HWND;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, SWP_FRAMECHANGED,
            SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WS_EX_APPWINDOW,
            WS_EX_TOOLWINDOW,
        };

        if self.hwnd == 0 {
            return;
        }
        let hwnd = self.hwnd as HWND;
        unsafe {
            let mut ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as usize;
            if is_tool {
                ex |= WS_EX_TOOLWINDOW as usize;
                ex &= !(WS_EX_APPWINDOW as usize);
            } else {
                ex &= !(WS_EX_TOOLWINDOW as usize);
                ex |= WS_EX_APPWINDOW as usize;
            }
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex as isize);
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }

    #[cfg(target_os = "windows")]
    fn set_rounded_corners(&self, enabled: bool) {
        use windows_sys::Win32::Foundation::HWND;
        use windows_sys::Win32::Graphics::Dwm::{
            DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DEFAULT,
            DWMWCP_DONOTROUND,
        };

        if self.hwnd == 0 {
            return;
        }
        let pref = if enabled {
            DWMWCP_DEFAULT
        } else {
            DWMWCP_DONOTROUND
        };
        unsafe {
            let _ = DwmSetWindowAttribute(
                self.hwnd as HWND,
                DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                &pref as *const _ as *const std::ffi::c_void,
                std::mem::size_of_val(&pref) as u32,
            );
        }
    }
}

/// Returns a logical top-left `(x, y)` centered on the primary monitor.
pub fn primary_monitor_centered_pos(win_w: f32, win_h: f32, fallback_scale: f32) -> (f32, f32) {
    if let Ok(monitors) = xcap::Monitor::all() {
        let primary = monitors
            .iter()
            .find(|m| m.is_primary().unwrap_or(false))
            .or_else(|| monitors.first());
        if let Some(m) = primary {
            let scale = m.scale_factor().unwrap_or(fallback_scale).max(1.0);
            #[cfg(target_os = "macos")]
            let (ox, oy, mw, mh) = {
                let _ = scale;
                (
                    m.x().unwrap_or(0) as f32,
                    m.y().unwrap_or(0) as f32,
                    m.width().unwrap_or(1440) as f32,
                    m.height().unwrap_or(900) as f32,
                )
            };
            #[cfg(not(target_os = "macos"))]
            let (ox, oy, mw, mh) = (
                m.x().unwrap_or(0) as f32 / scale,
                m.y().unwrap_or(0) as f32 / scale,
                m.width().unwrap_or(1920) as f32 / scale,
                m.height().unwrap_or(1080) as f32 / scale,
            );
            let x = ox + ((mw - win_w) * 0.5).max(40.0);
            let y = oy + ((mh - win_h) * 0.5).max(40.0);
            return (x, y);
        }
    }
    (200.0, 200.0)
}

/// Returns the primary monitor's logical `(width, height)` for initial window sizing.
pub fn primary_monitor_logical_size() -> (f32, f32) {
    if let Ok(monitors) = xcap::Monitor::all() {
        let primary = monitors
            .iter()
            .find(|m| m.is_primary().unwrap_or(false))
            .or_else(|| monitors.first());
        if let Some(m) = primary {
            let scale = m.scale_factor().unwrap_or(1.0).max(1.0);
            #[cfg(target_os = "macos")]
            {
                let _ = scale;
                return (
                    m.width().unwrap_or(1440) as f32,
                    m.height().unwrap_or(900) as f32,
                );
            }
            #[cfg(not(target_os = "macos"))]
            {
                return (
                    m.width().unwrap_or(1920) as f32 / scale,
                    m.height().unwrap_or(1080) as f32 / scale,
                );
            }
        }
    }
    (1280.0, 800.0)
}

/// Returns the current global cursor position in physical screen pixels (Windows),
/// allowing multi-monitor capture to target the display under the user's cursor.
pub fn cursor_position() -> Option<(i32, i32)> {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::Foundation::POINT;
        use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

        let mut pt = POINT { x: 0, y: 0 };
        unsafe {
            if GetCursorPos(&mut pt) != 0 {
                return Some((pt.x, pt.y));
            }
        }
        None
    }

    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

/// Display an OS-native error dialog without blocking the main UI thread.
pub fn show_error_dialog(title: &str, message: &str) {
    #[cfg(target_os = "macos")]
    {
        let title_esc = title.replace('"', "\\\"");
        let msg_esc = message.replace('"', "\\\"");
        let script = format!(
            "display dialog \"{}\" with title \"{}\" buttons {{\"Tamam\"}} default button \"Tamam\" with icon stop",
            msg_esc, title_esc
        );
        let _ = std::process::Command::new("osascript")
            .arg("-e")
            .arg(script)
            .spawn();
    }

    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            MessageBoxW, MB_ICONERROR, MB_OK, MB_TOPMOST,
        };

        let title_w: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        let msg_w: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
        std::thread::spawn(move || unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                msg_w.as_ptr(),
                title_w.as_ptr(),
                MB_OK | MB_ICONERROR | MB_TOPMOST,
            );
        });
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        eprintln!("[{title}] {message}");
    }
}

/// Load platform system fonts so Turkish diacritics, geometric icons, and symbols render cleanly.
pub fn load_system_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    #[cfg(target_os = "macos")]
    let font_candidates: &[(&str, bool)] = &[
        ("/System/Library/Fonts/Apple Symbols.ttf", false),
        ("/System/Library/Fonts/Supplemental/Arial Unicode.ttf", false),
    ];

    #[cfg(target_os = "windows")]
    let win_fonts_dir = std::env::var("WINDIR")
        .map(|w| format!("{w}\\Fonts"))
        .unwrap_or_else(|_| "C:\\Windows\\Fonts".to_string());

    #[cfg(target_os = "windows")]
    let win_paths = [
        (format!("{win_fonts_dir}\\segoeui.ttf"), true),
        (format!("{win_fonts_dir}\\seguisym.ttf"), false),
        (format!("{win_fonts_dir}\\seguiemj.ttf"), false),
        (format!("{win_fonts_dir}\\consola.ttf"), false),
    ];

    #[cfg(target_os = "windows")]
    let font_candidates: Vec<(&str, bool)> = win_paths
        .iter()
        .map(|(p, primary)| (p.as_str(), *primary))
        .collect();

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let font_candidates: &[(&str, bool)] = &[];

    for (font_path, insert_front) in font_candidates.iter().copied() {
        if let Ok(font_data) = std::fs::read(font_path) {
            let name = std::path::Path::new(font_path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("SysFont")
                .to_string();

            fonts.font_data.insert(
                name.clone(),
                std::sync::Arc::new(egui::FontData::from_owned(font_data)),
            );

            let is_mono_only = name.eq_ignore_ascii_case("consola.ttf");
            if !is_mono_only {
                let prop = fonts
                    .families
                    .entry(egui::FontFamily::Proportional)
                    .or_default();
                if insert_front {
                    prop.insert(0, name.clone());
                } else {
                    prop.push(name.clone());
                }
            }

            let mono = fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default();
            if is_mono_only {
                mono.insert(0, name);
            } else {
                mono.push(name);
            }
        }
    }

    ctx.set_fonts(fonts);
}

/// Platform-appropriate primary command key label ("Cmd" on macOS, "Ctrl" on Windows/Linux).
pub const fn cmd_key_label() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "Cmd"
    }
    #[cfg(not(target_os = "macos"))]
    {
        "Ctrl"
    }
}

/// Platform-appropriate background tray location label.
pub const fn tray_location_label() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "Menubar"
    }
    #[cfg(not(target_os = "macos"))]
    {
        "Sistem Tepsisi"
    }
}
