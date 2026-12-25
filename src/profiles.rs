// Profiles are self-contained saves. Slot zero is the original career.json,
// left in place so upgrading needs no migration or second copy. Filenames
// are numeric IDs only. A callsign is never used to build a filesystem path.
use std::io::{self, Write};
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

// Saves belong to the person playing, even when the game folder is read-only.
fn profile_root() -> io::Result<PathBuf> {
    #[cfg(not(target_os = "emscripten"))]
    let absolute = |key: &str| {
        std::env::var_os(key)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    #[cfg(windows)]
    let root = absolute("LOCALAPPDATA")
        .or_else(|| absolute("USERPROFILE").map(|p| p.join("AppData").join("Local")))
        .map(|p| p.join("Cold Freight"));
    #[cfg(all(not(windows), not(target_os = "emscripten")))]
    let root = absolute("XDG_DATA_HOME")
        .or_else(|| absolute("HOME").map(|p| p.join(".local/share")))
        .map(|p| p.join("cold-freight"));
    #[cfg(target_os = "emscripten")]
    let root = Some(PathBuf::from("/freight"));
    root.ok_or_else(|| io::Error::other("Could not locate your local application data folder."))
}

#[cfg(not(target_os = "emscripten"))]
fn lock_profiles(root: &Path) -> io::Result<fs::File> {
    fs::create_dir_all(root)?;
    let mut options = fs::OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    options.mode(0o600);
    let lock = options.open(root.join("profile.lock"))?;
    lock.try_lock().map_err(|error| match error {
        fs::TryLockError::WouldBlock => io::Error::other("Cold Freight is already running."),
        fs::TryLockError::Error(e) => e,
    })?;
    Ok(lock)
}

const MAX_NAME: usize = 16;
const PAGE_SIZE: usize = 5;
fn seed_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
}

fn original_name() -> String {
    "Operator 01".into()
}

fn name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '-')
}
fn valid_name(s: &str) -> bool {
    s.len() <= MAX_NAME && s.chars().all(name_char) && s.chars().any(|c| c.is_ascii_alphanumeric())
}

// Commit a complete JSON document or keep the previous one. create_new also
// prevents following a leftover temporary file or symlink after an interruption.
fn write_local(path: &Path, data: &[u8], new: bool) -> io::Result<()> {
    let temp = path.with_extension(format!("{}.tmp", seed_now()));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600);
    let mut f = options.open(&temp)?;
    let result = (|| {
        f.write_all(data)?;
        // File replacement is atomic. Avoid synchronous disk flushes in
        // the 120 Hz loop for periodic raid snapshots.
        #[cfg(not(target_os = "emscripten"))]
        if new {
            f.sync_data()?;
        }
        // Release the Windows file handle before publishing or replacing it.
        drop(f);
        #[cfg(target_os = "emscripten")]
        {
            // MEMFS does not implement hard links. This filesystem has
            // just one writer and no interleaving within a browser frame.
            if new && path.try_exists()? {
                return Err(io::ErrorKind::AlreadyExists.into());
            }
            fs::rename(&temp, path)?;
            browser::persist();
            Ok(())
        }
        #[cfg(not(target_os = "emscripten"))]
        if new {
            // Atomic create without clobbering an existing save.
            fs::hard_link(&temp, path)
        } else {
            fs::rename(&temp, path)
        }
    })();
    if new || result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
fn write_profile(path: &Path, career: &Profile, new: bool) -> io::Result<()> {
    write_local(path, &serde_json::to_vec(career)?, new)
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Dialog {
    #[default]
    Browse,
    Create,
    Rename,
    Delete,
}
#[derive(Clone, Copy, PartialEq)]
enum ProfileCmd {
    Open,
    Back,
    Pick(usize),
    Move(i32),
    Load,
    New,
    Rename,
    Delete,
    Submit,
    Erase,
}
struct Slot {
    id: u64,
    name: String,
    stats: Option<SlotStats>,
}
struct SlotStats {
    zone: usize,
    tier: i32,
    cash: i32,
    raids: i32,
    wins: i32,
    kills: i32,
    raid: Option<(f32, f32)>,
}
struct Profiles {
    root: PathBuf,
    active: Option<u64>,
    slots: Vec<Slot>,
    selected: usize,
    dialog: Dialog,
    draft: String,
}
impl Profiles {
    fn open(root: PathBuf) -> io::Result<(Self, Option<Profile>)> {
        let sub = root.join("profiles");
        fs::create_dir_all(&sub)?;
        if !sub.symlink_metadata()?.is_dir() {
            return Err(io::Error::other(
                "Profile directory must be a local directory",
            ));
        }
        let mut files = Self {
            root,
            active: None,
            slots: vec![],
            selected: 0,
            dialog: Dialog::Browse,
            draft: String::new(),
        };
        let remembered = fs::read_to_string(files.root.join("active"))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok());
        files.refresh(remembered)?;
        let mut current = None;
        if let Some(slot) = files.slots.get(files.selected) {
            if slot.stats.is_some() {
                current = Some(files.read(slot.id)?);
                files.active = Some(slot.id);
            }
        } else {
            files.dialog = Dialog::Create;
        }
        Ok((files, current))
    }
    fn path(&self, id: u64) -> PathBuf {
        if id == 0 {
            self.root.join("career.json")
        } else {
            self.root.join("profiles").join(format!("{id}.json"))
        }
    }
    fn read(&self, id: u64) -> io::Result<Profile> {
        let file = self.path(id);
        if !file.symlink_metadata()?.is_file() {
            return Err(io::Error::other("Unexpected save file type"));
        }
        let b: Profile = serde_json::from_slice(&fs::read(file)?)?;
        // Avoid indexing into content tables when a save is damaged.
        let bag_ok = |bag: &Bag| bag.iter().all(|a| a.id < ITEMS.len());
        if b.zone >= ZONES.len()
            || !valid_name(&b.callsign)
            || !bag_ok(&b.kit)
            || !bag_ok(&b.locker)
            || b.live.as_ref().is_some_and(|r| {
                !bag_ok(&r.kit)
                    || weapon(&r.kit, 0).is_none()
                    || r.weather >= WEATHER.len()
                    || r.entry >= 4
                    || r.exits.iter().any(|&x| x >= 4)
                    || r.loot.is_some_and(|i| i >= r.crates.len())
                    || r.foes.iter().any(|a| {
                        a.role >= ROLES.len() || a.g.id >= GUNS.len() || a.rig.id >= ITEMS.len()
                    })
                    || r.crates.iter().any(|c| {
                        !bag_ok(&c.inv)
                            || c.fallen
                                .is_some_and(|f| f.role >= ROLES.len() || f.gun.id >= GUNS.len())
                    })
            })
        {
            return Err(io::Error::other("Invalid profile data"));
        }
        Ok(b)
    }
    fn refresh(&mut self, prefer: Option<u64>) -> io::Result<()> {
        let mut ids = vec![];
        if self.path(0).try_exists()? {
            ids.push(0)
        }
        for entry in fs::read_dir(self.root.join("profiles"))? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            let file = entry.file_name();
            if let Some(id) = file
                .to_str()
                .and_then(|s| s.strip_suffix(".json"))
                .and_then(|s| s.parse::<u64>().ok())
                && id != 0
                && file == std::ffi::OsStr::new(&format!("{id}.json"))
            {
                ids.push(id);
            }
        }
        ids.sort_unstable();
        let mut slots = Vec::with_capacity(ids.len());
        for id in ids {
            let (name, stats) = match self.read(id) {
                Ok(b) => {
                    let stats = SlotStats {
                        zone: b.zone,
                        tier: b.tier(),
                        cash: b.cash,
                        raids: b.raids,
                        wins: b.wins,
                        kills: b.kills,
                        raid: b.live.as_ref().map(|r| (r.hp, (r.limit - r.time).max(0.))),
                    };
                    (b.callsign, Some(stats))
                }
                Err(_) => (
                    if id == 0 {
                        original_name()
                    } else {
                        format!("Save {id}")
                    },
                    None,
                ),
            };
            slots.push(Slot { id, name, stats });
        }
        self.slots = slots;
        self.selected = self
            .slots
            .iter()
            .position(|s| Some(s.id) == prefer)
            .unwrap_or(0);
        Ok(())
    }
    fn current(&self) -> Option<&Slot> {
        self.slots.get(self.selected)
    }
    fn activate(&mut self, id: u64) -> io::Result<()> {
        write_local(&self.root.join("active"), id.to_string().as_bytes(), false)?;
        self.active = Some(id);
        Ok(())
    }
    fn save(&self, career: &Profile) -> io::Result<()> {
        if let Some(id) = self.active {
            write_profile(&self.path(id), career, false)?;
        }
        Ok(())
    }
    fn check_name(&self, except: Option<u64>) -> Result<String, &'static str> {
        let name = self.draft.trim();
        if !valid_name(name) {
            return Err("Enter a callsign with at least one letter or number.");
        }
        if self
            .slots
            .iter()
            .any(|s| Some(s.id) != except && s.name.eq_ignore_ascii_case(name))
        {
            return Err("That callsign is already in use.");
        }
        Ok(name.to_owned())
    }
    fn create(&mut self) -> Result<Profile, &'static str> {
        let name = self.check_name(None)?;
        let id = self.slots.last().map_or(1, |s| s.id.saturating_add(1));
        let mut b = Profile::fresh(seed_now());
        b.callsign = name;
        write_profile(&self.path(id), &b, true)
            .map_err(|_| "Could not create a save. Check the data folder.")?;
        if self.activate(id).is_err() {
            let _ = self.refresh(self.active);
            return Err("Profile saved. Could not select it. Check folder permissions.");
        }
        Ok(b)
    }
    fn rename(&mut self) -> Result<(u64, String), &'static str> {
        let id = self.current().ok_or("Select a profile.")?.id;
        let name = self.check_name(Some(id))?;
        let mut b = self
            .read(id)
            .map_err(|_| "Cannot read that save. It was left untouched.")?;
        b.callsign = name.clone();
        write_profile(&self.path(id), &b, false).map_err(|_| "Could not save the new name.")?;
        self.slots[self.selected].name = name.clone();
        Ok((id, name))
    }
    fn load(&mut self) -> Result<Profile, &'static str> {
        let id = self.current().ok_or("Select a profile.")?.id;
        let profile = self
            .read(id)
            .map_err(|_| "Cannot read that save. It was left untouched.")?;
        self.activate(id)
            .map_err(|_| "Could not switch profiles. Check folder permissions.")?;
        Ok(profile)
    }
    fn delete(&mut self) -> Result<bool, &'static str> {
        if self.dialog != Dialog::Delete {
            return Err("Confirm deletion first.");
        }
        let id = self.current().ok_or("Select a profile.")?.id;
        if self.active == Some(id) {
            // Clear the marker before removal. On failure no save is lost.
            match fs::remove_file(self.root.join("active")) {
                Ok(()) => (),
                Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                Err(_) => return Err("Could not clear the active profile. No save was deleted."),
            }
        }
        fs::remove_file(self.path(id))
            .map_err(|_| "Could not delete that save. Check folder permissions.")?;
        #[cfg(target_os = "emscripten")]
        browser::persist();
        let was_active = self.active == Some(id);
        if was_active {
            self.active = None;
        }
        self.slots.remove(self.selected);
        self.selected = self.selected.min(self.slots.len().saturating_sub(1));
        self.dialog = if self.slots.is_empty() {
            Dialog::Create
        } else {
            Dialog::Browse
        };
        self.draft.clear();
        Ok(was_active)
    }
}

impl Game {
    fn typing(&self) -> bool {
        self.ui.page == PROFILES
            && self
                .profiles
                .as_ref()
                .is_some_and(|f| matches!(f.dialog, Dialog::Create | Dialog::Rename))
    }
    fn profile_action(&mut self, cmd: ProfileCmd) -> Result<(), &'static str> {
        use ProfileCmd::*;
        if cmd == Open {
            if !matches!(self.ui.page, MENU | PAUSE | RECORD) {
                return Ok(());
            }
            if self.dirty || self.save_error || self.ui.page == PAUSE {
                self.save();
                if self.save_error {
                    return Err("Could not save this profile. Switching is disabled.");
                }
            }
            let files = self.profiles.as_mut().ok_or("No profiles directory.")?;
            files
                .refresh(files.active)
                .map_err(|_| "Could not open the profiles folder.")?;
            files.dialog = Dialog::Browse;
            files.draft.clear();
            self.ui.prior = self.ui.page;
            self.ui.goto(PROFILES);
            self.k.held.fill(false);
            self.k.pressed.fill(false);
            self.audio_notice = 0.;
            return Ok(());
        }
        if self.ui.page != PROFILES {
            return Ok(());
        }
        let f = self.profiles.as_mut().ok_or("No profiles directory.")?;
        let mut next = None;
        match (f.dialog, cmd) {
            (_, Back) => {
                if f.dialog != Dialog::Browse && !f.slots.is_empty() {
                    f.dialog = Dialog::Browse;
                    f.draft.clear();
                } else if f.active.is_none() {
                    self.quit = true;
                } else {
                    self.ui.goto(self.ui.prior);
                }
            }
            (Dialog::Browse, Pick(i)) if i < f.slots.len() => f.selected = i,
            (Dialog::Browse, Move(delta)) => {
                f.selected = f
                    .selected
                    .saturating_add_signed(delta as isize)
                    .min(f.slots.len().saturating_sub(1));
            }
            (Dialog::Browse, Load) => {
                if f.active.is_some() && f.current().is_some_and(|s| f.active == Some(s.id)) {
                    self.ui.goto(self.ui.prior);
                } else {
                    next = Some(f.load()?);
                }
            }
            (Dialog::Browse, New) => {
                f.dialog = Dialog::Create;
                f.draft.clear();
            }
            (Dialog::Browse, Rename) => {
                let s = f.current().ok_or("Select a profile.")?;
                if s.stats.is_none() {
                    return Err("Cannot rename an unreadable save.");
                }
                f.draft = s.name.clone();
                f.dialog = Dialog::Rename;
            }
            (Dialog::Browse, Delete) if f.current().is_some() => f.dialog = Dialog::Delete,
            (Dialog::Delete, Erase) => {
                if f.delete()? {
                    // Discard everything belonging to the erased operator.
                    // Even the final save on exit must not recreate the file.
                    self.m = None;
                    self.b = Profile::fresh(seed_now());
                    self.dirty = false;
                    self.save_error = false;
                    self.ui.prior = MENU;
                    self.ui.report.clear();
                }
                self.ui.note = "Profile deleted".into();
            }
            (Dialog::Create, Submit) => next = Some(f.create()?),
            (Dialog::Rename, Submit) => {
                let (id, name) = f.rename()?;
                if Some(id) == f.active {
                    self.b.callsign = name;
                }
                f.dialog = Dialog::Browse;
                self.ui.note = "Callsign updated".into();
            }
            _ => (),
        }
        if let Some(b) = next {
            self.b = b;
            self.m = None;
            f.dialog = Dialog::Browse;
            f.draft.clear();
            self.dirty = false;
            self.save_error = false;
            self.k = Keys::new();
            self.ui = UI::new();
            sound::gain(self.b.volume, self.b.muted);
        }
        Ok(())
    }
    // Swallow all gameplay bindings (even Q, M, Space and +/-) in the
    // text editor. SDL delivers the characters with the actual keyboard layout.
    fn profile_event(&mut self, e: &Input) -> bool {
        use ProfileCmd::*;
        if e.kind == 9 && self.typing() {
            let f = self.profiles.as_mut().unwrap();
            self.ui.note.clear();
            let bytes = e.text.split(|&c| c == 0).next().unwrap_or_default();
            for c in String::from_utf8_lossy(bytes).chars() {
                if !name_char(c) {
                    self.ui.note =
                        "Use letters A-Z, numbers, spaces, dashes or underscores.".into();
                } else if f.draft.len() < MAX_NAME {
                    f.draft.push(c)
                }
            }
            return true;
        }
        if e.kind == 4 {
            return true;
        }
        if e.kind == 8 {
            self.act(Cmd::Profiles(Move(if e.y > 0. { -1 } else { 1 })));
            return true;
        }
        if e.kind != 3 {
            return false;
        }
        let f = self.profiles.as_mut().unwrap();
        let cmd = match (f.dialog, e.key) {
            (_, 41) => Back,
            (Dialog::Browse, 82) => Move(-1),
            (Dialog::Browse, 81) => Move(1),
            (Dialog::Browse, 75) => Move(-(PAGE_SIZE as i32)),
            (Dialog::Browse, 78) => Move(PAGE_SIZE as i32),
            (Dialog::Browse, 40 | 88) => Load,
            (Dialog::Browse, 17) => New,
            (Dialog::Browse, 59) => Rename,
            (Dialog::Browse, 76) => Delete,
            (Dialog::Create | Dialog::Rename, 42) => {
                f.draft.pop();
                self.ui.note.clear();
                return true;
            }
            (Dialog::Create | Dialog::Rename, 40 | 88) => Submit,
            // A held key or repeated Enter can never delete a career.
            _ => return true,
        };
        self.act(Cmd::Profiles(cmd));
        true
    }
}
