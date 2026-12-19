//! Local light pools and deterministic particles. They never use gameplay RNG.
use crate::{
    render::{Camera, Canvas},
    weather::WeatherState::*,
    world::World,
};

pub fn glow(c: &mut Canvas, x: f32, y: f32, r: f32, color: [u8; 3], power: f32) {
    if power < 0.015 {
        return;
    }
    let (w, h) = (c.w as i32, c.h as i32);
    for py in ((y - r) as i32).max(0)..=((y + r) as i32).min(h - 1) {
        for px in ((x - r) as i32).max(0)..=((x + r) as i32).min(w - 1) {
            let f = 1. - ((px as f32 - x).powi(2) + (py as f32 - y).powi(2)) / (r * r);
            if f > 0. {
                let i = (py as usize * c.w + px as usize) * 4;
                for k in 0..3 {
                    c.pixels[i + k] =
                        c.pixels[i + k].saturating_add((color[k] as f32 * f * f * power) as u8);
                }
            }
        }
    }
}
pub fn draw(c: &mut Canvas, w: &World, cam: &Camera) {
    let t = w.elapsed;
    let weather = w.weather.state();
    let storm = weather == Badai;
    let phase = t.rem_euclid(11.7);
    let flash = if storm {
        (1. - (phase - 2.4).abs() * 2.8).max(0.)
    } else {
        0.
    };
    let dark = match weather {
        Badai => 0.28,
        Hujan => 0.14,
        Salju => 0.08,
        _ => 0.,
    };
    let night = 1. - w.light();
    let cold = if weather == Salju { 0.16 } else { 0. };
    let sunset = (1. - ((w.state.time_of_day as f32 - 0.72) * 14.).abs()).max(0.);
    let factor = 1. - dark - cold;
    let add = [
        cold * 167. + sunset * 22. + flash * 31.,
        cold * 213. + dark * 22. + night * 4. + flash * 37.,
        cold * 249. + dark * 70. + night * 28. + flash * 47.,
    ];
    for pix in c.pixels.chunks_exact_mut(4) {
        for k in 0..3 {
            pix[k] = (pix[k] as f32 * factor + add[k]) as u8;
        }
    }
    let (dx, dy) = cam.project(
        w.player.pos.x + w.wind.direction.0[0] as f32,
        w.player.pos.y + w.wind.direction.0[1] as f32,
    );
    let (center_x, center_y) = (c.w as f32 / 2., c.h as f32 / 2.);
    let (view_w, view_h) = (c.w as f32, c.h as f32);
    let ax = (dx - center_x) / (10. * cam.zoom);
    let ay = (dy - center_y) / (10. * cam.zoom);
    if storm && (2.32..2.53).contains(&phase) {
        let mut x = if (t / 11.7) as i32 % 2 == 0 {
            (view_w * 0.19) as i32
        } else {
            (view_w * 0.8) as i32
        };
        for y in 0..58 {
            if y % 11 == 0 {
                x += 5;
            }
            x -= if y % 3 == 0 { 0 } else { 1 };
            c.blend(x, y, [222, 234, 255, 190]);
            c.blend(x + 1, y, [164, 188, 255, 90]);
            if y > 26 && y < 48 {
                c.blend(x + 2 * (y - 26), y - 1, [176, 211, 255, 104]);
            }
        }
    }
    let count = match weather {
        Hujan => 157,
        Badai => 192,
        Salju => 143,
        Angin => 42,
        Cerah => 22,
    };
    let w_px = c.w as u32;
    let h_px = c.h as u32;
    for i in 0..count {
        let hash = (i as u32 + 7).wrapping_mul(2654435761);
        let h = (hash ^ (hash >> 16)).wrapping_mul(2246822519);
        let x0 = (h % (w_px + 19)) as f32;
        let y0 = ((h >> 10) % (h_px + 17)) as f32;
        let s = ((h >> 18) % 100) as f32 / 100.;
        match weather {
            Hujan | Badai => {
                let speed = (if storm { 208. } else { 137. }) + s * 70.;
                let slant = ax * (if storm { 0.56 } else { 0.23 });
                let y = (y0 + t * speed) % (view_h + 18.) - 9.;
                let x = (x0 + slant * y + (t * 3. + s * 20.).sin() * 4.).rem_euclid(view_w + 20.)
                    - 10.;
                let len = if storm { 8 } else { 5 };
                for j in 0..len {
                    c.blend(
                        (x + slant * j as f32) as i32,
                        y as i32 + j,
                        [187, 218, 248, 43 + j as u8 * 13],
                    );
                }
                if i < 32 {
                    let q = (s + t * 2.2).fract();
                    let a = (q * 4.) as i32;
                    for k in [-1, 1] {
                        c.blend(
                            x0 as i32 + k * a,
                            y0 as i32,
                            [182, 221, 234, (149. * (1. - q)) as u8],
                        );
                    }
                }
            }
            Salju => {
                let x = (x0 + 9. * (t * 1.4 + s * 38.).sin() + 11. * ax).rem_euclid(view_w + 14.)
                    as i32
                    - 7;
                let y = ((y0 + t * (14. + s * 22.)) % (view_h + 10.)) as i32 - 5;
                c.blend(x, y, [248, 252, 255, 215]);
                if s > 0.55 {
                    c.blend(x + 1, y, [233, 250, 255, 173]);
                    c.blend(x, y + 1, [192, 229, 255, 185]);
                }
                if s > 0.9 {
                    c.blend(x - 1, y, [240, 248, 255, 130]);
                    c.blend(x, y - 1, [240, 248, 255, 130]);
                }
            }
            Angin => {
                let dist = ((t * (0.34 + s * 0.27) + s * 9.).fract() - 0.5) * 360.;
                let x = (x0 + ax * dist).rem_euclid(view_w + 10.) as i32 - 5;
                let y = (y0 + ay * dist + 7. * (t * 4. + x0).sin()).rem_euclid(view_h + 10.) as i32
                    - 5;
                let col = if i % 3 == 0 {
                    [236, 161, 68, 230]
                } else {
                    [180, 214, 94, 224]
                };
                c.blend(x, y, col);
                c.blend(x + 1, y, col);
                c.blend(x + 2, y + (t * 6. + x0).cos().signum() as i32, col);
                for j in 2..10 {
                    c.blend(
                        x - (j as f32 * ax) as i32,
                        y - (j as f32 * ay) as i32,
                        [241, 240, 200, 87 - 8 * j],
                    );
                }
            }
            Cerah => {
                let x = x0 + 6. * (t * 0.6 + s * 8.).cos();
                let y = y0 + 4. * (t + s * 15.).sin();
                let a = (t * 2. + y0).sin() * 0.5 + 0.5;
                c.blend(
                    x as i32,
                    y as i32,
                    [255, 243, 149, (a * (102. + night * 240.)) as u8],
                );
                if night > 0.12 {
                    glow(c, x, y, 5., [84, 91, 19], night * a);
                }
            }
        }
    }
}
