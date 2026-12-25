struct Game {
    b: Profile,
    m: Option<Map>,
    ui: UI,
    k: Keys,
    profiles: Option<Profiles>,
    quit: bool,
    dirty: bool,
    save_error: bool,
    audio_notice: f32,
}
const STEP: f32 = 1. / 120.;
impl Game {
    fn new(b: Profile, profiles: Option<Profiles>) -> Self {
        Self {
            b,
            m: None,
            ui: UI::new(),
            k: Keys::new(),
            profiles,
            quit: false,
            dirty: false,
            save_error: false,
            audio_notice: 0.,
        }
    }
    fn open(root: PathBuf) -> io::Result<Self> {
        let (profiles, b) = Profiles::open(root)?;
        let first = b.is_none();
        let mut game = Self::new(
            b.unwrap_or_else(|| Profile::fresh(seed_now())),
            Some(profiles),
        );
        if first {
            game.ui.goto(PROFILES);
        }
        Ok(game)
    }
    fn save(&mut self) {
        if let Some(files) = &self.profiles {
            self.save_error = files.save(&self.b).is_err();
        }
        self.dirty = false;
    }
    fn draw(&mut self) {
        self.ui
            .draw(&self.b, self.m.as_ref(), &self.k, self.profiles.as_ref());

        sound::room(
            self.ui.page == LIVE,
            self.b.live.as_ref().is_some_and(|r| r.bleed),
        );
        if matches!(self.ui.page, MENU | PAUSE) || self.ui.t < self.audio_notice {
            let msg = if !sound::ready() {
                "AUDIO OFFLINE     M   RETRY".to_string()
            } else if self.b.muted {
                "MUTED      M   UNMUTE".to_string()
            } else {
                format!("M   MUTE      − / +    {}%", self.b.volume)
            };
            let (x, y) = if self.ui.page == MENU {
                (1232., 45.)
            } else {
                (720., 119.)
            };
            rect(x - 132., y - 16., 264., 32., DARK, 223);
            center(
                x,
                y,
                14,
                if self.b.muted || !sound::ready() {
                    GOLD
                } else {
                    WHITE
                },
                &msg,
            );
        }
        if self.save_error {
            rect(405., 0., 630., 38., DARK, 255);
            center(
                720.,
                18.,
                16,
                RED,
                "Save failed. Check disk space before continuing.",
            )
        }
    }
    fn finish(&mut self, win: bool, cause: &str) {
        self.ui.report = self.b.finish(win, cause);
        self.ui.goto(if win { WON } else { LOST });
        self.m = None;
        self.save();
        self.k = Keys::new()
    }
    fn simulate(&mut self) {
        if self.ui.page == LIVE {
            let r = self.b.live.as_mut().unwrap();
            let was_pack = r.pack;
            let outcome = r.step(self.m.as_mut().unwrap(), &self.k, STEP);
            r.advance_heartbeat(STEP);
            if r.pack != was_pack {
                self.ui.note.clear();
                self.ui.scroll = [0; 2];
                self.ui.hover = None;
                self.k.held[240] = false;
                self.k.held[242] = false
            }
            if let Some(win) = outcome {
                let cause = r.cause.clone();
                self.finish(win, &cause)
            }
        }
        self.k.pressed.fill(false);
    }
    fn act(&mut self, cmd: Cmd) {
        use Cmd::*;
        match cmd {
            Play => sound::play(Cue::Reload, 0.46, 1.1),
            Scroll(..) | Back => (),
            _ => sound::play(Cue::Latch, 0.32, 1.),
        }
        self.ui.hover = None;
        self.ui.note.clear();
        if let Cmd::Profiles(action) = cmd {
            if let Err(msg) = self.profile_action(action) {
                self.ui.note = msg.into();
            }
            return;
        }
        let b = &mut self.b;
        let ui = &mut self.ui;
        if cmd != Forfeit && cmd != Wipe {
            ui.confirm = false
        }
        match cmd {
            Profiles(_) => unreachable!(),
            Page(n) => {
                if n == PAUSE {
                    self.dirty = true
                }
                ui.goto(n);
                self.k.held.fill(false);
                self.k.pressed.fill(false);
                return;
            }
            Play => {
                unsafe { discard_map(b.zone as i32) }
                self.m = Some(b.deploy());
                ui.goto(LIVE);
                self.k.held.fill(false);
                self.k.pressed.fill(false);
                self.dirty = true;
                return;
            }
            Quit => {
                self.quit = true;
                return;
            }
            Back => {
                let to = match ui.page {
                    HELP => ui.prior,
                    PAUSE => LIVE,
                    LIVE => PAUSE,
                    _ => MENU,
                };
                self.act(Page(to));
                return;
            }
            Scroll(j, d) => {
                ui.scroll[j] = (ui.scroll[j] as i32 + d).clamp(0, ui.max[j] as i32) as usize;
                return;
            }
            Quick => {
                if weapon(&b.kit, 0).is_none() && b.quick_kit() {
                    ui.note = "Reserve weapon and matching supplies packed".into()
                } else {
                    ui.note = "No reserve kit fits".into()
                }
            }
            Zone(i) => b.zone = i,
            Shop(i) => {
                ui.shop = i;
                ui.scroll[0] = 0;
                return;
            }
            Buy(i) => {
                let d = &ITEMS[i];
                let a = it(i, d.batch);
                if d.tier > b.tier() {
                    ui.note = format!(
                        "Unlocks at tier {} · {} more standing",
                        d.tier,
                        (d.tier - 1) * 3 - b.rep * 2 - b.wins
                    );
                    return;
                }
                if b.cash < a.cost() {
                    ui.note = "Not enough credit".into();
                    return;
                }
                b.cash -= a.cost();
                if !(20..32).contains(&i)
                    && (i >= 10 || weapon(&b.kit, 1).is_none())
                    && stow(&mut b.kit, a)
                {
                    ui.note = format!("{} added to loadout", d.name)
                } else {
                    put(&mut b.locker, a);
                    ui.note = format!("{} sent to locker", d.name)
                }
            }
            Store(i) => {
                let a = b.kit[i];
                if a.id == 35 && count(&b.kit, 35) == 1 && load(&b.kit) - a.mass() > 23. {
                    ui.note = "Unload excess weight first".into();
                    return;
                }
                put(&mut b.locker, b.kit.remove(i))
            }
            Empty => {
                for a in b.kit.drain(..) {
                    put(&mut b.locker, a)
                }
            }
            Pack(i) => {
                let a = &mut b.locker[i];
                let n = a.n.min(if (36..40).contains(&a.id) {
                    2
                } else {
                    ITEMS[a.id].batch
                });
                if stow(&mut b.kit, Item { n, ..*a }) {
                    a.n -= n;
                    if a.n == 0 {
                        b.locker.remove(i);
                    }
                } else {
                    ui.note = "Kit too heavy".into()
                }
            }
            Sell(i) => {
                let a = b.locker.remove(i);
                b.cash += a.val();
                ui.note = format!("Sold {} for {} cr", a.name(), a.val())
            }
            Cash => {
                let n = goods(&b.locker);
                b.cash += n;
                b.locker.retain(|a| a.id < 41);
                ui.note = format!("Sold trade goods for {} cr", n)
            }
            Fix(i) => {
                let a = &mut b.kit[i];
                let n = fix_cost(*a);
                if n <= b.cash {
                    b.cash -= n;
                    a.hp = ITEMS[a.id].dur as f32;
                    ui.note = format!("Repaired {}", a.name())
                } else {
                    ui.note = "Not enough credit".into()
                }
            }
            Edit(i) => {
                ui.work = if i == usize::MAX {
                    (ui.work + 1) % b.kit.iter().filter(|a| a.id < 10).count()
                } else {
                    b.kit.iter().take(i).filter(|a| a.id < 10).count()
                };
                ui.goto(BENCH);
                return;
            }
            Fit(id) => {
                let Some(i) = weapon(&b.kit, ui.work) else {
                    return;
                };
                let a = b.kit[i];
                let d = &ITEMS[id];
                if !a.fits(id) {
                    return;
                }
                let mut new = a;
                let alt = id ^ 1;
                new.mods &= !(1 << (alt - 20));
                new.mods ^= 1 << (id - 20);
                if !a.has(id) {
                    if load(&b.kit) - a.mass() + new.mass() > cap(&b.kit) {
                        ui.note = "Kit too heavy".into();
                        return;
                    }
                    if !spend(&mut b.locker, id, 1) && !spend(&mut b.kit, id, 1) {
                        if d.tier > b.tier() {
                            ui.note = format!("Unlocks at tier {}", d.tier);
                            return;
                        }
                        if b.cash < d.cost {
                            ui.note = "Not enough credit".into();
                            return;
                        }
                        b.cash -= d.cost;
                    }
                }
                if a.has(id) {
                    put(&mut b.locker, it(id, 1))
                }
                if a.has(alt) {
                    put(&mut b.locker, it(alt, 1))
                }
                let s = new.spec();
                if new.mag > s.size {
                    put(&mut b.locker, it(s.ammo, new.mag - s.size));
                    new.mag = s.size
                }
                let j = weapon(&b.kit, ui.work).unwrap();
                b.kit[j] = new;
            }
            Take(_) | All | Drop(_) | Equip(_) | Close => {
                let Some(r) = b.live.as_mut() else { return };
                if !r.pack {
                    return;
                }
                match cmd {
                    Close => {
                        r.pack = false;
                        r.loot = None;
                        ui.scroll = [0; 2]
                    }
                    Take(_) | All => {
                        if let Some(j) = r.loot {
                            let bag = &mut r.crates[j].inv;
                            let (lo, hi) = if let Take(i) = cmd {
                                (i, i + 1)
                            } else {
                                (0, bag.len())
                            };
                            for n in (lo..hi).rev() {
                                if stow(&mut r.kit, bag[n]) {
                                    bag.remove(n);
                                } else {
                                    ui.note = "Too heavy · drop gear to free space".into()
                                }
                            }
                        }
                    }
                    Equip(i) => {
                        let a = r.kit.remove(i);
                        r.kit.insert(0, a);
                        r.slot = 0;
                        r.cd = 0.35
                    }
                    Drop(i) => {
                        let a = r.kit[i];
                        if a.id < 10 && weapon(&r.kit, 1).is_none() {
                            ui.note = "Keep one weapon in hand".into();
                            return;
                        }
                        if a.id == 35 && count(&r.kit, 35) == 1 && load(&r.kit) - a.mass() > 23. {
                            ui.note = "Unload excess weight first".into();
                            return;
                        }
                        if r.loot.is_none() {
                            r.loot = Some(r.crates.len());
                            r.crates.push(Cache {
                                p: r.pos,
                                kind: "Dropped gear".into(),
                                inv: vec![],
                                body: false,
                                fallen: None,
                                locked: false,
                                open: true,
                            })
                        }
                        if a.id < 10 && i <= r.hand() {
                            r.slot = 0
                        }
                        put(&mut r.crates[r.loot.unwrap()].inv, r.kit.remove(i));
                    }
                    _ => (),
                }
            }
            Forfeit => {
                if !ui.confirm {
                    ui.confirm = true;
                    return;
                }
                self.finish(false, "Forfeited");
                return;
            }
            Wipe => {
                if !ui.confirm {
                    ui.confirm = true;
                    return;
                }
                let mut fresh = Profile::fresh(b.rng.next());
                fresh.callsign = b.callsign.clone();
                fresh.volume = b.volume;
                fresh.muted = b.muted;
                *b = fresh;
                ui.goto(MENU)
            }
        }
        self.dirty = true
    }
    fn event(&mut self, e: Input) {
        if self.ui.page == PROFILES && self.profile_event(&e) {
            return;
        }
        let code = e.key as usize;
        match e.kind {
            1 => self.quit = true,
            2 => {
                self.k = Keys::new();
                if self.ui.page == LIVE {
                    self.act(Cmd::Page(PAUSE))
                }
            }
            3 if code < 240 => {
                if matches!(code, 16 | 45 | 46 | 86 | 87) {
                    let b = &mut self.b;
                    if code == 16 {
                        b.muted = sound::ready() && !b.muted;
                        if b.volume == 0 {
                            b.volume = starting_volume()
                        }
                    } else {
                        b.volume = if code == 45 || code == 86 {
                            b.volume.saturating_sub(10)
                        } else {
                            b.volume.saturating_add(10).min(100)
                        };
                        b.muted = b.volume == 0;
                    }
                    if !sound::ready() {
                        sound::init(b.volume, b.muted, false)
                    }
                    sound::gain(b.volume, b.muted);
                    sound::play(Cue::Latch, 0.46, 1.);
                    self.dirty = true;
                    self.audio_notice = self.ui.t + 1.6;
                    return;
                }
                let page = self.ui.page;
                if code == 19 && page == MENU {
                    self.act(Cmd::Profiles(ProfileCmd::Open));
                } else if code == 41 || code == 19 && matches!(page, PAUSE | LIVE) {
                    if page == LIVE && self.b.live.as_ref().unwrap().pack {
                        self.act(Cmd::Close)
                    } else if page != MENU {
                        self.act(Cmd::Back)
                    }
                } else if code == 56 && page != HELP && page != LIVE {
                    self.act(Cmd::Page(HELP))
                } else if code == 20 && (page == MENU || page == PAUSE) {
                    self.quit = true
                } else if code == 23 && page == LIVE && self.b.live.as_ref().unwrap().pack {
                    self.act(Cmd::All)
                } else if page != LIVE && (code == 44 || code == 40) {
                    self.act(if page < 6 { Cmd::Play } else { Cmd::Back })
                } else {
                    self.k.held[code] = true;
                    self.k.pressed[code] = true
                }
            }
            4 if code < 240 => self.k.held[code] = false,
            5..=7 => {
                self.k.cursor = v(e.x, e.y);
                if e.kind == 6 && code <= 3 && code > 0 {
                    if self.ui.page == LIVE && !self.b.live.as_ref().unwrap().pack {
                        self.k.held[239 + code] = true;
                        self.k.pressed[239 + code] = true
                    } else if code == 1 {
                        if (self.ui.cursor - self.k.cursor).len() > 1. || self.ui.hover.is_none() {
                            self.draw()
                        }
                        if let Some(cmd) = self.ui.hover {
                            self.ui.pressed = Some((cmd, self.ui.t + 0.115));
                            self.act(cmd)
                        }
                    }
                } else if e.kind == 7 && code <= 3 {
                    self.k.held[239 + code] = false
                }
            }
            8 => {
                let j = usize::from(e.x > 720.);
                self.act(Cmd::Scroll(j, if e.y > 0. { -1 } else { 1 }))
            }
            _ => (),
        }
    }
}
fn startup_error(message: &str, interactive: bool) -> ! {
    eprintln!("{message}");
    startup::stage(message);
    #[cfg(windows)]
    if interactive {
        startup::dialog(message);
    }
    #[cfg(not(windows))]
    let _ = interactive;
    std::process::exit(1);
}
fn main() {
    if std::env::args_os().any(|arg| arg == "--version") {
        println!("Cold Freight {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if std::env::args_os().any(|a| a == "--verify") {
        start_video(true, false);
        sound::init(starting_volume(), false, true);
        verify();
        sound::check();
        sound::shutdown();
        unsafe { shutdown_game() };
        return;
    }
    let root = profile_root().unwrap_or_else(|e| startup_error(&e.to_string(), true));
    #[cfg(not(target_os = "emscripten"))]
    let _lock = lock_profiles(&root)
        .unwrap_or_else(|e| startup_error(&format!("Cannot lock {}.\n{e}", root.display()), true));
    #[cfg(windows)]
    let compatibility = startup::begin(&root);
    #[cfg(not(windows))]
    let compatibility = false;
    start_video(false, compatibility);
    startup::stage("Opening profiles");
    let mut game = Game::open(root).unwrap_or_else(|e| {
        startup_error(&format!("Cannot open Cold Freight profiles.\n{e}"), true)
    });
    let mut editing = false;
    if compatibility {
        startup::stage("Audio off for this launch. Press M in the menu to retry.");
    } else {
        startup::stage("Opening audio");
        sound::init(game.b.volume, game.b.muted, false);
        sound::play(Cue::Latch, 0.45, 0.9);
    }
    startup::stage("Drawing first frame");
    #[cfg(windows)]
    let mut first = true;
    let mut last = Instant::now();
    let mut since_save = last;
    let mut acc = 0.;
    let mut input = Input::default();
    drive(move || {
        let start = Instant::now();
        let dt = start.duration_since(last).as_secs_f32().min(0.1);
        last = start;
        game.ui.t += dt;
        loop {
            let typing = game.typing();
            if editing != typing {
                unsafe { text_mode(typing) }
                editing = typing;
            }
            if !unsafe { next_event(&mut input) } {
                break;
            }
            game.event(input)
        }
        if game.ui.page == LIVE {
            acc += dt;
            while acc >= STEP && game.ui.page == LIVE {
                game.simulate();
                acc -= STEP
            }
        } else {
            acc = 0.
        }
        if game.dirty {
            game.save();
            since_save = Instant::now()
        }
        game.draw();
        unsafe { frame_end() }
        #[cfg(windows)]
        if first {
            first = false;
            startup::ready();
        }
        if game.ui.page == LIVE && since_save.elapsed().as_secs_f32() > 1.5 {
            game.save();
            since_save = Instant::now()
        }
        if game.quit {
            if game.dirty || game.save_error || game.ui.page == LIVE {
                game.save();
            }
            sound::shutdown();
            unsafe { shutdown_game() }
            return false;
        }
        #[cfg(not(target_os = "emscripten"))]
        {
            let cap = if game.ui.page == LIVE { 186. } else { 60. };
            let wait = std::time::Duration::from_secs_f32(1. / cap).saturating_sub(start.elapsed());
            if !wait.is_zero() {
                std::thread::sleep(wait)
            }
        }
        true
    });
}

fn start_video(headless: bool, compatibility: bool) {
    if !unsafe { boot(headless, compatibility) } {
        let error = unsafe { CStr::from_ptr(error_msg()) }.to_string_lossy();
        startup_error(&format!("Cannot start Cold Freight: {error}"), !headless);
    }
}

#[cfg(not(target_os = "emscripten"))]
fn drive(mut frame: impl FnMut() -> bool) {
    while frame() {}
}
include!("verify.rs");
