use crate::{
    math::Vec2,
    render::{Camera, Canvas},
    world::World,
};
pub type Point = (f32, f32);
pub type Route = &'static [Point];
pub type Stop = (&'static str, f32, f32);
pub const VILLAGE: &[Stop] = &[
    ("Taman Kenangan", -12., 19.),
    ("Kamp Jamur", -130., 68.),
    ("Kebun Apel", 118., 86.),
    ("Pondok pemain", 40., -32.),
];
pub const STOPS: [[Stop; 3]; 5] = [
    [
        ("Sarang Akar", -34., -25.),
        ("Koloni Jamur", -24., 22.),
        ("Kebun Spora", 23., 28.),
    ],
    [
        ("Mata Air", -31., -33.),
        ("Kolam Pantul", -32., 16.),
        ("Dermaga", 25., 31.),
    ],
    [
        ("Peleburan", -34., -7.),
        ("Tambang", -22., 30.),
        ("Menara Bara", 28., -35.),
    ],
    [
        ("Makam Utara", -34., -30.),
        ("Aula Es", -30., 24.),
        ("Taman Lonceng", 28., 27.),
    ],
    [
        ("Lingkar Gema", -35., 0.),
        ("Observatorium", 0., -42.),
        ("Ruang Bayang", 30., 28.),
    ],
];
pub fn stops(w: &World) -> &'static [Stop] {
    if w.in_abyss {
        &STOPS[w.depth]
    } else {
        VILLAGE
    }
}
pub fn routes(depth: usize) -> &'static [Route] {
    match depth {
        0 => &[
            &[
                (0., -20.),
                (-15., -20.),
                (-34., -25.),
                (-39., -9.),
                (-37., 8.),
                (-24., 22.),
                (-10., 36.),
                (0., 40.),
            ],
            &[(0., 40.), (23., 28.), (34., 22.), (36., 8.)],
        ],
        1 => &[
            &[
                (0., -20.),
                (-14., -30.),
                (-31., -33.),
                (-43., -22.),
                (-42., 0.),
                (-32., 16.),
                (-14., 25.),
                (0., 25.),
            ],
            &[(0., 40.), (12., 33.), (25., 31.), (34., 20.), (36., 8.)],
        ],
        2 => &[
            &[
                (0., -20.),
                (-19., -20.),
                (-19., -7.),
                (-34., -7.),
                (-34., 12.),
                (-22., 12.),
                (-22., 30.),
                (0., 30.),
            ],
            &[
                (0., -20.),
                (14., -20.),
                (14., -35.),
                (28., -35.),
                (40., -35.),
                (40., -12.),
            ],
        ],
        3 => &[
            &[
                (0., -20.),
                (-17., -20.),
                (-17., -30.),
                (-34., -30.),
                (-34., 24.),
                (-30., 24.),
                (0., 24.),
            ],
            &[
                (0., -20.),
                (24., -20.),
                (24., -32.),
                (40., -32.),
                (40., -12.),
            ],
            &[(0., 40.), (28., 40.), (28., 27.), (28., 8.)],
        ],
        _ => &[
            &[
                (0., 40.),
                (-21., 33.),
                (-35., 18.),
                (-35., 0.),
                (-29., -20.),
                (-18., -35.),
                (0., -42.),
                (17., -36.),
                (30., -27.),
                (40., -12.),
            ],
            &[(0., 40.), (16., 38.), (30., 28.), (36., 8.)],
        ],
    }
}
pub const LINK: Route = &[(36., 8.), (40., -12.)];
pub fn near_path(depth: usize, p: Vec2, r: f32) -> bool {
    routes(depth).iter().copied().chain([LINK]).any(|route| {
        route.windows(2).any(|seg| {
            let a = Vec2::new(seg[0].0, seg[0].1);
            let v = Vec2::new(seg[1].0, seg[1].1).sub(a);
            let t = (p.sub(a).dot(v) / v.dot(v)).clamp(0., 1.);
            p.distance_to(a.add(v.scale(t))) < r
        })
    })
}
pub fn reserved(x: f32, z: f32) -> bool {
    VILLAGE
        .iter()
        .any(|&(_, a, b)| (x - a).abs() < 14. && (z - b).abs() < 12.)
        || (x.abs() < 12. && z.abs() < 10.)
        || ((x - 42.).abs() < 12. && (z - 38.).abs() < 10.)
        || (x + 96.).hypot(z - 24.) < 13.
}
pub fn village_floor(c: &mut Canvas, cam: &Camera, l: f32) {
    let area = |c: &mut Canvas, x, z, w, h, col| {
        c.draw_world_rect(cam, Vec2::new(x, z), Vec2::new(w, h), col, l)
    };
    let path = [184, 148, 100, 255];
    area(c, -12., 19., 11.4, 8.4, [78, 119, 91, 255]);
    area(c, -12., 19., 10.9, 7.9, [112, 148, 100, 255]);
    area(c, -12., 21.5, 1.28, 6.5, path);
    area(c, -12., 19., 9.6, 0.85, path);
    for a in [-130., 118.] {
        let b = if a < 0. { 68. } else { 86. };
        c.draw_world_ellipse(
            cam,
            Vec2::new(a, b),
            Vec2::new(10., 7.),
            [165, 158, 91, 255],
            l,
        );
    }
    for i in -5..=5 {
        area(
            c,
            -12. + (i % 2) as f32 * 0.24,
            22. + i as f32,
            0.59,
            0.36,
            [202, 186, 150, 255],
        );
    }
    // Small courts keep market goods off the through roads.
    for (i, &(_, _, x, z)) in crate::expedition::SITES.iter().enumerate() {
        let (dx, dz, width, height) = match i {
            0..=2 => (0., 7.3, 11., 2.85),
            3 => (-8.6, 2., 3.3, 5.4),
            4 => (9., 7.6, 5., 2.9),
            _ => (9., 4.5, 3.6, 4.7),
        };
        area(c, x + dx, z + dz, width, height, [155, 142, 92, 255]);
        area(
            c,
            x + dx,
            z + dz,
            width - 0.25,
            height - 0.3,
            [192, 165, 108, 255],
        );
    }
    // Pebbles and grass fringes stay fixed in world coordinates.
    for &(x, z, w, h) in crate::scene::VILLAGE_ROADS {
        let wide = w > h;
        let span = w.max(h);
        let along = if wide {
            cam.focus.x - x
        } else {
            cam.focus.y - z
        };
        let cross = if wide {
            cam.focus.y - z
        } else {
            cam.focus.x - x
        };
        if cross.abs() > 42. {
            continue;
        }
        for i in (along - 38.).max(-span).ceil() as i32..=(along + 38.).min(span).floor() as i32 {
            let m = (i * 73 + (x + z) as i32).rem_euclid(41);
            let side = if m % 2 == 0 { 1. } else { -1. };
            let lateral = side * (w.min(h) - 0.08 - (m % 5) as f32 * 0.10);
            let (a, b) = if wide {
                (x + i as f32, z + lateral)
            } else {
                (x + lateral, z + i as f32)
            };
            area(
                c,
                a,
                b,
                0.11 + (m % 4) as f32 * 0.09,
                0.12,
                if m % 3 == 0 {
                    [114, 123, 73, 255]
                } else {
                    [177, 135, 81, 255]
                },
            );
            if m % 4 == 0 {
                area(c, a, b - lateral * 0.77, 0.18, 0.08, [178, 137, 88, 255]);
            }
        }
    }
}
pub const TINT: [[u8; 4]; 5] = [
    [166, 212, 106, 255],
    [93, 227, 232, 255],
    [255, 145, 70, 255],
    [180, 221, 255, 255],
    [203, 141, 245, 255],
];
fn water(depth: usize) -> &'static [Route] {
    match depth {
        1 => &[
            &[
                (-51., -56.),
                (-38., -43.),
                (-31., -33.),
                (-27., -20.),
                (-32., -8.),
                (-28., 8.),
                (-32., 16.),
                (-15., 36.),
                (-19., 56.),
            ],
            &[(53., 56.), (45., 42.), (25., 31.), (20., 22.), (12., 19.)],
        ],
        2 => &[
            &[
                (-43., -56.),
                (-46., -33.),
                (-31., -25.),
                (-25., -13.),
                (-31., 0.),
                (-22., 12.),
                (-12., 23.),
                (-15., 39.),
                (-34., 56.),
            ],
            &[
                (49., -56.),
                (36., -39.),
                (35., -24.),
                (23., -15.),
                (28., 0.),
                (18., 19.),
                (20., 35.),
                (40., 56.),
            ],
            &[(-56., 27.), (-40., 21.), (-22., 12.)],
            &[(56., 21.), (38., 16.), (18., 19.)],
        ],
        _ => &[],
    }
}
pub fn abyss_floor(c: &mut Canvas, cam: &Camera, w: &World) {
    let n = w.depth;
    let tint = TINT[n];
    let disk = |c: &mut Canvas, p: Vec2, r: f32, col| {
        c.draw_world_ellipse(cam, p, Vec2::new(r, r), col, 1.)
    };
    let ring =
        |c: &mut Canvas, p: Vec2, r: f32, col| c.draw_world_ring(cam, p, r - 0.16, r, col, 1.);
    // Stamped cross sections follow the world projection, including camera rotation.
    let stroke = |c: &mut Canvas, line: Route, r: f32, col, pattern: bool| {
        for pair in line.windows(2) {
            let (a, b) = pair[0];
            let (x, y) = pair[1];
            let len = (x - a).hypot(y - b);
            let steps = (len * 2.).ceil() as i32;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let p = Vec2::new(a + (x - a) * t, b + (y - b) * t);
                if (p.x - cam.focus.x).abs() > 39. || (p.y - cam.focus.y).abs() > 39. {
                    continue;
                }
                if !pattern {
                    disk(c, p, r, col)
                } else if i % 5 == 0 {
                    let f = (w.elapsed * 2. + i as f32).sin() * 0.18;
                    c.draw_world_ellipse(
                        cam,
                        p.add(Vec2::new(f, 0.)),
                        Vec2::new(0.26, 0.11),
                        col,
                        1.,
                    );
                }
            }
        }
    };
    if n == 0 {
        for (x, z) in [
            (-47., -43.),
            (-51., 31.),
            (39., -45.),
            (47., 43.),
            (18., -32.),
            (-19., 0.),
            (20., 18.),
        ] {
            for i in 0..7 {
                let a = i as f32 * 0.897;
                for k in 0..25 {
                    let t = k as f32 * 0.5;
                    let theta = a + (t * 0.7).sin() * 0.18;
                    let p = Vec2::new(x + t * theta.cos(), z + t * theta.sin());
                    if p.x.abs() < 4.
                        || p.distance_to(cam.focus) > 36.
                        || p.distance_to(Vec2::new(0., -20.)) < 12.
                    {
                        continue;
                    }
                    disk(c, p, 0.79 - t * 0.037, [54, 36, 44, 255]);
                    disk(c, p, 0.54 - t * 0.031, [118, 78, 62, 255]);
                }
            }
        }
    }
    for &line in water(n) {
        let lava = n == 2;
        let r = if lava { 0.96 } else { 2.1 };
        stroke(
            c,
            line,
            r + 0.3,
            if lava {
                [140, 50, 45, 255]
            } else {
                [63, 138, 176, 255]
            },
            false,
        );
        stroke(
            c,
            line,
            r,
            if lava {
                [234, 83, 37, 255]
            } else {
                [28, 96, 135, 255]
            },
            false,
        );
        stroke(c, line, 0., tint, true);
    }
    if n == 1 {
        for p in [
            Vec2::new(-30., 8.),
            Vec2::new(-35., -34.),
            Vec2::new(34., 38.),
        ] {
            disk(c, p, 7., [57, 160, 172, 255]);
            disk(c, p, 6.6, [31, 106, 147, 255]);
            for k in 0..8 {
                let a = k as f32 * 2.4;
                let q = p.add(Vec2::new(a.cos() * 4., a.sin() * 4.));
                ring(
                    c,
                    q,
                    0.4 + (w.elapsed * 0.65 + a).fract(),
                    [114, 207, 234, 120],
                );
            }
        }
    }
    for &(_, x, z) in &STOPS[n] {
        let p = Vec2::new(x, z);
        if n == 3 {
            c.draw_world_rect(cam, p, Vec2::new(12., 10.), [115, 171, 198, 255], 1.);
            c.draw_world_rect(cam, p, Vec2::new(11.6, 9.6), [57, 93, 125, 255], 1.);
        }
        if n == 4 {
            for r in [9., 12., 12.6] {
                ring(c, p, r, [166, 90, 202, 255]);
            }
        }
    }
    for line in routes(n).iter().copied().chain([LINK]) {
        stroke(c, line, 1.62, [155, 137, 123, 255], false);
        stroke(c, line, 1.44, [84, 76, 94, 255], false);
        stroke(c, line, 0., tint, true);
    }
    // The artery remains continuous over lava, water and roots.
    c.draw_world_rect(
        cam,
        Vec2::new(20., 8.),
        Vec2::new(20., 1.),
        [85, 74, 91, 255],
        1.,
    );
    for s in [-1., 1.] {
        c.draw_world_rect(
            cam,
            Vec2::new(20., 8. + s),
            Vec2::new(20., 0.08),
            [155, 137, 123, 255],
            1.,
        );
    }
    for i in 1..20 {
        disk(c, Vec2::new(i as f32 * 2., 8.), 0.12, tint);
    }
    for &(_, x, z) in &STOPS[n] {
        let p = Vec2::new(x, z);
        disk(c, p, 5.4, [54, 52, 72, 255]);
        ring(c, p, 5.4, tint);
        ring(c, p, 4.8, [135, 121, 150, 255]);
        for k in 0..12 {
            let a = k as f32 * std::f32::consts::TAU / 12.;
            let p = p.add(Vec2::new(a.cos() * 4.2, a.sin() * 4.2));
            disk(c, p, 0.17, tint);
        }
    }
    let p = Vec2::new(0., -20.);
    for r in [10.8, 11.4] {
        ring(c, p, r, [tint[0], tint[1], tint[2], 135]);
    }
}
