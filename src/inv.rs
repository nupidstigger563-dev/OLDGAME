//! Player state, inventory, hotbar, crafting queue, metabolism, progression.

use crate::data::*;
use crate::math::*;
use crate::world::*;

#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub item: usize,
    pub count: u32,
    pub cond: f32,
}

impl Slot {
    pub fn empty() -> Slot {
        Slot { item: usize::MAX, count: 0, cond: 0.0 }
    }
    pub fn is_empty(&self) -> bool {
        self.count == 0 || self.item == usize::MAX
    }
    pub fn new(item: usize, count: u32, cond: f32) -> Slot {
        Slot { item, count, cond }
    }
}

#[derive(Clone)]
pub struct Recipe {
    pub item: usize,
    pub count: u32,
}

#[derive(Clone)]
pub struct CraftJob {
    pub item: usize,
    pub count: u32,
    pub done: u32,
    pub progress: f32,
}

#[derive(Clone)]
pub struct Toast {
    pub text: String,
    pub t: f32,
    pub col: [f32; 3],
}

#[derive(Clone)]
pub struct DeathMarker {
    pub pos: V3,
    pub t: f32,
}

pub struct Player {
    pub pos: V3,
    pub vel: V3,
    pub yaw: f32,
    pub pitch: f32,
    pub on_ground: bool,
    pub crouch: bool,
    pub sprint: bool,
    pub hp: f32,
    pub max_hp: f32,
    pub food: f32,
    pub water: f32,
    pub dead: bool,
    pub respawn_t: f32,
    pub inv: Vec<Slot>,
    pub bar: [usize; 6],
    pub active: usize,
    pub gear: [usize; 3], // head, chest, legs
    pub gear_cond: [f32; 3],
    pub blueprints: std::collections::HashSet<usize>,
    pub craft: Vec<CraftJob>,
    pub toasts: Vec<Toast>,
    pub death_marker: Option<DeathMarker>,
    pub spawn_pos: V3,
    pub kills: u32,
    pub xp: f32,
    pub bleed: f32,
    pub in_water: bool,
    pub step_phase: f32,
    pub bob: f32,
    pub flash: f32,
    pub last_damage_t: f32,
    pub hit_marker: f32,
    pub killed_by: String,
    pub third_person: bool,
    pub auto_run: bool,
    pub swing_t: f32,
    pub swing_kind: u8,
    pub reload_t: f32,
    pub use_t: f32,
    pub using_item: usize,
    pub recoil: f32,
    pub ads: f32,
    pub near_workbench: u8,
    pub near_campfire: bool,
    pub blu_just_unlocked: Vec<usize>,
    pub menu_open: bool,
    pub view_yaw_smooth: f32,
    pub base_radius: f32,
    pub ads_gun: bool,
    pub fire_cd: f32,
    /// old-school pattern recoil (radians), deliberately sticky so it must be compensated
    pub recoil_pitch: f32,
    pub recoil_yaw: f32,
    pub recoil_bloom: f32,
    pub pattern_i: usize,
    pub last_shot: f32,
    pub hits: u32,
}

impl Player {
    pub fn new(data: &Data, spawn: V3) -> (Player, Vec<Recipe>) {
        let mut p = Player {
            pos: spawn.add(V3::new(0.0, 0.2, 0.0)),
            vel: V3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            on_ground: false,
            crouch: false,
            sprint: false,
            hp: 100.0,
            max_hp: 100.0,
            food: 500.0,
            water: 500.0,
            dead: false,
            respawn_t: 0.0,
            inv: vec![Slot::empty(); 36],
            bar: [usize::MAX; 6],
            active: 0,
            gear: [usize::MAX; 3],
            gear_cond: [0.0; 3],
            blueprints: std::collections::HashSet::new(),
            craft: Vec::new(),
            toasts: Vec::new(),
            death_marker: None,
            spawn_pos: spawn,
            kills: 0,
            xp: 0.0,
            bleed: 0.0,
            in_water: false,
            step_phase: 0.0,
            bob: 0.0,
            flash: 0.0,
            last_damage_t: -10.0,
            hit_marker: 0.0,
            killed_by: String::new(),
            third_person: false,
            auto_run: false,
            swing_t: 0.0,
            swing_kind: 0,
            reload_t: 0.0,
            use_t: 0.0,
            using_item: usize::MAX,
            recoil: 0.0,
            ads: 0.0,
            near_workbench: 0,
            near_campfire: false,
            blu_just_unlocked: Vec::new(),
            menu_open: false,
            view_yaw_smooth: 0.0,
            base_radius: 50.0,
            ads_gun: false,
            fire_cd: 0.0,
            recoil_pitch: 0.0,
            recoil_yaw: 0.0,
            recoil_bloom: 0.0,
            pattern_i: 0,
            last_shot: -10.0,
            hits: 0,
        };
        // default starting loadout (OLDGAME): rock + torch + a little materials
        let rock = data.id("rock").unwrap_or(0);
        let torch = data.id("torch").unwrap_or(0);
        let wood = data.id("wood").unwrap_or(0);
        let cloth = data.id("cloth").unwrap_or(0);
        p.bar[0] = rock;
        p.bar[1] = torch;
        p.inv[0] = Slot::new(rock, 1, 100.0);
        p.inv[1] = Slot::new(torch, 1, 50.0);
        p.inv[2] = Slot::new(wood, 120, 0.0);
        p.inv[3] = Slot::new(cloth, 10, 0.0);
        // default blueprints: everything workbench 0 and flagged default
        for (i, it) in data.items.iter().enumerate() {
            let wb0 = it.craftable && it.workbench == 0;
            let def = match data.get(&it.short) {
                Some(d) => d.workbench == 0 || d.craftable,
                None => false,
            };
            if wb0 && def {
                p.blueprints.insert(i);
            }
        }
        // mobile-style recipe order: hand-picked early game list + the rest by kind
        let mut list: Vec<usize> = Vec::new();
        let order = [
            "building.planner", "hammer", "stonehatchet", "stone.pickaxe", "pickaxe", "torch", "bandage", "sleepingbag",
            "campfire", "furnace", "box.wooden", "workbench1", "cupboard.tool", "door.hinged.wood", "lock.code",
            "bow.hunting", "arrow.wooden", "spear.wooden", "spear.stone", "bone.club", "hammer.salvaged",
            "wood.armor.helmet", "wood.armor.jacket", "wood.armor.pants", "burlap.shirt", "burlap.trousers",
            "burlap.headwrap", "burlap.shoes", "cloth", "lowgradefuel", "gunpowder", "furnace.large",
            "workbench2", "workbench3", "rifle.semiauto", "pistol.semiauto", "shotgun.double", "shotgun.pump",
            "crossbow", "bow.compound", "smg.mp5", "smg.2", "smg.thompson", "rifle.bolt", "rifle.l96", "rifle.ak",
            "rifle.lr300", "lmg.m249", "pistol.python", "pistol.revolver", "pistol.m92", "pistol.eoka", "rocket.launcher",
            "explosive.satchel", "explosive.timed", "grenade.f1", "grenade.beancan", "ammo.rifle", "ammo.pistol",
            "ammo.shotgun", "ammo.handmade.shell", "ammo.nailgun.nails", "metalpipe", "metalspring", "gears",
            "metal.facemask", "metal.plate.torso", "roadsign.jacket", "roadsign.kilt", "longsword", "machete",
            "explosives", "largemedkit", "syringe.medical", "antiradpills", "water.purifier", "fridge", "locker",
            "trap.bear", "barricade.wood", "barricade.stone", "barricade.metal", "ladder.wooden.wall",
        ];
        for s in order {
            if let Some(i) = data.id(s) {
                if !list.contains(&i) {
                    list.push(i);
                }
            }
        }
        for (i, it) in data.items.iter().enumerate() {
            if it.craftable && !list.contains(&i) {
                list.push(i);
            }
        }
        let recipes = list.into_iter().map(|i| Recipe { item: i, count: data.items[i].craft_out }).collect();
        (p, recipes)
    }

    pub fn held(&self) -> Option<Slot> {
        let s = self.bar[self.active];
        if s == usize::MAX {
            return None;
        }
        self.inv.iter().copied().find(|sl| !sl.is_empty() && sl.item == s)
    }
    pub fn held_index(&self) -> Option<usize> {
        let s = self.bar[self.active];
        if s == usize::MAX {
            return None;
        }
        self.inv.iter().position(|sl| !sl.is_empty() && sl.item == s)
    }
    pub fn equip(&mut self, item: usize) -> bool {
        // put into bar slot if not already there (replace active slot)
        if self.bar.contains(&item) {
            return true;
        }
        let cur = self.active;
        let old = self.bar[cur];
        // move old back simply by clearing (items stay in inventory)
        self.bar[cur] = item;
        let _ = old;
        true
    }
    pub fn sync_bar(&mut self) {
        // clear bar entries that no longer exist in inventory
        for i in 0..6 {
            let it = self.bar[i];
            if it != usize::MAX && !self.inv.iter().any(|s| !s.is_empty() && s.item == it) {
                self.bar[i] = usize::MAX;
            }
        }
        // ensure held item exists in bar
        if let Some(sl) = self.inv.iter().copied().find(|s| !s.is_empty() && s.item == self.bar[self.active]) {
            let _ = sl;
        }
    }
    pub fn count(&self, item: usize) -> u32 {
        self.inv.iter().filter(|s| !s.is_empty() && s.item == item).map(|s| s.count).sum()
    }
    pub fn add_item(&mut self, data: &Data, item: usize, count: u32, cond: f32) -> u32 {
        if count == 0 {
            return 0;
        }
        let stack = data.items[item].stack.max(1);
        let mut left = count;
        // fill existing stacks
        for s in self.inv.iter_mut() {
            if left == 0 {
                break;
            }
            if !s.is_empty() && s.item == item && s.count < stack {
                let add = (stack - s.count).min(left);
                s.count += add;
                left -= add;
            }
        }
        for s in self.inv.iter_mut() {
            if left == 0 {
                break;
            }
            if s.is_empty() {
                let add = stack.min(left);
                *s = Slot::new(item, add, cond);
                left -= add;
            }
        }
        count - left
    }
    pub fn remove_item(&mut self, item: usize, count: u32) -> bool {
        if self.count(item) < count {
            return false;
        }
        let mut left = count;
        for s in self.inv.iter_mut() {
            if left == 0 {
                break;
            }
            if !s.is_empty() && s.item == item {
                let take = s.count.min(left);
                s.count -= take;
                left -= take;
                if s.count == 0 {
                    *s = Slot::empty();
                }
            }
        }
        self.sync_bar();
        true
    }
    pub fn toast(&mut self, text: &str, col: [f32; 3]) {
        self.toasts.push(Toast { text: text.to_string(), t: 0.0, col });
        if self.toasts.len() > 6 {
            self.toasts.remove(0);
        }
    }
    pub fn cond_frac(&self, s: &Slot) -> f32 {
        if s.cond <= 0.0 {
            return 1.0;
        }
        s.cond
    }
    /// returns true if item broke
    pub fn damage_held(&mut self, amount: f32) -> bool {
        if let Some(idx) = self.held_index() {
            let max = self.inv[idx].cond;
            if max > 1.0 {
                self.inv[idx].cond = (max - amount).max(0.0);
                if self.inv[idx].cond <= 0.0 {
                    let s = self.inv[idx];
                    self.inv[idx] = Slot::empty();
                    self.sync_bar();
                    return true;
                }
            }
        }
        false
    }
    pub fn armor_protect(&self, data: &Data) -> f32 {
        let mut prot: f32 = 0.0;
        for i in 0..3 {
            if self.gear[i] != usize::MAX {
                let it = &data.items[self.gear[i]];
                prot += match it.short.as_str() {
                    "burlap.headwrap" | "burlap.shirt" | "burlap.trousers" | "burlap.gloves" | "burlap.shoes" => 0.05,
                    "wood.armor.helmet" | "wood.armor.jacket" | "wood.armor.pants" => 0.2,
                    "roadsign.jacket" | "roadsign.kilt" | "roadsign.gloves" => 0.3,
                    "metal.facemask" | "metal.plate.torso" => 0.5,
                    "coffeecan.helmet" | "bucket.helmet" => 0.25,
                    "riot.helmet" | "heavy.plate.helmet" => 0.55,
                    "hazmatsuit" => 0.1,
                    _ => 0.1,
                };
            }
        }
        prot.min(0.8)
    }
}
