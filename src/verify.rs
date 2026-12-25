// Headless integration harness. Never opens the user's profile.
fn verify() {
    let mut game = Game::new(Profile::fresh(714), None);
    let shoot = |g: &mut Game, s: &str| {
        g.draw();
        if let Ok(folder) = std::env::var("FREIGHT_SHOTS") {
            let file = CString::new(format!("{folder}/{s}.png")).unwrap();
            unsafe { snap(file.as_ptr()) }
        }
        unsafe { frame_end() }
    };
    let press = |g: &mut Game, key: i32| {
        g.event(Input {
            kind: 3,
            key,
            ..Default::default()
        });
        g.event(Input {
            kind: 4,
            key,
            ..Default::default()
        });
    };
    let click = |g: &mut Game, x: f32, y: f32| {
        g.event(Input {
            kind: 6,
            key: 1,
            x,
            y,
            ..Default::default()
        });
        g.event(Input {
            kind: 7,
            key: 1,
            x,
            y,
            ..Default::default()
        })
    };
    // Exercise the interactive profile path with real saves in a private fixture.
    {
        let scratch = Fixture::new();
        let mut operator = Game::open(scratch.0.clone()).unwrap();
        let type_text = |game: &mut Game, name: &str| {
            unsafe extern "C" {
                fn verify_text_event(text: *const c_char, input: *mut Input) -> bool;
            }
            let mut input = Input::default();
            let text = CString::new(name).unwrap();
            assert!(unsafe { verify_text_event(text.as_ptr(), &mut input) });
            game.event(input);
        };
        assert!(operator.typing());
        shoot(&mut operator, "first-launch");
        for scan in [16, 20, 44, 45, 46, 19] {
            press(&mut operator, scan)
        }
        assert!(operator.typing() && !operator.b.muted && !operator.quit);
        type_text(&mut operator, "Quartermaster");
        click(&mut operator, 193., 663.);
        assert_eq!(operator.ui.page, MENU);
        assert_eq!(operator.b.callsign, "Quartermaster");
        operator.b.zone = 5;
        operator.b.cash = 7350;
        operator.b.raids = 10;
        operator.b.wins = 6;
        operator.b.kills = 25;
        operator.b.rep = 4;
        operator.b.rng = Rng(5214);
        operator.act(Cmd::Play);
        operator.b.live.as_mut().unwrap().time = 74.;
        let paused = serde_json::to_vec(&operator.b).unwrap();
        press(&mut operator, 41);
        shoot(&mut operator, "saved-raid");
        click(&mut operator, 534., 471.);
        assert_eq!(operator.ui.page, PROFILES);
        press(&mut operator, 17);
        type_text(&mut operator, "Signal-07");
        press(&mut operator, 40);
        assert_eq!(operator.ui.page, MENU);
        assert_eq!(operator.b.cash, 4600);
        assert!(operator.b.live.is_none() && operator.m.is_none());
        click(&mut operator, 343., 323.);
        assert_eq!(operator.ui.page, PROFILES);
        press(&mut operator, 59);
        press(&mut operator, 42);
        type_text(&mut operator, "8");
        click(&mut operator, 232., 672.);
        assert_eq!(operator.b.callsign, "Signal-08");
        click(&mut operator, 263., 252.);
        assert_eq!(operator.profiles.as_ref().unwrap().selected, 0);
        shoot(&mut operator, "profiles");
        click(&mut operator, 1164., 690.);
        shoot(&mut operator, "delete-profile");
        press(&mut operator, 40);
        assert!(operator.profiles.as_ref().unwrap().dialog == Dialog::Delete);
        press(&mut operator, 41);
        click(&mut operator, 935., 620.);
        assert_eq!(operator.ui.page, MENU);
        assert_eq!(serde_json::to_vec(&operator.b).unwrap(), paused);
        let mut restored = Game::open(scratch.0.clone()).unwrap();
        assert_eq!(serde_json::to_vec(&restored.b).unwrap(), paused);
        press(&mut restored, 44);
        assert_eq!(restored.ui.page, LIVE);
        press(&mut restored, 41);
        click(&mut restored, 510., 469.);
        click(&mut restored, 264., 340.);
        click(&mut restored, 1145., 698.);
        click(&mut restored, 901., 563.);
        assert_eq!(restored.profiles.as_ref().unwrap().slots.len(), 1);
        press(&mut restored, 41);
        assert_eq!(restored.ui.page, PAUSE);
        press(&mut restored, 41);
        assert_eq!(restored.ui.page, LIVE);
        assert_eq!(serde_json::to_vec(&restored.b).unwrap(), paused);
        println!("Profile controls, isolated careers, paused raid, restart and deletion passed.");
    }
    shoot(&mut game, "menu");
    press(&mut game, 16);
    assert!(game.b.muted);
    press(&mut game, 16);
    assert!(!game.b.muted);
    press(&mut game, 45);
    assert_eq!(game.b.volume, 70);
    press(&mut game, 46);
    assert_eq!(game.b.volume, 80);
    game.audio_notice = 0.;
    click(&mut game, 212., 430.);
    assert_eq!(game.ui.page, AREAS);
    shoot(&mut game, "areas");
    game.act(Cmd::Page(GEAR));
    shoot(&mut game, "gear");
    // Exercise the new faceplates with the same pointer path as a real click.
    // Tapping a disabled pager or tier must never move inventory or buy gear.
    let inventory_before = serde_json::to_vec(&game.b).unwrap();
    click(&mut game, 1298., 228.);
    assert_eq!(game.ui.scroll[1], 0);
    click(&mut game, 1341., 228.);
    assert_eq!(game.ui.scroll[1], 1);
    assert!(game.ui.down(Cmd::Scroll(1, 1)));
    click(&mut game, 1298., 228.);
    assert_eq!(game.ui.scroll[1], 0);
    assert_eq!(inventory_before, serde_json::to_vec(&game.b).unwrap());
    game.act(Cmd::Page(RECORD));
    shoot(&mut game, "record");
    game.act(Cmd::Page(STORE));
    shoot(&mut game, "trader");
    click(&mut game, 791., 225.);
    assert!(game.ui.down(Cmd::Shop(0)));
    shoot(&mut game, "pressed");
    game.ui.t += 0.14;
    assert!(!game.ui.down(Cmd::Shop(0)));
    shoot(&mut game, "hover");
    game.k.cursor = v(212., 430.);
    if std::env::var_os("FREIGHT_SHOTS").is_some() {
        for j in 1..5 {
            game.act(Cmd::Shop(j));
            shoot(&mut game, &format!("stock-{j}"))
        }
        game.act(Cmd::Shop(0));
    }
    game.act(Cmd::Page(BENCH));
    game.act(Cmd::Fit(20));
    game.act(Cmd::Fit(24));
    assert_eq!(game.b.kit[0].mods, 17);
    shoot(&mut game, "bench");
    click(&mut game, 1230., 337.);
    assert!(game.ui.hover.is_none());
    assert_eq!(game.b.kit[0].mods, 17);
    println!("Button states, paging and locked equipment passed.");
    let kit_before = serde_json::to_vec(&game.b).unwrap();
    game.k.cursor = v(880., 343.);
    shoot(&mut game, "compare");
    assert_eq!(kit_before, serde_json::to_vec(&game.b).unwrap());
    game.k.cursor = v(212., 430.);
    if let Ok(dir) = std::env::var("FREIGHT_SHOTS") {
        unsafe { frame_begin(false) }
        rect(0., 0., 1440., 810., PANEL, 255);
        for id in 0..52 {
            let a = it(id, 1);
            let x = 32. + (id % 8) as f32 * 174.;
            let y = 23. + (id / 8) as f32 * 110.;
            rect(x, y, 170., 106., DARK, 255);
            icon(a, x + 85., y + 41., 164., 79.);
            center(x + 85., y + 90., 15, WHITE, a.name());
        }
        let file = CString::new(format!("{dir}/catalog.png")).unwrap();
        unsafe {
            snap(file.as_ptr());
            frame_end()
        }
    }
    game.act(Cmd::Page(MENU));
    press(&mut game, 56);
    shoot(&mut game, "manual");
    press(&mut game, 41);
    let now = Instant::now();
    press(&mut game, 44);
    assert_eq!(game.ui.page, LIVE);
    game.draw();
    unsafe {
        sync_draw();
        frame_end()
    }
    println!("Deployment to first rendered frame: {:?}", now.elapsed());
    shoot(&mut game, "spawn");
    press(&mut game, 8);
    for _ in 0..108 {
        game.simulate()
    }
    assert!(game.b.live.as_ref().unwrap().pack);
    shoot(&mut game, "pack");
    press(&mut game, 23);
    press(&mut game, 43);
    game.simulate();
    let saved = serde_json::to_vec(&game.b).unwrap();
    if let Ok(path) = std::env::var("FREIGHT_SHOTS") {
        let path = PathBuf::from(path).join("verify-career.json");
        write_profile(&path, &game.b, false).unwrap();
        let check: Profile = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(check.live.unwrap().gun().mods, 17);
    }
    let mut reopened = Game::new(serde_json::from_slice(&saved).unwrap(), None);
    reopened.act(Cmd::Play);
    assert_eq!(
        reopened.m.as_ref().unwrap().cells,
        game.m.as_ref().unwrap().cells
    );
    assert_eq!(reopened.b.live.as_ref().unwrap().gun().mods, 17);
    assert!(goods(&reopened.b.live.as_ref().unwrap().kit) > 0);
    click(&mut game, 800., 622.);
    game.simulate();
    assert_eq!(game.b.live.as_ref().unwrap().gun().mag, 29);
    press(&mut game, 21);
    for _ in 0..270 {
        game.simulate()
    }
    assert_eq!(game.b.live.as_ref().unwrap().gun().mag, 30);
    let m = game.m.as_ref().unwrap();
    let r = game.b.live.as_mut().unwrap();
    r.pos = v(33.5, 30.5);
    r.time = 18.;
    r.dir = -0.32;
    let mut rng = Rng(233);
    r.pos = m.near(r.pos, 3., &mut rng);
    r.spawn(m, m.near(r.pos, 6., &mut rng), 3);
    shoot(&mut game, "yard");
    if std::env::var_os("FREIGHT_SHOTS").is_some() {
        let raid = game.b.live.as_mut().unwrap();
        let original = serde_json::to_vec(&raid).unwrap();
        raid.bleed = true;
        raid.hp = 24.;
        raid.arm = true;
        raid.extract = 2.9;
        raid.advance_heartbeat(0.05);
        shoot(&mut game, "wounded");
        let raid = game.b.live.as_mut().unwrap();
        raid.pack = true;
        shoot(&mut game, "wounded-pack");
        game.b.live = Some(serde_json::from_slice(&original).unwrap());
        let raid = game.b.live.as_mut().unwrap();
        let map = game.m.as_ref().unwrap();
        raid.foes.clear();
        for role in 0..5 {
            let ideal = raid.pos + unit(role as f32 * 1.23) * 6.2;
            let point = map.near(ideal, 1.8, &mut rng);
            raid.spawn(map, point, role);
            raid.hit(Some(0), 10000., 100., "verification");
        }
        raid.fx.clear();
        raid.time += 0.24;
        shoot(&mut game, "fall");
        game.b.live.as_mut().unwrap().time += 0.45;
        shoot(&mut game, "fallen");
        let raid = game.b.live.as_mut().unwrap();
        let blast = raid.pos + v(2., -3.);
        raid.fx.push(Fx {
            p: blast,
            q: blast,
            kind: 5,
            ttl: 0.214,
        });
        raid.fx.push(Fx {
            p: raid.pos - v(3., -1.),
            q: raid.pos,
            kind: 6,
            ttl: 0.152,
        });
        shoot(&mut game, "blast");
        game.b.live = Some(serde_json::from_slice(&original).unwrap());
        let old = game.k.cursor;
        for step in 0..8 {
            let d = unit(step as f32 * std::f32::consts::FRAC_PI_4);
            game.k.cursor = MID + d * 222.;
            game.k.held[7] = d.x > 0.1;
            game.k.held[4] = d.x < -0.1;
            game.k.held[26] = d.y < -0.1;
            game.k.held[22] = d.y > 0.1;
            game.k.held[6] = step == 4;
            game.k.held[225] = step == 1;
            let raid = game.b.live.as_mut().unwrap();
            raid.foes.clear();
            if step == 6 {
                raid.start(0, 1.9);
            }
            for _ in 0..if step == 6 { 90 } else { 17 + step * 2 } {
                game.simulate()
            }
            shoot(&mut game, &format!("stride-{step}"));
            game.b.live = Some(serde_json::from_slice(&original).unwrap());
            game.k = Keys::new();
        }
        game.b.live.as_mut().unwrap().foes.clear();
        game.k.cursor = v(1170., 391.);
        game.k.held[242] = true;
        for _ in 0..50 {
            game.simulate()
        }
        assert!(game.b.live.as_ref().unwrap().focus > 0.9);
        shoot(&mut game, "focus");
        click(&mut game, 1170., 391.);
        game.simulate();
        shoot(&mut game, "recoil");
        game.k.held[242] = false;
        press(&mut game, 21);
        for _ in 0..97 {
            game.simulate()
        }
        assert!(game.b.live.as_ref().unwrap().act.is_some());
        shoot(&mut game, "reloading");
        game.b.live = Some(serde_json::from_slice(&original).unwrap());
        game.k = Keys::new();
        game.k.cursor = old;
        unsafe { frame_begin(false) }
        rect(0., 0., 1440., 810., 0x626e73, 255);
        for role in 0..6 {
            display(
                70.,
                94. + role as f32 * 119.,
                24,
                WHITE,
                if role == 0 {
                    "OPERATOR"
                } else {
                    ROLES[role - 1]
                },
            );
            for i in 0..8 {
                let pose = Pose {
                    fall: 0.,
                    x: 282. + i as f32 * 147.,
                    y: 123. + role as f32 * 119.,
                    scale: 1.44,
                    angle: i as f32 * std::f32::consts::FRAC_PI_4,
                    travel: 0.,
                    phase: i as f32 * 0.78,
                    motion: 1.,
                    sprint: if role == 4 { 1. } else { 0. },
                    crouch: 0.,
                    focus: 0.,
                    kick: 0.,
                    reload: 0.,
                    time: 0.,
                    role: role as i32,
                    gun: [4, 0, 5, 7, 2, 8][role],
                    gear: if role == 5 { 13 } else { 1 },
                    mods: 0,
                    ident: -1,
                };
                unsafe { actor(&pose) }
            }
            unsafe { submit_actors() }
        }
        let folder = std::env::var("FREIGHT_SHOTS").unwrap();
        let file = CString::new(format!("{folder}/roster.png")).unwrap();
        unsafe {
            snap(file.as_ptr());
            frame_end()
        }
        unsafe { frame_begin(false) }
        rect(0., 0., 1440., 810., 0x6b767b, 255);
        for role in 1..=5 {
            let y = role as f32 * 144. - 28.;
            display(40., y, 22, WHITE, ROLES[role - 1]);
            for i in 0..7 {
                let pose = Pose {
                    x: 258. + i as f32 * 172.,
                    y: y + 20.,
                    scale: 1.64,
                    angle: -0.5 + (i - 3).max(0) as f32 * 0.86,
                    fall: [0., 0.4, 0.75, 1., 1., 1., 1.][i as usize],
                    role: role as i32,
                    gun: [4, 0, 5, 7, 2, 8][role],
                    gear: if role == 5 { 13 } else { 1 },
                    ident: i,
                    ..Pose::default()
                };
                unsafe { fallen(&pose) }
            }
        }
        let file = CString::new(format!("{folder}/fallen-roster.png")).unwrap();
        unsafe {
            snap(file.as_ptr());
            frame_end();
        }
    }
    press(&mut game, 41);
    shoot(&mut game, "paused");
    press(&mut game, 41);
    let locker = value(&game.b.locker);
    game.b.live.as_mut().unwrap().hp = 0.;
    game.b.live.as_mut().unwrap().cause = "Rifleman / Pike 61".into();
    game.simulate();
    assert_eq!(game.ui.page, LOST);
    assert_eq!(value(&game.b.locker), locker);
    assert!(game.b.kit.is_empty());
    assert!(game.b.live.is_none());
    shoot(&mut game, "lost");
    press(&mut game, 44);
    game.b.cash = 0;
    press(&mut game, 44);
    let r = game.b.live.as_mut().unwrap();
    assert!(r.gun().loan);
    r.foes.clear();
    r.pos = game.m.as_ref().unwrap().gates[r.exits[0]];
    put(&mut r.kit, it(43, 2));
    for _ in 0..610 {
        game.simulate()
    }
    assert_eq!(game.ui.page, WON);
    assert_eq!(game.b.tier(), 2);
    assert_eq!(game.b.cash, 1200);
    assert!(game.b.kit.is_empty());
    assert_eq!(goods(&game.b.locker), 1940);
    shoot(&mut game, "won");
    press(&mut game, 44);
    game.act(Cmd::Cash);
    assert_eq!(game.b.cash, 3140);
    game.act(Cmd::Buy(4));
    assert_eq!(game.b.cash, 190);
    game.act(Cmd::Buy(8));
    assert_eq!(game.b.cash, 190);
    assert_eq!(game.b.kit[0].id, 4);
    println!(
        "Input, raid save, search, reload, death, recovery, extraction, reputation, tier and trade checks passed."
    );
    let mut total = 0;
    let mut targets = 0;
    for (z, district) in ZONES.iter().enumerate() {
        for seed in 1..=24 {
            let mut p = Profile::fresh(seed * 673);
            p.zone = z;
            p.raids = 1;
            let mut m = p.deploy();
            let r = p.live.as_ref().unwrap();
            assert!(r.crates.iter().any(|a| a.locked));
            assert!(!r.exits.contains(&r.entry));
            for point in m
                .gates
                .into_iter()
                .chain(r.crates.iter().map(|b| b.p))
                .chain(r.foes.iter().map(|a| a.pos))
            {
                assert!(m.free(point), "Blocked spawn {} {:?}", z, point);
                let a = m.gates[0];
                if (a - point).len() > 0.2 {
                    let waypoint = m.route(a, point);
                    assert!(
                        (waypoint - a).len() > 0.01,
                        "No route to {:?} in {}",
                        point,
                        z
                    );
                }
                targets += 1;
            }
            if seed == 1 {
                let mut test = Game::new(p, None);
                test.act(Cmd::Play);
                let now = Instant::now();
                test.draw();
                unsafe { frame_end() }
                println!("{} / first paint {:?}", district.name, now.elapsed());
                if std::env::var_os("FREIGHT_SHOTS").is_some() {
                    shoot(&mut test, &format!("entry-{z}"));
                    let r = test.b.live.as_mut().unwrap();
                    let center = if z == 5 {
                        v(31.5, 31.5)
                    } else {
                        v(m.w as f32 / 2., m.h as f32 / 2.)
                    };
                    r.pos = m.near(center, 3., &mut Rng(213));
                    assert!((r.pos - center).len() < 5.);
                    r.time = 14.;
                    shoot(&mut test, &format!("district-{z}"));
                }
            }
            total += 1;
        }
    }
    println!("{total} live map layouts / {targets} connected gates, spawns and caches.");
    benchmark(false);
    if std::env::var_os("FREIGHT_COMPARE").is_some() {
        benchmark(true)
    }
}
fn benchmark(legacy: bool) {
    let mut g = Game::new(Profile::fresh(74293), None);
    g.b.zone = 12;
    g.act(Cmd::Play);
    if legacy {
        // Replay the exact pre-update map, patrol mix and movement sample.
        println!("Original layout, matched movement sample");
        let old = g.b.live.take().unwrap();
        let map = Map::build(12, old.seed, 0);
        let mut r = Raid::new(&map, old.seed, old.kit, true, g.b.rep);
        r.layout = 0;
        g.b.live = Some(r);
        g.m = Some(map);
    }
    let m = g.m.as_mut().unwrap();
    let r = g.b.live.as_mut().unwrap();
    r.pos = m.near(v(38., 34.), 4., &mut Rng(77));
    let start = Instant::now();
    for _ in 0..7200 {
        r.hp = 100.;
        r.step(m, &g.k, STEP);
    }
    println!(
        "60 seconds of simulation in {:?} / {} enemies",
        start.elapsed(),
        r.foes.len()
    );
    g.draw();
    unsafe {
        sync_draw();
        frame_end()
    }
    let raid = g.b.live.as_ref().unwrap();
    println!(
        "Visible opponents in frame sample: {}",
        raid.foes
            .iter()
            .filter(|a| raid.visible(g.m.as_ref().unwrap(), a.pos))
            .count()
    );
    // Exercise both cue and overlay during the default frame benchmark.
    if !legacy {
        let r = g.b.live.as_mut().unwrap();

        r.bleed = true;
        r.hp = 26.;
        r.pulse = 0.;
        r.advance_heartbeat(STEP);
        g.draw();
        unsafe {
            sync_draw();
            frame_end()
        }
    }
    let mut times = [0u128; 240];
    let start = Instant::now();
    for (i, value) in times.iter_mut().enumerate() {
        let now = Instant::now();
        g.k.held[4] = i % 80 < 40;
        g.k.held[7] = i % 80 >= 40;
        // Keep the benchmark operator alive under fire for the full sample.
        // The new layout still spends every measured frame bleeding.
        g.b.live.as_mut().unwrap().hp = 100.;
        g.simulate();
        g.draw();
        unsafe {
            sync_draw();
            frame_end()
        }
        *value = now.elapsed().as_micros();
    }
    times.sort_unstable();
    println!(
        "Simulated movement and 240 synchronized frames in {:?}. Median {} us, p95 {} us, max {} us",
        start.elapsed(),
        times[120],
        times[228],
        times[239]
    );
    #[cfg(target_os = "linux")]
    if let Ok(status) = fs::read_to_string("/proc/self/status")
        && let Some(line) = status.lines().find(|s| s.starts_with("VmHWM"))
    {
        println!("{line}");
    }
    unsafe { discard_map(-1) }
}

// A fixture always owns a fresh directory. No game path or name is accepted.
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        #[cfg(unix)]
        use std::os::unix::fs::DirBuilderExt;
        let path = std::env::temp_dir().join(format!(
            "cold-freight-check-{}-{}",
            std::process::id(),
            seed_now()
        ));
        #[cfg(unix)]
        fs::DirBuilder::new().mode(0o700).create(&path).unwrap();
        #[cfg(not(unix))]
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
