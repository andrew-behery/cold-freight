const MENU: i32 = 0;
const AREAS: i32 = 1;
const GEAR: i32 = 2;
const BENCH: i32 = 3;
const STORE: i32 = 4;
const RECORD: i32 = 5;
const LIVE: i32 = 6;
const PAUSE: i32 = 7;
const HELP: i32 = 8;
const LOST: i32 = 9;
const WON: i32 = 10;
const PROFILES: i32 = 11;
const TABS: [&str; 5] = ["Locations", "Loadout", "Gunsmith", "Trader", "Field record"];
#[derive(Clone, Copy, PartialEq)]
enum Cmd {
    Profiles(ProfileCmd),
    Quick,
    Page(i32),
    Play,
    Quit,
    Back,
    Zone(usize),
    Store(usize),
    Pack(usize),
    Sell(usize),
    Cash,
    Fix(usize),
    Empty,
    Edit(usize),
    Fit(usize),
    Shop(usize),
    Buy(usize),
    Take(usize),
    All,
    Equip(usize),
    Drop(usize),
    Close,
    Forfeit,
    Wipe,
    Scroll(usize, i32),
}
struct UI {
    page: i32,
    prior: i32,
    hover: Option<Cmd>,
    cursor: V,
    scroll: [usize; 2],
    max: [usize; 2],
    shop: usize,
    work: usize,
    note: String,
    report: String,
    confirm: bool,
    t: f32,
    pressed: Option<(Cmd, f32)>,
}
fn fix_cost(a: Item) -> i32 {
    (a.cost() as f32 * (1. - a.hp / ITEMS[a.id].dur as f32) * 0.29).ceil() as i32
}
fn description(a: Item) -> String {
    match a.id {
        0..10 => format!(
            "{} · {}/{} · {}%{}",
            ITEMS[a.spec().ammo].name,
            a.mag,
            a.spec().size,
            a.hp.ceil() as i32,
            if a.loan { " · loan" } else { "" }
        ),
        32..=34 => format!(
            "Class {} · {}/{}",
            a.id - 30,
            a.hp.ceil() as i32,
            ITEMS[a.id].dur
        ),
        _ => ITEMS[a.id].desc.to_string(),
    }
}
impl UI {
    fn new() -> Self {
        Self {
            page: MENU,
            prior: MENU,
            hover: None,
            cursor: v(0., 0.),
            scroll: [0; 2],
            max: [0; 2],
            shop: 0,
            work: 0,
            note: String::new(),
            report: String::new(),
            confirm: false,
            t: 0.,
            pressed: None,
        }
    }
    fn goto(&mut self, next: i32) {
        if next == HELP {
            self.prior = self.page
        }
        self.page = next;
        self.scroll = [0; 2];
        self.max = [0; 2];
        self.note.clear();
        self.confirm = false;
        self.hover = None
    }
    #[allow(clippy::too_many_arguments)] // Geometry and behavior are specified together at each call site.
    fn button(&mut self, x: f32, y: f32, w: f32, h: f32, name: &str, cmd: Cmd, on: bool) {
        let warn = matches!(
            cmd,
            Cmd::Wipe
                | Cmd::Forfeit
                | Cmd::Drop(_)
                | Cmd::Profiles(ProfileCmd::Delete | ProfileCmd::Erase)
        );
        let disabled = name.starts_with("Tier ")
            || matches!(cmd,Cmd::Scroll(j,d) if (d<0&&self.scroll[j]==0)||(d>0&&self.scroll[j]==self.max[j]));
        let hot = !disabled && self.target(x, y, w, h, cmd);
        let pressed = self.down(cmd);
        let bg = if disabled {
            0x232a2c
        } else if pressed {
            0xbc8641
        } else if hot && warn {
            0xd58268
        } else if hot {
            0xe4e3d5
        } else if on {
            GOLD
        } else if warn {
            0x3d2a26
        } else {
            0x333c3d
        };
        rect(x, y, w, h, bg, if on || hot { 255 } else { 220 });
        rect(
            x,
            y,
            w,
            1.,
            if warn { RED } else { WHITE },
            if disabled { 30 } else { 75 },
        );
        rect(x, y + h - 2., w, 2., 0x050809, 70);
        if on || hot {
            rect(x + 1., y + 3., 2., h - 6., DARK, 110);
        }
        let col = if disabled {
            0x899493
        } else if hot || on || pressed {
            DARK
        } else if warn {
            0xf2ac96
        } else {
            WHITE
        };
        text(
            x + w * 0.5,
            y + h * 0.5 - 1. + if pressed { 2. } else { 0. },
            if h >= 46. {
                21
            } else if w < 80. {
                14
            } else {
                15
            },
            col,
            1,
            i32::from(h >= 46.),
            name,
        );
    }
    fn target(&mut self, x: f32, y: f32, w: f32, h: f32, cmd: Cmd) -> bool {
        let hot = self.cursor.x >= x
            && self.cursor.x < x + w
            && self.cursor.y >= y
            && self.cursor.y < y + h;
        if hot {
            self.hover = Some(cmd)
        }
        hot
    }
    fn down(&self, cmd: Cmd) -> bool {
        self.pressed.is_some_and(|(c, t)| c == cmd && self.t < t)
    }
    fn menu(&mut self, b: &Profile) {
        let z = &ZONES[b.zone];
        unsafe { warm_boundary(b.zone as i32) }
        let kit = b.live.as_ref().map_or(&b.kit, |r| &r.kit);
        let x = 74.;
        pic(33, 0, 0, 0, v(x, 78.), 0.48, 1.);
        for i in 0..3 {
            rect(x + 1. + i as f32 * 6., 49., 3., 11., GOLD, 240)
        }
        code(x + 30., 54., 14, WHITE, "NORTH LINE   /   SOLO EXTRACTION");
        let open = Cmd::Profiles(ProfileCmd::Open);
        let hot = self.target(x, 302., 354., 41., open);
        rect(x, 302., 354., 41., if hot { LIT } else { DARK }, 208);
        rect(x, 302., 3., 41., if hot { GOLD } else { GREEN }, 230);
        label(
            x + 17.,
            322.,
            if b.callsign.len() > 13 { 13 } else { 16 },
            WHITE,
            &b.callsign,
        );
        text(
            x + 339.,
            322.,
            14,
            if hot { WHITE } else { GOLD },
            2,
            2,
            "PROFILES  [P]",
        );
        let active = b.live.is_some();
        let mut nav = vec![(if active { "RESUME RAID" } else { "DEPLOY" }, Cmd::Play, 0)];
        if !active {
            for (i, t) in TABS.iter().enumerate() {
                nav.push((*t, Cmd::Page(i as i32 + 1), i + 1))
            }
        }
        nav.push(("Field manual", Cmd::Page(HELP), 6));
        for (i, (name, cmd, glyph)) in nav.iter().enumerate() {
            let y = if i == 0 {
                351.
            } else {
                421. + (i - 1) as f32 * 43.
            };
            let h = if i == 0 { 56. } else { 41. };
            let hot = self.target(x, y, 354., h, *cmd);
            let pressed = self.down(*cmd);
            let c = if i == 0 {
                DARK
            } else if hot {
                GOLD
            } else {
                WHITE
            };
            rect(
                x,
                y,
                354.,
                h,
                if pressed {
                    0x99733f
                } else if i == 0 {
                    if hot { 0xfed390 } else { GOLD }
                } else if hot {
                    LIT
                } else {
                    DARK
                },
                if i == 0 { 255 } else { 183 },
            );
            let cy = y + h / 2. + if pressed { 1. } else { 0. };
            symbol(*glyph as i32, x + 27., cy, if i == 0 { 29. } else { 24. });
            display(
                x + 55.,
                cy - 1.,
                if i == 0 { 28 } else { 20 },
                c,
                &name.to_uppercase(),
            );
            if i == 0 {
                code(x + 279., cy, 14, DARK, "SPACE")
            } else {
                rect(x, y + h, 354., 1., LIGHT, 54);
                text(
                    x + 333.,
                    cy,
                    16,
                    if hot { GOLD } else { LIGHT },
                    2,
                    2,
                    if *glyph == 6 { "?" } else { "›" },
                );
                if hot {
                    rect(x, y, 3., h, GOLD, 255)
                }
            }
        }
        if !active && weapon(kit, 0).is_none() && weapon(&b.locker, 0).is_some() {
            self.button(
                448.,
                351.,
                214.,
                56.,
                "Equip reserve kit",
                Cmd::Quick,
                false,
            )
        }
        if let Some(i) = weapon(kit, 0) {
            icon(kit[i], x + 44., 716., 94., 40.)
        }
        label(
            x + 101.,
            716.,
            16,
            WHITE,
            weapon(kit, 0).map_or("Loan kit", |i| kit[i].name()),
        );
        right(x + 353., 716., 17, GOLD, &format!("{} cr", b.cash));
        rect(x, 743., 354., 1., LIGHT, 90);
        code(
            x,
            768.,
            14,
            LIGHT,
            &format!(
                "RAIDS {:02}   SURVIVED {:02}   KILLS {:02}",
                b.raids, b.wins, b.kills
            ),
        );
        code(482., 768., 14, WHITE, "[Q] QUIT");
        text(
            1360.,
            655.,
            15,
            GOLD,
            2,
            2,
            &format!("DISTRICT  {:02} / 13", b.zone + 1),
        );
        text(1360., 702., 51, WHITE, 2, 1, &z.name.to_uppercase());
        right(1248., 751., 16, WHITE, z.land);
        for i in 0..5 {
            rect(
                1265. + i as f32 * 20.,
                744.,
                15.,
                15.,
                if i < z.risk { GOLD } else { LIT },
                255,
            )
        }
    }
    fn draw(&mut self, b: &Profile, m: Option<&Map>, k: &Keys, files: Option<&Profiles>) {
        self.hover = None;
        self.cursor = k.cursor;
        let z = &ZONES[b.zone];
        unsafe { frame_begin(self.page == LIVE && !b.live.as_ref().unwrap().pack) }
        if [LIVE, PAUSE].contains(&self.page) || self.page == HELP && self.prior == PAUSE {
            render_raid(b, m.unwrap(), k);
            if self.page == LIVE {
                if let Some(r) = &b.live
                    && r.pack
                {
                    self.inventory(b, true);
                    if r.bleed || r.hurt > 0. {
                        wounds(r, 0.59)
                    }
                }
                return;
            }
        } else {
            pic(0, 0, 0, 0, v(0., 0.), 1., 1.);
            snow(self.t, false)
        }
        if self.page == PROFILES {
            self.profile_screen(files.unwrap());
            return;
        }
        if self.page == MENU {
            self.menu(b);
            return;
        }
        rect(
            0.,
            0.,
            1440.,
            810.,
            0x0e1316,
            if self.page >= PAUSE { 182 } else { 221 },
        );
        if (AREAS..=RECORD).contains(&self.page) {
            code(68., 37., 14, GOLD, "CF   /   NORTH LINE     +     SHELTER");
            title(65., 86., 56, &TABS[self.page as usize - 1].to_uppercase());
            right(1150., 68., 21, GOLD, &format!("{} cr", b.cash));
            self.button(
                1180.,
                45.,
                192.,
                42.,
                "Main menu    ESC",
                Cmd::Page(MENU),
                false,
            );
            rect(67., 130., 1305., 48., DARK, 212);
            for (i, name) in TABS.iter().enumerate() {
                let x = 67. + i as f32 * 192.;
                let index = i as i32 + 1;
                let selected = self.page == index;
                let hot = self.target(x, 130., 192., 48., Cmd::Page(index));
                if hot || selected {
                    rect(x, 130., 192., 48., LIT, if hot { 196 } else { 110 });
                    rect(x, 175., 192., 3., GOLD, 255)
                }
                symbol(index, x + 25., 154., 23.);
                display(
                    x + 48.,
                    153.,
                    19,
                    if selected || hot { GOLD } else { WHITE },
                    &name.to_uppercase(),
                );
            }
            text(
                1348.,
                154.,
                14,
                LIGHT,
                2,
                2,
                &format!("SUPPLY TIER  {:02}", b.tier()),
            );
            match self.page {
                AREAS => {
                    let start = self.list(0, "Insertion district", 13, 9);
                    for (i, u) in ZONES.iter().enumerate().skip(start).take(9) {
                        let y = 254. + (i - start) as f32 * 48.;
                        let hot = self.cursor.x > 67.
                            && self.cursor.x < 699.
                            && self.cursor.y > y
                            && self.cursor.y < y + 46.;
                        if hot {
                            self.hover = Some(Cmd::Zone(i))
                        }
                        let selected = i == b.zone;
                        rect(
                            67.,
                            y,
                            632.,
                            46.,
                            if hot || selected { LIT } else { PANEL },
                            240,
                        );
                        label(
                            86.,
                            y + 22.,
                            15,
                            if selected { GOLD } else { LIGHT },
                            &format!("{:02}", i + 1),
                        );
                        label(136., y + 22., 17, WHITE, u.name);
                        label(354., y + 22., 14, LIGHT, u.land);
                        for j in 0..5 {
                            rect(
                                595. + j as f32 * 17.,
                                y + 16.,
                                12.,
                                14.,
                                if j < u.risk { GOLD } else { DARK },
                                245,
                            )
                        }
                    }
                    pic(1, b.zone as i32, 0, z.skin, v(731., 203.), 0.89, 1.);
                    rect(731., 455., 641., 108., DARK, 155);
                    title(757., 500., 49, &z.name.to_uppercase());
                    label(
                        754.,
                        551.,
                        16,
                        GOLD,
                        &format!(
                            "{}   /   {}   /   THREAT {}",
                            z.land,
                            time_text(300. + 25. * z.rows.len() as f32),
                            z.risk
                        ),
                    );
                    label(754., 589., 16, WHITE, z.brief);
                    label(
                        754.,
                        622.,
                        14,
                        LIGHT,
                        "Two corner gates open per raid. Read the signs.",
                    );
                    label(754., 657., 15, GREEN, &z.ends.join(" / "));
                }
                GEAR => self.inventory(b, false),
                BENCH => self.bench(b),
                STORE => self.trader(b),
                _ => {
                    panel(67., 206., 632., 484.);
                    panel(732., 206., 640., 484.);
                    rect(732., 206., 640., 3., GOLD, 255);
                    title(97., 253., 34, "DISTRICT CLEARANCES");
                    for (i, u) in ZONES.iter().enumerate() {
                        let y = 303. + i as f32 * 29.;
                        if i % 2 == 0 {
                            rect(80., y - 14., 603., 28., PANEL, 168)
                        }
                        code(96., y, 15, GOLD, &format!("{:02}", i + 1));
                        label(142., y, 16, WHITE, u.name);
                        right(654., y, 16, WHITE, &format!("{} extracts", b.clears[i]))
                    }
                    title(756., 245., 40, "SERVICE RECORD");
                    let rate = 100. * b.wins as f32 / b.raids.max(1) as f32;
                    text(1312., 341., 66, WHITE, 2, 1, &format!("{rate:.0}%"));
                    text(1312., 392., 14, LIGHT, 2, 2, "SURVIVAL RATE");
                    rect(756., 460., 590., 1., LIGHT, 92);
                    for (i, s) in [
                        format!("{} / {} raids survived", b.wins, b.raids),
                        format!("{} kills   /   {} contracts", b.kills, b.rep),
                        format!("Personal best    {} cr", b.best),
                        format!("Trader tier {} of 5", b.tier()),
                    ]
                    .iter()
                    .enumerate()
                    {
                        label(756., 300. + i as f32 * 39., 18, WHITE, s)
                    }
                    label(756., 494., 15, GOLD, "ACTIVE CONTRACT");
                    label(756., 529., 17, WHITE, CONTRACTS[b.job()]);
                    self.button(
                        756.,
                        617.,
                        330.,
                        44.,
                        if self.confirm {
                            "Confirm reset of this profile"
                        } else {
                            "Reset this profile"
                        },
                        Cmd::Wipe,
                        false,
                    );
                    self.button(
                        1103.,
                        617.,
                        241.,
                        44.,
                        "Profiles",
                        Cmd::Profiles(ProfileCmd::Open),
                        false,
                    );
                }
            }
            label(
                67.,
                738.,
                17,
                GOLD,
                if self.note.is_empty() {
                    z.name
                } else {
                    &self.note
                },
            );
            label(
                67.,
                769.,
                14,
                LIGHT,
                "Death or timeout costs every item you carry. Your locker stays safe.",
            );
            if self.page == GEAR && weapon(&b.kit, 0).is_none() && weapon(&b.locker, 0).is_some() {
                self.button(
                    769.,
                    726.,
                    293.,
                    55.,
                    "Equip reserve kit",
                    Cmd::Quick,
                    false,
                )
            }
            self.button(1098., 726., 274., 55., "DEPLOY     SPACE", Cmd::Play, true)
        } else {
            panel(302., 93., 836., 624.);
            let accent = if self.page == LOST {
                RED
            } else if self.page == WON {
                GREEN
            } else {
                GOLD
            };
            rect(302., 93., 836., 3., accent, 255);
            for i in 0..4 {
                rect(1070. + i as f32 * 9., 112., 5., 14., accent, 195)
            }
            if self.page == PAUSE || self.page == WON || self.page == LOST {
                pic(1, b.zone as i32, 0, z.skin, v(778., 322.), 0.44, 0.9);
                rect(778., 322., 317., 179., DARK, 60);
                text(1075., 468., 26, WHITE, 2, 1, &z.name.to_uppercase());
            }
            match self.page {
                HELP => {
                    title(357., 156., 47, "FIELD MANUAL");
                    let rows = [
                        ("WASD / Arrows", "Move in screen directions"),
                        ("Shift / C", "Hold to sprint / move quietly"),
                        ("Mouse / Left click", "Aim / fire. Space also fires"),
                        ("Right click / F", "Hold to focus and steady your shot"),
                        ("R / V / B", "Reload or clear jam / swap ammo / fire mode"),
                        ("1 / 2 / 3", "First gun / second gun / throw frag"),
                        ("4 / 5 / 6", "Trauma kit / dressing / splint"),
                        ("E / Tab / X", "Search / pack / cancel action"),
                        ("G", "Hold for open gates and contract"),
                        ("M / − / +", "Mute / lower volume / raise volume"),
                        ("Esc / F11", "Pause / toggle fullscreen"),
                    ];
                    for (i, (a, t)) in rows.iter().enumerate() {
                        let y = 218. + i as f32 * 31.;
                        if i % 2 == 0 {
                            rect(340., y - 14., 757., 29., PANEL, 200)
                        }
                        code(357., y, 16, GOLD, a);
                        label(598., y, 16, WHITE, t)
                    }
                    label(
                        357.,
                        579.,
                        15,
                        GREEN,
                        "Find the named gate and stay inside for five seconds.",
                    );
                    label(
                        357.,
                        609.,
                        15,
                        LIGHT,
                        "A white arc means footsteps nearby. Searching leaves you exposed.",
                    );
                    self.button(357., 648., 255., 42., "Back    Esc", Cmd::Back, true);
                }
                PAUSE => {
                    title(355., 184., 57, "PAUSED");
                    right(1094., 181., 20, GOLD, &b.callsign);
                    label(
                        356.,
                        244.,
                        17,
                        LIGHT,
                        "Your raid is saved locally. Quitting preserves your position.",
                    );
                    for (i, (t, cmd)) in [
                        ("Resume     Esc", Cmd::Back),
                        ("Field manual     ?", Cmd::Page(HELP)),
                        ("Save and switch profile", Cmd::Profiles(ProfileCmd::Open)),
                        ("Save and quit", Cmd::Quit),
                        (
                            if self.confirm {
                                "Confirm gear loss"
                            } else {
                                "Forfeit raid"
                            },
                            Cmd::Forfeit,
                        ),
                    ]
                    .iter()
                    .enumerate()
                    {
                        self.button(355., 313. + i as f32 * 69., 360., 54., t, *cmd, i == 0)
                    }
                }
                _ => {
                    code(361., 187., 16, accent, "CF    /    AFTER ACTION REPORT");
                    text(
                        1071.,
                        186.,
                        15,
                        LIGHT,
                        2,
                        2,
                        &format!("FILE   {:05}", b.raids),
                    );
                    title(
                        359.,
                        274.,
                        70,
                        if self.page == WON {
                            "EXTRACTED"
                        } else if self.report.contains("Gates sealed") {
                            "LEFT BEHIND"
                        } else if self.report.contains("Forfeited") {
                            "RAID FORFEITED"
                        } else {
                            "KILLED IN ACTION"
                        },
                    );
                    for (i, s) in self.report.lines().enumerate() {
                        label(
                            362.,
                            356. + i as f32 * 58.,
                            16,
                            if i == 0 { WHITE } else { accent },
                            s,
                        )
                    }
                    label(
                        362.,
                        536.,
                        16,
                        LIGHT,
                        &format!(
                            "Trader tier {}   /   {} cr   /   {} successful raids",
                            b.tier(),
                            b.cash,
                            b.wins
                        ),
                    );
                    self.button(
                        362.,
                        592.,
                        369.,
                        57.,
                        "Return to shelter   SPACE",
                        Cmd::Page(MENU),
                        true,
                    );
                }
            }
        }
    }
    fn list(&mut self, side: usize, name: &str, n: usize, visible: usize) -> usize {
        let x = 67. + side as f32 * 672.;
        panel(x, 204., 632., 488.);
        let risk = name.starts_with("AT RISK");
        let safe = name.starts_with("SAFE");
        if risk || safe {
            symbol(if risk { 8 } else { 7 }, x + 27., 228., 24.)
        }
        display(
            x + if risk || safe { 50. } else { 15. },
            227.,
            20,
            if safe { GREEN } else { GOLD },
            &name.to_uppercase(),
        );
        self.max[side] = n.saturating_sub(visible);
        self.scroll[side] = self.scroll[side].min(self.max[side]);
        let start = self.scroll[side];
        if n > visible {
            right(
                x + 528.,
                228.,
                13,
                LIGHT,
                &format!("{}–{} / {}", start + 1, (start + visible).min(n), n),
            );
            for j in 0..2 {
                self.button(
                    x + 540. + j as f32 * 43.,
                    212.,
                    38.,
                    32.,
                    if j == 0 { "<" } else { ">" },
                    Cmd::Scroll(side, if j == 0 { -1 } else { 1 }),
                    false,
                )
            }
        }
        start
    }
    fn inventory(&mut self, b: &Profile, in_raid: bool) {
        let live = b.live.as_ref();
        let kit = live.map_or(&b.kit, |r| &r.kit);
        let other = live.map_or(Some(&b.locker), |r| r.loot.map(|j| &r.crates[j].inv));
        if in_raid {
            rect(0., 0., 1440., 810., DARK, 194);
            title(66., 107., 51, "FIELD PACK");
            label(
                68.,
                164.,
                16,
                RED,
                "LIVE RAID   /   You are exposed while searching",
            );
            self.button(1143., 87., 225., 47., "Close   TAB", Cmd::Close, false);
        }
        for (side, inv) in [Some(kit), other].into_iter().enumerate() {
            let Some(inv) = inv else {
                let r = live.unwrap();
                let z = &ZONES[b.zone];
                panel(739., 204., 632., 488.);
                title(762., 261., 43, z.name);
                label(766., 327., 16, GOLD, "ACTIVE GATES");
                label(
                    766.,
                    366.,
                    18,
                    WHITE,
                    &format!("{}   /   {}", z.ends[r.exits[0]], z.ends[r.exits[1]]),
                );
                label(766., 449., 16, GOLD, "CONTRACT");
                label(766., 488., 17, WHITE, CONTRACTS[b.job()]);
                label(
                    766.,
                    602.,
                    15,
                    LIGHT,
                    "Hold position for 5 seconds at an open gate.",
                );
                continue;
            };
            let x = 67. + side as f32 * 672.;
            let name = if side == 0 {
                format!(
                    "AT RISK     /     {} cr      ·      {:.1} / {} kg",
                    value(kit),
                    load(kit),
                    cap(kit)
                )
            } else if let Some(r) = live {
                r.crates[r.loot.unwrap()].kind.clone()
            } else {
                format!("SAFE LOCKER     /     {} cr", value(inv))
            };
            let start = self.list(side, &name, inv.len(), 7);
            for (i, &a) in inv.iter().enumerate().skip(start).take(7) {
                let y = 254. + (i - start) as f32 * 54.;
                let hot = self.cursor.x >= x
                    && self.cursor.x < x + 632.
                    && self.cursor.y >= y
                    && self.cursor.y < y + 53.;
                rect(
                    x,
                    y,
                    632.,
                    53.,
                    if hot {
                        LIT
                    } else if i % 2 == 1 {
                        0x1b2224
                    } else {
                        PANEL
                    },
                    239,
                );
                rect(x + 4., y + 2., 97., 49., 0x0b1011, 160);
                rect(
                    x + 3.,
                    y + 4.,
                    2.,
                    45.,
                    if side == 0 { GOLD } else { GREEN },
                    if hot { 255 } else { 124 },
                );
                icon(a, x + 53., y + 26., 96., 47.);
                let equipped = side == 0 && live.is_some_and(|r| r.hand() == i);
                label(
                    x + 112.,
                    y + 14.,
                    16,
                    if equipped { GREEN } else { WHITE },
                    &if a.n > 1 {
                        format!("{} ×{}", a.name(), a.n)
                    } else {
                        a.name().into()
                    },
                );
                label(x + 112., y + 36., 14, LIGHT, &description(a));
                if a.id < 10 && a.mods != 0 {
                    code(
                        x + 288.,
                        y + 14.,
                        13,
                        GOLD,
                        &format!("+{} MOD", a.mods.count_ones()),
                    )
                }
                if side == 0 {
                    if in_raid {
                        if a.id < 10 && !equipped {
                            self.button(x + 414., y + 9., 101., 34., "Equip", Cmd::Equip(i), false)
                        }
                        self.button(x + 523., y + 9., 94., 34., "Drop", Cmd::Drop(i), false)
                    } else {
                        if a.id < 10 {
                            self.button(x + 369., y + 9., 59., 34., "Mod", Cmd::Edit(i), false)
                        }
                        if fix_cost(a) > 0 {
                            self.button(
                                x + 433.,
                                y + 9.,
                                99.,
                                34.,
                                &format!("Fix {}", fix_cost(a)),
                                Cmd::Fix(i),
                                false,
                            )
                        }
                        self.button(x + 537., y + 9., 84., 34., "Store", Cmd::Store(i), false)
                    }
                } else if in_raid {
                    right(x + 492., y + 26., 14, GOLD, &format!("{} cr", a.val()));
                    self.button(x + 514., y + 9., 103., 34., "Take", Cmd::Take(i), false)
                } else {
                    if a.id < 41 {
                        self.button(x + 392., y + 9., 90., 34., "Pack", Cmd::Pack(i), false)
                    }
                    self.button(
                        x + 490.,
                        y + 9.,
                        131.,
                        34.,
                        &format!("Sell {}", a.val()),
                        Cmd::Sell(i),
                        false,
                    )
                }
            }
            if side == 1 {
                if in_raid {
                    self.button(x + 15., 642., 220., 39., "Take all    T", Cmd::All, true)
                } else {
                    self.button(
                        x + 15.,
                        642.,
                        333.,
                        39.,
                        &format!("Sell trade goods    {} cr", goods(inv)),
                        Cmd::Cash,
                        false,
                    )
                }
            } else if !in_raid {
                self.button(x + 15., 642., 143., 39., "Store all", Cmd::Empty, false);
                label(
                    x + 176.,
                    661.,
                    13,
                    LIGHT,
                    if weapon(kit, 0).is_none() {
                        "A loan pistol is issued for this raid."
                    } else {
                        "First two guns ready. Best rig worn."
                    },
                );
            }
        }
        if in_raid {
            label(68., 746., 16, GOLD, &self.note)
        }
    }
    fn bench(&mut self, b: &Profile) {
        let guns: Vec<_> = b.kit.iter().filter(|a| a.id < 10).collect();
        if guns.is_empty() {
            title(68., 322., 37, "PACK A WEAPON FROM THE LOCKER");
            return;
        }
        self.work = self.work.min(guns.len() - 1);
        let a = *guns[self.work];
        let g = a.spec();
        let parts: Vec<_> = (20..32).filter(|&id| a.fits(id)).collect();
        let start = self.list(1, "Compatible parts", parts.len(), 8);
        let hovered = (self.cursor.x >= 740.
            && self.cursor.x < 1370.
            && self.cursor.y >= 254.
            && self.cursor.y < 686.)
            .then(|| {
                parts
                    .get(start + ((self.cursor.y - 254.) / 54.) as usize)
                    .copied()
            })
            .flatten();
        let mut preview = a;
        if let Some(id) = hovered {
            preview.mods &= !(1 << ((id ^ 1) - 20));
            preview.mods ^= 1 << (id - 20);
        }
        let spec = preview.spec();
        panel(67., 205., 634., 486.);
        rect(79., 289., 606., 196., 0x212b2e, 221);
        code(
            93.,
            473.,
            13,
            if hovered.is_some() { GOLD } else { LIGHT },
            &hovered.map_or_else(
                || {
                    format!(
                        "{}   /   {} FITTED     HOVER TO COMPARE",
                        ITEMS[g.ammo].name,
                        a.mods.count_ones()
                    )
                },
                |id| {
                    format!(
                        "PREVIEW   /   {} {}",
                        if a.has(id) { "REMOVE" } else { "FIT" },
                        ITEMS[id].name.to_uppercase()
                    )
                },
            ),
        );

        title(89., 251., 42, a.name());
        self.button(
            500.,
            224.,
            178.,
            39.,
            "Next weapon",
            Cmd::Edit(usize::MAX),
            false,
        );
        for j in 0..17 {
            rect(76. + j as f32 * 38., 294., 1., 195., LIGHT, 22)
        }
        for j in 0..6 {
            rect(76., 294. + j as f32 * 38., 609., 1., LIGHT, 22)
        }
        pic(30, a.id as i32, preview.mods, 0, v(383., 377.), 0.83, 1.);
        let differences = [
            0.,
            0.,
            0.,
            (spec.size - g.size) as f32,
            spec.reload - g.reload,
            spec.kick - g.kick,
            spec.range - g.range,
            spec.sound - g.sound,
            1000. * (spec.aim - g.aim),
        ];
        let stats = [
            ("DAMAGE", format!("{:0.0} ×{}", g.damage, g.pellets)),
            ("PEN", format!("{:0.0}", g.pen)),
            ("RPM", format!("{:0.0}", g.rpm)),
            ("CAPACITY", g.size.to_string()),
            ("RELOAD", format!("{:0.2}s", g.reload)),
            ("KICK", format!("{:0.1}", g.kick)),
            ("REACH", format!("{:0.1}", g.range)),
            ("REPORT", format!("{:0.1}", g.sound)),
            ("FOCUS", format!("{:0.0}ms", g.aim * 1000.)),
        ];
        for (i, (name, val)) in stats.iter().enumerate() {
            let x = 90. + (i % 3) as f32 * 208.;
            let y = 514. + (i / 3) as f32 * 58.;
            label(x, y, 13, LIGHT, name);
            title(x, y + 26., 25, val);
            let delta = differences[i];
            if delta.abs() > 0.001 {
                let better = (delta < 0.) == matches!(i, 4 | 5 | 7 | 8);
                code(
                    x + 82.,
                    y + 26.,
                    15,
                    if better { GREEN } else { RED },
                    &if i == 4 {
                        format!("{delta:+.2}s")
                    } else if i == 3 || i == 8 {
                        format!("{delta:+.0}")
                    } else {
                        format!("{delta:+.1}")
                    },
                );
            }
        }

        for (j, &id) in parts.iter().skip(start).take(8).enumerate() {
            let y = 254. + j as f32 * 54.;
            let d = &ITEMS[id];
            rect(
                740.,
                y,
                630.,
                53.,
                if hovered == Some(id) { LIT } else { PANEL },
                236,
            );
            icon(it(id, 1), 780., y + 26., 55., 46.);
            if a.has(id) {
                rect(740., y, 3., 53., GOLD, 255)
            }
            label(823., y + 14., 16, WHITE, d.name);
            label(823., y + 35., 14, LIGHT, d.desc);
            let owned = count(&b.locker, id) + count(&b.kit, id) > 0;
            let t = if a.has(id) {
                "Remove".to_string()
            } else if owned {
                "Fit".to_string()
            } else if d.tier > b.tier() {
                format!("Tier {}", d.tier)
            } else {
                format!("Fit · {} cr", d.cost)
            };
            self.button(1188., y + 8., 168., 36., &t, Cmd::Fit(id), a.has(id))
        }
    }
    fn trader(&mut self, b: &Profile) {
        let offers = [0..10, 10..20, 32..36, 36..41, 20..32][self.shop].clone();
        let mut ids = offers.collect::<Vec<_>>();
        ids.sort_by_key(|&i| ITEMS[i].tier);
        let start = self.list(0, "Quartermaster", ids.len(), 8);
        for (j, &i) in ids.iter().skip(start).take(8).enumerate() {
            let y = 254. + j as f32 * 54.;
            let d = &ITEMS[i];
            let a = it(i, d.batch);
            rect(67., y, 632., 53., PANEL, 246);
            rect(71., y + 2., 108., 49., DARK, 203);
            icon(a, 125., y + 27., 106., 48.);
            label(
                189.,
                y + 15.,
                16,
                WHITE,
                &if d.batch > 1 {
                    format!("{} ×{}", a.name(), d.batch)
                } else {
                    a.name().to_string()
                },
            );
            label(
                189.,
                y + 37.,
                13,
                LIGHT,
                &if i < 10 {
                    format!(
                        "{} · {} · {} RPM",
                        d.desc, ITEMS[GUNS[i].ammo].name, GUNS[i].rpm
                    )
                } else {
                    d.desc.to_string()
                },
            );
            self.button(
                539.,
                y + 9.,
                145.,
                35.,
                &if b.tier() < d.tier {
                    format!("Tier {}", d.tier)
                } else {
                    format!("{} cr", a.cost())
                },
                Cmd::Buy(i),
                false,
            );
        }
        for (i, name) in ["Guns", "Ammo", "Gear", "Supplies", "Parts"]
            .iter()
            .enumerate()
        {
            self.button(
                742. + i as f32 * 126.,
                205.,
                121.,
                41.,
                name,
                Cmd::Shop(i),
                i == self.shop,
            )
        }
        panel(741., 266., 630., 420.);
        title(765., 314., 41, &format!("SUPPLY TIER {} / 5", b.tier()));
        let standing = (b.wins + b.rep * 2).min(12);
        for i in 0..12 {
            rect(
                766. + i as f32 * 48.,
                345.,
                if i % 3 == 2 { 38. } else { 45. },
                5.,
                if i < standing { GOLD } else { LIT },
                244,
            )
        }
        text(
            1340.,
            316.,
            15,
            LIGHT,
            2,
            2,
            &format!("STANDING   {standing:02}/12"),
        );
        rect(762., 459., 585., 1., LIGHT, 96);
        label(
            765.,
            388.,
            16,
            GOLD,
            &format!("CONTRACT   /   +{} cr", b.pay()),
        );
        label(765., 426., 19, WHITE, CONTRACTS[b.job()]);
        for (i, t) in [
            "Extract for 1 standing. Contracts add 2 more.",
            "Every 3 standing unlocks another supply tier.",
            "",
            "Purchases go straight into your kit when they fit.",
            "Parts and spare weapons go to your locker.",
            "Guns include one magazine. Buy reserve ammo here.",
        ]
        .iter()
        .enumerate()
        {
            label(765., 490. + i as f32 * 30., 15, LIGHT, t)
        }
    }
}

include!("profile_ui.rs");
