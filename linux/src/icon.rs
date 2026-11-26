// The app icon: the Xarantine mug (assets/xarantine.svg), stored as 256 x 256 RGBA pixels
// in assets/xarantine-256.rgba (made by scripts/icon_rgba.py) and scaled here to each size.
// The same picture as the Windows app; the window, and the PNGs in the desktop entry (desktop.rs).

const MASTER: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/xarantine-256.rgba"));
const MASTER_SIZE: u32 = 256;
const _: () = assert!(MASTER.len() == (MASTER_SIZE * MASTER_SIZE * 4) as usize);

// chosen: brightness of the grey (off) icon, as a share of the picture's own brightness
const OFF_DIM: f32 = 0.8;

/// RGBA pixels of the icon at `size` x `size`, dimmed (grey) when `on` is false.
pub fn icon_rgba(size: u32, on: bool) -> Vec<u8> {
    let scale = MASTER_SIZE as f32 / size as f32;
    let mut px = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        let (y0, y1) = (y as f32 * scale, (y + 1) as f32 * scale);
        for x in 0..size {
            let (x0, x1) = (x as f32 * scale, (x + 1) as f32 * scale);
            // average of the stored pixels this pixel covers, each by the part of it covered;
            // colours weighted by their alpha, so transparent corners don't darken the edge
            let (mut rgb, mut alpha, mut area) = ([0.0f32; 3], 0.0f32, 0.0f32);
            for my in y0.floor() as u32..(y1.ceil() as u32).min(MASTER_SIZE) {
                let wy = y1.min(my as f32 + 1.0) - y0.max(my as f32);
                for mx in x0.floor() as u32..(x1.ceil() as u32).min(MASTER_SIZE) {
                    let w = wy * (x1.min(mx as f32 + 1.0) - x0.max(mx as f32));
                    let i = ((my * MASTER_SIZE + mx) * 4) as usize;
                    let a = MASTER[i + 3] as f32 * w;
                    for c in 0..3 {
                        rgb[c] += MASTER[i + c] as f32 * a;
                    }
                    alpha += a;
                    area += w;
                }
            }
            if alpha > 0.0 {
                for c in &mut rgb {
                    *c /= alpha;
                }
            }
            if !on {
                let grey = (0.299 * rgb[0] + 0.587 * rgb[1] + 0.114 * rgb[2]) * OFF_DIM;
                rgb = [grey; 3];
            }
            let a = if area > 0.0 { alpha / area } else { 0.0 };
            px.extend([rgb[0].round() as u8, rgb[1].round() as u8, rgb[2].round() as u8, a.round() as u8]);
        }
    }
    px
}

#[cfg(test)]
mod icon_tests {
    use super::icon_rgba;

    #[test]
    fn every_size_has_its_pixels_and_clear_corners() {
        for size in [16, 24, 32, 48, 64, 128, 256] {
            for on in [true, false] {
                let px = icon_rgba(size, on);
                assert_eq!(px.len(), (size * size * 4) as usize);
                assert_eq!(px[3], 0, "top-left corner is transparent at {size}");
            }
        }
    }

    #[test]
    fn full_size_is_the_stored_picture() {
        // colour is compared only where the pixel shows: a transparent pixel's colour is 0 here
        let px = icon_rgba(256, true);
        for (got, want) in px.chunks(4).zip(super::MASTER.chunks(4)) {
            assert_eq!(got[3], want[3]);
            if want[3] > 0 {
                assert_eq!(&got[..3], &want[..3]);
            }
        }
    }

    #[test]
    fn off_is_grey() {
        let px = icon_rgba(32, false);
        assert!(px.chunks(4).all(|p| p[0] == p[1] && p[1] == p[2]));
    }
}
