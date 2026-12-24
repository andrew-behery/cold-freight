const MID: V = V { x: 720., y: 432. };
const ROLES: [&str; 5] = ["Stray", "Rifleman", "Hunter", "Rusher", "Warden"];
const WEATHER: [&str; 5] = ["Snow", "Rain", "Dusk", "Mist", "Overcast"];
#[derive(Serialize, Deserialize)]
struct Cache {
    p: V,
    kind: String,
    inv: Bag,
    open: bool,
    locked: bool,
    body: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fallen: Option<Fallen>,
}
// Independent of the searchable inventory, including after a save or full strip.
#[derive(Clone, Copy, Serialize, Deserialize)]
struct Fallen {
    role: usize,
    angle: f32,
    gun: Item,
    armor: usize,
    at: f32,
}
#[derive(Serialize, Deserialize)]
struct Agent {
    pos: V,
    home: V,
    goal: V,
    way: V,
    last: V,
    role: usize,
    hp: f32,
    dir: f32,
    rig: Item,
    g: Item,
    lag: f32,
    alert: f32,
    sight: f32,
    think: f32,
    step: f32,
    walk: f32,
    burst: i32,
    side: f32,
}
#[derive(Serialize, Deserialize)]
struct Action {
    what: usize,
    left: f32,
    total: f32,
}
impl Action {
    fn name(&self) -> &str {
        match self.what {
            0 | 1 => "RELOADING",
            2 => "CLEARING JAM",
            36..=38 => ITEMS[self.what].name,
            _ => "SEARCHING",
        }
    }
}
#[derive(Clone, Copy, Serialize, Deserialize)]
struct Fx {
    p: V,
    q: V,
    kind: i32,
    ttl: f32,
}
#[derive(Serialize, Deserialize)]
struct Raid {
    #[serde(default)]
    layout: u8,
    #[serde(skip)]
    pulse: f32,
    seed: u64,
    rng: Rng,
    entry: usize,
    exits: [usize; 2],
    weather: usize,
    kit: Bag,
    slot: usize,
    pos: V,
    dir: f32,
    walk: f32,
    hp: f32,
    stam: f32,
    winded: bool,
    bleed: bool,
    leg: bool,
    arm: bool,
    sprint: bool,
    quiet: bool,
    time: f32,
    limit: f32,
    shots: i32,
    kills: i32,
    searched: i32,
    vault: bool,
    boss: bool,
    reinforce: f32,
    extract: f32,
    cd: f32,
    focus: f32,
    kick: f32,
    hurt: f32,
    step: f32,
    act: Option<Action>,
    pack: bool,
    loot: Option<usize>,
    foes: Vec<Agent>,
    crates: Vec<Cache>,
    fx: Vec<Fx>,
    cause: String,
    msg: String,
    msg_t: f32,
}
impl Raid {
    fn new(m: &Map, seed: u64, kit: Bag, first: bool, rep: i32) -> Self {
        let mut rng = Rng(seed ^ 582945);
        let z = &ZONES[m.z];
        let entry = if first { 0 } else { rng.roll(4) };
        let exits = [(entry + 2) % 4, (entry + 1 + 2 * rng.roll(2)) % 4];
        let pos = m.gates[entry];
        let weather = if z.skin == 8 {
            rng.one(&[2, 4])
        } else if z.skin == 0 {
            if first { 0 } else { rng.one(&[0, 0, 2, 3]) }
        } else {
            1 + rng.roll(4)
        };
        let mut r = Self {
            layout: 1,
            pulse: 0.,
            seed,
            rng,
            entry,
            exits,
            weather,
            kit,
            slot: 0,
            pos,
            dir: 0.78,
            walk: 0.,
            hp: 100.,
            stam: 100.,
            winded: false,
            bleed: false,
            leg: false,
            arm: false,
            sprint: false,
            quiet: false,
            time: 0.,
            limit: 300. + 25. * z.rows.len() as f32,
            shots: 0,
            kills: 0,
            searched: 0,
            vault: false,
            boss: false,
            reinforce: 81.,
            extract: 0.,
            cd: 0.,
            focus: 0.,
            kick: 0.,
            hurt: 0.,
            step: 0.,
            act: None,
            pack: false,
            loot: None,
            foes: vec![],
            crates: vec![],
            fx: vec![],
            cause: String::new(),
            msg: String::new(),
            msg_t: 0.,
        };
        let mut candidates = vec![];
        for &(p, t, _) in &m.tiles {
            if t == b'~' {
                continue;
            }
            let p = p + v(5.5, 5.5);
            let inside = b"VDHW".contains(&t);
            if inside || r.rng.f() < 0.62 {
                let g = &mut r.rng;
                let q = if inside { p } else { m.near(p, 3.9, g) };
                let mut inv = vec![];
                let kind = match t {
                    b'V' => {
                        inv.push(it(g.one(&[8, 9, 7, 5]), 1));
                        inv.push(it(46, 1));
                        inv.push(it(45, 1));
                        inv.push(it(20 + g.roll(12), 1));
                        "Bonded safe"
                    }
                    b'D' => {
                        inv.push(it(36, 2));
                        inv.push(it(g.one(&[37, 38, 48]), 2));
                        "Medical case"
                    }
                    b'W' | b'R' | b'C' => {
                        let id = g.roll(4 + z.risk);
                        if g.f() < 0.37 {
                            inv.push(it(id, 1))
                        }
                        inv.push(it(20 + g.roll(12), 1));
                        let ammo = GUNS[id].ammo + usize::from(g.f() < 0.22);
                        inv.push(it(ammo, ITEMS[ammo].batch));
                        "Arms case"
                    }
                    _ => {
                        inv.push(it(g.one(&[36, 37, 38, 39, 37, 37]), 1));
                        "Supply crate"
                    }
                };
                if g.f() < 0.085 {
                    inv.push(it(40, 1))
                }
                inv.push(it(
                    if g.f() < 0.07 * z.risk as f32 {
                        g.one(&[44, 45, 47, 50])
                    } else {
                        g.one(&[41, 42, 43, 48, 49])
                    },
                    1,
                ));
                r.crates.push(Cache {
                    p: q,
                    kind: kind.into(),
                    inv,
                    open: false,
                    locked: t == b'V',
                    body: false,
                    fallen: None,
                });
            }
            let q = m.near(p, 4., &mut r.rng);
            if (q - pos).len() > 16. {
                candidates.push(q)
            }
            if t == b'V' {
                let q = m.near(p, 2., &mut r.rng);
                r.spawn(m, q, 4)
            }
        }
        let n =
            (candidates.len() as f32 * 0.4).ceil() as usize + z.risk + (rep as usize / 3).min(4);
        for _ in 0..n.min(candidates.len()) {
            let p = candidates.swap_remove(r.rng.roll(candidates.len()));
            let role = if z.risk < 3 {
                r.rng.one(&[0, 0, 0, 1, 1, 2, 3])
            } else {
                r.rng.one(&[0, 1, 1, 1, 2, 3, 3])
            };
            r.spawn(m, p, role)
        }
        // Mobile sentries watch the two extraction approaches and respond to nearby fire.
        for gate in exits {
            let gate = m.gates[gate];
            let inset = v(
                if gate.x < 4. { 1. } else { -1. },
                if gate.y < 4. { 1. } else { -1. },
            );
            let edge = if r.rng.roll(2) == 0 {
                v(inset.x * 9., 0.)
            } else {
                v(0., inset.y * 9.)
            };
            let p = m.near(gate + edge, 1.35, &mut r.rng);
            r.spawn(m, p, if z.risk < 3 { 0 } else { 1 });
        }
        let p = pos + (m.gates[exits[0]] - pos).unit() * 1.32;
        r.crates.push(Cache {
            p,
            kind: "Transit bag".into(),
            inv: vec![it(37, 1), it(r.rng.one(&[41, 48, 49]), 1), it(36, 1)],
            open: false,
            locked: false,
            body: false,
            fallen: None,
        });
        r
    }
    fn spawn(&mut self, m: &Map, p: V, role: usize) {
        let rng = &mut self.rng;
        let id = rng.one(match role {
            0 => &[0, 1, 2],
            1 => &[4, 5],
            2 => &[7, 9],
            3 => &[3, 6, 2],
            _ => &[8, 5],
        });
        let mut g = it(id, 1);
        g.hp = 48. + rng.f() * 47.;
        if role > 0 && rng.f() < 0.56 {
            g.mods = if role == 2 { 2 } else { 1 }
        }
        let mut armor = it(if role == 4 { 34 } else { 32 + rng.roll(2) }, 1);
        if role == 0 {
            armor.hp = 0.
        }
        self.foes.push(Agent {
            pos: p,
            home: p,
            goal: m.near(p, 6., rng),
            way: p,
            last: p,
            role,
            hp: if role == 4 {
                145.
            } else if role == 0 {
                78.
            } else {
                94.
            },
            dir: rng.f() * std::f32::consts::TAU,
            rig: armor,
            g,
            lag: 0.,
            alert: 0.,
            sight: 0.,
            think: rng.f() * 0.35,
            step: 0.,
            walk: 0.,
            burst: 0,
            side: if rng.roll(2) == 1 { 1. } else { -1. },
        });
    }
    fn hand(&self) -> usize {
        weapon(&self.kit, self.slot).unwrap_or_else(|| weapon(&self.kit, 0).unwrap())
    }
    fn gun(&self) -> Item {
        self.kit[self.hand()]
    }
    fn scale(&self) -> f32 {
        1. - self.focus * if self.gun().has(21) { 0.28 } else { 0.12 }
    }
    fn screen(&self, p: V) -> V {
        MID + (p - self.pos).proj() * self.scale()
    }
    fn visible(&self, m: &Map, p: V) -> bool {
        let u = self.screen(p);
        (p - self.pos).len()
            < match self.weather {
                3 => 11.,
                2 => 13.,
                _ => 20.,
            } + self.focus * 3.
            && u.x > 8.
            && u.y > 35.
            && u.x < 1432.
            && u.y < 803.
            && m.clear(self.pos, p)
    }
    fn nearby(&self, m: &Map) -> Option<usize> {
        self.crates
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                !a.inv.is_empty() && (a.p - self.pos).len() < 2.18 && m.clear(a.p, self.pos)
            })
            .min_by_key(|(_, a)| ((a.p - self.pos).len() * 100.) as i32)
            .map(|(i, _)| i)
    }
    fn alert(&mut self, p: V, r: f32) {
        for a in &mut self.foes {
            if (a.pos - p).len() < r && a.sight == 0. {
                a.alert = 7.;
                a.last = p;
                a.think = 0.
            }
        }
    }
    fn tip(&mut self, msg: &str) {
        self.msg = msg.into();
        self.msg_t = 1.6
    }
    fn start(&mut self, what: usize, d: f32) {
        if what <= 2 {
            sound::play(Cue::Reload, 0.52, 1.)
        } else {
            sound::play(Cue::Latch, 0.28, 0.73)
        }
        self.act = Some(Action {
            what,
            total: d,
            left: d,
        })
    }
    fn completed(&mut self, what: usize) {
        sound::play(Cue::Latch, 0.37, 1.18);
        let i = self.hand();
        let g = self.kit[i];
        let s = g.spec();
        match what {
            0 | 1 => {
                if what == 1 {
                    let mut rounds = it(s.ammo, g.mag);
                    rounds.loan = g.loan;
                    put(&mut self.kit, rounds);
                    self.kit[i].ap = !g.ap;
                    self.kit[i].mag = 0;
                }
                let ammo = self.kit[i].spec().ammo;
                let n = count(&self.kit, ammo).min(s.size - self.kit[i].mag);
                self.kit[i].mag += n;
                spend(&mut self.kit, ammo, n);
            }
            2 => self.kit[i].jam = false,
            36..=38 => {
                if spend(&mut self.kit, what, 1) {
                    match what {
                        36 => self.hp = (self.hp + 48.).min(100.),
                        37 => self.bleed = false,
                        _ => {
                            self.leg = false;
                            self.arm = false
                        }
                    }
                }
            }
            _ => {
                let j = what - 100;
                let b = &mut self.crates[j];
                if (b.p - self.pos).len() > 2.2 {
                    return;
                }
                if b.locked {
                    if !spend(&mut self.kit, 40, 1) {
                        return;
                    }
                    b.locked = false;
                    self.vault = true
                }
                if !b.open {
                    self.searched += 1
                }
                b.open = true;
                self.loot = Some(j);
                self.pack = true
            }
        }
    }
    fn hit(&mut self, target: Option<usize>, dmg: f32, pen: f32, source: &str) {
        fn reduce(rig: &mut Item, amt: f32, pen: f32) -> f32 {
            if rig.hp <= 0. {
                return amt;
            }
            let resist = (([22., 34., 45.][rig.id - 32]
                * (0.62 + 0.38 * rig.hp / ITEMS[rig.id].dur as f32)
                - pen
                + 12.)
                / 28.)
                .clamp(0.02, 0.88);
            rig.hp = (rig.hp - (amt * (0.29 + 0.3 * resist)).ceil()).max(0.);
            amt * (1. - resist)
        }
        let p;
        if let Some(i) = target {
            let a = &mut self.foes[i];
            p = a.pos;
            a.hp -= reduce(&mut a.rig, dmg, pen);
            a.alert = 9.;
            a.last = self.pos;
            let facing = a.dir;
            a.dir = (self.pos - p).dir();
            if a.hp <= 0. {
                let mut inv = vec![
                    a.g,
                    it(GUNS[a.g.id].ammo, 13 + self.rng.roll(27) as i32),
                    it(self.rng.one(&[36, 37, 38, 39, 41]), 1),
                ];
                if a.rig.hp > 0. {
                    inv.push(a.rig)
                }
                if a.role == 4 {
                    self.boss = true;
                    inv.push(it(40, 1));
                    inv.push(it(51, 1))
                } else if self.rng.f() < 0.22 {
                    inv.push(it(20 + self.rng.roll(12), 1))
                }
                self.crates.push(Cache {
                    p,
                    kind: ROLES[a.role].into(),
                    inv,
                    open: false,
                    locked: false,
                    body: true,
                    fallen: Some(Fallen {
                        role: a.role,
                        angle: facing,
                        gun: a.g,
                        armor: a.rig.id,
                        at: self.time,
                    }),
                });
                self.kills += 1;
                self.foes.swap_remove(i);
            }
        } else {
            p = self.pos;
            let d = if let Some(i) = rig(&self.kit) {
                reduce(&mut self.kit[i], dmg, pen)
            } else {
                dmg
            };
            self.hp -= d;
            self.hurt = 0.45;
            self.cause = source.to_string();
            if d > 14. && self.rng.f() < 0.35 {
                self.bleed = true
            }
            if d > 20. && self.rng.f() < 0.2 {
                if self.rng.f() < 0.5 {
                    self.leg = true
                } else {
                    self.arm = true
                }
            }
            if self.act.as_ref().is_some_and(|a| a.what >= 100) {
                self.act = None
            }
        }
        sound::spatial(
            Cue::Suppressed,
            p - self.pos,
            if target.is_some() { 0.22 } else { 0.55 },
            0.74,
        );
        self.fx.push(Fx {
            p,
            q: p,
            kind: 2,
            ttl: 0.23,
        });
    }
    fn fire(&mut self, m: &Map, shooter: Option<usize>, angle: f32, spread: f32) {
        let (p, g) = if let Some(i) = shooter {
            let a = &mut self.foes[i];
            a.g.mag -= 1;
            (a.pos, a.g)
        } else {
            let i = self.hand();
            let g = &mut self.kit[i];
            g.mag -= 1;
            g.hp = (g.hp - 0.15).max(0.);
            if g.hp < 48. && self.rng.f() < (48. - g.hp) * 0.0013 {
                g.jam = true
            }
            (self.pos, *g)
        };
        let s = g.spec();
        sound::fire(g.id, g.has(22), p - self.pos, shooter.is_some());
        if shooter.is_none() {
            self.shots += 1;
            self.cd = 60. / s.rpm;
            self.kick = (self.kick + s.kick * (1. - self.focus * 0.45)).min(14.);
            self.alert(p, s.sound)
        } else {
            self.alert(p, 9.)
        }
        for _ in 0..s.pellets {
            let dir = unit(
                angle
                    + (self.rng.f() + self.rng.f() - 1.) * spread
                    + if s.pellets > 1 {
                        (self.rng.f() - 0.5) * 0.26
                    } else {
                        0.
                    },
            );
            let mut len = m.ray(p, dir, s.range * 1.25, false);
            let mut off = 1.;
            let mut hit = None;
            let mut test = |t: V, i: usize, r: f32| {
                let dv = t - p;
                let k = dv.x * dir.x + dv.y * dir.y;
                let l = (dv.x * dir.y - dv.y * dir.x).abs();
                if k >= 0. && k < len && l < r {
                    len = k;
                    hit = Some(i);
                    off = l
                }
            };
            if shooter.is_some() {
                test(self.pos, 0, 0.34)
            } else {
                for (i, a) in self.foes.iter().enumerate() {
                    test(a.pos, i, 0.43)
                }
            }
            self.fx.push(Fx {
                p,
                q: p + dir * len,
                kind: if shooter.is_some() { 1 } else { 0 },
                ttl: 0.085,
            });
            if hit.is_none() && len < s.range * 1.25 {
                self.fx.push(Fx {
                    p: p + dir * len,
                    q: p,
                    kind: 6,
                    ttl: 0.23,
                });
            }
            if let Some(i) = hit {
                let dmg = s.damage * (1.32 - len / s.range * 0.53).clamp(0.48, 1.);
                if let Some(j) = shooter {
                    self.hit(
                        None,
                        dmg * 0.81,
                        s.pen,
                        &format!("{} / {}", ROLES[self.foes[j].role], g.name()),
                    )
                } else {
                    let head =
                        self.focus > 0.86 && off < 0.14 && s.pellets == 1 && self.rng.f() < 0.55;
                    self.hit(
                        Some(i),
                        dmg * if head { 2.18 } else { 1. },
                        if head { 99. } else { s.pen },
                        "",
                    )
                }
            }
        }
    }
    fn ai(&mut self, m: &mut Map, dt: f32) {
        let p = self.pos;
        let awake = self.time > 10. || (self.pos - m.gates[self.entry]).len() > 3.;
        for i in 0..self.foes.len() {
            if self.hp <= 0. {
                break;
            }
            let distance = (p - self.foes[i].pos).len();
            let track = distance < 17. && self.visible(m, self.foes[i].pos);
            let a = &mut self.foes[i];
            let role = a.role;
            let angle = (p - a.pos).dir();
            let s = a.g.spec();
            a.lag -= dt;
            a.think -= dt;
            a.alert = (a.alert - dt).max(0.);
            let range = ([8.6, 11.1, 14.6, 10., 13.][role] + ZONES[m.z].risk as f32 * 0.25)
                * if self.quiet && a.alert == 0. {
                    0.61
                } else {
                    1.
                };
            let sees = track
                && (awake || a.alert > 0.)
                && distance < range
                && (a.alert > 0. || distance < 2.5 || (angle - a.dir).cos() > -0.08);
            let mut shoot = false;
            let mut call = false;
            if sees {
                if a.sight <= 0. {
                    a.lag = a
                        .lag
                        .max([0.64, 0.47, 0.61, 0.34, 0.31][role] + self.rng.f() * 0.18);
                    call = true;
                }
                a.sight += dt;
                a.last = p;
                a.dir = angle;
                a.alert = 7.;
                if a.lag <= 0. && self.time > 2.5 {
                    if a.g.mag == 0 {
                        a.g.mag = s.size;
                        a.lag = s.reload;
                        sound::spatial(Cue::Reload, a.pos - p, 0.36, 1.);
                    } else {
                        shoot = true;
                        a.burst += 1;
                        a.lag = 60. / s.rpm;
                        if !s.auto || a.burst >= 4 {
                            a.burst = 0;
                            a.lag = a.lag.max(0.38 + self.rng.f() * 0.41)
                        }
                    }
                }
            } else {
                a.sight = 0.
            }
            let mut speed = if a.alert == 0. {
                1.18
            } else if role == 3 {
                3.86
            } else {
                2.34
            };
            if sees {
                if a.lag > 1. || a.hp < 27. || distance < 2. {
                    a.way = a.pos - unit(angle) * 2.
                } else if distance
                    > if role == 3 {
                        3.1
                    } else if role == 0 {
                        5.6
                    } else {
                        9.7
                    }
                {
                    a.way = p
                } else if role == 2 {
                    a.way = a.pos
                } else {
                    if a.think <= 0. {
                        a.side *= -1.;
                        a.think = 0.7 + self.rng.f() * 1.6
                    }
                    a.way = a.pos + unit(angle + std::f32::consts::FRAC_PI_2) * a.side;
                    speed = 1.35
                }
            } else if a.think <= 0. {
                let dest = if a.alert > 0. {
                    a.last
                } else {
                    if (a.goal - a.pos).len() < 0.6 {
                        a.goal = m.near(a.home, if role == 4 { 4. } else { 7. }, &mut self.rng)
                    }
                    a.goal
                };
                a.way = m.route(a.pos, dest);
                a.think = 0.12 + self.rng.f() * 0.09;
            }
            let dv = a.way - a.pos;
            if dv.len() > 0.07 {
                if !sees {
                    a.dir = dv.dir()
                }
                m.slide(&mut a.pos, dv.unit() * speed * dt);
                a.walk += speed * dt * 3.7;
                a.step -= speed * dt;
                if a.step <= 0. {
                    a.step = 1.13;
                    if distance < 9. {
                        sound::step(a.pos - p, true, if track { 0.41 } else { 0.29 });
                    }
                    if distance < 7. && !track {
                        self.fx.push(Fx {
                            p: a.pos,
                            q: p,
                            kind: 3,
                            ttl: 0.44,
                        })
                    }
                }
            } else if !sees {
                a.dir += dt * 1.4
            }
            let error = [0.236, 0.168, 0.097, 0.18, 0.12][role]
                * (1.32 - a.sight * 0.26).clamp(0.52, 1.2)
                * if self.sprint { 1.28 } else { 1. };
            if call {
                self.alert(p, 9.)
            }
            if shoot {
                self.fire(m, Some(i), angle, error)
            }
        }
    }
}
// SDL scancodes. Movement and weapons run on a fixed 120 Hz clock.
#[derive(Clone)]
struct Keys {
    held: [bool; 256],
    pressed: [bool; 256],
    cursor: V,
}
impl Keys {
    fn new() -> Self {
        Self {
            held: [false; 256],
            pressed: [false; 256],
            cursor: v(950., 454.),
        }
    }
    fn down(&self, i: usize) -> bool {
        self.held[i]
    }
    fn tap(&self, i: usize) -> bool {
        self.pressed[i]
    }
}
impl Raid {
    fn danger(&self) -> f32 {
        (1. - self.hp / 100.).clamp(0., 1.)
    }
    fn bpm(&self) -> f32 {
        86. + 62. * self.danger()
    }
    fn advance_heartbeat(&mut self, dt: f32) {
        if !self.bleed || self.hp <= 0. {
            self.pulse = 0.;
            return;
        }
        let period = 60. / self.bpm();
        if self.pulse == 0. || self.pulse >= period {
            self.pulse = (self.pulse - period).max(0.);
            sound::play(
                Cue::Heart,
                0.44 + self.danger() * 0.31,
                1. + self.danger() * 0.12,
            );
        }
        self.pulse += dt;
    }
    // Peaks follow the recorded pair of heart sounds.
    fn throb(&self) -> f32 {
        let t = self.pulse * (1. + self.danger() * 0.12);
        let peak = |at: f32| (1. - (t - at).abs() / 0.10).max(0.).powi(2);
        peak(0.055) + 0.77 * peak(0.24)
    }
    fn step(&mut self, m: &mut Map, k: &Keys, dt: f32) -> Option<bool> {
        self.time += dt;
        self.msg_t -= dt;
        self.cd -= dt;
        self.hurt = (self.hurt - dt).max(0.);
        self.kick = (self.kick - dt * 19.).max(0.);
        if self.bleed {
            self.hp -= dt;
            if self.hp <= 0. {
                self.cause = "Blood loss".into()
            }
        }
        if self.time >= self.limit {
            self.cause = "Gates sealed".into();
            return Some(false);
        }
        if self.hp <= 0. {
            return Some(false);
        }
        let mut det = None;
        self.fx.retain_mut(|f| {
            f.ttl -= dt;
            if f.ttl <= 0. && f.kind == 4 {
                det = Some(f.q)
            }
            f.ttl > 0.
        });
        if let Some(p) = det {
            sound::spatial(Cue::Blast, p - self.pos, 1., 1.);
            self.fx.push(Fx {
                p,
                q: p,
                kind: 5,
                ttl: 0.33,
            });
            self.alert(p, 23.);
            for i in (0..=self.foes.len()).rev() {
                let t = if i == 0 {
                    self.pos
                } else {
                    self.foes[i - 1].pos
                };
                let d = (t - p).len();
                if d < 4.3 && m.clear(t, p) {
                    self.hit(
                        i.checked_sub(1),
                        210. * (1. - d / 4.3),
                        39.,
                        "Fragmentation",
                    )
                }
            }
        }
        let g = self.gun();
        let s = g.spec();
        if k.tap(43) && self.act.is_none() {
            self.pack = !self.pack;
            self.loot = None
        }
        if k.tap(27) {
            self.act = None;
            self.pack = false;
            self.loot = None
        }
        let dv = v(
            (k.down(7) || k.down(79)) as i32 as f32 - (k.down(4) || k.down(80)) as i32 as f32,
            (k.down(22) || k.down(81)) as i32 as f32 - (k.down(26) || k.down(82)) as i32 as f32,
        )
        .inv()
        .unit();
        let moving = dv.len() > 0.1 && !self.pack;
        let aiming = (k.down(242) || k.down(9)) && self.act.is_none() && !self.pack;
        self.quiet = k.down(6) || k.down(224);
        if self.stam <= 1. {
            self.winded = true
        }
        if self.stam > 24. {
            self.winded = false
        }
        self.sprint = moving
            && (k.down(225) || k.down(229))
            && !self.winded
            && !self.leg
            && !self.quiet
            && !aiming
            && self.act.is_none();
        self.stam = (self.stam + dt * if self.sprint { -18. } else { 13. }).clamp(0., 100.);
        self.focus = (self.focus + dt * if aiming { 1. } else { -2. } / s.aim).clamp(0., 1.);
        let aim = (k.cursor - MID + v(0., 25. * self.scale())).inv();
        if !self.pack && aim.len() > 0.04 {
            self.dir = aim.dir()
        }
        if moving {
            let speed = if self.sprint {
                6.35
            } else if self.quiet {
                1.64
            } else {
                3.66
            } * if aiming {
                if g.has(29) { 0.78 } else { 0.58 }
            } else {
                1.
            } * if self.leg { 0.53 } else { 1. }
                * if self.act.is_some() { 0.5 } else { 1. }
                * (1.15 - load(&self.kit) / 74.).clamp(0.59, 1.);
            m.slide(&mut self.pos, dv * (dt * speed));
            self.walk += dt * speed * 3.8;
            self.step -= dt * speed;
            if self.step < 0. {
                self.step = 1.08;
                sound::step(
                    v(0., 0.),
                    false,
                    if self.sprint {
                        0.35
                    } else if self.quiet {
                        0.08
                    } else {
                        0.22
                    },
                );
                self.alert(
                    self.pos,
                    if self.sprint {
                        9.
                    } else if self.quiet {
                        1.2
                    } else {
                        3.6
                    },
                )
            }
        }
        if let Some(a) = self.act.as_mut() {
            a.left -= dt;
            if a.left <= 0. {
                let what = a.what;
                self.act = None;
                self.completed(what)
            }
        } else if !self.pack {
            let i = self.hand();
            if k.tap(30) || k.tap(31) {
                let slot = usize::from(k.tap(31));
                if weapon(&self.kit, slot).is_some() {
                    self.slot = slot;
                    sound::play(Cue::Latch, 0.43, 0.85);
                    self.cd = 0.35;
                    self.focus = 0.
                } else {
                    self.tip("No second weapon")
                }
            } else if k.tap(21) || k.tap(25) {
                let change = k.tap(25);
                if g.jam {
                    self.start(2, 1.22)
                } else if !change && g.mag == s.size {
                    self.tip("Magazine full")
                } else if count(&self.kit, if change { s.ammo ^ 1 } else { s.ammo }) < 1 {
                    self.tip("No matching reserve")
                } else {
                    self.start(change as usize, s.reload + if change { 0.4 } else { 0. })
                }
            } else if k.tap(5) && s.auto {
                sound::play(Cue::Latch, 0.32, 1.26);
                self.kit[i].auto = !g.auto
            } else if k.tap(8) {
                if let Some(j) = self.nearby(m) {
                    let b = &self.crates[j];
                    if b.locked && count(&self.kit, 40) == 0 {
                        self.tip("Seal cutter required")
                    } else if b.open {
                        self.pack = true;
                        self.loot = Some(j)
                    } else {
                        let dur = if b.locked {
                            3.25
                        } else if b.body {
                            1.24
                        } else {
                            0.74
                        };
                        self.start(j + 100, dur);
                        self.alert(self.pos, if dur > 3. { 13. } else { 3. })
                    }
                }
            } else if k.tap(33) || k.tap(34) || k.tap(35) {
                let id = if k.tap(33) {
                    36
                } else if k.tap(34) {
                    37
                } else {
                    38
                };
                if count(&self.kit, id) == 0 {
                    self.tip("No supplies left")
                } else if id == 36 && self.hp >= 100.
                    || id == 37 && !self.bleed
                    || id == 38 && !self.arm && !self.leg
                {
                    self.tip("Treatment unnecessary")
                } else {
                    self.start(id, if id == 36 { 2.85 } else { 1.76 })
                }
            } else if k.tap(32) {
                if spend(&mut self.kit, 39, 1) {
                    sound::play(Cue::Latch, 0.42, 1.28);
                    let d = unit(self.dir);
                    let len = (m.ray(self.pos, d, (aim.len() / self.scale()).min(10.), true)
                        - 0.14)
                        .max(0.);
                    self.fx.push(Fx {
                        p: self.pos,
                        q: self.pos + d * len,
                        kind: 4,
                        ttl: 1.65,
                    });
                } else {
                    self.tip("No grenades")
                }
            } else if self.cd <= 0.
                && !self.sprint
                && (k.tap(240) || k.tap(44) || g.auto && (k.down(240) || k.down(44)))
            {
                if g.mag == 0 || g.jam {
                    sound::play(Cue::Latch, 0.36, 1.35);
                    self.tip(if g.jam {
                        "Jam / R to clear"
                    } else {
                        "Empty / R to reload"
                    });
                    self.cd = 0.22
                } else {
                    let spread =
                        (0.066 * if g.has(25) { 0.55 } else { 1. } * (1. - self.focus * 0.87)
                            + if moving {
                                if g.has(24) { 0.047 } else { 0.072 }
                            } else {
                                0.
                            }
                            + self.kick * 0.014
                            + if self.arm { 0.077 } else { 0. })
                            * if g.has(20) { 0.81 } else { 1. }
                            * if self.quiet { 0.72 } else { 1. };
                    self.fire(m, None, self.dir, spread)
                }
            }
        }
        self.ai(m, dt);
        if self.hp <= 0. {
            return Some(false);
        }
        if self.time >= self.reinforce && self.foes.len() < 40 {
            let gate = m
                .gates
                .iter()
                .max_by_key(|p| ((**p - self.pos).len() * 100.) as i32)
                .unwrap();
            for role in [1, 3] {
                let p = m.near(*gate, 2., &mut self.rng);
                self.spawn(m, p, role)
            }
            self.reinforce = self.time + 60. + self.rng.f() * 35.;
        }
        if self
            .exits
            .iter()
            .any(|&i| (m.gates[i] - self.pos).len() < 1.98)
        {
            if self.extract == 0. {
                self.alert(self.pos, 10.);
            }
            self.extract += dt
        } else {
            self.extract = 0.
        }
        if self.extract >= 5. { Some(true) } else { None }
    }
}
