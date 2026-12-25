use super::*;
#[test]
fn keycaps_preserve_costs_and_labels() {
    assert_eq!(
        legend("Return to shelter   SPACE"),
        ("Return to shelter", Some("SPACE"))
    );
    assert_eq!(legend("New Profile     [N]"), ("New Profile", Some("N")));
    assert_eq!(legend("Fit · 1200 cr"), ("Fit · 1200 cr", None));
    assert_eq!(
        legend("Sell trade goods    0 cr"),
        ("Sell trade goods    0 cr", None)
    );
}

#[test]
fn button_feedback_stops_on_navigation() {
    let mut ui = UI::new();
    ui.pressed = Some((Cmd::Play, 0.115));
    assert!(ui.down(Cmd::Play));
    ui.goto(GEAR);
    assert!(!ui.down(Cmd::Play));
    ui.cursor = v(101., 15.);
    assert!(!ui.target(0., 0., 100., 40., Cmd::Play));
    assert!(ui.target(100., 0., 100., 40., Cmd::Back));
    assert!(ui.hover == Some(Cmd::Back));
}

fn run() -> (Map, Raid) {
    let mut b = Profile::fresh(880);
    let m = b.deploy();
    let mut r = b.live.take().unwrap();
    r.foes.clear();
    r.time = 20.;
    (m, r)
}
#[test]
fn reserve_rearms_without_minting_items() {
    let mut b = Profile::fresh(4242);
    let _m = b.deploy();
    b.finish(false, "Test");
    let before = value(&b.locker);
    assert!(b.quick_kit());
    assert_eq!(b.kit[0].id, 2);
    assert_eq!(count(&b.kit, 10), 90);
    assert_eq!(value(&b.kit) + value(&b.locker), before);
    assert_eq!(b.cash, 4600);
}
#[test]
fn cover_blocks_fire_in_both_directions() {
    let (m, mut r) = run();
    let obstacle = m.blocks.iter().find(|a| a.k == 4 && a.h == 6).unwrap();
    let a = obstacle.p + v(-0.8, 3.);
    let b = obstacle.p + v(2.8, 3.);
    assert!(!m.clear(a, b));
    assert!(!m.clear(b, a));
    r.pos = a;
    r.spawn(&m, b, 1);
    let hp = r.foes[0].hp;
    r.fire(&m, None, 0., 0.);
    assert_eq!(r.foes[0].hp, hp);
    r.fire(&m, Some(0), std::f32::consts::PI, 0.);
    assert_eq!(r.hp, 100.);
}
#[test]
fn shots_drop_real_enemy_inventory() {
    let (m, mut r) = run();
    r.pos = v(2., 1.);
    r.spawn(&m, v(6., 1.), 0);
    let gun = r.foes[0].g;
    let before = r.crates.len();
    for _ in 0..4 {
        if r.foes.is_empty() {
            break;
        }
        r.fire(&m, None, 0., 0.)
    }
    assert_eq!(r.kills, 1);
    assert!(r.foes.is_empty());
    assert_eq!(r.crates.len(), before + 1);
    assert_eq!(r.crates.last().unwrap().inv[0].id, gun.id)
}
#[test]
fn exposed_stationary_player_dies_to_patrol() {
    let (mut m, mut r) = run();
    r.pos = v(2., 1.);
    r.spawn(&m, v(6., 1.), 4);
    r.foes[0].dir = std::f32::consts::PI;
    let k = Keys::new();
    let mut end = None;
    for _ in 0..1200 {
        end = r.step(&mut m, &k, STEP);
        if end.is_some() {
            break;
        }
    }
    assert_eq!(end, Some(false));
    assert!(r.cause.contains("Warden"))
}
#[test]
fn ammo_swaps_do_not_duplicate_rounds() {
    let (_m, mut r) = run();
    put(&mut r.kit, it(17, 19));
    r.completed(1);
    assert!(r.gun().ap);
    assert_eq!(r.gun().mag, 19);
    assert_eq!(count(&r.kit, 16), 120);
    r.completed(1);
    assert_eq!(r.gun().mag, 30);
    assert_eq!(count(&r.kit, 17), 19);
    assert_eq!(count(&r.kit, 16), 90);
}
#[test]
fn timed_heals_and_jam_clear() {
    let (mut m, mut r) = run();
    r.hp = 22.;
    r.bleed = true;
    r.arm = true;
    r.kit[0].jam = true;
    let mut k = Keys::new();
    for key in [21, 34, 35, 33] {
        k.pressed[key] = true;
        r.step(&mut m, &k, STEP);
        k.pressed[key] = false;
        assert!(r.act.is_some());
        for _ in 0..360 {
            r.step(&mut m, &k, STEP);
        }
    }
    assert!(!r.gun().jam && !r.bleed && !r.arm);
    assert!(r.hp > 63.);
    assert_eq!(count(&r.kit, 36), 1);
}
#[test]
fn only_active_exits_allow_extraction() {
    let (mut m, mut r) = run();
    let k = Keys::new();
    for _ in 0..701 {
        assert!(r.step(&mut m, &k, STEP).is_none())
    }
    assert_eq!(r.extract, 0.);
    let end = m.gates[r.exits[0]];
    r.pos = end;
    for _ in 0..350 {
        assert!(r.step(&mut m, &k, STEP).is_none())
    }
    assert!(r.extract > 2.);
    r.pos = m.gates[r.entry];
    r.step(&mut m, &k, STEP);
    assert_eq!(r.extract, 0.);
    r.pos = end;
    r.time = r.limit - 0.001;
    assert_eq!(r.step(&mut m, &k, STEP), Some(false));
}
#[test]
fn over_time_patrols_and_gear_stay_bounded() {
    for z in 0..13 {
        let mut career = Profile::fresh(15 + z as u64);
        career.zone = z;
        career.raids = 4;
        let mut m = career.deploy();
        let r = career.live.as_mut().unwrap();
        let mut k = Keys::new();
        k.held[225] = true;
        for t in 0..10800 {
            if t % 260 == 0 {
                k.held[4] = false;
                k.held[7] = false;
                k.held[22] = false;
                k.held[26] = false;
                k.held[[4, 7, 22, 26][r.rng.roll(4)]] = true
            }
            r.hp = 100.;
            r.step(&mut m, &k, STEP);
            if t % 120 == 0 {
                assert!(m.free(r.pos));
                assert!(r.foes.iter().all(|a| m.free(a.pos)));
                assert!(r.foes.len() <= 41)
            }
        }
        assert!(r.reinforce > 90.);
    }
}
#[test]
fn career_roundtrips_with_a_live_raid() {
    let mut b = Profile::fresh(9182);
    let m = b.deploy();
    let bytes = serde_json::to_vec(&b).unwrap();
    let mut next: Profile = serde_json::from_slice(&bytes).unwrap();
    let m2 = next.deploy();
    assert_eq!(m.cells, m2.cells);
    next.finish(false, "Gates sealed");
    assert!(next.live.is_none());
    assert!(next.kit.is_empty());
    let roundtrip: Profile = serde_json::from_slice(&serde_json::to_vec(&next).unwrap()).unwrap();
    assert!(roundtrip.live.is_none());
    assert!(roundtrip.kit.is_empty());
    assert_eq!(roundtrip.raids, 1);
}

#[test]
fn audio_settings_migrate_and_persist() {
    let mut save = serde_json::to_value(Profile::fresh(291)).unwrap();
    let fields = save.as_object_mut().unwrap();
    fields.remove("volume");
    fields.remove("muted");
    let mut career: Profile = serde_json::from_value(save).unwrap();
    assert_eq!((career.volume, career.muted), (80, false));
    career.muted = true;
    career.volume = 60;
    let saved: Profile = serde_json::from_slice(&serde_json::to_vec(&career).unwrap()).unwrap();
    assert_eq!((saved.volume, saved.muted), (60, true));
}

#[test]
fn every_floor_cell_is_reachable() {
    let mut failures = vec![];
    for (zone, z) in ZONES.iter().enumerate() {
        for seed in 1..=64 {
            let m = Map::new(zone, seed * 13984091);
            let mut todo = vec![(2, 2)];
            let mut seen = m.cells.clone();
            while let Some((x, y)) = todo.pop() {
                if x < 0 || x >= m.w || y < 0 || y >= m.h {
                    continue;
                }
                let id = (y * m.w + x) as usize;
                if seen[id] != 0 {
                    continue;
                }
                seen[id] = 3;
                todo.extend([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]);
            }
            for &(p, t, _) in &m.tiles {
                if b"VDHW".contains(&t) {
                    assert!(m.free(p + v(5.5, 5.5)), "{} cache {:?}", z.name, p)
                }
            }
            if seen.contains(&0) {
                let bad: Vec<_> = seen
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| **c == 0)
                    .take(10)
                    .map(|(i, _)| (i as i32 % m.w, i as i32 / m.w))
                    .collect();
                failures.push((z.name, seed, bad));
                break;
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn pre_upgrade_raid_resumes_on_original_geometry() {
    for z in 0..ZONES.len() {
        let mut p = Profile::fresh(6817);
        p.zone = z;
        p.deploy();
        let seed = p.live.as_ref().unwrap().seed;
        let original = Map::build(z, seed, 0);
        let mut json = serde_json::to_value(&p).unwrap();
        json["live"].as_object_mut().unwrap().remove("layout");
        let mut restored: Profile = serde_json::from_value(json).unwrap();
        assert_eq!(restored.deploy().cells, original.cells);
        assert_ne!(Map::new(z, seed).cells, original.cells);
    }
}

#[test]
fn fallen_gear_survives_looting_and_resume() {
    let (m, mut r) = run();
    for role in 0..5 {
        r.spawn(&m, v(5., 2.), role);
        let g = r.foes[0].g;
        let armor = r.foes[0].rig.id;
        r.hit(Some(0), 10000., 100., "Test");
        let body = r.crates.last_mut().unwrap();
        body.inv.clear();
        let reloaded: Cache = serde_json::from_slice(&serde_json::to_vec(body).unwrap()).unwrap();
        let f = reloaded.fallen.unwrap();
        assert!(reloaded.body && reloaded.inv.is_empty());
        assert_eq!(
            (f.role, f.gun.id, f.gun.mods, f.armor),
            (role, g.id, g.mods, armor)
        );
    }
}

#[test]
fn pulse_tracks_bleeding_without_changing_simulation() {
    let (mut m, mut raid) = run();
    let rng = raid.rng.0;
    raid.advance_heartbeat(STEP);
    assert_eq!(raid.pulse, 0.);
    raid.bleed = true;
    let count_beats = |r: &mut Raid, hp: f32| {
        r.hp = hp;
        r.pulse = 0.;
        let mut beats = 0;
        for _ in 0..1200 {
            let prev = r.pulse;
            r.advance_heartbeat(STEP);
            if prev == 0. || prev > r.pulse {
                beats += 1;
            }
            assert!((0.0..=1.0).contains(&r.throb()));
        }
        beats
    };
    assert!(count_beats(&mut raid, 22.) > count_beats(&mut raid, 92.));
    assert_eq!(raid.rng.0, rng);
    let saved: Raid = serde_json::from_slice(&serde_json::to_vec(&raid).unwrap()).unwrap();
    assert!(saved.bleed && saved.pulse == 0.);
    raid.start(37, STEP);
    for _ in 0..3 {
        raid.step(&mut m, &Keys::new(), STEP);
        raid.advance_heartbeat(STEP);
    }
    assert!(!raid.bleed);
    assert_eq!(raid.pulse, 0.);
}
#[test]
fn channels_allow_bullets_but_block_feet() {
    for z in [2, 3, 5, 10] {
        let m = Map::new(z, 14123);
        let b = m.blocks.iter().find(|b| b.k == CHANNEL).unwrap();
        let p = b.p + v(0.5, 0.5);
        assert!(!m.free(p));
        assert_eq!(m.ray(p, v(1., 0.), 1., false), 1.);
        assert!(m.ray(p, v(1., 0.), 1., true) < 1.);
    }
}

mod profiles {
    use super::*;
    use ProfileCmd::*;

    #[test]
    fn a_second_instance_cannot_write_the_same_profile_directory() {
        let dir = Fixture::new();
        let root = dir.0.join("Operator Δ").join("Cold Freight");
        let lock = lock_profiles(&root).unwrap();
        assert!(lock_profiles(&root).is_err());
        drop(lock);
        let _reopened = lock_profiles(&root).unwrap();
    }

    #[test]
    fn new_saves_do_not_overwrite_existing_files_and_updates_are_clean() {
        let dir = Fixture::new();
        let file = dir.0.join("profile.json");
        write_local(&file, b"first", true).unwrap();
        assert!(write_local(&file, b"collision", true).is_err());
        assert_eq!(fs::read(&file).unwrap(), b"first");
        write_local(&file, b"update", false).unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"update");
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
    }

    fn open_at(dir: &Fixture) -> Game {
        Game::open(dir.0.clone()).unwrap()
    }
    fn file_set(game: &Game) -> &Profiles {
        game.profiles.as_ref().unwrap()
    }
    fn submit(game: &mut Game, name: &str) {
        game.profiles.as_mut().unwrap().draft = name.to_owned();
        game.act(Cmd::Profiles(Submit));
    }
    #[test]
    fn old_career_stays_in_place_during_new_profile_and_resumes_exact_raid() {
        let dir = Fixture::new();
        let mut old = Profile::fresh(518);
        old.zone = 11;
        old.rep = 7;
        old.cash = 9431;
        old.volume = 50;
        old.deploy();
        let mut json = serde_json::to_value(&old).unwrap();
        json.as_object_mut().unwrap().remove("callsign");
        let bytes = serde_json::to_vec(&json).unwrap();
        let path = dir.0.join("career.json");
        fs::write(&path, &bytes).unwrap();
        let mut game = open_at(&dir);
        assert_eq!(file_set(&game).active, Some(0));
        assert_eq!(game.b.callsign, original_name());
        game.act(Cmd::Profiles(Open));
        game.act(Cmd::Profiles(New));
        submit(&mut game, "Snow");
        assert_eq!(game.b.cash, 4600);
        assert!(game.b.live.is_none());
        assert_eq!(game.b.rep, 0);
        assert_eq!(game.b.volume, starting_volume());
        game.b.cash = 135;
        game.b.muted = true;
        game.save();
        let mut again = open_at(&dir);
        assert_eq!(again.b.callsign, "Snow");
        assert!(again.b.muted);
        assert_eq!(again.b.cash, 135);
        again.act(Cmd::Profiles(Open));
        again.act(Cmd::Profiles(Pick(0)));
        again.act(Cmd::Profiles(Load));
        assert_eq!(fs::read(&path).unwrap(), bytes);
        assert_eq!(
            serde_json::to_vec(&old).unwrap(),
            serde_json::to_vec(&again.b).unwrap()
        );
        assert_eq!(open_at(&dir).b.zone, 11);
    }
    #[test]
    fn deleting_last_profile_never_recreates_it() {
        let dir = Fixture::new();
        let mut g = open_at(&dir);
        assert!(g.typing());
        submit(&mut g, "First");
        g.act(Cmd::Profiles(Open));
        let path = file_set(&g).path(file_set(&g).active.unwrap());
        g.act(Cmd::Profiles(Erase)); // no confirmation
        assert!(path.exists());
        g.act(Cmd::Profiles(Delete));
        g.act(Cmd::Profiles(Back));
        assert!(path.exists());
        g.act(Cmd::Profiles(Delete));
        g.act(Cmd::Profiles(Erase));
        g.save();
        assert!(!path.exists());
        assert!(g.typing() && file_set(&g).active.is_none());
        let mut next = open_at(&dir);
        assert!(next.typing());
        submit(&mut next, "First");
        assert_eq!(next.b.callsign, "First");
        assert_eq!(file_set(&next).active, Some(1));
        assert_eq!(next.ui.page, MENU);
    }
    #[test]
    fn deleting_active_leaves_other_save_intact() {
        let dir = Fixture::new();
        let mut g = open_at(&dir);
        submit(&mut g, "West");
        let path = file_set(&g).path(1);
        let before = fs::read(&path).unwrap();
        g.act(Cmd::Profiles(Open));
        g.act(Cmd::Profiles(New));
        submit(&mut g, "East");
        g.act(Cmd::Profiles(Open));
        g.act(Cmd::Profiles(Delete));
        g.act(Cmd::Profiles(Erase));
        assert!(file_set(&g).active.is_none());
        g.act(Cmd::Profiles(Load));
        assert_eq!(g.b.callsign, "West");
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(file_set(&open_at(&dir)).slots.len(), 1);
    }
    #[test]
    fn names_are_labels_only_and_rename_preserves_progress() {
        let dir = Fixture::new();
        let mut g = open_at(&dir);
        for invalid in [
            "",
            "   ",
            "../career",
            "-----",
            "Not a valid callsign",
            "a/b",
        ] {
            submit(&mut g, invalid);
            assert!(g.typing());
        }
        assert_eq!(fs::read_dir(dir.0.join("profiles")).unwrap().count(), 0);
        submit(&mut g, "  Ridge  ");
        assert_eq!(g.b.callsign, "Ridge");
        g.b.cash = 2345;
        g.dirty = true;
        g.act(Cmd::Profiles(Open));
        g.act(Cmd::Profiles(New));
        submit(&mut g, "rIDge");
        assert!(g.typing());
        submit(&mut g, "Dawn");
        g.act(Cmd::Profiles(Open));
        g.act(Cmd::Profiles(Pick(0)));
        g.act(Cmd::Profiles(Rename));
        submit(&mut g, "dawn");
        assert!(g.typing());
        submit(&mut g, "Relay 5");
        assert_eq!(g.b.callsign, "Dawn");
        g.act(Cmd::Profiles(Load));
        assert_eq!(g.b.cash, 2345);
        assert_eq!(g.b.callsign, "Relay 5");
        g.act(Cmd::Profiles(Open));
        g.act(Cmd::Profiles(Rename));
        submit(&mut g, "Telegraph");
        assert_eq!(g.b.callsign, "Telegraph");
        assert_eq!(open_at(&dir).b.callsign, "Telegraph");
    }
    #[test]
    fn broken_file_is_not_overwritten_or_loaded() {
        let dir = Fixture::new();
        let original = dir.0.join("career.json");
        fs::write(&original, b"{partial").unwrap();
        let mut g = open_at(&dir);
        assert!(file_set(&g).active.is_none());
        assert!(file_set(&g).current().unwrap().stats.is_none());
        g.act(Cmd::Profiles(Load));
        assert_eq!(g.ui.page, PROFILES);
        g.save();
        g.act(Cmd::Profiles(New));
        submit(&mut g, "Second");
        g.save();
        assert_eq!(open_at(&dir).b.callsign, "Second");
        assert_eq!(fs::read(&original).unwrap(), b"{partial");
    }
    #[test]
    fn pagination_and_renaming_do_not_change_active_id() {
        let dir = Fixture::new();
        let mut g = open_at(&dir);
        for i in 0..12 {
            if i != 0 {
                g.act(Cmd::Profiles(New))
            }
            submit(&mut g, &format!("Operator {i}"));
            g.act(Cmd::Profiles(Open));
        }
        assert_eq!(file_set(&g).selected, 11);
        g.act(Cmd::Profiles(Move(-5)));
        assert_eq!(file_set(&g).selected, 6);
        g.act(Cmd::Profiles(Move(-999)));
        assert_eq!(file_set(&g).selected, 0);
        g.act(Cmd::Profiles(Move(999)));
        assert_eq!(file_set(&g).selected, 11);
        assert_eq!(file_set(&g).active, Some(12));
        assert_eq!(open_at(&dir).b.callsign, "Operator 11");
    }
    #[test]
    fn failed_save_prevents_switch_and_new_save_cannot_overwrite_existing_file() {
        let dir = Fixture::new();
        let mut g = open_at(&dir);
        submit(&mut g, "Solo");
        let folder = dir.0.join("profiles");
        let offline = dir.0.join("offline");
        let path = file_set(&g).path(1);
        let contents = fs::read(&path).unwrap();
        assert!(write_local(&path, b"new", true).is_err());
        assert_eq!(fs::read(&path).unwrap(), contents);
        fs::rename(&folder, &offline).unwrap();
        g.dirty = true;
        g.act(Cmd::Profiles(Open));
        assert!(g.save_error);
        assert_eq!(g.ui.page, MENU);
        fs::rename(&offline, &folder).unwrap();
        g.act(Cmd::Profiles(Open));
        assert!(!g.save_error);
        assert_eq!(g.ui.page, PROFILES);
    }
}
