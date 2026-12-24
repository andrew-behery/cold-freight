impl UI {
    fn profile_screen(&mut self, files: &Profiles) {
        use ProfileCmd::*;
        let command = Cmd::Profiles;
        let back = if files.active.is_some() {
            "Back    Esc"
        } else {
            "Quit    Esc"
        };
        if matches!(files.dialog, Dialog::Create | Dialog::Rename) {
            // First launch shares the title artwork with the shelter.
            let new = files.dialog == Dialog::Create;
            let first = files.slots.is_empty();
            pic(33, 0, 0, 0, v(74., 72.), 0.48, 1.);
            code(76., 49., 14, GOLD, "CF   /   NORTH LINE    +    PERSONNEL");
            panel(70., 325., 618., 405.);
            rect(70., 325., 618., 3., GOLD, 255);
            title(
                103.,
                385.,
                45,
                if new {
                    "CREATE PROFILE"
                } else {
                    "RENAME PROFILE"
                },
            );
            label(
                105.,
                430.,
                17,
                LIGHT,
                if new {
                    "Each operator has a separate locker, career and active raid."
                } else {
                    "Change the callsign. Your equipment and progress stay with you."
                },
            );
            code(105., 478., 14, GOLD, "OPERATOR CALLSIGN");
            text(
                651.,
                478.,
                14,
                LIGHT,
                2,
                2,
                &format!("{:02} / {MAX_NAME}", files.draft.len()),
            );
            rect(104., 500., 550., 60., 0x0c1214, 248);
            rect(104., 558., 550., 2., GOLD, 228);
            if files.draft.is_empty() {
                label(128., 529., 20, 0x849193, "Type your callsign");
            } else {
                code(125., 529., 25, WHITE, &files.draft)
            }
            if self.t.fract() < 0.62 {
                rect(
                    117. + files.draft.len() as f32 * 15.
                        + if files.draft.is_empty() { 0. } else { 12. },
                    516.,
                    2.,
                    26.,
                    GOLD,
                    220,
                );
            }
            if self.note.is_empty() {
                label(
                    105.,
                    589.,
                    15,
                    LIGHT,
                    "A–Z   /   0–9   /   spaces, dashes and underscores",
                );
            } else {
                label(
                    105.,
                    589.,
                    15,
                    if self.note == "Profile deleted" {
                        GREEN
                    } else {
                        RED
                    },
                    &self.note,
                );
            }
            self.button(
                104.,
                641.,
                332.,
                54.,
                if new {
                    "CREATE PROFILE     ENTER"
                } else {
                    "SAVE NAME     ENTER"
                },
                command(Submit),
                true,
            );
            self.button(
                454.,
                641.,
                200.,
                54.,
                if first {
                    "Quit    Esc"
                } else {
                    "Cancel    Esc"
                },
                command(Back),
                false,
            );
            return;
        }
        rect(0., 0., 1440., 810., 0x0e1417, 214);
        if files.dialog == Dialog::Delete {
            let slot = files.current().unwrap();
            panel(365., 178., 710., 454.);
            rect(365., 178., 710., 4., RED, 255);
            code(405., 226., 15, RED, "PERSONNEL   /   PERMANENT REMOVAL");
            title(404., 285., 46, "DELETE THIS PROFILE?");
            rect(404., 331., 632., 76., DARK, 247);
            symbol(5, 438., 367., 31.);
            label(471., 368., 22, WHITE, &slot.name);
            if files.active == Some(slot.id) {
                right(1010., 368., 16, GOLD, "ACTIVE")
            }
            label(
                405.,
                450.,
                18,
                WHITE,
                "Its locker, credits, progress and any saved raid will be erased.",
            );
            label(
                405.,
                488.,
                17,
                RED,
                if self.note.is_empty() {
                    "This cannot be undone. Other profiles will stay intact."
                } else {
                    &self.note
                },
            );
            self.button(405., 542., 253., 54., "Cancel    Esc", command(Back), true);
            self.button(
                678.,
                542.,
                356.,
                54.,
                "Delete permanently",
                command(Erase),
                false,
            );
            return;
        }
        code(68., 37., 14, GOLD, "CF   /   NORTH LINE    +    PERSONNEL");
        title(66., 89., 56, "PROFILES");
        self.button(
            891.,
            46.,
            270.,
            50.,
            "NEW PROFILE     [N]",
            command(New),
            true,
        );
        self.button(1181., 46., 190., 50., back, command(Back), false);
        panel(68., 146., 636., 582.);
        let first = files.selected / PAGE_SIZE * PAGE_SIZE;
        let last = (first + PAGE_SIZE).min(files.slots.len());
        code(92., 183., 15, LIGHT, "SAVED OPERATORS");
        text(
            673.,
            183.,
            14,
            LIGHT,
            2,
            2,
            &format!(
                "{:02} – {:02}  /  {:02}",
                first + 1,
                last,
                files.slots.len()
            ),
        );
        for (i, s) in files.slots.iter().enumerate().take(last).skip(first) {
            let y = 214. + (i - first) as f32 * 86.;
            let selected = files.selected == i;
            let active = files.active == Some(s.id);
            let hot = self.target(85., y, 602., 81., command(Pick(i)));
            rect(
                85.,
                y,
                602.,
                81.,
                if selected {
                    0x46463a
                } else if hot {
                    LIT
                } else {
                    DARK
                },
                230,
            );
            if selected || hot {
                rect(85., y, 4., 81., if selected { GOLD } else { WHITE }, 255)
            }
            let c = if selected { GOLD } else { LIGHT };
            code(106., y + 40., 17, c, &format!("{:02}", i + 1));
            rect(151., y + 15., 1., 51., LIGHT, 62);
            label(174., y + 25., 20, WHITE, &s.name);
            if let Some(stats) = &s.stats {
                let (state, status) = if stats.raid.is_some() {
                    ("IN RAID", GOLD)
                } else {
                    ("SHELTER", LIGHT)
                };
                label(
                    174.,
                    y + 57.,
                    15,
                    LIGHT,
                    &format!(
                        "{}    /    {} raids    /    Tier {}",
                        ZONES[stats.zone].name, stats.raids, stats.tier
                    ),
                );
                text(664., y + 57., 14, status, 2, 2, state);
            } else {
                label(174., y + 57., 15, RED, "Unreadable save");
            }
            if active {
                rect(578., y + 13., 88., 24., 0x20372e, 255);
                code(594., y + 25., 13, GREEN, "ACTIVE");
            }
        }
        code(100., 691., 14, LIGHT, "SCROLL   /   ARROW KEYS");
        if first > 0 {
            self.button(
                471.,
                668.,
                97.,
                40.,
                "Prev",
                command(Move(-(PAGE_SIZE as i32))),
                false,
            )
        }
        if last < files.slots.len() {
            self.button(
                579.,
                668.,
                97.,
                40.,
                "Next",
                command(Move(PAGE_SIZE as i32)),
                false,
            )
        }
        panel(735., 146., 636., 582.);
        if let Some(slot) = files.current() {
            if let Some(s) = &slot.stats {
                let z = &ZONES[s.zone];
                pic(1, s.zone as i32, 0, z.skin, v(735., 146.), 0.88, 0.96);
                rect(735., 355., 636., 145., DARK, 204);
                label(763., 393., 27, WHITE, &slot.name);
                let state = match s.raid {
                    Some((hp, left)) => format!(
                        "RAID SAVED    /    {} HP    /    {}",
                        hp.ceil() as i32,
                        time_text(left)
                    ),
                    None => format!("IN SHELTER    /    TIER {:02}", s.tier),
                };
                code(
                    764.,
                    440.,
                    15,
                    if s.raid.is_some() { GOLD } else { GREEN },
                    &state,
                );
                right(1343., 440., 17, WHITE, z.name);
                for (j, (name, n)) in [
                    ("RAIDS", s.raids),
                    ("SURVIVED", s.wins),
                    ("KILLS", s.kills),
                    ("CREDITS", s.cash),
                ]
                .iter()
                .enumerate()
                {
                    let x = 764. + j as f32 * 145.;
                    code(x, 511., 14, LIGHT, name);
                    display(x, 550., 30, WHITE, &n.to_string());
                }
                self.button(
                    763.,
                    603.,
                    580.,
                    51.,
                    if files.active == Some(slot.id) {
                        "RETURN TO ACTIVE PROFILE"
                    } else {
                        "LOAD PROFILE     ENTER"
                    },
                    command(Load),
                    true,
                );
                self.button(
                    763.,
                    669.,
                    279.,
                    39.,
                    "Rename    F2",
                    command(Rename),
                    false,
                );
            } else {
                title(766., 209., 39, "SAVE UNAVAILABLE");
                label(
                    768.,
                    267.,
                    17,
                    WHITE,
                    "This profile could not be read. Its file was left untouched.",
                );
                label(
                    768.,
                    303.,
                    17,
                    LIGHT,
                    "Choose another profile or create a new one.",
                );
                let file = files.path(slot.id);
                code(
                    768.,
                    360.,
                    16,
                    GOLD,
                    &file.file_name().unwrap().to_string_lossy(),
                );
            }
            self.button(
                1062.,
                669.,
                281.,
                39.,
                "Delete profile",
                command(Delete),
                false,
            )
        }
        if self.note.is_empty() {
            label(
                69.,
                766.,
                16,
                LIGHT,
                "Profiles are saved on this machine. Switching operators keeps your current raid on hold.",
            );
        } else {
            label(
                69.,
                766.,
                16,
                if matches!(self.note.as_str(), "Callsign updated" | "Profile deleted") {
                    GREEN
                } else {
                    RED
                },
                &self.note,
            );
        }
    }
}
