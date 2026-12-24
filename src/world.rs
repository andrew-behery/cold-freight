struct Zone {
    name: &'static str,
    land: &'static str,
    brief: &'static str,
    ends: [&'static str; 4],
    rows: &'static [&'static str],
    risk: usize,
    skin: i32,
}
#[derive(Clone, Copy, Serialize, Deserialize)]
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn roll(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }
    fn f(&mut self) -> f32 {
        self.roll(1000000) as f32 / 1000000.
    }
    fn one(&mut self, choices: &[usize]) -> usize {
        choices[self.roll(choices.len())]
    }
}
#[derive(Default, Debug, Clone, Copy, Serialize, Deserialize)]
struct V {
    x: f32,
    y: f32,
}
fn v(x: f32, y: f32) -> V {
    V { x, y }
}
impl std::ops::Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        v(self.x + b.x, self.y + b.y)
    }
}
impl std::ops::Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        v(self.x - b.x, self.y - b.y)
    }
}
impl std::ops::Mul<f32> for V {
    type Output = Self;
    fn mul(self, s: f32) -> Self {
        v(self.x * s, self.y * s)
    }
}
impl V {
    fn len(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    fn dir(self) -> f32 {
        // Round once to the game angle. On new glibc, the f32 atan2 symbol
        // would require glibc 2.43 on the machine running the Linux build.
        f64::from(self.y).atan2(f64::from(self.x)) as f32
    }
    fn unit(self) -> V {
        self * (1. / self.len().max(0.001))
    }
    fn proj(self) -> V {
        v((self.x - self.y) * 32., (self.x + self.y) * 19.)
    }
    fn inv(self) -> V {
        v(self.x / 64. + self.y / 38., self.y / 38. - self.x / 64.)
    }
}
fn unit(angle: f32) -> V {
    v(angle.cos(), angle.sin())
}
struct Block {
    p: V,
    w: i32,
    h: i32,
    k: i32,
    n: i32,
}
struct Map {
    z: usize,
    w: i32,
    h: i32,
    cells: Vec<u8>,
    blocks: Vec<Block>,
    tiles: Vec<(V, u8, i32)>,
    lights: Vec<V>,
    gates: [V; 4],
    paths: Vec<i32>,
    queue: Vec<i32>,
    stamp: Vec<u32>,
    epoch: u32,
}
include!("layouts.rs");
impl Map {
    fn new(z: usize, seed: u64) -> Self {
        Self::build(z, seed, 1)
    }
    // Unversioned active raids must reconstruct every old cell, including
    // the original RNG sequence for the perimeter.
    fn build(z: usize, seed: u64, layout: u8) -> Self {
        let zone = &ZONES[z];
        let mut rng = Rng(seed);
        let w = zone.rows[0].len() as i32 * 11 + 8;
        let h = zone.rows.len() as i32 * 11 + 8;
        let n = (w * h) as usize;
        let a = w as f32 - 2.7;
        let b = h as f32 - 2.7;
        let mut m = Self {
            z,
            w,
            h,
            cells: vec![0; n],
            blocks: vec![],
            tiles: vec![],
            lights: vec![],
            gates: [v(2.7, 2.7), v(a, 2.7), v(a, b), v(2.7, b)],
            paths: vec![0; n],
            queue: Vec::with_capacity(n),
            stamp: vec![0; n],
            epoch: 0,
        };
        for (j, line) in zone.rows.iter().enumerate() {
            for (i, t) in line.bytes().enumerate() {
                let x = i as i32 * 11 + 4;
                let y = j as i32 * 11 + 4;
                let p = v(x as f32, y as f32);
                let kind = match t {
                    b'~' => 1,
                    b'=' => 2,
                    b'T' => 3,
                    b'F' | b'L' => 4,
                    b'W' | b'H' => 6,
                    b'V' => 7,
                    b'D' => 8,
                    _ => 5,
                };
                m.tiles.push((p, t, kind));
                let mut add = |u: i32, d: i32, a: i32, b: i32, k: i32| {
                    let (x, y) = (x + u, y + d);
                    for j in y..y + b {
                        for i in x..x + a {
                            m.cells[(j * w + i) as usize] =
                                if k == 0 || k == CHANNEL { 2 } else { 1 };
                        }
                    }
                    if k != 0 {
                        m.blocks.push(Block {
                            p: v(x as f32, y as f32),
                            w: a,
                            h: b,
                            k,
                            n: ((i + j) % 4) as i32,
                        })
                    }
                };
                if layout > 0 && t != b'~' {
                    let lit = district_cover(z, t, i, j, &mut rng, &mut add);
                    if let Some(lamp) = lit {
                        m.lights.push(p + lamp);
                    }
                    continue;
                }
                match t {
                    b'~' => add(0, 0, 11, 11, 0),
                    b'W' | b'H' | b'D' | b'V' => {
                        for (u, d, a, b) in [
                            (1, 1, 9, 1),
                            (1, 2, 1, 7),
                            (1, 9, 3, 1),
                            (7, 9, 3, 1),
                            (9, 2, 1, 2),
                            (9, 7, 1, 2),
                        ] {
                            add(u, d, a, b, 3)
                        }
                        add(3, 3, 1, 3, 8);
                        add(6, 6, 2, 1, 8);
                        if t == b'W' || t == b'V' {
                            add(6, 2, 2, 2, 7)
                        }
                        m.lights.push(p + v(8.4, 8.4))
                    }
                    b'F' | b'L' => {
                        for u in [1, 5, 8] {
                            for d in [1, 5, 8] {
                                if rng.f() > 0.26 {
                                    let rock = t == b'L' || rng.f() < 0.2;
                                    let a = if rock { 2 } else { 1 };
                                    add(
                                        u + rng.roll(2) as i32,
                                        d + rng.roll(2) as i32,
                                        a,
                                        a,
                                        if rock { 11 } else { 10 },
                                    )
                                }
                            }
                        }
                    }
                    b'K' => {
                        add(1, 1, 4, 4, 12);
                        add(6, 6, 4, 4, 12);
                        add(1, 8, 3, 1, 9);
                        add(8, 1, 1, 3, 9);
                        m.lights.push(p + v(5., 5.))
                    }
                    b'C' | b'T' => {
                        let k = if t == b'C' { 4 } else { 5 };
                        add(1, 1, 2, 6, k);
                        add(7, 4, 2, 6, k);
                        if k == 4 {
                            add(1, 8, 4, 2, 4)
                        } else if rng.roll(2) == 1 {
                            add(4, 2, 2, 2, 7)
                        }
                    }
                    b'A' | b'=' => {
                        add(2, 1 + rng.roll(2) as i32, 4, 2, 14);
                        if t == b'A' {
                            add(6, 6, 2, 4, 14)
                        }
                        add(1, 8, 3, 1, 9);
                        m.lights.push(p + v(9., 1.))
                    }
                    _ => {
                        add(1, 1, 2, 3, 7);
                        add(2, 7, 5, 1, 9);
                        add(7, 2, 2, 3, 7);
                        add(8, 8, 2, 2, 13)
                    }
                }
            }
        }
        // Broken vehicle barricades interrupt the perimeter without sealing off a gate.
        for side in 0..4 {
            let len = if side % 2 == 0 { w } else { h };
            let gap = if layout == 0 {
                16
            } else {
                [18, 13, 25, 11, 19, 22, 24, 14, 28, 23, 18, 11, 12][z]
            };
            for t in (13..len - 8).step_by(gap) {
                let offset = rng.roll(2) as i32;
                let (x, y, a, b) = match side {
                    0 => (t, offset, 2, 3),
                    1 => (w - 3 - offset, t, 3, 2),
                    2 => (t, h - 3 - offset, 2, 3),
                    _ => (offset, t, 3, 2),
                };
                for j in y..y + b {
                    for i in x..x + a {
                        m.cells[(j * w + i) as usize] = 1
                    }
                }
                m.blocks.push(Block {
                    p: v(x as f32, y as f32),
                    w: a,
                    h: b,
                    k: if layout > 0 {
                        match z {
                            0 | 2 => 4,
                            4 | 11 => 3,
                            7 => 8,
                            8 | 9 | 10 | 12 => LANDMARK,
                            _ => 9,
                        }
                    } else if side % 2 == 0 {
                        7
                    } else {
                        9
                    },
                    n: 0,
                });
            }
        }
        m
    }
    fn cell(&self, p: V) -> u8 {
        if p.x < 0. || p.y < 0. || p.x >= self.w as f32 || p.y >= self.h as f32 {
            1
        } else {
            self.cells[(p.y as i32 * self.w + p.x as i32) as usize]
        }
    }
    fn free(&self, p: V) -> bool {
        [
            v(-0.29, -0.29),
            v(-0.29, 0.29),
            v(0.29, -0.29),
            v(0.29, 0.29),
        ]
        .iter()
        .all(|d| self.cell(p + *d) == 0)
    }
    fn slide(&self, p: &mut V, d: V) {
        let u = v(p.x + d.x, p.y);
        if self.free(u) {
            *p = u
        }
        let u = v(p.x, p.y + d.y);
        if self.free(u) {
            *p = u
        }
    }
    fn near(&self, p: V, r: f32, rng: &mut Rng) -> V {
        for _ in 0..65 {
            let q = p + v(rng.f() - 0.5, rng.f() - 0.5) * (2. * r);
            if self.free(q) {
                return q;
            }
        }
        if self.free(p) {
            return p;
        }
        self.gates[0]
    }
    fn ray(&self, p: V, d: V, limit: f32, feet: bool) -> f32 {
        let mut x = p.x.floor();
        let mut y = p.y.floor();
        let dx = d.x.signum();
        let dy = d.y.signum();
        let fx = 1. / d.x.abs().max(0.000001);
        let fy = 1. / d.y.abs().max(0.000001);
        let mut tx = fx * (if dx > 0. { x + 1. - p.x } else { p.x - x });
        let mut ty = fy * (if dy > 0. { y + 1. - p.y } else { p.y - y });
        while tx.min(ty) < limit {
            let t = tx.min(ty);
            if tx < ty {
                x += dx;
                tx += fx
            } else {
                y += dy;
                ty += fy
            }
            let k = self.cell(v(x, y));
            if k == 1 || feet && k == 2 {
                return t;
            }
        }
        limit
    }
    fn clear(&self, a: V, b: V) -> bool {
        let d = b - a;
        self.ray(a, d.unit(), d.len(), false) >= d.len()
    }
    // Shortest path through static cover. Reuse scratch arrays across agents without clearing the grid.
    fn route(&mut self, a: V, b: V) -> V {
        let src = a.y as i32 * self.w + a.x as i32;
        let dst = b.y as i32 * self.w + b.x as i32;
        if src == dst {
            return b;
        }
        self.epoch += 1;
        self.queue.clear();
        self.queue.push(dst);
        self.stamp[dst as usize] = self.epoch;
        let mut head = 0;
        while head < self.queue.len() {
            let i = self.queue[head];
            head += 1;
            for j in [i - 1, i + 1, i - self.w, i + self.w] {
                if j < 0 || j >= self.w * self.h || (i % self.w - j % self.w).abs() > 1 {
                    continue;
                }
                let k = j as usize;
                if self.cells[k] != 0 || self.stamp[k] == self.epoch {
                    continue;
                }
                self.stamp[k] = self.epoch;
                self.paths[k] = i;
                if j == src {
                    return v((i % self.w) as f32 + 0.5, (i / self.w) as f32 + 0.5);
                }
                self.queue.push(j);
            }
        }
        a
    }
}
