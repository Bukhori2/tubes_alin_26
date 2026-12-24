use super::*;
use crate::render::Sprite;
pub(super) fn village_details<'a>(
    a: &'a Assets,
    w: &World,
    put: &mut impl FnMut(f32, f32, &'a Sprite, f32),
    characters: &mut Vec<CharacterDraw<'a>>,
) {
    let v = &a.village;
    let t = w.elapsed;
    // The memorial garden opens south onto the footpath to the farm.
    if w.player.pos.distance_to(Vec2::new(-12., 19.)) < 56. {
        for i in -3..=3 {
            let x = -12. + 3.2 * i as f32;
            put(x, 11., &v["ironrail"], 1.);
            if i != 0 {
                put(x, 27., &v["ironrail"], 1.);
            }
        }
        for s in [-1., 1.] {
            let x = -12. + s * 10.8;
            for z in [12., 16., 22., 26.] {
                put(x, z, &v["cypress"], 1.08);
            }
            for z in [14., 18., 20., 24.] {
                put(x, z, &v["bush"], 1.);
            }
            put(-12. + s * 1.9, 27., &v["gatepost"], 1.);
            put(-12. + s * 3., 13., &a.village_lamp, 1.6);
            put(-12. + s * 4.7, 25., &v["bench"], 1.);
            for (k, z) in [15.7, 21.9].into_iter().enumerate() {
                for i in 0..3 {
                    let u = -12. + s * (3. + i as f32 * 3.);
                    put(u, z, &v[["grave0", "grave1", "grave2"][(k + i) % 3]], 1.04);
                    put(
                        u + s * 0.83,
                        z + 0.46,
                        &v[["lilies", "lavender", "poppies"][(i + 2 * k) % 3]],
                        0.63,
                    );
                }
            }
            put(-12. + s * 8., 25., &v["lavender"], 1.2);
        }
        put(-12., 13., &v["memorial"], 1.25);
    }
    for (x, z, k) in [
        (-10., -1., "maple"),
        (-10., 1., "basket"),
        (-15.7, 3.8, "barrel"),
        (-2., -2., "lilies"),
        (-7., 7., "bush"),
        (4., 10., "oak"),
        (1., 5., "planter"),
        (5., 6., "sign"),
        (-11., 8., "lavender"),
        (2., 9., "bush"),
        (6., 15., "sakura"),
        (-89., 29., "boulder"),
        (-104., 30., "cypress"),
        (-103., 17., "slate"),
        (-90., 16., "cypress"),
        (-106., 23., "fern"),
        (-88., 23., "lavender"),
        (-97., 32., "lilies"),
        (-93., 33., "bush"),
        (31., 36., "bench"),
        (33., 37., "lilies"),
        (49., 39., "sunflowers"),
        (52., 37., "maple"),
        (31., 32., "oak"),
        (50., 43., "bush"),
        (42., 45., "poppies"),
        (34., 44., "hay"),
        (46., 45., "lavender"),
        (34., -26., "bench"),
        (47., -25., "sakura"),
        (49., -32., "oak"),
        (32., -32., "ore"),
        (37., -38., "apple"),
        (46., -35., "maple"),
        (35., -25., "poppies"),
        (37., -36., "fern"),
        (47., -27., "bush"),
        (-42., -14., "bench"),
        (-30., -14., "sign"),
        (-42., -2., "lilies"),
        (-30., -1., "sunflowers"),
    ] {
        put(x, z, &v[k], 1.);
    }
    put(-13.5, 1.4, &a.market_stall, 1.4);
    characters.push(CharacterDraw {
        x: -13.,
        z: 3.6,
        sheet: &a.npcs[0],
        direction: Direction::Down,
        moving: false,
        phase: 0.25,
    });
    put(3., 2.2, &a.village_well, 1.12);
    for (x, z) in [
        (-99., 29.),
        (-93., 29.),
        (1., 2.),
        (0.5, -2.2),
        (38., -26.),
        (38., 36.),
    ] {
        put(x, z, &a.village_lamp, 1.48);
    }
    for &(name, x, z) in &landscape::VILLAGE[1..3] {
        if w.player.pos.distance_to(Vec2::new(x, z)) > 52. {
            continue;
        }
        let orchard = name == "Kebun Apel";
        for i in 0..4 {
            for side in [-1., 1.] {
                let u = x + side * (4. + i as f32 * 2.65);
                put(u, z - 6., &v[if orchard { "apple" } else { "cedar" }], 0.82);
                put(
                    u,
                    z + 7. + (i as f32 * 1.9).sin(),
                    &v[if orchard { "sunflowers" } else { "toadstools" }],
                    1.15,
                );
                put(
                    u + 0.7,
                    z - 5.,
                    &v[if orchard { "berries" } else { "fern" }],
                    0.82,
                );
            }
        }
        put(
            x - 5.,
            z - 2.,
            if orchard { &a.market_stall } else { &v["tent"] },
            1.55,
        );
        put(
            x + 5.,
            z - 1.,
            if orchard {
                a.produce_cart.frame(t * 3.)
            } else {
                &v["campfire"]
            },
            1.34,
        );
        put(
            x + 8.,
            z + 1.,
            &v[if orchard { "basket" } else { "log" }],
            1.,
        );
        put(x - 6., z + 3., &v["bench"], 1.);
        put(x + 4., z + 3., &v["barrel"], 1.);
        characters.push(CharacterDraw {
            x: x - 3. + t.sin(),
            z: z + 1.6,
            sheet: &a.npcs[1],
            direction: if t.cos() >= 0. {
                Direction::Right
            } else {
                Direction::Left
            },
            moving: true,
            phase: z * 0.1,
        });
        put(x + 3. + (t * 1.5).sin() * 2., z + 5., &v["rabbit"], 0.94);
    }
    // Small rest areas around the outer ring.
    for (x, z) in [
        (-196., -246.),
        (-94., -246.),
        (224., -224.),
        (125., -224.),
        (-196., 245.),
        (-100., 245.),
        (224., 244.),
        (90., 244.),
        (78., -88.),
        (176., 125.),
    ] {
        put(x - 5., z - 3., &v["tent"], 1.18);
        put(x - 3., z - 5., &v["flag"], 1.);
        put(x - 6., z - 1., &v["campfire"], 1.);
        put(x + 4., z + 4., &v["bench"], 1.);
    }
}
pub(super) fn district<'a>(
    a: &'a Assets,
    w: &World,
    put: &mut impl FnMut(f32, f32, &'a Sprite, f32),
    i: usize,
    x: f32,
    z: f32,
    characters: &mut Vec<CharacterDraw<'a>>,
) {
    let v = &a.village;
    let t = w.elapsed;
    let items: &[(f32, f32, &str)] = match i {
        0 => &[
            (-5., 6.7, "basket"),
            (7., 7.5, "barrel"),
            (9., 7.6, "crate"),
            (-8., 9., "sunflowers"),
            (4., 9.4, "basket"),
        ],
        1 => &[
            (-7., 7., "ore"),
            (-1., 7., "anvil"),
            (2., 7., "slate"),
            (6., 8., "bench"),
            (10., 6., "crate"),
        ],
        2 => &[
            (-9., 7., "grainbin"),
            (-5., 7., "hay"),
            (6., 7., "apple"),
            (10., 7., "apple"),
            (-4., 9., "sunflowers"),
            (7., 9., "basket"),
        ],
        3 => &[
            (-10., 0., "tent"),
            (-6.5, 0., "mapboard"),
            (-8., 5., "chest"),
            (-6., 5., "flag"),
            (8., 7., "bench"),
        ],
        4 => &[
            (-9., 1., "bench"),
            (-8., 6., "potions"),
            (6., 6., "lilies"),
            (9., 6., "lavender"),
            (12., 6., "fern"),
            (6., 9., "lavender"),
            (9., 9., "poppies"),
            (12., 9., "lilies"),
        ],
        _ => &[
            (-9., 2., "sakura"),
            (-8., 8., "bench"),
            (8., 2., "bench"),
            (8., 7., "bench"),
            (11., 2., "basket"),
            (11., 7., "barrel"),
        ],
    };
    for &(u, b, key) in items {
        put(x + u, z + b, &v[key], 1.04);
    }
    match i {
        0 => {
            put(x - 9., z + 7., &a.market_stall, 1.6);
            put(x + 1., z + 7., &a.market_stall, 1.6);
            put(x + 5., z + 7., a.produce_cart.frame(t * 3.), 1.);
        }
        1 => put(x - 4., z + 7., a.forge.frame(t * 4.), 1.2),
        2 => put(x + 0.5, z + 7.3, a.windmill.frame(t * 4.), 1.33),
        _ => {}
    }
    let phase = t * 0.58 + i as f32;
    let side = if i >= 3 { -1. } else { 1. };
    characters.push(CharacterDraw {
        x: x + phase.sin() * 4.,
        z: z + 2.45,
        sheet: &a.npcs[1],
        direction: if phase.cos() >= 0. {
            Direction::Right
        } else {
            Direction::Left
        },
        moving: true,
        phase: i as f32 * 0.3,
    });
    characters.push(CharacterDraw {
        x: x + if i == 0 { -9. } else { 3.5 * side },
        z: z + 9.1,
        sheet: &a.npcs[0],
        direction: Direction::Down,
        moving: false,
        phase: i as f32 * 0.6,
    });
    for s in [-1., 1.] {
        put(
            x + 11.7 * s,
            z + if i >= 3 { 7.8 } else { 5.8 },
            &a.village_lamp,
            1.5,
        );
        if i == 4 && s > 0. {
            continue;
        }
        put(
            x + 13.3 * s,
            z - 6.,
            &v[if i == 4 { "lilies" } else { "maple" }],
            1.,
        );
        put(x + 11. * s, z + 11.6, &v["bush"], 1.15);
        put(x + 8.8 * s, z + 11.2, &v["poppies"], 1.);
    }
    if i == 0 || i == 2 || i == 5 {
        put(x - 3. + phase.sin(), z + 9.5, a.hen.frame(t * 3.), 0.9);
    }
}
pub(super) fn depth_details<'a>(
    stacks: &mut Vec<StackDraw<'a>>,
    cam: &Camera,
    a: &'a Assets,
    w: &World,
) {
    let n = w.depth;
    let v = &a.village;
    let relic = &a.abyss_relic[n];
    let life = a.depth_life[n].frame(w.elapsed * 3.);
    let mut place = |x:f32, z:f32, sprite: &'a Sprite, scale| {
        // Keep the NPC patrol corridor and the ground immediately in front clear.
        if crate::systems::NPCS.iter().any(|npc| w.npc_on_map(npc)
            && (npc.x - x).abs() < 2.5 && (-1.0..3.2).contains(&(z - npc.z))) {
            return;
        }
        push(
            stacks,
            cam,
            Vec2::new(x, z),
            SpriteStack {
                sprite,
                layers: 1,
                spacing: 0.,
                scale,
                base_shade: 1.,
            },
            0.,
            0.,
            0.,
        )
    };
    for (j, &(_, x, z)) in landscape::STOPS[n].iter().enumerate() {
        let main = &v[[
            "shrine00", "shrine01", "shrine02", "shrine10", "shrine11", "shrine12", "shrine20",
            "shrine21", "shrine22", "shrine30", "shrine31", "shrine32", "shrine40", "shrine41",
            "shrine42",
        ][n * 3 + j]];
        let offset = if n == 4 && j == 1 { 5.5 } else { 0. };
        place(x + offset, z - 1.95, main, 1.14);
        if n == 1 && j == 2 {
            for s in [-1., 1.] {
                place(x + s * 5., z - 4., &v["post"], 1.2);
            }
        }
        if n == 3 && j == 1 {
            for u in [-9., 9.] {
                for dz in [-6., -1., 4., 8.] {
                    place(x + u, z + dz, relic, 1.28);
                }
            }
        }
        if n == 4 && j == 2 {
            place(x - 5., z - 3., &v["memorial"], 1.35);
        }
        if n == 0 && j == 1 {
            place(x - 4., z - 3., &v["log"], 1.22);
        }

        for i in 0..14 {
            let t = i as f32 * std::f32::consts::TAU / 14.;
            let q = Vec2::new(x + 7.2 * t.cos(), z + 7.2 * t.sin());
            if (i + j) % 3 == 0
                || (q.x - x).abs() < 2.8 && q.y < z
                || (n == 3 && j == 1)
                || q.x.abs() < 3.2
                || landscape::near_path(n, q, 2.4)
                || (q.y - 8.).abs() < 2.4 && q.x > 0.
            {
                continue;
            }
            let obj = match n {
                0 => {
                    if i % 2 == 0 {
                        &v["toadstools"]
                    } else {
                        life
                    }
                }
                1 => {
                    if i % 2 == 0 {
                        relic
                    } else {
                        &a.crystal
                    }
                }
                2 => {
                    if i % 2 == 0 {
                        life
                    } else {
                        &v["slate"]
                    }
                }
                3 if j == 0 => &v[["grave0", "grave1", "grave2"][i % 3]],
                _ => {
                    if i % 2 == 0 {
                        life
                    } else {
                        relic
                    }
                }
            };
            place(q.x, q.y, obj, 0.94 + (i % 3) as f32 * 0.18);
        }
        for s in [-1., 1.] {
            let side = Vec2::new(x + 3.7 * s, z + 2.7);
            if !landscape::near_path(n, side, 1.9) && side.x.abs() > 2.6 {
                place(side.x, side.y, if j == 1 { relic } else { life }, 0.77);
            }
            if j == 0 && n != 3 {
                place(x + 4.5 * s, z - 2.3, relic, 0.73);
            }
            if n == 1 && j == 2 {
                place(x + 3. * s, z + 4., &v["gatepost"], 1.);
            }
            if n == 2 && j == 1 {
                place(x + 2.7 * s, z - 0.3, &v["crate"], 1.1);
            }
        }
    }
    for i in 0..18 {
        let angle = i as f32 * std::f32::consts::TAU / 18.;
        let p = Vec2::new(12.6 * angle.cos(), -20. + 12.6 * angle.sin());
        if p.x.abs() > 4. && !landscape::near_path(n, p, 2.6) {
            place(p.x, p.y, if i % 2 == 0 { life } else { relic }, 1.1);
        }
    }
    for s in [-1., 1.] {
        for k in -13..=13 {
            let z = k as f32 * 4. + 0.7;
            if (z + 20.).abs() < 11.
                || (z - 8.).abs() < 3.
                || (z - 40.).abs() < 5.
                || landscape::near_path(n, Vec2::new(s * 4.6, z), 2.)
            {
                continue;
            }
            place(
                s * 4.6,
                z,
                if k % 3 == 0 { life } else { relic },
                if k % 3 == 0 { 0.85 } else { 0.48 },
            );
        }
    }
}
pub(super) fn highlights(
    canvas: &mut Canvas,
    w: &World,
    cam: &Camera,
    a: &Assets,
    items: &[StackDraw],
) {
    use crate::atmosphere::glow;
    let night = 1. - w.light();
    let v = &a.village;
    for item in items {
        let sprite = item.stack.sprite;
        let scale = item.stack.scale * cam.zoom;
        let (x, y) = (item.base_x, item.base_y);
        let is = |s: &Sprite| std::ptr::eq(s, sprite);
        let lit = |s: &str| is(&v[s]);
        if !(-64.0..cam.view_w + 64.0).contains(&x) || !(-64.0..cam.view_h + 64.0).contains(&y) {
            continue;
        }
        if is(&a.village_lamp) || lit("gatepost") || lit("campfire") {
            let y = y - sprite.h as f32 * scale * 0.73;
            let flicker = (w.elapsed * 4. + x * 0.04).sin() * 0.04;
            glow(
                canvas,
                x,
                y,
                26. * cam.zoom,
                [255, 146, 48],
                night * 0.81 + 0.08 + flicker,
            );
            glow(canvas, x, y, 5. * cam.zoom, [255, 219, 113], night + 0.28);
        } else if is(&a.portal) || lit("memorial") {
            glow(
                canvas,
                x,
                y - 14. * scale,
                23. * cam.zoom,
                [90, 173, 229],
                0.21 + (w.elapsed * 2.).sin() * 0.065,
            );
        } else if w.in_abyss {
            if sprite.w == 46 && sprite.h == 49
                || is(&a.abyss_relic[w.depth])
                || is(a.depth_life[w.depth].frame(w.elapsed * 3.))
                || is(&a.crystal)
            {
                let [r, g, b, _] = landscape::TINT[w.depth];
                glow(
                    canvas,
                    x,
                    y - 9. * scale,
                    21. * scale,
                    [r, g, b],
                    0.18 + (w.elapsed * 2. + x).sin() * 0.06,
                );
            }
        } else if night > 0.04
            && !matches!((sprite.w,sprite.h), (64,64) | (72,72))
            && sprite.w > 38
            && sprite.h > 30
            && !is(&a.tree)
            && !is(a.lumi.frame(w))
        {
            for s in [-1., 1.] {
                glow(
                    canvas,
                    x + sprite.w as f32 * scale * 0.28 * s,
                    y - 12. * scale,
                    11. * scale,
                    [245, 131, 38],
                    night * 0.65,
                );
            }
        }
    }
}
