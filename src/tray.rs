use eframe::egui;
use tray_icon::Icon;

/// Render the squircle app icon matching `src/bin/generate_icon.rs` at `render_size`,
/// then downsample smoothly with Lanczos3 to `target_size` so small tray/window icons
/// look crisp and identical to the `.exe` icon.
fn render_app_icon_rgba(target_size: u32) -> Vec<u8> {
    use image::{Rgba, RgbaImage, imageops::FilterType};

    let size: u32 = 256;
    let mut img = RgbaImage::new(size, size);
    let scale = size as f32 / 1024.0;
    let center = size as f32 * 0.5;
    let radius = size as f32 * 0.46; // slightly fuller for 16-32px tray readability

    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 - center).abs();
            let dy = (y as f32 - center).abs();
            let squircle_dist = (dx.powi(4) + dy.powi(4)).powf(0.25);

            if squircle_dist <= radius {
                let edge_alpha = ((radius - squircle_dist) / 1.5).clamp(0.0, 1.0);

                let norm_y = y as f32 / size as f32;
                let norm_x = x as f32 / size as f32;

                let mut r = (28.0 + 40.0 * norm_y) as u8;
                let mut g = (25.0 + 70.0 * norm_x + 30.0 * norm_y) as u8;
                let mut b = (85.0 + 140.0 * norm_y) as u8;

                // Subtle inner glass highlight border
                let border_w = 8.0 * scale;
                if squircle_dist >= radius - border_w {
                    let f = ((squircle_dist - (radius - border_w)) / border_w).clamp(0.0, 1.0);
                    r = (r as f32 * (1.0 - f * 0.4) + 255.0 * f * 0.4) as u8;
                    g = (g as f32 * (1.0 - f * 0.4) + 255.0 * f * 0.4) as u8;
                    b = (b as f32 * (1.0 - f * 0.4) + 255.0 * f * 0.4) as u8;
                }

                // Map back to 1024x1024 design space for exact parity with generate_icon.rs
                let sx = x as f32 / scale;
                let sy = y as f32 / scale;

                let cdx = sx - 512.0;
                let cdy = sy - 527.0;
                let lens_dist = (cdx * cdx + cdy * cdy).sqrt();

                // Electric Cyan viewfinder crop marks
                let in_crop_tl = (sx >= 240.0 && sx <= 340.0 && sy >= 240.0 && sy <= 270.0)
                    || (sx >= 240.0 && sx <= 270.0 && sy >= 240.0 && sy <= 340.0);
                let in_crop_tr = (sx >= 684.0 && sx <= 784.0 && sy >= 240.0 && sy <= 270.0)
                    || (sx >= 754.0 && sx <= 784.0 && sy >= 240.0 && sy <= 340.0);
                let in_crop_bl = (sx >= 240.0 && sx <= 340.0 && sy >= 754.0 && sy <= 784.0)
                    || (sx >= 240.0 && sx <= 270.0 && sy >= 684.0 && sy <= 784.0);
                let in_crop_br = (sx >= 684.0 && sx <= 784.0 && sy >= 754.0 && sy <= 784.0)
                    || (sx >= 754.0 && sx <= 784.0 && sy >= 684.0 && sy <= 784.0);

                if in_crop_tl || in_crop_tr || in_crop_bl || in_crop_br {
                    r = 0;
                    g = 190;
                    b = 255;
                } else if lens_dist <= 220.0 {
                    if lens_dist >= 195.0 {
                        let shade = 180 + (40.0 * (1.0 - (cdx / 200.0)).clamp(0.0, 1.5)) as u8;
                        r = shade;
                        g = shade;
                        b = shade.min(240);
                    } else if lens_dist >= 175.0 {
                        r = 20;
                        g = 22;
                        b = 30;
                    } else if lens_dist >= 150.0 {
                        r = 0;
                        g = 122;
                        b = 255;
                    } else if lens_dist >= 60.0 {
                        let refl = if cdx + cdy < -40.0 && cdx + cdy > -160.0 {
                            90
                        } else {
                            15
                        };
                        r = 12 + refl;
                        g = 15 + refl;
                        b = 35 + refl;
                    } else {
                        let mini_refl =
                            if (cdx + 25.0).powi(2) + (cdy + 25.0).powi(2) < 250.0 {
                                240
                            } else {
                                20
                            };
                        r = mini_refl;
                        g = mini_refl;
                        b = (mini_refl as f32 * 1.05).min(255.0) as u8;
                    }
                }

                // Amber / gold flash dot in top-right
                let flash_dx = sx - 700.0;
                let flash_dy = sy - 340.0;
                if flash_dx * flash_dx + flash_dy * flash_dy <= 576.0 {
                    r = 255;
                    g = 204;
                    b = 0;
                }

                img.put_pixel(x, y, Rgba([r, g, b, (255.0 * edge_alpha) as u8]));
            }
        }
    }

    let resized = image::imageops::resize(&img, target_size, target_size, FilterType::Lanczos3);
    resized.into_raw()
}

/// Build the system tray / menu bar icon.
/// - On macOS: crisp white template-style camera silhouette for the top menu bar.
/// - On Windows/other: exact same squircle camera-lens app icon as the `.exe` for visual consistency.
pub fn create_camera_icon() -> Icon {
    #[cfg(target_os = "macos")]
    {
        let width = 32usize;
        let height = 32usize;
        let mut rgba = vec![0u8; width * height * 4];

        for y in 0..height {
            for x in 0..width {
                let idx = (y * width + x) * 4;
                let in_body = x >= 4 && x <= 27 && y >= 10 && y <= 25;
                let in_bump = x >= 11 && x <= 20 && y >= 7 && y <= 9;

                let dx = (x as i32) - 16;
                let dy = (y as i32) - 17;
                let dist_sq = dx * dx + dy * dy;
                let in_lens_hole = dist_sq <= 25;
                let in_lens_center = dist_sq <= 7;

                let flash_dist_sq = ((x as i32) - 8).pow(2) + ((y as i32) - 13).pow(2);
                let in_flash = flash_dist_sq <= 2;

                if (in_body || in_bump) && (!in_lens_hole || in_lens_center) || in_flash {
                    rgba[idx] = 255;
                    rgba[idx + 1] = 255;
                    rgba[idx + 2] = 255;
                    rgba[idx + 3] = 255;
                }
            }
        }

        Icon::from_rgba(rgba, width as u32, height as u32).expect("Failed to create tray icon")
    }

    #[cfg(not(target_os = "macos"))]
    {
        let size = 32u32;
        let rgba = render_app_icon_rgba(size);
        Icon::from_rgba(rgba, size, size).expect("Failed to create tray icon")
    }
}

/// Build a 64x64 runtime window icon for the app window / taskbar / Alt+Tab.
pub fn create_window_icon() -> egui::IconData {
    let size = 64u32;
    egui::IconData {
        rgba: render_app_icon_rgba(size),
        width: size,
        height: size,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_and_window_icons_build() {
        let _tray_icon = create_camera_icon();
        let win_icon = create_window_icon();
        assert_eq!(win_icon.width, 64);
        assert_eq!(win_icon.height, 64);
        assert_eq!(win_icon.rgba.len(), 64 * 64 * 4);
    }
}
