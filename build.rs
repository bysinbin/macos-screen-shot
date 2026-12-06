#[cfg(target_os = "windows")]
fn generate_default_ico(path: &std::path::Path) -> std::io::Result<()> {
    // Generate a crisp 64x64 32-bit BGRA Windows .ico with no extra build dependencies.
    let size: u32 = 64;
    let center = size as f32 * 0.5;
    let radius = size as f32 * 0.44;

    let mut xor_pixels = vec![0u8; (size * size * 4) as usize];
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

                let cdx = x as f32 - center;
                let cdy = y as f32 - (center + 1.0);
                let lens_dist = (cdx * cdx + cdy * cdy).sqrt();

                if lens_dist <= 14.0 {
                    if lens_dist >= 12.2 {
                        r = 210;
                        g = 215;
                        b = 230;
                    } else if lens_dist >= 10.8 {
                        r = 20;
                        g = 22;
                        b = 30;
                    } else if lens_dist >= 9.0 {
                        r = 0;
                        g = 140;
                        b = 255;
                    } else if lens_dist >= 3.8 {
                        r = 20;
                        g = 28;
                        b = 52;
                    } else {
                        r = 215;
                        g = 235;
                        b = 255;
                    }
                }

                let fdx = x as f32 - 44.0;
                let fdy = y as f32 - 21.0;
                if fdx * fdx + fdy * fdy <= 4.5 {
                    r = 255;
                    g = 204;
                    b = 0;
                }

                // BMP inside ICO is bottom-up BGRA
                let bmp_y = size - 1 - y;
                let idx = ((bmp_y * size + x) * 4) as usize;
                xor_pixels[idx] = b;
                xor_pixels[idx + 1] = g;
                xor_pixels[idx + 2] = r;
                xor_pixels[idx + 3] = (255.0 * edge_alpha) as u8;
            }
        }
    }

    let and_row_bytes = ((size + 31) / 32) * 4;
    let and_mask = vec![0u8; (and_row_bytes * size) as usize];
    let dib_header_size: u32 = 40;
    let image_bytes = dib_header_size + xor_pixels.len() as u32 + and_mask.len() as u32;

    let mut ico = Vec::with_capacity(22 + image_bytes as usize);
    // ICONDIR (6 bytes)
    ico.extend_from_slice(&0u16.to_le_bytes()); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // type = ICO
    ico.extend_from_slice(&1u16.to_le_bytes()); // count = 1
    // ICONDIRENTRY (16 bytes)
    ico.push(size as u8);
    ico.push(size as u8);
    ico.push(0); // color count
    ico.push(0); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // planes
    ico.extend_from_slice(&32u16.to_le_bytes()); // bpp
    ico.extend_from_slice(&image_bytes.to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes()); // offset
    // BITMAPINFOHEADER (40 bytes)
    ico.extend_from_slice(&dib_header_size.to_le_bytes());
    ico.extend_from_slice(&(size as i32).to_le_bytes());
    ico.extend_from_slice(&((size * 2) as i32).to_le_bytes()); // height * 2 for XOR+AND
    ico.extend_from_slice(&1u16.to_le_bytes()); // planes
    ico.extend_from_slice(&32u16.to_le_bytes()); // bpp
    ico.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    ico.extend_from_slice(&(xor_pixels.len() as u32).to_le_bytes());
    ico.extend_from_slice(&0i32.to_le_bytes());
    ico.extend_from_slice(&0i32.to_le_bytes());
    ico.extend_from_slice(&0u32.to_le_bytes());
    ico.extend_from_slice(&0u32.to_le_bytes());
    // Pixel data + AND mask
    ico.extend_from_slice(&xor_pixels);
    ico.extend_from_slice(&and_mask);

    std::fs::write(path, ico)
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=app_icon.ico");

    #[cfg(target_os = "windows")]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let mut res = winresource::WindowsResource::new();
            res.set("ProductName", "ScreenShot");
            res.set("FileDescription", "ScreenShot - Ekran Alıntısı ve İşaretleme Aracı");

            let custom_ico = std::path::Path::new("app_icon.ico");
            if custom_ico.exists() {
                res.set_icon(custom_ico.to_str().unwrap());
            } else if let Ok(out_dir) = std::env::var("OUT_DIR") {
                let generated = std::path::Path::new(&out_dir).join("app_icon.ico");
                if generate_default_ico(&generated).is_ok() {
                    res.set_icon(generated.to_str().unwrap());
                }
            }

            if let Err(e) = res.compile() {
                println!("cargo:warning=Windows resource embedding skipped: {e}");
            }
        }
    }
}
