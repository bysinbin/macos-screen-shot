use crate::platform;
use image::RgbaImage;
use xcap::{Monitor, Window};

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub app_name: String,
    pub title: String,
    /// Coordinates in physical pixels relative to the captured monitor's top-left origin.
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[allow(dead_code)]
pub struct CapturedScreen {
    pub image: RgbaImage,
    pub monitor_name: String,
    /// Monitor origin in physical pixels on Windows (logical points on macOS).
    pub monitor_x: i32,
    pub monitor_y: i32,
    pub scale_factor: f32,
    pub physical_width: u32,
    pub physical_height: u32,
    pub windows: Vec<WindowInfo>,
}

#[cfg(target_os = "macos")]
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGRequestScreenCaptureAccess() -> bool;
    fn CGPreflightScreenCaptureAccess() -> bool;
}

#[allow(dead_code)]
pub fn has_screen_capture_permission() -> bool {
    #[cfg(target_os = "macos")]
    unsafe {
        CGPreflightScreenCaptureAccess()
    }
    #[cfg(not(target_os = "macos"))]
    true
}

#[allow(dead_code)]
pub fn request_screen_capture_permission() -> bool {
    #[cfg(target_os = "macos")]
    unsafe {
        CGRequestScreenCaptureAccess()
    }
    #[cfg(not(target_os = "macos"))]
    true
}

impl CapturedScreen {
    /// Enumerate visible windows intersecting the captured monitor, preserving top-to-bottom
    /// Z-order and normalizing bounds into physical pixels relative to `(monitor_x, monitor_y)`.
    pub fn detect_windows(
        monitor_x: i32,
        monitor_y: i32,
        physical_width: u32,
        physical_height: u32,
        scale_factor: f32,
    ) -> Vec<WindowInfo> {
        let mut detected_windows = Vec::new();
        let scale = scale_factor.max(1.0);

        if let Ok(windows) = Window::all() {
            for w in windows {
                if let Ok(is_min) = w.is_minimized() {
                    if is_min {
                        continue;
                    }
                }
                let raw_w = w.width().unwrap_or_default();
                let raw_h = w.height().unwrap_or_default();
                if raw_w < 50 || raw_h < 50 {
                    continue;
                }

                let app_name = w.app_name().unwrap_or_default();
                let title = w.title().unwrap_or_default();
                let raw_x = w.x().unwrap_or_default();
                let raw_y = w.y().unwrap_or_default();

                // Filter out OS shell background / IME / our own overlay windows on Windows.
                #[cfg(target_os = "windows")]
                {
                    if Self::is_ignored_windows_shell_window(
                        &title,
                        &app_name,
                        raw_w,
                        raw_h,
                        physical_width,
                        physical_height,
                    ) {
                        continue;
                    }
                }

                #[cfg(target_os = "macos")]
                let (rel_x, rel_y, width, height) = (
                    ((raw_x - monitor_x) as f32 * scale).round() as i32,
                    ((raw_y - monitor_y) as f32 * scale).round() as i32,
                    (raw_w as f32 * scale).round() as u32,
                    (raw_h as f32 * scale).round() as u32,
                );

                #[cfg(not(target_os = "macos"))]
                let (rel_x, rel_y, width, height) = {
                    let _ = scale;
                    (raw_x - monitor_x, raw_y - monitor_y, raw_w, raw_h)
                };

                // Skip windows that don't intersect the captured monitor at all.
                let right = rel_x + width as i32;
                let bottom = rel_y + height as i32;
                if right <= 0
                    || bottom <= 0
                    || rel_x >= physical_width as i32
                    || rel_y >= physical_height as i32
                {
                    continue;
                }

                detected_windows.push(WindowInfo {
                    app_name,
                    title,
                    x: rel_x,
                    y: rel_y,
                    width,
                    height,
                });
            }
        }
        detected_windows
    }

    #[cfg(target_os = "windows")]
    fn is_ignored_windows_shell_window(
        title: &str,
        app_name: &str,
        width: u32,
        height: u32,
        mon_w: u32,
        mon_h: u32,
    ) -> bool {
        let ignored_titles = [
            "Program Manager",
            "Windows Input Experience",
            "Microsoft Text Input Application",
            "Default IME",
            "MSCTFIME UI",
            "ScreenShot",
            "Ekran Alıntısı Ayarları",
        ];
        if ignored_titles.iter().any(|t| title.eq_ignore_ascii_case(t)) {
            return true;
        }
        // Skip untitled fullscreen desktop/shell host windows (e.g., WorkerW)
        if title.is_empty()
            && width >= mon_w.saturating_sub(20)
            && height >= mon_h.saturating_sub(20)
        {
            return true;
        }
        // Skip untitled explorer shell windows other than normal visible windows
        if title.is_empty()
            && (app_name.eq_ignore_ascii_case("Windows Explorer")
                || app_name.eq_ignore_ascii_case("explorer.exe")
                || app_name.is_empty())
        {
            return true;
        }
        false
    }

    fn select_target_monitor() -> Result<Monitor, String> {
        // On Windows (multi-monitor), prefer the display where the user's cursor currently is.
        if let Some((cx, cy)) = platform::cursor_position() {
            if let Ok(mon) = Monitor::from_point(cx, cy) {
                return Ok(mon);
            }
        }

        let monitors = Monitor::all().map_err(|e| {
            #[cfg(target_os = "macos")]
            let _ = request_screen_capture_permission();
            format!("Monitör listesi alınamadı: {e}")
        })?;
        if monitors.is_empty() {
            return Err("Monitör bulunamadı".to_string());
        }

        let primary = monitors
            .into_iter()
            .find(|m| m.is_primary().unwrap_or(false))
            .or_else(|| Monitor::all().ok()?.into_iter().next())
            .ok_or_else(|| "Yakalanacak monitör bulunamadı".to_string())?;
        Ok(primary)
    }

    pub fn capture_primary() -> Result<Self, String> {
        #[cfg(target_os = "macos")]
        if !has_screen_capture_permission() {
            let _ = request_screen_capture_permission();
            let _ = std::process::Command::new("open")
                .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture")
                .spawn();
            return Err("macOS Ekran Kaydı izni verilmemiş!\n\nUygulamaların ve pencerelerin yakalanabilmesi için macOS'ta 'Ekran Kaydı' izni gereklidir. İzin verilmediğinde macOS yalnızca masaüstü duvar kağıdını gösterir.\n\nSistem Ayarları açıldı:\nLütfen 'ScreenShot' uygulamasının yanındaki izni açın (zaten açıksa, eksi (-) butonu ile kaldırıp '+' butonu ile /Applications/ScreenShot.app olarak tekrar ekleyin) ve uygulamayı yeniden başlatın.".to_string());
        }

        // Method 1 (macOS): Use macOS native screencapture utility.
        // This is 100% reliable across Spaces, Fullscreen Apps,
        // and doesn't suffer from TCC ad-hoc window-redaction bugs.
        #[cfg(target_os = "macos")]
        {
            let tmp_path = std::env::temp_dir().join(format!("scr_shot_{}.png", std::process::id()));
            let output = std::process::Command::new("/usr/sbin/screencapture")
                .arg("-x")
                .arg(&tmp_path)
                .output();

            if let Ok(out) = output {
                if out.status.success() && tmp_path.exists() {
                    if let Ok(dyn_img) = image::open(&tmp_path) {
                        let _ = std::fs::remove_file(&tmp_path);
                        let rgba = dyn_img.to_rgba8();
                        let pw = rgba.width();
                        let ph = rgba.height();

                        let (monitor_x, monitor_y, scale_factor) = Self::select_target_monitor()
                            .map(|m| {
                                (
                                    m.x().unwrap_or(0),
                                    m.y().unwrap_or(0),
                                    m.scale_factor().unwrap_or(2.0).max(1.0),
                                )
                            })
                            .unwrap_or((0, 0, 2.0));

                        let detected_windows =
                            Self::detect_windows(monitor_x, monitor_y, pw, ph, scale_factor);

                        return Ok(Self {
                            image: rgba,
                            monitor_name: "Primary Display".to_string(),
                            monitor_x,
                            monitor_y,
                            scale_factor,
                            physical_width: pw,
                            physical_height: ph,
                            windows: detected_windows,
                        });
                    }
                    let _ = std::fs::remove_file(&tmp_path);
                }
            }
        }

        // Method 2 (Windows native GDI BitBlt with CAPTUREBLT + xcap fallback)
        let target = Self::select_target_monitor()?;

        let monitor_name = target
            .name()
            .unwrap_or_else(|_| "Primary Display".to_string());
        let monitor_x = target.x().unwrap_or(0);
        let monitor_y = target.y().unwrap_or(0);
        let mon_w = target.width().unwrap_or(0);
        let mon_h = target.height().unwrap_or(0);
        let scale_factor = target.scale_factor().unwrap_or(1.0).max(1.0);

        #[cfg(target_os = "windows")]
        let image = match Self::capture_windows_gdi(monitor_x, monitor_y, mon_w, mon_h) {
            Ok(img) => img,
            Err(gdi_err) => target.capture_image().map_err(|xcap_err| {
                format!("Ekran görüntüsü yakalanamadı (GDI: {gdi_err} | xcap: {xcap_err})")
            })?,
        };

        #[cfg(not(target_os = "windows"))]
        let image = {
            let _ = (mon_w, mon_h);
            target.capture_image().map_err(|e| {
                #[cfg(target_os = "macos")]
                let _ = request_screen_capture_permission();
                format!("Ekran görüntüsü yakalanamadı: {e}")
            })?
        };

        let physical_width = image.width();
        let physical_height = image.height();

        let detected_windows = Self::detect_windows(
            monitor_x,
            monitor_y,
            physical_width,
            physical_height,
            scale_factor,
        );

        Ok(Self {
            image,
            monitor_name,
            monitor_x,
            monitor_y,
            scale_factor,
            physical_width,
            physical_height,
            windows: detected_windows,
        })
    }

    #[cfg(target_os = "windows")]
    fn capture_windows_gdi(
        x: i32,
        y: i32,
        width: u32,
        height: u32,
    ) -> Result<RgbaImage, String> {
        use windows_sys::Win32::Foundation::GetLastError;
        use windows_sys::Win32::Graphics::Gdi::{
            BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC,
            GetDIBits, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT,
            DIB_RGB_COLORS, SRCCOPY,
        };

        if width == 0 || height == 0 {
            return Err(format!("Geçersiz monitör boyutu: {width}x{height}"));
        }

        let w = width as i32;
        let h = height as i32;

        unsafe {
            let screen_dc = GetDC(std::ptr::null_mut());
            if screen_dc.is_null() {
                return Err(format!("GetDC(NULL) başarısız (err={})", GetLastError()));
            }

            let mem_dc = CreateCompatibleDC(screen_dc);
            if mem_dc.is_null() {
                let err = GetLastError();
                ReleaseDC(std::ptr::null_mut(), screen_dc);
                return Err(format!("CreateCompatibleDC başarısız (err={err})"));
            }

            let bitmap = CreateCompatibleBitmap(screen_dc, w, h);
            if bitmap.is_null() {
                let err = GetLastError();
                DeleteDC(mem_dc);
                ReleaseDC(std::ptr::null_mut(), screen_dc);
                return Err(format!(
                    "CreateCompatibleBitmap({w}x{h}) başarısız (err={err})"
                ));
            }

            let old_obj = SelectObject(mem_dc, bitmap);
            if old_obj.is_null() {
                let err = GetLastError();
                DeleteObject(bitmap);
                DeleteDC(mem_dc);
                ReleaseDC(std::ptr::null_mut(), screen_dc);
                return Err(format!("SelectObject başarısız (err={err})"));
            }

            let mut blt_ok = BitBlt(
                mem_dc,
                0,
                0,
                w,
                h,
                screen_dc,
                x,
                y,
                SRCCOPY | CAPTUREBLT,
            );
            if blt_ok == 0 {
                // Retry without CAPTUREBLT for drivers/sessions that reject layered blits.
                blt_ok = BitBlt(mem_dc, 0, 0, w, h, screen_dc, x, y, SRCCOPY);
            }
            if blt_ok == 0 {
                let err = GetLastError();
                SelectObject(mem_dc, old_obj);
                DeleteObject(bitmap);
                DeleteDC(mem_dc);
                ReleaseDC(std::ptr::null_mut(), screen_dc);
                return Err(format!(
                    "BitBlt({x},{y},{w}x{h}) başarısız (err={err})"
                ));
            }

            let mut bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h, // top-down DIB
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: [std::mem::zeroed(); 1],
            };

            let mut pixels = vec![0u8; (width as usize) * (height as usize) * 4];
            let scanlines = GetDIBits(
                mem_dc,
                bitmap,
                0,
                height,
                pixels.as_mut_ptr().cast(),
                &mut bmi,
                DIB_RGB_COLORS,
            );

            SelectObject(mem_dc, old_obj);
            DeleteObject(bitmap);
            DeleteDC(mem_dc);
            ReleaseDC(std::ptr::null_mut(), screen_dc);

            if scanlines == 0 {
                return Err(format!("GetDIBits başarısız (err={})", GetLastError()));
            }

            // Convert BGRA -> RGBA and force opaque alpha (GDI leaves alpha channel 0)
            for px in pixels.chunks_exact_mut(4) {
                px.swap(0, 2);
                px[3] = 255;
            }

            RgbaImage::from_raw(width, height, pixels)
                .ok_or_else(|| "RgbaImage::from_raw başarısız".to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_shell_window_filter_rules() {
        assert!(CapturedScreen::is_ignored_windows_shell_window(
            "Program Manager",
            "Windows Explorer",
            1920,
            1080,
            1920,
            1080
        ));
        assert!(CapturedScreen::is_ignored_windows_shell_window(
            "",
            "explorer.exe",
            1920,
            1080,
            1920,
            1080
        ));
        assert!(CapturedScreen::is_ignored_windows_shell_window(
            "ScreenShot",
            "ScreenShot.exe",
            1920,
            1080,
            1920,
            1080
        ));
        assert!(!CapturedScreen::is_ignored_windows_shell_window(
            "Visual Studio Code",
            "Code.exe",
            1200,
            800,
            1920,
            1080
        ));
    }

    #[cfg(target_os = "windows")]
    #[test]
    #[ignore = "Requires a Windows desktop session with an active display"]
    fn windows_monitor_and_window_detection_work() {
        let monitor =
            CapturedScreen::select_target_monitor().expect("Monitor enumeration failed on Windows");
        let w = monitor.width().unwrap_or(0);
        let h = monitor.height().unwrap_or(0);
        let scale = monitor.scale_factor().unwrap_or(1.0);
        let mx = monitor.x().unwrap_or(0);
        let my = monitor.y().unwrap_or(0);

        assert!(w > 0 && h > 0, "Expected non-zero monitor size, got {w}x{h}");
        assert!(scale >= 1.0, "Expected scale >= 1.0, got {scale}");

        let windows = CapturedScreen::detect_windows(mx, my, w, h, scale);
        for win in &windows {
            assert!(!win.title.eq_ignore_ascii_case("Program Manager"));
            assert!(!win.title.eq_ignore_ascii_case("ScreenShot"));
            assert!(win.width >= 50 && win.height >= 50);
        }
    }

    #[cfg(target_os = "windows")]
    #[test]
    #[ignore = "Requires an unlocked interactive Windows desktop session for BitBlt"]
    fn windows_live_screen_capture_succeeds() {
        let captured = CapturedScreen::capture_primary().expect("Screen capture failed on Windows");
        assert!(captured.physical_width > 0);
        assert!(captured.physical_height > 0);
        assert_eq!(captured.image.width(), captured.physical_width);
        assert_eq!(captured.image.height(), captured.physical_height);
    }
}
