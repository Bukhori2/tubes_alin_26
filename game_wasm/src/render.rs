//! Framebuffer RGBA, rasterisasi sprite (rotasi + skala + pivot), dan kamera 2.5D.

use crate::math::Vec2;
use linalg::Mat2;

pub type Rgba = [u8; 4];

pub const VIEW_W: usize = 320;
pub const VIEW_H: usize = 180;
/// Skala dasar dunia → layar (piksel per unit dunia pada zoom 1).
pub const PX_PER_UNIT: f32 = 10.0;
/// Kompresi sumbu-y agar dunia terlihat miring (oblique), bukan murni dari atas.
pub const Y_SQUASH: f32 = 0.78;

/// Sprite 2D RGBA8 hasil dekode PNG.
#[derive(Clone)]
pub struct Sprite {
    pub w: u32,
    pub h: u32,
    pub pixels: Vec<Rgba>,
}

impl Sprite {
    pub fn from_png(bytes: &[u8]) -> Result<Self, String> {
        let decoder = png::Decoder::new(bytes);
        let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
        let mut buffer = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buffer).map_err(|e| e.to_string())?;
        if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
            return Err(format!(
                "butuh PNG RGBA8, dapat {:?}/{:?}",
                info.color_type, info.bit_depth
            ));
        }
        let len = info.line_size * info.height as usize;
        let pixels = buffer[..len]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| [p[0], p[1], p[2], p[3]])
            .collect();
        Ok(Self {
            w: info.width,
            h: info.height,
            pixels,
        })
    }

    pub fn pixel(&self, x: u32, y: u32) -> Rgba {
        self.pixels[(y * self.w + x) as usize]
    }
}

/// Parameter pewarnaan saat sprite digambar.
#[derive(Clone, Copy)]
pub struct Style {
    /// Pengali kecerahan (1.0 = warna asli).
    pub shade: f32,
    /// Cahaya waktu dunia 0..1 (malam menggelapkan dan membirukan).
    pub light: f32,
    /// Kilatan merah 0..1 saat objek terkena serangan.
    pub flash: f32,
}

impl Style {
    pub fn new(light: f32) -> Self {
        Self {
            shade: 1.0,
            light,
            flash: 0.0,
        }
    }
}

/// Satu tumpukan sprite (sprite stacking): objek 3D semu = N irisan horizontal.
#[derive(Clone, Copy)]
pub struct SpriteStack<'a> {
    pub sprite: &'a Sprite,
    /// Jumlah irisan.
    pub layers: u32,
    /// Jarak vertikal antar-irisan dalam piksel layar (skala zoom 1).
    pub spacing: f32,
    /// Skala sprite (piksel layar per piksel sprite pada zoom 1).
    pub scale: f32,
    /// Kecerahan irisan paling bawah; irisan teratas selalu 1.0.
    pub base_shade: f32,
}

impl SpriteStack<'_> {
    /// Pusat irisan ke-`layer` pada layar.
    ///
    /// Offset vertikal diterapkan SEBELUM rotasi: setiap irisan punya pusat
    /// sendiri, dan rotasi dilakukan mengelilingi pusat irisan itu (bukan
    /// mengelilingi pangkal objek), sehingga offset tidak ikut berputar.
    pub fn layer_center_y(&self, base_y: f32, layer: u32, zoom: f32) -> f32 {
        let half_h = self.sprite.h as f32 * self.scale * zoom / 2.0;
        base_y - half_h - layer as f32 * self.spacing * zoom
    }

    fn layer_shade(&self, layer: u32) -> f32 {
        if self.layers <= 1 {
            return 1.0;
        }
        let t = layer as f32 / (self.layers - 1) as f32;
        self.base_shade + (1.0 - self.base_shade) * t
    }
}

/// Framebuffer RGBA yang bisa dibaca JavaScript lewat pointer.
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<u8>,
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            pixels: vec![0; w * h * 4],
        }
    }

    pub fn set(&mut self, x: i32, y: i32, color: Rgba) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let index = (y as usize * self.w + x as usize) * 4;
        self.pixels[index..index + 4].copy_from_slice(&color);
    }

    /// Alpha-blend satu piksel di atas isi framebuffer.
    pub fn blend(&mut self, x: i32, y: i32, src: Rgba) {
        if src[3] == 0 {
            return;
        }
        if src[3] == 255 {
            self.set(x, y, src);
            return;
        }
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let index = (y as usize * self.w + x as usize) * 4;
        let alpha = src[3] as f32 / 255.0;
        let inverse = 1.0 - alpha;
        for channel in 0..3 {
            self.pixels[index + channel] =
                (src[channel] as f32 * alpha + self.pixels[index + channel] as f32 * inverse) as u8;
        }
        self.pixels[index + 3] = 255;
    }

    /// Gambar sprite dengan rotasi `angle` radian mengelilingi tengah sprite,
    /// skala seragam, dan sampling nearest-neighbor.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_sprite(
        &mut self,
        sprite: &Sprite,
        center_x: f32,
        center_y: f32,
        angle: f32,
        scale: f32,
        style: Style,
    ) {
        if sprite.w == 0 || sprite.h == 0 || scale <= 0.0 || !scale.is_finite() {
            return;
        }
        let (sin, cos) = angle.sin_cos();
        let half_w = sprite.w as f32 * scale / 2.0;
        let half_h = sprite.h as f32 * scale / 2.0;
        let radius = (half_w * half_w + half_h * half_h).sqrt().ceil();

        let min_x = (center_x - radius).floor().max(0.0) as i32;
        let max_x = (center_x + radius).ceil().min(self.w as f32) as i32;
        let min_y = (center_y - radius).floor().max(0.0) as i32;
        let max_y = (center_y + radius).ceil().min(self.h as f32) as i32;

        for y in min_y..max_y {
            for x in min_x..max_x {
                // Vektor dari pusat ke tengah piksel tujuan.
                let px = x as f32 + 0.5 - center_x;
                let py = y as f32 + 0.5 - center_y;
                // Rotasi balik (-angle) ke ruang sprite, lalu lepas skala.
                let sx = (px * cos + py * sin) / scale + sprite.w as f32 / 2.0;
                let sy = (-px * sin + py * cos) / scale + sprite.h as f32 / 2.0;
                let ix = sx.floor() as i32;
                let iy = sy.floor() as i32;
                if ix < 0 || iy < 0 || ix >= sprite.w as i32 || iy >= sprite.h as i32 {
                    continue;
                }
                let color = sprite.pixel(ix as u32, iy as u32);
                if color[3] == 0 {
                    continue;
                }
                self.blend(x, y, shade_color(color, style));
            }
        }
    }

    /// Gambar satu tumpukan sprite stacking.
    ///
    /// Painter's algorithm: irisan digambar dari bawah ke atas, tiap irisan
    /// digeser ke atas sebesar `spacing` piksel per lapisan. Semua irisan
    /// memakai sudut dan pivot (tengah sprite) yang sama.
    pub fn draw_stack(
        &mut self,
        stack: &SpriteStack,
        base_x: f32,
        base_y: f32,
        angle: f32,
        zoom: f32,
        style: Style,
    ) {
        for layer in 0..stack.layers {
            let center_y = stack.layer_center_y(base_y, layer, zoom);
            let layer_style = Style {
                shade: stack.layer_shade(layer),
                ..style
            };
            self.draw_sprite(
                stack.sprite,
                base_x,
                center_y,
                angle,
                stack.scale * zoom,
                layer_style,
            );
        }
    }

    /// Isi poligon persegi panjang berorientasi dunia (dipakai untuk jalan, petak, dll).
    pub fn draw_world_rect(
        &mut self,
        cam: &Camera,
        center: Vec2,
        half: Vec2,
        color: Rgba,
        light: f32,
    ) {
        let projection = cam.projection();
        let (cx, cy) = cam.project(center.x, center.y);
        let horizontal = projection.apply(Vec2::new(half.x, 0.));
        let vertical = projection.apply(Vec2::new(0., half.y));
        let rx = horizontal.x.abs() + vertical.x.abs() + 1.;
        let ry = horizontal.y.abs() + vertical.y.abs() + 1.;
        let min_x = (cx - rx).floor().max(0.) as i32;
        let max_x = (cx + rx).ceil().min(self.w as f32) as i32;
        let min_y = (cy - ry).floor().max(0.) as i32;
        let max_y = (cy + ry).ceil().min(self.h as f32) as i32;
        let color = lit_color(color, 1.0, light);
        for y in min_y..max_y {
            for x in min_x..max_x {
                let (wx, wz) = unproject_raw(cam, &projection, x as f32 + 0.5, y as f32 + 0.5);
                if (wx - center.x).abs() <= half.x && (wz - center.y).abs() <= half.y {
                    self.set(x, y, color);
                }
            }
        }
    }

    /// Isi elips berorientasi dunia (mis. lantai kedalaman).
    pub fn draw_world_ellipse(
        &mut self,
        cam: &Camera,
        center: Vec2,
        radius: Vec2,
        color: Rgba,
        light: f32,
    ) {
        let biggest = radius.x.max(radius.y);
        let (min_x, max_x, min_y, max_y) = cam.screen_bounds(center, biggest);
        let projection = cam.projection();
        let color = lit_color(color, 1.0, light);
        for y in min_y..max_y {
            for x in min_x..max_x {
                let (wx, wz) = unproject_raw(cam, &projection, x as f32 + 0.5, y as f32 + 0.5);
                let nx = (wx - center.x) / radius.x;
                let nz = (wz - center.y) / radius.y;
                if nx * nx + nz * nz <= 1.0 {
                    self.set(x, y, color);
                }
            }
        }
    }

    /// Cincin elips tipis di permukaan tanah (mis. efek serangan).
    pub fn draw_world_ring(
        &mut self,
        cam: &Camera,
        center: Vec2,
        inner: f32,
        outer: f32,
        color: Rgba,
        light: f32,
    ) {
        let (min_x, max_x, min_y, max_y) = cam.screen_bounds(center, outer);
        let projection = cam.projection();
        let color = lit_color(color, 1.0, light);
        let inner_ratio = (inner / outer) * (inner / outer);
        for y in min_y..max_y {
            for x in min_x..max_x {
                let (wx, wz) = unproject_raw(cam, &projection, x as f32 + 0.5, y as f32 + 0.5);
                let dx = wx - center.x;
                let dz = wz - center.y;
                let t = (dx * dx + dz * dz) / (outer * outer);
                if t <= 1.0 && t >= inner_ratio {
                    self.blend(x, y, color);
                }
            }
        }
    }
}

/// Proyeksi dunia → layar: `M = diag(s, s·Y_SQUASH) · rotation(yaw)` dengan
/// `s = zoom · PX_PER_UNIT`.
///
/// Matriks `m` dan invers `m_inv` dihitung **sekali** di konstruktor, bukan di
/// dalam loop piksel.
#[derive(Clone, Copy, Debug)]
pub struct Projection {
    m: Mat2,
    m_inv: Mat2,
}

impl Projection {
    pub fn new(yaw: f32, zoom: f32) -> Self {
        let scale = zoom as f64 * PX_PER_UNIT as f64;
        let m = Mat2::scaling(scale, scale * Y_SQUASH as f64).mul(Mat2::rotation(yaw as f64));
        let m_inv = m
            .inverse()
            .expect("zoom positif dan yaw berhingga selalu invertibel");
        Self { m, m_inv }
    }

    /// Terapkan proyeksi ke koordinat lokal (relatif fokus).
    pub fn apply(&self, v: Vec2) -> Vec2 {
        let out = self.m.mul_vec([v.x as f64, v.y as f64]);
        Vec2::new(out[0] as f32, out[1] as f32)
    }

    /// Kebalikan [`Self::apply`].
    pub fn unapply(&self, v: Vec2) -> Vec2 {
        let out = self.m_inv.mul_vec([v.x as f64, v.y as f64]);
        Vec2::new(out[0] as f32, out[1] as f32)
    }
}

/// Kamera 2.5D: mengikuti fokus, memutar dunia, dan memperbesar.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub focus: Vec2,
    pub yaw: f32,
    pub zoom: f32,
    pub view_w: f32,
    pub view_h: f32,
}

impl Camera {
    /// Proyeksi untuk yaw/zoom saat ini; hitung sekali lalu pakai berulang.
    pub fn projection(&self) -> Projection {
        Projection::new(self.yaw, self.zoom)
    }

    pub fn project(&self, x: f32, z: f32) -> (f32, f32) {
        let local = self
            .projection()
            .apply(Vec2::new(x - self.focus.x, z - self.focus.y));
        (self.view_w / 2.0 + local.x, self.view_h / 2.0 + local.y)
    }

    /// Kebalikan `project` (dipakai pengujian dan alat bantu).
    #[allow(dead_code)]
    pub fn unproject(&self, sx: f32, sy: f32) -> (f32, f32) {
        unproject_raw(self, &self.projection(), sx, sy)
    }

    /// Kotak batas layar untuk bentuk dunia di sekitar `center` dengan radius dunia.
    fn screen_bounds(&self, center: Vec2, radius: f32) -> (i32, i32, i32, i32) {
        let (cx, cy) = self.project(center.x, center.y);
        let rx = radius * self.zoom * PX_PER_UNIT + 1.0;
        let ry = radius * self.zoom * PX_PER_UNIT * Y_SQUASH + 1.0;
        (
            (cx - rx).floor().max(0.0) as i32,
            (cx + rx).ceil().min(self.view_w) as i32,
            (cy - ry).floor().max(0.0) as i32,
            (cy + ry).ceil().min(self.view_h) as i32,
        )
    }
}

fn unproject_raw(cam: &Camera, projection: &Projection, sx: f32, sy: f32) -> (f32, f32) {
    let local = projection.unapply(Vec2::new(
        sx - cam.view_w / 2.0,
        sy - cam.view_h / 2.0,
    ));
    (cam.focus.x + local.x, cam.focus.y + local.y)
}

/// Terapkan bayangan lapisan, cahaya waktu, dan kilatan merah ke warna sprite.
pub fn shade_color(color: Rgba, style: Style) -> Rgba {
    let lit = lit_color(color, style.shade, style.light);
    if style.flash <= 0.0 {
        return lit;
    }
    let flash = style.flash.clamp(0.0, 1.0);
    let keep = 1.0 - flash;
    [
        (lit[0] as f32 * keep + 255.0 * flash) as u8,
        (lit[1] as f32 * keep + 70.0 * flash) as u8,
        (lit[2] as f32 * keep + 70.0 * flash) as u8,
        lit[3],
    ]
}

/// Kalikan warna dengan `shade` dan cahaya waktu; malam menggeser ke biru.
pub fn lit_color(color: Rgba, shade: f32, light: f32) -> Rgba {
    let factor = (shade * (0.45 + 0.55 * light)).clamp(0.0, 1.5);
    let night = ((1.0 - light).clamp(0.0, 1.0)) * 0.25;
    let r = color[0] as f32 * factor;
    let g = color[1] as f32 * factor;
    let b = color[2] as f32 * factor;
    [
        (r * (1.0 - night) + 18.0 * night).min(255.0) as u8,
        (g * (1.0 - night) + 26.0 * night).min(255.0) as u8,
        (b * (1.0 - night) + 64.0 * night).min(255.0) as u8,
        color[3],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid_sprite(w: u32, h: u32, color: Rgba) -> Sprite {
        Sprite {
            w,
            h,
            pixels: vec![color; (w * h) as usize],
        }
    }

    fn center_dot_sprite() -> Sprite {
        // 5x5 transparan dengan satu titik hijau tepat di tengah (pivot).
        let mut pixels = vec![[0, 0, 0, 0]; 25];
        pixels[2 * 5 + 2] = [0, 255, 0, 255];
        Sprite { w: 5, h: 5, pixels }
    }

    #[test]
    fn rotasi_mengelilingi_pusat_sprite() {
        let sprite = center_dot_sprite();
        for angle in [
            0.0,
            90.0f32.to_radians(),
            180.0f32.to_radians(),
            270.0f32.to_radians(),
        ] {
            let mut canvas = Canvas::new(16, 16);
            canvas.draw_sprite(&sprite, 8.5, 8.5, angle, 1.0, Style::new(1.0));
            assert_eq!(
                canvas.pixels[(8 * 16 + 8) * 4 + 1],
                255,
                "titik tengah harus tetap di pivot untuk sudut {angle}"
            );
        }
    }

    #[test]
    fn lapisan_stack_naik_ke_atas_dan_makin_terang() {
        let sprite = solid_sprite(1, 1, [255, 255, 255, 255]);
        let stack = SpriteStack {
            sprite: &sprite,
            layers: 3,
            spacing: 3.0,
            scale: 1.0,
            base_shade: 0.4,
        };
        assert_eq!(stack.layer_center_y(15.0, 0, 1.0), 14.5);
        assert_eq!(stack.layer_center_y(15.0, 1, 1.0), 11.5);
        assert_eq!(stack.layer_center_y(15.0, 2, 1.0), 8.5);

        let mut canvas = Canvas::new(16, 16);
        canvas.draw_stack(&stack, 8.0, 15.0, 0.0, 1.0, Style::new(1.0));
        // Satu piksel per lapisan, dari bawah ke atas.
        let alpha = |canvas: &Canvas, x: usize, y: usize| canvas.pixels[(y * 16 + x) * 4 + 3];
        let red = |canvas: &Canvas, x: usize, y: usize| canvas.pixels[(y * 16 + x) * 4];
        assert_eq!(alpha(&canvas, 7, 14), 255);
        assert_eq!(alpha(&canvas, 7, 11), 255);
        assert_eq!(alpha(&canvas, 7, 8), 255);
        // Lapisan bawah lebih gelap daripada lapisan atas (gradasi bayangan).
        assert!(red(&canvas, 7, 14) < red(&canvas, 7, 8));
    }

    #[test]
    fn kamera_proyeksi_dan_inversnya_konsisten() {
        let cam = Camera {
            focus: Vec2::new(3.0, -2.0),
            yaw: 0.7,
            zoom: 1.3,
            view_w: VIEW_W as f32,
            view_h: VIEW_H as f32,
        };
        let (sx, sy) = cam.project(5.0, 4.0);
        let (wx, wz) = cam.unproject(sx, sy);
        assert!((wx - 5.0).abs() < 1e-4);
        assert!((wz - 4.0).abs() < 1e-4);
    }

    /// Referensi rumus lama (sebelum Mat2) untuk tes golden.
    fn rumus_lama(cam: &Camera, x: f32, z: f32) -> (f32, f32) {
        let (sin, cos) = cam.yaw.sin_cos();
        let dx = x - cam.focus.x;
        let dz = z - cam.focus.y;
        let scale = cam.zoom * PX_PER_UNIT;
        (
            VIEW_W as f32 / 2.0 + (dx * cos - dz * sin) * scale,
            VIEW_H as f32 / 2.0 + (dx * sin + dz * cos) * scale * Y_SQUASH,
        )
    }

    #[test]
    fn proyeksi_mat2_identik_dengan_rumus_lama() {
        for (yaw, zoom) in [(0.0, 1.0), (0.7, 1.3), (-1.2, 0.6), (2.9, 2.2)] {
            let cam = Camera {
                focus: Vec2::new(3.0, -2.0),
                yaw,
                zoom,
                view_w: VIEW_W as f32,
                view_h: VIEW_H as f32,
            };
            for gx in [-30.0, -7.5, 0.0, 4.25, 38.0] {
                for gz in [-25.0, -1.0, 0.0, 12.5, 38.0] {
                    let (new_x, new_y) = cam.project(gx, gz);
                    let (old_x, old_y) = rumus_lama(&cam, gx, gz);
                    assert!((new_x - old_x).abs() < 1e-4, "x: {new_x} vs {old_x}");
                    assert!((new_y - old_y).abs() < 1e-4, "y: {new_y} vs {old_y}");
                    // Invers proyeksi juga harus konsisten.
                    let (wx, wz) = cam.unproject(new_x, new_y);
                    assert!((wx - gx).abs() < 1e-3, "wx: {wx} vs {gx}");
                    assert!((wz - gz).abs() < 1e-3, "wz: {wz} vs {gz}");
                }
            }
        }
    }

    #[test]
    fn warna_malam_lebih_gelap_dan_kebiruannya_naik() {
        let day = lit_color([200, 200, 200, 255], 1.0, 1.0);
        let night = lit_color([200, 200, 200, 255], 1.0, 0.15);
        assert!(night[0] < day[0]);
        assert!(night[2] as i32 - night[0] as i32 > day[2] as i32 - day[0] as i32);
    }
}
