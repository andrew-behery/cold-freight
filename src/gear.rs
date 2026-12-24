struct Def {
    name: &'static str,
    cost: i32,
    kg: f32,
    desc: &'static str,
    tier: i32,
    batch: i32,
    dur: i32,
}
#[derive(Clone, Copy)]
struct Gun {
    ammo: usize,
    damage: f32,
    pen: f32,
    rpm: f32,
    size: i32,
    kick: f32,
    range: f32,
    reload: f32,
    auto: bool,
    pellets: i32,
    sound: f32,
    aim: f32,
}
#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
struct Item {
    id: usize,
    n: i32,
    mods: i32,
    hp: f32,
    mag: i32,
    ap: bool,
    auto: bool,
    jam: bool,
    loan: bool,
}
fn it(id: usize, n: i32) -> Item {
    Item {
        id,
        n,
        mods: 0,
        hp: ITEMS[id].dur as f32,
        mag: if id < 10 { GUNS[id].size } else { 0 },
        ap: false,
        auto: id < 10 && GUNS[id].auto,
        jam: false,
        loan: false,
    }
}
impl Item {
    fn name(self) -> &'static str {
        ITEMS[self.id].name
    }
    fn fits(self, id: usize) -> bool {
        !(self.id < 2 && matches!(id, 21 | 24 | 25 | 28..=31)
            || self.id == 3 && matches!(id, 22 | 26 | 27))
    }
    fn has(self, id: usize) -> bool {
        self.mods & (1 << (id - 20)) != 0
    }
    fn cost(self) -> i32 {
        ITEMS[self.id].cost * self.n
    }
    fn val(self) -> i32 {
        if self.loan {
            return 0;
        }
        if self.id >= 41 {
            return self.cost();
        }
        (self.cost() as f32 * 0.56 * (0.25 + 0.75 * self.hp / ITEMS[self.id].dur as f32)) as i32
            + (20..32)
                .filter(|&i| self.has(i))
                .map(|i| ITEMS[i].cost / 2)
                .sum::<i32>()
    }
    fn mass(self) -> f32 {
        ITEMS[self.id].kg * self.n as f32
            + self.mag as f32 * 0.019
            + (20..32)
                .filter(|&i| self.has(i))
                .map(|i| ITEMS[i].kg)
                .sum::<f32>()
    }
    fn spec(self) -> Gun {
        let mut g = GUNS[self.id];
        if self.ap {
            g.ammo += 1;
            g.pen += 20.;
            g.damage *= 0.88;
            if self.id == 3 {
                g.damage = 89.;
                g.pen = 37.;
                g.pellets = 1;
                g.range *= 1.8
            }
        }
        if self.id < 2 {
            g.sound = 14.
        }
        for j in 20..32 {
            if self.has(j) {
                match j {
                    20 => g.aim *= 0.64,
                    21 => g.aim *= 1.8,
                    22 => {
                        g.sound *= 0.32;
                        g.range *= 0.88
                    }
                    23 => {
                        g.kick *= 0.74;
                        g.sound *= 1.35
                    }
                    24 => g.kick *= 0.82,
                    26 => {
                        g.size = (g.size * 3 + 1) / 2;
                        g.reload *= 1.24
                    }
                    27 => g.reload *= 0.76,
                    28 => {
                        g.kick *= 0.77;
                        g.aim *= 1.24
                    }
                    29 => g.aim *= 0.78,
                    30 => {
                        g.range *= 1.3;
                        g.aim *= 1.25
                    }
                    31 => {
                        g.range *= 0.86;
                        g.aim *= 0.68
                    }
                    _ => (),
                }
            }
        }
        g
    }
}
type Bag = Vec<Item>;
fn put(inv: &mut Bag, a: Item) {
    if a.n <= 0 {
        return;
    }
    if !(a.id < 10 || (32..=35).contains(&a.id))
        && let Some(b) = inv.iter_mut().find(|b| b.id == a.id && a.loan == b.loan)
    {
        b.n += a.n;
        return;
    }
    inv.push(a)
}
fn count(inv: &[Item], id: usize) -> i32 {
    inv.iter().filter(|a| a.id == id).map(|a| a.n).sum()
}
fn spend(inv: &mut Bag, id: usize, mut n: i32) -> bool {
    if count(inv, id) < n {
        return false;
    }
    for a in inv.iter_mut().filter(|a| a.id == id) {
        let v = n.min(a.n);
        n -= v;
        a.n -= v;
    }
    inv.retain(|a| a.n > 0);
    true
}
fn load(inv: &[Item]) -> f32 {
    inv.iter().map(|a| a.mass()).sum()
}
fn cap(inv: &[Item]) -> f32 {
    if count(inv, 35) > 0 { 36. } else { 23. }
}
fn stow(inv: &mut Bag, a: Item) -> bool {
    if load(inv) + a.mass() > if a.id == 35 { 36. } else { cap(inv) } {
        false
    } else {
        put(inv, a);
        true
    }
}
fn value(inv: &[Item]) -> i32 {
    inv.iter().map(|v| v.val()).sum()
}
fn goods(inv: &[Item]) -> i32 {
    inv.iter().filter(|a| a.id >= 41).map(|a| a.val()).sum()
}
fn weapon(inv: &[Item], slot: usize) -> Option<usize> {
    inv.iter()
        .enumerate()
        .filter(|(_, a)| a.id < 10)
        .nth(slot)
        .map(|(i, _)| i)
}
fn rig(inv: &[Item]) -> Option<usize> {
    inv.iter()
        .enumerate()
        .filter(|(_, a)| (32..=34).contains(&a.id) && a.hp > 0.)
        .max_by_key(|(_, a)| a.id)
        .map(|(i, _)| i)
}
const CONTRACTS: [&str; 12] = [
    "Extract with two trade goods",
    "Kill three patrols and extract",
    "Open the bonded safe and extract",
    "Kill the Warden and extract",
    "Extract with 3,000 cr in goods",
    "Extract in under three minutes",
    "Search five caches and extract",
    "Extract with two firearms",
    "Escape a threat 3+ district",
    "Extract without firing a shot",
    "Extract with three kills in 150s",
    "Extract with a Warden seal",
];
fn starting_volume() -> u8 {
    80
}
#[derive(Serialize, Deserialize)]
struct Profile {
    #[serde(default = "original_name")]
    callsign: String,
    #[serde(default = "starting_volume")]
    volume: u8,
    #[serde(default)]
    muted: bool,
    zone: usize,
    cash: i32,
    rep: i32,
    wins: i32,
    raids: i32,
    kills: i32,
    best: i32,
    clears: [i32; 13],
    kit: Bag,
    locker: Bag,
    live: Option<Raid>,
    rng: Rng,
}
impl Profile {
    fn fresh(seed: u64) -> Self {
        Self {
            zone: 0,
            callsign: original_name(),
            volume: starting_volume(),
            muted: false,
            cash: 4600,
            rep: 0,
            wins: 0,
            raids: 0,
            kills: 0,
            best: 0,
            clears: [0; 13],
            kit: vec![
                it(4, 1),
                it(16, 90),
                it(32, 1),
                it(36, 2),
                it(37, 2),
                it(38, 1),
                it(39, 1),
            ],
            locker: vec![
                it(2, 1),
                it(10, 90),
                it(3, 1),
                it(14, 20),
                it(20, 1),
                it(24, 1),
                it(36, 2),
                it(37, 2),
            ],
            live: None,
            rng: Rng(seed.max(1)),
        }
    }
    fn tier(&self) -> i32 {
        (1 + (self.rep * 2 + self.wins) / 3).min(5)
    }
    fn job(&self) -> usize {
        self.rep as usize % CONTRACTS.len()
    }
    fn pay(&self) -> i32 {
        1200 + 220 * self.job() as i32 + (90 * self.rep).min(3000)
    }
    // Dress from reserve stock without drawing any money or committing to a raid.
    fn quick_kit(&mut self) -> bool {
        let Some(i) = weapon(&self.locker, 0) else {
            return false;
        };
        let gun = self.locker[i];
        let ammo = gun.spec().ammo;
        if !stow(&mut self.kit, gun) {
            return false;
        }
        self.locker.remove(i);
        for (id, n) in [(ammo, ITEMS[ammo].batch * 3), (36, 2), (37, 2), (38, 1)] {
            let n = n.min(count(&self.locker, id));
            if n > 0 && stow(&mut self.kit, it(id, n)) {
                spend(&mut self.locker, id, n);
            }
        }
        if rig(&self.kit).is_none()
            && let Some(i) = rig(&self.locker)
            && stow(&mut self.kit, self.locker[i])
        {
            self.locker.remove(i);
        }
        true
    }
    fn deploy(&mut self) -> Map {
        if let Some(r) = &self.live {
            return Map::build(self.zone, r.seed, r.layout);
        }
        let seed = self.rng.next();
        let m = Map::new(self.zone, seed);
        let mut k = std::mem::take(&mut self.kit);
        if weapon(&k, 0).is_none() {
            for mut a in [it(0, 1), it(10, 28), it(37, 1)] {
                a.loan = true;
                put(&mut k, a)
            }
        }
        self.live = Some(Raid::new(&m, seed, k, self.raids == 0, self.rep));
        m
    }
    fn finish(&mut self, win: bool, cause: &str) -> String {
        let r = self.live.take().unwrap();
        self.raids += 1;
        self.kills += r.kills;
        let cash = goods(&r.kit);
        let done = [
            r.kit
                .iter()
                .filter(|a| a.id >= 41)
                .map(|a| a.n)
                .sum::<i32>()
                >= 2,
            r.kills >= 3,
            r.vault,
            r.boss,
            cash >= 3000,
            r.time < 180.,
            r.searched >= 5,
            weapon(&r.kit, 1).is_some(),
            ZONES[self.zone].risk >= 3,
            r.shots == 0,
            r.kills >= 3 && r.time < 150.,
            count(&r.kit, 51) > 0,
        ][self.job()];
        let mut details = format!(
            "{}   /   {} kills   /   {} searched   /   {}\n",
            ZONES[self.zone].name,
            r.kills,
            r.searched,
            time_text(r.time)
        );
        if win {
            self.wins += 1;
            self.clears[self.zone] += 1;
            let pay = if done { self.pay() } else { 0 };
            if done {
                self.rep += 1;
                self.cash += pay
            }
            self.best = self.best.max(cash + pay);
            for a in r.kit.into_iter().filter(|a| !a.loan) {
                if a.id >= 41 || (20..32).contains(&a.id) {
                    put(&mut self.locker, a)
                } else {
                    put(&mut self.kit, a)
                }
            }
            details += &format!(
                "{} cr in goods stored    /    {} cr contract paid",
                cash, pay
            )
        } else {
            details += &format!("{}    /    {} cr carried gear lost", cause, value(&r.kit))
        }
        details
    }
}
