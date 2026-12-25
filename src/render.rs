#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Input {
    kind: i32,
    key: i32,
    x: f32,
    y: f32,
    text: [u8; 32],
}
unsafe extern "C" {
    fn boot(headless: bool, compatibility: bool) -> bool;
    fn error_msg() -> *const c_char;
    fn shutdown_game();
    fn next_event(input: *mut Input) -> bool;
    fn text_mode(active: bool);
    fn frame_begin(playing: bool);
    fn frame_end();
    fn discard_map(next_skin: i32);
    fn warm_boundary(district: i32);
    fn sync_draw();
    fn snap(path: *const c_char);
    #[link_name = "box"]
    fn raw_box(x: f32, y: f32, w: f32, h: f32, c: u32, a: i32);
    fn seg(x: f32, y: f32, u: f32, v: f32, col: u32, a: i32);
    fn txt(
        msg: *const c_char,
        x: f32,
        y: f32,
        size: i32,
        col: u32,
        align: i32,
        font: i32,
        max_width: f32,
    );
    fn image(k: i32, v: i32, n: i32, skin: i32, x: f32, y: f32, z: f32, a: f32, rot: f32);
}
const DARK: u32 = 0x101415;
const PANEL: u32 = 0x202729;
const LIT: u32 = 0x394345;
const WHITE: u32 = 0xebeae0;
const LIGHT: u32 = 0xacb6b5;
const GOLD: u32 = 0xf4b358;
const GREEN: u32 = 0xaccba5;
const RED: u32 = 0xfa7962;
fn rect(x: f32, y: f32, w: f32, h: f32, col: u32, a: i32) {
    unsafe { raw_box(x, y, w, h, col, a) }
}
fn line(a: V, b: V, col: u32, alpha: i32) {
    unsafe { seg(a.x, a.y, b.x, b.y, col, alpha) }
}
fn text(x: f32, y: f32, size: i32, col: u32, align: i32, font: i32, s: &str) {
    let s = CString::new(s).unwrap();
    unsafe { txt(s.as_ptr(), x, y, size, col, align, font, 0.) }
}
fn label(x: f32, y: f32, size: i32, col: u32, s: &str) {
    text(x, y, size, col, 0, 0, s)
}
fn right(x: f32, y: f32, size: i32, col: u32, s: &str) {
    text(x, y, size, col, 2, 0, s)
}
fn title(x: f32, y: f32, size: i32, s: &str) {
    text(x, y, size, WHITE, 0, 1, s)
}
fn center(x: f32, y: f32, size: i32, col: u32, s: &str) {
    text(x, y, size, col, 1, 0, s)
}
fn pic(k: i32, b: i32, n: i32, skin: i32, p: V, z: f32, a: f32) {
    unsafe { image(k, b, n, skin, p.x, p.y, z, a, 0.) }
}
fn panel(x: f32, y: f32, w: f32, h: f32) {
    rect(x + 2., y + 4., w, h, 0x030709, 88);
    rect(x, y, w, h, DARK, 239);
    rect(x, y, w, 1., LIGHT, 116);
    rect(x, y + 1., 1., h - 1., LIGHT, 32);
    rect(x, y + h - 1., w, 1., 0x030609, 160)
}
fn display(x: f32, y: f32, size: i32, col: u32, s: &str) {
    text(x, y, size, col, 0, 1, s)
}
fn code(x: f32, y: f32, size: i32, col: u32, s: &str) {
    text(x, y, size, col, 0, 2, s)
}
fn symbol(id: i32, x: f32, y: f32, scale: f32) {
    pic(34, id, 0, 0, v(x, y), scale / 64., 1.)
}
fn icon(a: Item, x: f32, y: f32, w: f32, h: f32) {
    if a.id < 10 {
        pic(
            32,
            a.id as i32,
            a.mods,
            0,
            v(x, y),
            (w / 720.).min(h / 256.),
            1.,
        )
    } else {
        pic(31, a.id as i32, 0, 0, v(x, y), h.min(w) / 144., 1.)
    }
}
fn snow(t: f32, rain: bool) {
    for i in 0..185 {
        let j = i as f32;
        let m = (i % 7) as f32 / 7.;
        let x = (j * 641.71 + t * 14. * (m + 1.)) % 1440.;
        let y = (j * 327.32 + t * if rain { 878. } else { 39. } * (m + 0.58)) % 810.;
        if rain {
            line(v(x, y), v(x + 2., y + 16.), WHITE, 66)
        } else {
            rect(
                x,
                y,
                m * 1.7 + 0.6,
                m * 1.7 + 0.8,
                WHITE,
                (m * 124.) as i32 + 48,
            )
        }
    }
}
fn time_text(t: f32) -> String {
    let a = (t as i32).max(0);
    format!("{}:{:02}", a / 60, a % 60)
}
#[repr(C)]
#[derive(Default)]
struct Pose {
    x: f32,
    y: f32,
    scale: f32,
    angle: f32,
    travel: f32,
    phase: f32,
    motion: f32,
    sprint: f32,
    crouch: f32,
    focus: f32,
    kick: f32,
    reload: f32,
    time: f32,
    fall: f32,
    role: i32,
    gun: i32,
    gear: i32,
    mods: i32,
    ident: i32,
}
unsafe extern "C" {
    fn fallen(pose: *const Pose);
    fn actor(pose: *const Pose);
    fn submit_actors();
    fn muzzle(i: usize, out: *mut f32);
}
fn human(r: &Raid, k: &Keys, index: Option<usize>) {
    let foe = index.map(|i| &r.foes[i]);
    let (pos, role, angle, walk, gun, travel, gear, run, low, focus, reload) = if let Some(a) = foe
    {
        let speed = a.g.spec().reload;
        let reload = if a.g.mag == a.g.spec().size && a.lag > 0. {
            1. - (a.lag / speed).min(1.)
        } else {
            0.
        };
        (
            a.pos,
            a.role as i32 + 1,
            a.dir,
            a.walk,
            a.g,
            a.way - a.pos,
            (a.rig.id as i32 - 31).max(0),
            a.role == 3 && a.alert > 0.,
            false,
            (a.sight * 2.).min(1.),
            reload,
        )
    } else {
        let dir = v(
            (k.down(7) || k.down(79)) as i32 as f32 - (k.down(4) || k.down(80)) as i32 as f32,
            (k.down(22) || k.down(81)) as i32 as f32 - (k.down(26) || k.down(82)) as i32 as f32,
        )
        .inv()
        .unit();
        let reload = r
            .act
            .as_ref()
            .filter(|a| a.what <= 2)
            .map_or(0., |a| 1. - a.left / a.total);
        let armor = rig(&r.kit).map_or(0, |i| r.kit[i].id as i32 - 31);
        (
            r.pos,
            0,
            r.dir,
            r.walk,
            r.gun(),
            if r.pack { v(0., 0.) } else { dir },
            armor + 10 * i32::from(count(&r.kit, 35) > 0),
            r.sprint,
            r.quiet,
            r.focus,
            reload,
        )
    };
    let p = r.screen(pos);
    let kick =
        r.fx.iter()
            .filter(|f| f.kind < 2 && (f.p - pos).len() < 0.45)
            .map(|f| f.ttl / 0.085)
            .fold(0., f32::max);
    let pose = Pose {
        x: p.x,
        y: p.y,
        scale: r.scale(),
        angle,
        travel: travel.dir(),
        phase: walk * std::f32::consts::TAU / if foe.is_some() { 3.7 } else { 3.8 },
        motion: if travel.len() > 0.07 { 1. } else { 0. },
        sprint: if run { 1. } else { 0. },
        crouch: if low { 1. } else { 0. },
        focus,
        kick,
        reload,
        time: r.time,
        fall: 0.,
        role,
        gun: gun.id as i32,
        gear,
        mods: gun.mods,
        ident: index.map_or(0, |i| 1 + i as i32),
    };
    unsafe { actor(&pose) }
}
fn remains(r: &Raid, i: usize) {
    let a = &r.crates[i];
    // Pre-upgrade careers have only the role name and any remaining loot.
    let f = a.fallen.unwrap_or_else(|| Fallen {
        role: ROLES.iter().position(|&name| name == a.kind).unwrap_or(0),
        angle: i as f32 * 2.4,
        gun: a
            .inv
            .iter()
            .find(|g| g.id < GUNS.len())
            .copied()
            .unwrap_or_else(|| it(0, 1)),
        armor: rig(&a.inv).map_or(0, |idx| a.inv[idx].id),
        at: -1.,
    });
    let p = r.screen(a.p);
    let t = ((r.time - f.at) / 0.42).clamp(0., 1.);
    let pose = Pose {
        x: p.x,
        y: p.y,
        scale: r.scale(),
        angle: f.angle,
        fall: t * t * (2. - t),
        role: f.role as i32 + 1,
        gun: f.gun.id as i32,
        gear: f.armor.saturating_sub(31) as i32,
        mods: f.gun.mods,
        ident: i as i32,
        time: f.at,
        ..Pose::default()
    };
    let pool = ((r.time - f.at) / 1.7).clamp(0., 1.);
    if t > 0.6 {
        let offset = unit(f.angle).proj() * -0.27;
        pic(
            20,
            0,
            (i % 3) as i32,
            0,
            p + offset * r.scale(),
            (0.23 + 0.64 * pool) * r.scale(),
            0.86,
        );
    }
    unsafe { fallen(&pose) }
    if !a.inv.is_empty() && t == 1. {
        let c = if a.open { 0x98a9a5 } else { 0xfce2a9 };
        rect(p.x - 5., p.y + 11., 10., 4., DARK, 185);
        rect(p.x - 4., p.y + 12., 8., 2., c, 230);
    }
}
// Flicker, drifting sparks and smoke follow a local phase. Rendering must
// never advance the simulation RNG or create additional collision geometry.
fn firelight(p: V, scale: f32, t: f32, power: f32) {
    let glow = (0.85 + 0.08 * (t * 12.1).sin() + 0.06 * (t * 21.8).cos()) * power;
    pic(22, 3, 0, 0, p, scale * 0.98, glow * 0.39);
    pic(22, 1, 0, 0, p, scale * 0.38, glow * 0.61);
    for i in 0..3 {
        let f = (t * 0.43 + i as f32 / 3.).fract();
        let at = p + v(9. * f + 29. * f * f, -8. - f * 93.) * scale;
        pic(
            19,
            1,
            0,
            0,
            at,
            (0.31 + 0.52 * f) * scale,
            power * (1. - f) * 0.52,
        );
    }
    for i in 0..13 {
        let j = i as f32;
        let f = (t * (0.72 + j * 0.021) + j * 0.38).fract();
        let at = p + v(
            (j * 3.7 + f * 5.).sin() * 12. + f * f * 24.,
            -f * (33. + j * 5.),
        ) * scale;
        line(
            at,
            at + v(1., -2.) * scale,
            if i % 3 == 0 { 0xffdb7c } else { 0xff6b1a },
            (245. * power * (1. - f)) as i32,
        );
    }
}
fn render_raid(base: &Profile, m: &Map, k: &Keys) {
    let r = base.live.as_ref().unwrap();
    let z = r.scale();
    let zone = &ZONES[m.z];
    let skin = m.z as i32;
    let screen = |u: V| r.screen(u);
    let within = |p: V, a: f32| p.x > -a && p.x < 1440. + a && p.y > -a && p.y < 810. + a;
    // The terrain margins continue beyond the perimeter in every direction.
    for j in -4..zone.rows.len() as i32 + 4 {
        for i in -4..zone.rows[0].len() as i32 + 4 {
            let p = screen(v((i * 11 + 4) as f32, (j * 11 + 4) as f32));
            if p.x < -358. || p.x > 1798. || p.y > 814. || p.y < -425. {
                continue;
            }
            let kind = if i >= 0
                && i < zone.rows[0].len() as i32
                && j >= 0
                && j < zone.rows.len() as i32
            {
                m.tiles[j as usize * zone.rows[0].len() + i as usize].2
            } else {
                0
            };
            pic(
                2,
                kind,
                if kind == 0 {
                    (i + j).rem_euclid(2)
                } else {
                    (i * 3 + j + (i * j) % 7).rem_euclid(3)
                },
                skin,
                p,
                z,
                1.,
            );
        }
    }
    if matches!(m.z, 2 | 10) {
        let width = zone.rows[0].len();
        for (i, &(origin, t, _)) in m.tiles.iter().enumerate() {
            if t != b'~' || !within(screen(origin + v(5.5, 5.5)), 400.) {
                continue;
            }
            for (side, (dx, dy)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
                let x = (i % width) as i32 + dx;
                let y = (i / width) as i32 + dy;
                if x >= 0
                    && y >= 0
                    && x < width as i32
                    && y < zone.rows.len() as i32
                    && zone.rows[y as usize].as_bytes()[x as usize] != b'~'
                {
                    pic(25, side as i32, 0, skin, screen(origin), z, 1.)
                }
            }
        }
    }
    for axis in 0..2 {
        let end = if axis == 1 { m.w } else { m.h };
        let edge = if axis == 1 { m.h } else { m.w };
        for j in (0..end).step_by(5) {
            let t = (j.min(end - 5)) as f32;
            for o in [0., (edge - 4) as f32] {
                let p = screen(if axis == 1 { v(t, o) } else { v(o, t) });
                if within(p, 181.) {
                    pic(24, axis, 0, skin, p, z, 1.)
                }
            }
        }
    }
    for side in 0..4 {
        let a = m.gates[side];
        let b = m.gates[(side + 1) % 4];
        let outer = |p: V| {
            v(
                if p.x < 4. { 0. } else { m.w as f32 },
                if p.y < 4. { 0. } else { m.h as f32 },
            )
        };
        let (u, vv) = (outer(a), outer(b));
        let n = ((vv - u).len() / 2.5).ceil() as i32;
        for j in 0..n {
            let p = screen(u + (vv - u) * (j as f32 / n as f32));
            if !within(p, 120.) {
                continue;
            }
            let q = screen(u + (vv - u) * ((j + 1) as f32 / n as f32));
            rect(p.x - 2., p.y - 45. * z, 4., 46. * z, DARK, 236);
            for l in 0..5 {
                let o = v(0., l as f32 * 10. * z);
                line(p - o, q - o, DARK, 183)
            }
        }
        let p = screen(a);
        let open = r.exits.contains(&side);
        if open {
            pic(23, 0, 0, 0, p, z, 1.)
        }
        if within(p, 155.) {
            let x = p.x + if side == 1 { -77. } else { 77. };
            let y = p.y - 91.;
            rect(x - 2., y + 16., 4., 64., DARK, 235);
            panel(x - 66., y - 22., 132., 44.);
            center(x, y - 10., 14, WHITE, zone.ends[side]);
            center(
                x,
                y + 9.,
                12,
                if open { GREEN } else { LIGHT },
                if open { "OPEN" } else { "CLOSED" },
            );
            rect(x - 55., y + 5., 8., 8., if open { GREEN } else { RED }, 255);
            pic(22, 1, 0, 0, v(x - 49., y + 39.), 0.55, 0.25);
        }
    }
    let mut list = Vec::with_capacity(180);
    for (i, b) in m.blocks.iter().enumerate() {
        let p = screen(b.p);
        // Trenches and channels belong to the floor, below every shadow.
        if b.k == CHANNEL {
            let c = screen(b.p + v(b.w as f32 * 0.5, b.h as f32 * 0.5));
            if within(c, 412.) {
                pic(CHANNEL, b.w * 16 + b.h, 0, skin, p, z, 1.);
                if m.z == 3 {
                    pic(
                        22,
                        3,
                        0,
                        0,
                        c,
                        z * 1.12,
                        0.44 + 0.08 * (r.time * 6. + b.p.x).sin(),
                    );
                }
                for j in 0..14 {
                    let d = j as f32;
                    let t = (r.time * 0.74 + d * 1.314 + b.p.x * 0.1).fract();
                    let local = v(
                        (d * 0.618 + 0.24).fract() * b.w as f32,
                        (0.15 + t * 0.7) * b.h as f32,
                    );
                    let mut u = screen(b.p + local);
                    if m.z == 3 {
                        u.y -= t * t * 57. * z;
                        rect(u.x, u.y, 1.8, 2.2, 0xffdb7c, (241. * (1. - t)) as i32)
                    } else {
                        rect(
                            u.x,
                            u.y,
                            3. + d % 8.,
                            1.,
                            0xafd6d8,
                            (85. * (t * std::f32::consts::PI).sin()) as i32,
                        );
                    }
                }
            }
            continue;
        }
        if !within(p, 455.) {
            continue;
        }
        let d = r.pos.x.clamp(b.p.x, b.p.x + b.w as f32) + r.pos.y.clamp(b.p.y, b.p.y + b.h as f32);
        list.push((d, 0, i))
    }
    for (i, b) in r.crates.iter().enumerate() {
        if (b.body || !b.inv.is_empty()) && within(screen(b.p), 70.) {
            list.push((b.p.x + b.p.y - 0.2, 1, i))
        }
    }
    for (i, a) in r.foes.iter().enumerate() {
        if r.visible(m, a.pos) {
            list.push((200. + a.pos.x + a.pos.y, 2, i))
        }
    }
    // Drawing the actors last keeps visible threats legible even behind tall foreground art.
    // Sight tests above still hide anyone whose line of sight crosses a solid tile.
    list.push((200. + r.pos.x + r.pos.y, 3, 0));
    list.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    for (d, kind, i) in list {
        match kind {
            0 => {
                let b = &m.blocks[i];
                let rel = b.p - r.pos;
                let a = if d > r.pos.x + r.pos.y
                    && rel.x < 2.6
                    && rel.y < 2.6
                    && rel.x + b.w as f32 > 0.
                    && rel.y + b.h as f32 > 0.
                {
                    0.31
                } else {
                    1.
                };
                let variation = match b.k {
                    3..=5 | 7..=14 => {
                        ((b.p.x as i32 * 37 + b.p.y as i32 * 7 + i as i32 * 13) / 5 + b.n) % 4
                    }
                    _ => b.n,
                };
                pic(b.k, b.w * 16 + b.h, variation, skin, screen(b.p), z, a);
                if b.k == 13 && matches!(m.z, 3 | 9) && variation != 3 {
                    let center = screen(b.p + v(b.w as f32, b.h as f32) * 0.5);
                    let offset = if variation % 2 == 0 && m.z == 3 {
                        v(-13., -19.)
                    } else {
                        v(-12., 3.)
                    };
                    firelight(center + offset * z, z * 0.65, r.time + b.p.y, 0.55 * a);
                }
                if b.k == LANDMARK {
                    let c = screen(b.p + v(b.w as f32, b.h as f32) * 0.5);
                    let phase = r.time + b.p.x * 0.3 + b.p.y * 0.86;
                    match m.z {
                        3 | 9 if m.z == 3 || b.n == 1 => {
                            let p = c - if m.z == 3 { v(0., 129.) } else { v(6., 49.) } * z;
                            for j in 0..4 {
                                let t = (phase * 0.49 + 0.25 * j as f32).fract();
                                let u = p + v(t * 45., -t * 67.) * z;
                                pic(
                                    19,
                                    i32::from(m.z == 3),
                                    0,
                                    0,
                                    u,
                                    (0.18 + t * 0.59) * z,
                                    (1. - t) * 0.51 * a,
                                );
                            }
                        }
                        6 if phase.fract() < 0.18 => {
                            pic(22, 4, 0, 0, c + v(17., -149.) * z, z * 0.29, a * 0.8)
                        }
                        11 => pic(
                            22,
                            2,
                            0,
                            0,
                            c - v(0., 46.) * z,
                            z * 0.74,
                            a * (0.29 + 0.05 * (phase * 9.).sin()),
                        ),
                        _ => (),
                    }
                }
            }
            1 => {
                let a = &r.crates[i];
                if a.body {
                    remains(r, i);
                    continue;
                }
                pic(
                    21,
                    a.locked as i32,
                    0,
                    0,
                    screen(a.p),
                    z,
                    if a.open { 0.76 } else { 1. },
                );
                if !a.open {
                    let u = screen(a.p);
                    rect(
                        u.x - 5. * z,
                        u.y - 21. * z,
                        10. * z,
                        3. * z,
                        if a.locked { GOLD } else { WHITE },
                        240,
                    );
                }
            }
            2 => human(r, k, Some(i)),
            _ => human(r, k, None),
        }
    }
    if r.weather == 2 {
        rect(0., 0., 1440., 810., 0x07182a, 74)
    } else if r.weather == 3 {
        rect(0., 0., 1440., 810., 0xc5dce4, 37)
    }
    for &u in &m.lights {
        let p = screen(u);
        if !within(p, 151.) {
            continue;
        }
        let phase = r.time + u.x * 0.41 + u.y * 0.23;
        let fixture = (u.x * 13. + u.y * 7.) as usize % 5;
        if m.z == 11 || (m.z == 7 && fixture > 2) {
            let tint = if fixture == 0 { 4 } else { 2 };
            let lamp = p - v(0., 46. * z);
            pic(22, tint, 0, 0, lamp, 0.72 * z, 0.37);
            rect(lamp.x - 18., lamp.y - 2., 36., 5., DARK, 227);
            rect(
                lamp.x - 16.,
                lamp.y,
                32.,
                2.,
                if tint == 2 { 0xaff1fc } else { 0xff6138 },
                255,
            );
            continue;
        }
        let id = if fixture < 2 {
            1
        } else if matches!(m.z, 3 | 6 | 8 | 9 | 12) {
            6
        } else {
            0
        };
        let power = 0.91 + (phase * 3.2).sin() * 0.07;
        pic(22, 3, 0, 0, p, z * 1.55, power * 0.29);
        pic(36, id, 0, 0, p, z, 1.);
        if id == 1 {
            let at = p + v(27., -64.) * z;
            pic(22, 1, 0, 0, at, z * 0.68, power * 0.5);
            pic(22, 0, 0, 0, at, z * 0.22, power * 0.52);
        } else {
            firelight(
                p - v(0., if id == 6 { 49. } else { 37. }) * z,
                z,
                phase,
                power,
            );
        }
    }
    // Small incandescent axle signals and broken highlights along the quay.
    for &(origin, t, _) in &m.tiles {
        let center = screen(origin + v(5.5, 5.5));
        if !within(center, 380.) {
            continue;
        }
        if t == b'~' {
            for i in 0..38 {
                let j = i as f32;
                let p = center
                    + v(
                        (j * 17.7).cos() * 115. + (r.time + j).sin() * 5.,
                        (j * 65.).sin() * 99.,
                    );
                let a = (1. + (j * 3.4 + r.time * 2.).sin()) * 48.;
                rect(
                    p.x,
                    p.y,
                    4. + j % 9.,
                    1.,
                    if i % 7 == 0 { GOLD } else { WHITE },
                    a as i32,
                );
            }
        }
        if t == b'T' {
            let p = screen(origin + v(2., 7.));
            pic(22, 1, 0, 0, p, 0.79 * z, 0.32);
            rect(p.x - 4., p.y - 17. * z, 8., 3., 0xffba62, 240);
        }
    }
    unsafe { submit_actors() }
    // Look up only poses submitted by this frame's visibility pass.
    let barrel = |i: usize, pos: V| {
        let mut tip = [0f32; 2];
        unsafe { muzzle(i, tip.as_mut_ptr()) }
        screen(pos) + v(tip[0], tip[1]) * z
    };
    if r.gun().has(25) {
        let u = unit(r.dir);
        let q = screen(r.pos + u * m.ray(r.pos, u, 9., false));
        line(barrel(0, r.pos), q - v(0., 25. * z), RED, 210);
    }
    for f in &r.fx {
        let p = screen(f.p) - v(0., 26. * z);
        let q = screen(f.q) - v(0., 26. * z);
        match f.kind {
            0 | 1 => {
                let p = if f.kind == 0 {
                    barrel(0, r.pos)
                } else if let Some((i, a)) = r
                    .foes
                    .iter()
                    .enumerate()
                    .find(|(_, a)| (a.pos - f.p).len() < 0.45 && r.visible(m, a.pos))
                {
                    barrel(i + 1, a.pos)
                } else {
                    p
                };
                line(
                    p,
                    q,
                    if f.kind == 0 { GOLD } else { RED },
                    (f.ttl * 2950.) as i32,
                );
                let flash = (f.ttl / 0.085).clamp(0., 1.);
                let u = (q - p).unit();
                pic(22, 0, 0, 0, p + u * 3., 0.29 * z, flash * 0.88);
                for j in -2..=2 {
                    let d = unit(u.dir() + j as f32 * 0.3);
                    line(
                        p,
                        p + d * ((14. - 3. * (j as f32).abs()) * flash * z),
                        0xffebad,
                        (250. * flash) as i32,
                    );
                }
            }
            2 => {
                let t = (1. - f.ttl / 0.23).clamp(0., 1.);
                pic(19, 2, 0, 0, p, (0.28 + 0.31 * t) * z, 0.6 * (1. - t));
                for j in 0..13 {
                    let d = unit(j as f32 * 2.19);
                    let u = p + d * ((21. + (j % 5) as f32 * 6.) * t * z) + v(0., t * t * 32. * z);
                    line(u, u + d * 4., 0x8c2114, (247. * (1. - t)) as i32);
                    rect(u.x, u.y, 2., 2., 0x501014, (238. * (1. - t)) as i32)
                }
            }
            3 => {
                let a = (p - MID).dir();
                let u = MID - v(0., 23.);
                for j in -10..10 {
                    line(
                        u + unit(a + j as f32 * 0.026) * 84.,
                        u + unit(a + (j + 1) as f32 * 0.026) * 84.,
                        WHITE,
                        184,
                    )
                }
            }
            4 => {
                let t = ((f.ttl - 1.16) * 2.).max(0.);
                let b = q + (p - q) * t - v(0., (t * std::f32::consts::PI).sin() * 64.);
                rect(b.x - 5., b.y - 5., 10., 10., RED, 255)
            }
            5 => {
                let t = (1. - f.ttl / 0.33).clamp(0., 1.);
                let wave = |angle: f32| {
                    let d = unit(angle);
                    p + v(d.x, d.y * 0.594) * (173. * z * t.sqrt()) + v(0., 19. * z)
                };
                for i in 0..56 {
                    let arc = std::f32::consts::TAU / 56.;
                    line(
                        wave(i as f32 * arc),
                        wave((i + 1) as f32 * arc),
                        0xffdea5,
                        (172. * (1. - t)) as i32,
                    );
                }
                for j in 0..24 {
                    let d = unit(j as f32 * 2.4);
                    let u = p + d * ((62. + (j % 5) as f32 * 27.) * z * t);
                    let u = u + v(0., (t * t * 68. - 55. * t) * z);
                    line(
                        u,
                        u + d * (z * 13. * (1. - t)),
                        0xffcc74,
                        (250. * (1. - t)) as i32,
                    );
                    if j % 3 == 0 {
                        pic(19, 1, 0, 0, u, 0.83 * z * t, (1. - t) * 0.86);
                    }
                }
                pic(22, 3, 0, 0, p, 2.52 * z, (1. - t).powi(2));
                pic(22, 0, 0, 0, p, 1.7 * z, (1. - t).powi(3));
            }
            6 => {
                let t = (1. - f.ttl / 0.23).clamp(0., 1.);
                let metal = !matches!(m.z, 1 | 4 | 5 | 8);
                let d = (q - p).dir();
                let c = if metal { 0xffcc7a } else { 0xe4c89b };
                pic(
                    19,
                    0,
                    0,
                    0,
                    p - v(0., 16. * t) * z,
                    (0.13 + 0.36 * t) * z,
                    (1. - t) * 0.65,
                );
                if metal {
                    pic(22, 0, 0, 0, p, 0.37 * z, (1. - t).powi(4));
                }
                for j in 0..7 {
                    let u = unit(d + (j as f32 * 3.7 + p.x).sin() * 1.42);
                    let a = p + u * ((22. + (j % 3) as f32 * 13.) * t * z) + v(0., 37. * t * t * z);
                    line(
                        a,
                        a + u * ((1. - t) * if metal { 10. } else { 4. }),
                        c,
                        (255. * (1. - t)) as i32,
                    );
                }
            }
            _ => (),
        }
    }
    if r.weather <= 1 {
        snow(r.time, r.weather == 1)
    }
    if r.bleed || r.hurt > 0. {
        wounds(r, 1.);
    } else {
        pic(37, 0, 0, 0, v(0., 0.), 2., 1.);
    }
    if !r.pack {
        hud(base, m, k)
    }
}
fn wounds(r: &Raid, amount: f32) {
    let intensity = if r.bleed {
        0.52 + 0.24 * r.danger() + 0.24 * r.throb()
    } else {
        0.
    };
    let impact = (r.hurt / 0.45).clamp(0., 1.);
    pic(
        18,
        i32::from(impact > 0.5),
        0,
        0,
        v(0., 0.),
        2.,
        (intensity + impact * 0.94).min(1.) * amount,
    );
}
fn hud(base: &Profile, m: &Map, k: &Keys) {
    let r = base.live.as_ref().unwrap();
    let zone = &ZONES[m.z];
    let g = r.gun();
    let s = g.spec();
    panel(26., 691., 294., 93.);
    rect(
        26.,
        691.,
        3.,
        93.,
        if r.hp < 40. { RED } else { GREEN },
        236,
    );
    if r.bleed {
        code(150., 761., 14, RED, &format!("{:.0} BPM", r.bpm()));
    }
    symbol(9, 55., 718., 30.);
    display(
        79.,
        716.,
        33,
        if r.hp < 40. { RED } else { WHITE },
        &format!("{:02}", r.hp.ceil() as i32),
    );
    for (i, val) in [r.hp, r.stam].iter().enumerate() {
        let y = 707. + i as f32 * 15.;
        rect(146., y, 155., 7., LIT, 255);
        rect(
            146.,
            y,
            1.55 * val,
            7.,
            if i == 1 {
                0x8fabbb
            } else if r.hp < 40. {
                RED
            } else {
                GREEN
            },
            255,
        );
        for j in 1..10 {
            rect(146. + j as f32 * 15.5, y, 1., 7., DARK, 150);
        }
    }
    rect(42., 741., 258., 1., LIGHT, 67);
    code(
        46.,
        761.,
        15,
        WHITE,
        &format!(
            "RIG  {:02}",
            rig(&r.kit).map_or(0, |i| r.kit[i].hp.ceil() as i32)
        ),
    );
    right(
        299.,
        761.,
        14,
        LIGHT,
        if r.sprint {
            "SPRINT"
        } else if r.quiet {
            "CREEP"
        } else if r.winded {
            "WINDED"
        } else {
            "WALK"
        },
    );
    if r.bleed || r.leg || r.arm {
        rect(26., 646., 294., 39., 0x852f23, 247);
        if r.bleed {
            rect(26., 646., 294., 39., 0xbd2219, (r.throb() * 163.) as i32);
            // The little double peak shares the audio clock even on mute.
            let pulse = if r.throb() > 0.24 { WHITE } else { 0xffaaa1 };
            let wave = [
                (0., 0.),
                (6., 0.),
                (9., -4.),
                (12., 4.),
                (15., -10.),
                (18., 7.),
                (21., 0.),
                (26., 0.),
            ];
            for segment in wave.windows(2) {
                let p = |a: (f32, f32)| v(35. + a.0, 665. + a.1);
                line(p(segment[0]), p(segment[1]), pulse, 255);
            }
        } else {
            symbol(8, 48., 665., 26.);
        }
        display(
            69.,
            665.,
            18,
            WHITE,
            &format!(
                "{}    {}",
                if r.bleed { "[5] BLEED" } else { "" },
                if r.leg || r.arm { "[6] FRACTURE" } else { "" }
            ),
        );
    }
    panel(1086., 691., 328., 93.);
    icon(g, 1151., 720., 111., 44.);
    let low = g.jam || g.mag == 0;
    text(
        1350.,
        718.,
        43,
        if low { RED } else { GOLD },
        2,
        1,
        if g.jam {
            "JAM".into()
        } else {
            format!("{:02}", g.mag)
        }
        .as_str(),
    );
    text(
        1398.,
        727.,
        17,
        WHITE,
        2,
        2,
        &format!("/{}", count(&r.kit, s.ammo)),
    );
    rect(1100., 742., 295., 3., LIT, 244);
    rect(
        1100.,
        742.,
        295. * g.mag as f32 / s.size as f32,
        3.,
        if low { RED } else { GOLD },
        240,
    );
    display(1102., 764., 18, WHITE, &g.name().to_uppercase());
    right(
        1396.,
        764.,
        14,
        if low { RED } else { LIGHT },
        &if low {
            "R   /   RELOAD".into()
        } else {
            format!(
                "{}    /    {}",
                ITEMS[s.ammo].name,
                if g.auto {
                    "AUTO"
                } else if g.id == 3 {
                    "PUMP"
                } else if g.id == 7 {
                    "BOLT"
                } else {
                    "SEMI"
                }
            )
        },
    );
    for (i, id) in [39, 36, 37, 38].into_iter().enumerate() {
        let x = 510. + i as f32 * 106.;
        let n = count(&r.kit, id);
        let style = if n > 0 {
            Finish::Navigation
        } else {
            Finish::Disabled
        };
        pic(35, style as i32 * 4, 99, 52, v(x, 732.), 1., 0.95);
        keycap(x + 32., 758., &(i + 3).to_string());
        icon(it(id, 1), x + 54., 758., 38., 38.);
        right(
            x + 88.,
            758.,
            17,
            if n > 0 { WHITE } else { LIGHT },
            &n.to_string(),
        );
    }
    panel(1244., 26., 170., 49.);
    code(1260., 50., 14, LIGHT, "RAID");
    text(
        1396.,
        49.,
        29,
        if r.limit - r.time < 60. { RED } else { WHITE },
        2,
        1,
        &time_text(r.limit - r.time),
    );
    if r.time < 7. || k.down(10) {
        panel(27., 26., 389., 140.);
        title(46., 54., 29, zone.name);
        right(394., 53., 14, LIGHT, WEATHER[r.weather]);
        label(
            46.,
            86.,
            15,
            GREEN,
            &format!(
                "EXITS   {} / {}",
                zone.ends[r.exits[0]], zone.ends[r.exits[1]]
            ),
        );
        label(46., 117., 14, GOLD, CONTRACTS[base.job()]);
        label(46., 145., 13, LIGHT, "Hold G  Briefing     TAB  Pack")
    } else {
        pic(
            35,
            Finish::Navigation as i32 * 4,
            145,
            38,
            v(27., 26.),
            1.,
            0.94,
        );
        keycap(61., 45., "G");
        display(79., 44., 17, WHITE, "BRIEFING")
    }
    let mut prog = 0.;
    let msg = if r.extract > 0. {
        prog = r.extract / 5.;
        format!("EXTRACTING    {:0.1} s", 5. - r.extract)
    } else if let Some(a) = &r.act {
        prog = 1. - a.left / a.total;
        format!("{}    X  Cancel", a.name())
    } else if r.msg_t > 0. {
        r.msg.clone()
    } else if let Some(i) = r.nearby(m) {
        let b = &r.crates[i];
        format!(
            "E   {}  {}",
            if b.open {
                "Open"
            } else if b.locked {
                "Unlock"
            } else {
                "Search"
            },
            b.kind
        )
    } else {
        String::new()
    };
    if !msg.is_empty() {
        let w = (msg.len() as f32 * 9.6 + 40.).max(234.);
        let prompt = msg.strip_prefix("E   ");
        let x = 720. - w / 2.;
        if prompt.is_some() {
            pic(
                35,
                Finish::Navigation as i32 * 4,
                w as i32,
                41,
                v(x, 499.),
                1.,
                0.97,
            );
            keycap(x + 34., 519., "E");
        } else {
            panel(x, 499., w, 41.);
        }
        text(
            if prompt.is_some() { 741. } else { 720. },
            519.,
            17,
            if r.extract > 0. { GREEN } else { WHITE },
            1,
            0,
            prompt.unwrap_or(&msg),
        );
        rect(720. - w / 2., 537., w * prog, 4., GREEN, 255)
    }
    let u = k.cursor;
    let d = 11. - r.focus * 5. + r.kick;
    for dir in [v(1., 0.), v(-1., 0.), v(0., 1.), v(0., -1.)] {
        let p = u + dir * d;
        let q = p + dir * 8.;
        let offset = v(dir.y, dir.x);
        line(p - offset, q - offset, DARK, 255);
        line(p + offset, q + offset, DARK, 255);
        line(p, q, WHITE, 255)
    }
    rect(u.x - 2., u.y - 2., 4., 4., GOLD, 255)
}
