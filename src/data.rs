//! Game data: items, recipes, combat stats. Loaded from the packed OLDGAME asset bundle
//! (assets/data.tsv, a plain text table derived from the OldRust item definitions).

use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Res,
    Weapon,
    Tool,
    Ammo,
    Food,
    Med,
    Attire,
    Deploy,
}

impl Kind {
    pub fn from_str(s: &str) -> Kind {
        match s {
            "weapon" => Kind::Weapon,
            "tool" => Kind::Tool,
            "ammo" => Kind::Ammo,
            "food" => Kind::Food,
            "med" => Kind::Med,
            "attire" => Kind::Attire,
            "deploy" => Kind::Deploy,
            _ => Kind::Res,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Kind::Res => "Resources",
            Kind::Weapon => "Weapons",
            Kind::Tool => "Tools",
            Kind::Ammo => "Ammo",
            Kind::Food => "Food & Water",
            Kind::Med => "Medical",
            Kind::Attire => "Clothing",
            Kind::Deploy => "Deployables",
        }
    }
    pub fn model(self) -> &'static str {
        match self {
            Kind::Res => "res",
            Kind::Weapon => "weapon",
            Kind::Tool => "tool",
            Kind::Ammo => "ammo",
            Kind::Food => "food",
            Kind::Med => "med",
            Kind::Attire => "attire",
            Kind::Deploy => "deploy",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ItemDef {
    pub short: String,
    pub name: String,
    pub kind: Kind,
    pub stack: u32,
    pub cond_max: f32,
    pub craftable: bool,
    pub workbench: u8,
    pub craft_time: f32,
    pub craft_out: u32,
    pub ingredients: Vec<(String, u32)>,
    pub wclass: String,
    pub magazine: u32,
    pub repeat_delay: f32,
    pub reload_time: f32,
    pub dmg: f32,
    pub speed: f32,
    /// "gun" | "melee" | "explosive" | ""
    pub dmg_kind: String,
    pub ammo: String,
    pub model: String,
    pub heal: f32,
    pub heal_time: f32,
    pub food: f32,
    pub water: f32,
    pub fuel: bool,
    pub smelt_in: String,
    pub smelt_out: String,
    pub icon: u32,
    pub desc: String,
}

impl ItemDef {
    pub fn is_melee(&self) -> bool {
        self.dmg_kind == "melee" && self.dmg > 0.0
    }
    pub fn is_gun(&self) -> bool {
        self.dmg_kind == "gun"
    }
    pub fn is_explosive(&self) -> bool {
        self.dmg_kind == "explosive"
    }
    pub fn is_consumable(&self) -> bool {
        self.kind == Kind::Food || self.kind == Kind::Med
    }
    pub fn is_ranged(&self) -> bool {
        self.is_gun() || self.is_explosive()
    }
    pub fn can_equip(&self) -> bool {
        self.kind == Kind::Weapon || self.kind == Kind::Tool
    }
}

pub struct Data {
    pub items: Vec<ItemDef>,
    pub index: HashMap<String, usize>,
    pub map: MapData,
    pub icons: Vec<u8>,
    pub icon_size: u32,
    pub icon_count: u32,
}

pub struct MapData {
    pub size: u32,
    pub world: f32,
    pub heights: Vec<f32>,
}

impl MapData {
    pub fn height_at(&self, x: f32, z: f32) -> f32 {
        let n = self.size - 1;
        let fx = (x / self.world + 0.5) * n as f32;
        let fz = (z / self.world + 0.5) * n as f32;
        if fx < 0.0 || fz < 0.0 || fx >= n as f32 || fz >= n as f32 {
            return -14.0;
        }
        let ix = fx as usize;
        let iz = fz as usize;
        let tx = fx - ix as f32;
        let tz = fz - iz as f32;
        let i00 = iz * self.size as usize + ix;
        let i10 = i00 + 1;
        let i01 = i00 + self.size as usize;
        let i11 = i01 + 1;
        let a = self.heights[i00] * (1.0 - tx) + self.heights[i10] * tx;
        let b = self.heights[i01] * (1.0 - tx) + self.heights[i11] * tx;
        a * (1.0 - tz) + b * tz
    }
    pub fn normal_at(&self, x: f32, z: f32) -> [f32; 3] {
        let e = 1.5;
        let hx = self.height_at(x + e, z) - self.height_at(x - e, z);
        let hz = self.height_at(x, z + e) - self.height_at(x, z - e);
        let nx = -hx;
        let nz = -hz;
        let ny = 2.0 * e;
        let l = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-5);
        [nx / l, ny / l, nz / l]
    }
    /// 0 = water, 1 = sand, 2 = grass, 3 = forest, 4 = rock, 5 = snow
    pub fn biome(&self, x: f32, z: f32) -> u8 {
        let h = self.height_at(x, z);
        if h < 0.3 {
            return 0;
        }
        if h < 1.6 {
            return 1;
        }
        let n = self.normal_at(x, z);
        let hsh = ((x * 0.017).sin() * 0.5 + (z * 0.013).cos() * 0.5) * 0.5 + 0.5;
        if h > 34.0 || n[1] < 0.78 {
            if h > 44.0 {
                return 5;
            }
            return 4;
        }
        if h > 22.0 && hsh > 0.35 {
            return 4;
        }
        if hsh > 0.52 && h < 20.0 {
            return 3;
        }
        2
    }
}

impl Data {
    pub fn load(dir: &Path) -> Result<Data, String> {
        let tsv = fs::read_to_string(dir.join("data.tsv")).map_err(|e| format!("data.tsv: {e}"))?;
        let mut items = Vec::new();
        let mut index = HashMap::new();
        for (li, line) in tsv.lines().enumerate() {
            if li == 0 || line.trim().is_empty() {
                continue;
            }
            let c: Vec<&str> = line.split('\t').collect();
            if c.len() < 27 {
                continue;
            }
            let f = |i: usize| -> f32 { c[i].parse::<f32>().unwrap_or(0.0) };
            let u = |i: usize| -> u32 { c[i].parse::<f32>().unwrap_or(0.0) as u32 };
            let short = c[0].to_string();
            let mut ings = Vec::new();
            if !c[9].is_empty() {
                for part in c[9].split(';') {
                    if let Some((a, b)) = part.split_once(':') {
                        ings.push((a.to_string(), b.parse::<u32>().unwrap_or(1)));
                    }
                }
            }
            let mut smelt_in = String::new();
            let mut smelt_out = String::new();
            if !c[24].is_empty() {
                if let Some((a, b)) = c[24].split_once(':') {
                    smelt_in = a.to_string();
                    smelt_out = b.to_string();
                }
            }
            let def = ItemDef {
                name: c[1].to_string(),
                kind: Kind::from_str(c[2]),
                stack: u(3).max(1),
                cond_max: f(4),
                craftable: c[5] == "1",
                workbench: u(6) as u8,
                craft_time: f(7).max(0.5),
                craft_out: u(8).max(1),
                ingredients: ings,
                wclass: c[10].to_string(),
                magazine: u(11),
                repeat_delay: f(12).max(0.08),
                reload_time: f(13).max(0.3),
                dmg: f(14),
                speed: f(15),
                dmg_kind: c[16].to_string(),
                ammo: c[17].to_string(),
                model: c[18].to_string(),
                heal: f(19),
                heal_time: f(20).max(0.3),
                food: f(21),
                water: f(22),
                fuel: c[23] == "1",
                smelt_in,
                smelt_out,
                icon: u(25),
                desc: c[26].to_string(),
                short: short.clone(),
            };
            index.insert(short, items.len());
            items.push(def);
        }
        // map
        let mb = fs::read(dir.join("map.bin")).map_err(|e| format!("map.bin: {e}"))?;
        if mb.len() < 12 {
            return Err("map.bin too small".into());
        }
        let size = u32::from_le_bytes([mb[0], mb[1], mb[2], mb[3]]);
        let world = f32::from_le_bytes([mb[8], mb[9], mb[10], mb[11]]);
        let n = (size * size) as usize;
        let mut heights = Vec::with_capacity(n);
        for i in 0..n {
            let o = 12 + i * 4;
            heights.push(f32::from_le_bytes([mb[o], mb[o + 1], mb[o + 2], mb[o + 3]]));
        }
        // icons
        let ib = fs::read(dir.join("icons.bin")).map_err(|e| format!("icons.bin: {e}"))?;
        let (icon_size, icons) = if ib.len() >= 4 {
            (u32::from_le_bytes([ib[0], ib[1], ib[2], ib[3]]), ib[4..].to_vec())
        } else {
            (0, Vec::new())
        };
        let px = (icon_size * icon_size * 4).max(1) as usize;
        let icon_count = (icons.len() / px) as u32;
        Ok(Data {
            items,
            index,
            map: MapData { size, world, heights },
            icons,
            icon_size,
            icon_count,
        })
    }
    pub fn id(&self, short: &str) -> Option<usize> {
        self.index.get(short).copied()
    }
    pub fn get(&self, short: &str) -> Option<&ItemDef> {
        self.index.get(short).map(|&i| &self.items[i])
    }
    pub fn icon(&self, item: usize) -> Option<&[u8]> {
        let d = &self.items[item];
        if d.icon == 0 || self.icon_size == 0 {
            return None;
        }
        let px = (self.icon_size * self.icon_size * 4) as usize;
        let start = (d.icon as usize - 1) * px;
        if start + px <= self.icons.len() {
            Some(&self.icons[start..start + px])
        } else {
            None
        }
    }
}
