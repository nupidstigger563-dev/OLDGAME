//! World state: nature nodes, buildings, deployables, animals, pickups, particles, projectiles.

use crate::data::*;
use crate::math::*;
use std::collections::HashMap;

pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407) | 1)
    }
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 16) as u32
    }
    pub fn f(&mut self) -> f32 {
        (self.next_u32() & 0xFFFFFF) as f32 / 16777216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn int(&mut self, n: u32) -> u32 {
        if n == 0 {
            0
        } else {
            self.next_u32() % n
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeKind {
    Tree,
    Rock,
    Hemp,
    Bush,
    Barrel,
    Crate,
}

#[derive(Clone)]
pub struct Node {
    pub id: u32,
    pub kind: NodeKind,
    pub pos: V3,
    pub model: &'static str,
    pub scale: f32,
    pub yaw: f32,
    /// remaining harvestable amount
    pub hp: f32,
    pub max_hp: f32,
    pub alive: bool,
    pub shake: f32,
    pub respawn: f32,
    pub radius: f32,
    /// 0 stones, 1 metal ore, 2 sulfur ore, 3 hq ore
    pub ore: u8,
    pub ore_left: f32,
    pub looted: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Piece {
    Foundation,
    FoundationTri,
    Floor,
    FloorTri,
    Wall,
    Doorway,
    Window,
    Ramp,
    Roof,
    Steps,
}

impl Piece {
    pub fn name(self) -> &'static str {
        match self {
            Piece::Foundation => "Foundation",
            Piece::FoundationTri => "Triangle Foundation",
            Piece::Floor => "Floor",
            Piece::FloorTri => "Triangle Floor",
            Piece::Wall => "Wall",
            Piece::Doorway => "Doorway",
            Piece::Window => "Window",
            Piece::Ramp => "Ramp",
            Piece::Roof => "Roof",
            Piece::Steps => "Stairs",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Piece::Foundation => "foundation",
            Piece::FoundationTri => "foundation_tri",
            Piece::Floor => "floor",
            Piece::FloorTri => "floor_tri",
            Piece::Wall => "wall",
            Piece::Doorway => "doorway",
            Piece::Window => "window",
            Piece::Ramp => "ramp",
            Piece::Roof => "roof",
            Piece::Steps => "steps",
        }
    }
    pub fn from_key(k: &str) -> Piece {
        match k {
            "foundation" => Piece::Foundation,
            "foundation_tri" => Piece::FoundationTri,
            "floor" => Piece::Floor,
            "floor_tri" => Piece::FloorTri,
            "wall" => Piece::Wall,
            "doorway" => Piece::Doorway,
            "window" => Piece::Window,
            "ramp" => Piece::Ramp,
            "roof" => Piece::Roof,
            _ => Piece::Steps,
        }
    }
    /// Base build cost (twig) — later grades multiply
    pub fn base_cost(self) -> (&'static str, u32) {
        match self {
            Piece::Foundation => ("wood", 50),
            Piece::FoundationTri => ("wood", 25),
            Piece::Floor => ("wood", 25),
            Piece::FloorTri => ("wood", 13),
            Piece::Wall => ("wood", 50),
            Piece::Doorway => ("wood", 35),
            Piece::Window => ("wood", 35),
            Piece::Ramp => ("wood", 25),
            Piece::Roof => ("wood", 25),
            Piece::Steps => ("wood", 50),
        }
    }
    pub fn upgrade_cost(self, grade: u8) -> (&'static str, u32) {
        // grade target: 1 wood, 2 stone, 3 metal, 4 armored
        match grade {
            1 => {
                let (it, a) = self.base_cost();
                (it, a * 2)
            }
            2 => match self {
                Piece::Foundation | Piece::Steps => ("stones", 300),
                Piece::FoundationTri => ("stones", 150),
                Piece::Floor | Piece::Ramp | Piece::Roof => ("stones", 150),
                Piece::FloorTri => ("stones", 75),
                Piece::Wall => ("stones", 300),
                Piece::Doorway | Piece::Window => ("stones", 210),
            },
            3 => match self {
                Piece::Foundation | Piece::Steps => ("metal.fragments", 200),
                Piece::FoundationTri => ("metal.fragments", 100),
                Piece::Floor | Piece::Ramp | Piece::Roof => ("metal.fragments", 100),
                Piece::FloorTri => ("metal.fragments", 50),
                Piece::Wall => ("metal.fragments", 200),
                Piece::Doorway | Piece::Window => ("metal.fragments", 140),
            },
            _ => match self {
                Piece::Foundation | Piece::Steps => ("metal.refined", 25),
                Piece::FoundationTri => ("metal.refined", 13),
                Piece::Floor | Piece::Ramp | Piece::Roof => ("metal.refined", 13),
                Piece::FloorTri => ("metal.refined", 7),
                Piece::Wall => ("metal.refined", 25),
                Piece::Doorway | Piece::Window => ("metal.refined", 18),
            },
        }
    }
    pub fn grade_hp(grade: u8, piece: Piece) -> f32 {
        let _ = piece;
        match grade {
            0 => 10.0,
            1 => 250.0,
            2 => 500.0,
            3 => 1000.0,
            _ => 2000.0,
        }
    }
    pub fn size(self) -> f32 {
        3.0
    }
}

pub fn grade_name(g: u8) -> &'static str {
    match g {
        0 => "Twig",
        1 => "Wood",
        2 => "Stone",
        3 => "Sheet Metal",
        _ => "Armored",
    }
}

#[derive(Clone)]
pub struct Building {
    pub id: u32,
    pub piece: Piece,
    pub pos: V3,
    pub yaw: f32,
    pub grade: u8,
    pub hp: f32,
    pub max_hp: f32,
    pub flash: f32,
}

#[derive(Clone)]
pub struct Deployable {
    pub id: u32,
    pub item: usize,
    pub pos: V3,
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub lit: bool,
    pub fuel: f32,
    pub open: bool,
    pub items: Vec<(usize, u32)>,
    pub prog: f32,
    pub flash: f32,
    pub out: Vec<(usize, u32)>,
    pub level: u32, // upgrade level / count
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Species {
    Boar,
    Wolf,
    Bear,
    Stag,
    Chicken,
}

impl Species {
    pub fn info(self) -> (&'static str, f32, f32, f32, f32, f32, &'static str) {
        // model, scale, hp, walk speed, run speed, damage, sound
        match self {
            Species::Boar => ("boar", 1.0, 100.0, 1.8, 6.0, 14.0, "animal_hurt"),
            Species::Wolf => ("wolf", 1.0, 120.0, 2.2, 7.2, 18.0, "wolf_growl"),
            Species::Bear => ("bear", 1.25, 300.0, 1.8, 6.6, 34.0, "wolf_growl"),
            Species::Stag => ("stag", 1.0, 150.0, 2.0, 7.0, 0.0, "animal_hurt"),
            Species::Chicken => ("chicken", 1.0, 15.0, 1.2, 4.0, 0.0, "chicken"),
        }
    }
    pub fn meat(self) -> &'static str {
        match self {
            Species::Boar => "meat.boar",
            Species::Wolf => "wolfmeat.raw",
            Species::Bear => "bearmeat",
            Species::Stag => "deermeat.raw",
            Species::Chicken => "chicken.raw",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Species::Boar => "Boar",
            Species::Wolf => "Wolf",
            Species::Bear => "Bear",
            Species::Stag => "Stag",
            Species::Chicken => "Chicken",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AiState {
    Wander,
    Flee,
    Chase,
    Attack,
    Dead,
}

#[derive(Clone)]
pub struct Animal {
    pub id: u32,
    pub species: Species,
    pub pos: V3,
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub state: AiState,
    pub target: V3,
    pub timer: f32,
    pub attack_cd: f32,
    pub flash: f32,
    pub size: f32,
    pub speed_now: f32,
    pub vocal: f32,
    pub walk_phase: f32,
}

#[derive(Clone, Copy)]
pub struct Decor {
    pub pos: V3,
    pub yaw: f32,
    pub scale: f32,
    /// 0 tuft, 1 fern, 2 log, 3 mushroom
    pub kind: u8,
}

#[derive(Clone)]
pub struct Pickup {
    pub id: u32,
    pub item: usize,
    pub count: u32,
    pub cond: f32,
    pub pos: V3,
    pub vel: V3,
    pub age: f32,
    pub dropped_by_player: bool,
    pub owned: bool,
}

#[derive(Clone)]
pub struct Backpack {
    pub id: u32,
    pub pos: V3,
    pub age: f32,
    pub items: Vec<(usize, u32, f32)>,
}

#[derive(Clone, Copy)]
pub struct Particle {
    pub pos: V3,
    pub vel: V3,
    pub life: f32,
    pub max: f32,
    pub size: f32,
    pub col: [f32; 4],
    pub grav: f32,
    pub kind: u8, // 0 billboard, 1 debris cube
    pub rot: f32,
    pub layer: i32,
}

#[derive(Clone, Copy)]
pub struct Projectile {
    pub pos: V3,
    pub vel: V3,
    pub life: f32,
    pub dmg: f32,
    pub radius: f32,
    pub kind: u8, // 0 arrow, 1 rocket, 2 grenade/charge
    pub fuse: f32,
    pub item: usize,
    pub owner_player: bool,
    pub stuck: bool,
}

pub struct World {
    pub nodes: Vec<Node>,
    pub decor: Vec<Decor>,
    pub grid: HashMap<(i32, i32), Vec<u32>>,
    pub buildings: Vec<Building>,
    pub deployables: Vec<Deployable>,
    pub animals: Vec<Animal>,
    pub pickups: Vec<Pickup>,
    pub backpacks: Vec<Backpack>,
    pub particles: Vec<Particle>,
    pub projectiles: Vec<Projectile>,
    pub next_id: u32,
    pub time: f32,
    pub spawn: V3,
    pub seed: u64,
    pub traps_armed: Vec<(u32, f32)>,
}

pub const CELL: f32 = 16.0;

impl World {
    pub fn new(data: &Data, seed: u64) -> World {
        let mut rng = Rng::new(seed);
        let mut nodes = Vec::new();
        let mut decor: Vec<Decor> = Vec::new();
        let mut grid: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        let map = &data.map;
        let mut next_id = 1u32;

        // --- pick a spawn point near the island centre
        let mut spawn = V3::new(0.0, map.height_at(0.0, 0.0), 0.0);
        'outer: for ring in 0..40 {
            for k in 0..12 {
                let a = k as f32 / 12.0 * std::f32::consts::TAU + ring as f32 * 0.3;
                let r = ring as f32 * 6.0;
                let x = a.cos() * r;
                let z = a.sin() * r;
                let h = map.height_at(x, z);
                if h > 2.5 && h < 14.0 && map.biome(x, z) == 2 {
                    let n = map.normal_at(x, z);
                    if n[1] > 0.95 {
                        spawn = V3::new(x, h, z);
                        break 'outer;
                    }
                }
            }
        }
        let _ = &mut rng;

        // --- trees & rocks on a jittered grid
        let step = 6.0f32;
        let n = (map.world / step) as i32;
        for gz in -n..n {
            for gx in -n..n {
                let x = gx as f32 * step + rng.range(-2.6, 2.6);
                let z = gz as f32 * step + rng.range(-2.6, 2.6);
                if x * x + z * z > 340.0 * 340.0 {
                    continue;
                }
                let h = map.height_at(x, z);
                let biome = map.biome(x, z);
                if (x - spawn.x).abs() < 5.0 && (z - spawn.z).abs() < 5.0 {
                    continue;
                }
                let spawn_d = ((x - spawn.x).powi(2) + (z - spawn.z).powi(2)).sqrt();
                let mut placed = false;
                let dens = match biome {
                    3 => 0.80,
                    2 => 0.14,
                    4 => 0.07,
                    1 => 0.03,
                    5 => 0.04,
                    _ => 0.0,
                };
                if rng.f() < dens && spawn_d > 8.0 {
                    // spacing: look left/up cells via grid later; simple distance check on map hash
                    let sp = 2.2f32;
                    let mut ok = true;
                    for (dx, dz) in [(-1.0f32, 0.0f32), (0.0, -1.0), (-1.0, -1.0), (1.0, -1.0)] {
                        let px = x + dx * sp;
                        let pz = z + dz * sp;
                        let key = ((px / sp).floor() as i32, (pz / sp).floor() as i32);
                        let hh = (keyhash(key.0, key.1, 5) * 1000.0) as u32;
                        let _ = hh;
                    }
                    if ok {
                        let _ = &mut ok;
                        let r = rng.f();
                        if (biome == 3 || (biome == 2 && r < 0.5)) && rng.f() < 0.08 {
                            // dead standing tree
                            nodes.push(Node {
                                id: next_id,
                                kind: NodeKind::Tree,
                                pos: V3::new(x, h, z),
                                model: if rng.f() < 0.5 { "tree_dead" } else { "tree_dead_s" },
                                scale: rng.range(0.8, 1.2),
                                yaw: rng.range(0.0, 6.28),
                                hp: 120.0,
                                max_hp: 120.0,
                                alive: true,
                                shake: 0.0,
                                respawn: 0.0,
                                radius: 0.45,
                                ore: 0,
                                ore_left: 0.0,
                                looted: false,
                            });
                            next_id += 1;
                        } else if biome == 3 || (biome == 2 && r < 0.5) {
                            let kind = if rng.f() < 0.6 { 0 } else { 1 };
                            let (model, scale, wood) = if kind == 0 {
                                let s = rng.f() * 2.0;
                                if s < 0.5 { ("tree_pine_s", 0.62, 150.0) } else if s < 0.85 { ("tree_pine", 0.86, 250.0) } else { ("tree_pine_l", 1.12, 380.0) }
                            } else {
                                let s = rng.f() * 2.0;
                                if s < 0.5 { ("tree_oak_s", 0.68, 160.0) } else if s < 0.85 { ("tree_oak", 0.9, 260.0) } else { ("tree_oak_l", 1.12, 400.0) }
                            };
                            nodes.push(Node {
                                id: next_id,
                                kind: NodeKind::Tree,
                                pos: V3::new(x, h, z),
                                model,
                                scale,
                                yaw: rng.range(0.0, 6.28),
                                hp: wood,
                                max_hp: wood,
                                alive: true,
                                shake: 0.0,
                                respawn: 0.0,
                                radius: 0.55 * scale,
                                ore: 0,
                                ore_left: 0.0,
                                looted: false,
                            });
                            next_id += 1;
                            placed = true;
                        }
                    }
                }
                let _ = placed;

                // rocks
                if rng.f() < match biome { 2 => 0.06, 3 => 0.07, 4 => 0.42, 1 => 0.05, 5 => 0.3, _ => 0.0 } && spawn_d > 10.0 {
                    let r = rng.f();
                    let (ore, ore_left) = if biome == 4 {
                        if r < 0.45 { (1u8, 140.0) } else if r < 0.65 { (2u8, 120.0) } else if r < 0.78 { (3u8, 60.0) } else { (0u8, 0.0) }
                    } else if r < 0.75 {
                        (0, 0.0)
                    } else {
                        (0, 0.0)
                    };
                    let sc = rng.range(0.8, 1.7);
                    nodes.push(Node {
                        id: next_id,
                        kind: NodeKind::Rock,
                        pos: V3::new(x + 3.0, h, z + 3.0),
                        model: "rock",
                        scale: sc,
                        yaw: rng.range(0.0, 6.28),
                        hp: 100.0 * sc,
                        max_hp: 100.0 * sc,
                        alive: true,
                        shake: 0.0,
                        respawn: 0.0,
                        radius: 0.85 * sc,
                        ore,
                        ore_left,
                        looted: false,
                    });
                    next_id += 1;
                }

                // decorative tufts, ferns, logs & mushrooms
                if biome == 2 || biome == 3 {
                    if rng.f() < 0.62 {
                        let jx = x + rng.range(-2.8, 2.8);
                        let jz = z + rng.range(-2.8, 2.8);
                        let jh = map.height_at(jx, jz);
                        if jh > 0.5 && map.biome(jx, jz) != 0 {
                            decor.push(Decor { pos: V3::new(jx, jh, jz), yaw: rng.range(0.0, 6.28), scale: rng.range(0.7, 1.5), kind: if rng.f() < 0.16 { 1 } else { 0 } });
                        }
                    }
                    if rng.f() < 0.02 {
                        let jx = x + rng.range(-2.0, 2.0);
                        let jz = z + rng.range(-2.0, 2.0);
                        let jh = map.height_at(jx, jz);
                        if jh > 0.6 {
                            decor.push(Decor { pos: V3::new(jx, jh, jz), yaw: rng.range(0.0, 6.28), scale: rng.range(0.7, 1.2), kind: if rng.f() < 0.5 { 2 } else { 3 } });
                        }
                    }
                }

                // hemp & berry bushes
                if (biome == 2 || biome == 3) && rng.f() < 0.075 && spawn_d > 6.0 {
                    let hemp = rng.f() < 0.55;
                    nodes.push(Node {
                        id: next_id,
                        kind: if hemp { NodeKind::Hemp } else { NodeKind::Bush },
                        pos: V3::new(x + 1.5, h, z - 1.5),
                        model: if hemp { "hemp" } else { "berry_bush" },
                        scale: rng.range(0.85, 1.25),
                        yaw: rng.range(0.0, 6.28),
                        hp: 20.0,
                        max_hp: 20.0,
                        alive: true,
                        shake: 0.0,
                        respawn: 0.0,
                        radius: 0.45,
                        ore: 0,
                        ore_left: 0.0,
                        looted: false,
                    });
                    next_id += 1;
                }

                // loot containers
                if biome != 0 && biome != 5 && rng.f() < 0.018 && spawn_d > 14.0 {
                    let barrel = rng.f() < 0.5;
                    nodes.push(Node {
                        id: next_id,
                        kind: if barrel { NodeKind::Barrel } else { NodeKind::Crate },
                        pos: V3::new(x - 2.5, h, z + 2.0),
                        model: if barrel { "barrel" } else { "crate" },
                        scale: rng.range(0.95, 1.1),
                        yaw: rng.range(0.0, 6.28),
                        hp: if barrel { 75.0 } else { 100.0 },
                        max_hp: if barrel { 75.0 } else { 100.0 },
                        alive: true,
                        shake: 0.0,
                        respawn: 0.0,
                        radius: 0.5,
                        ore: 0,
                        ore_left: 0.0,
                        looted: false,
                    });
                    next_id += 1;
                }
            }
        }
        // spatial index for nodes
        for i in 0..nodes.len() {
            let p = nodes[i].pos;
            let key = ((p.x / CELL).floor() as i32, (p.z / CELL).floor() as i32);
            grid.entry(key).or_default().push(i as u32);
        }

        let mut w = World {
            nodes,
            decor,
            grid,
            buildings: Vec::new(),
            deployables: Vec::new(),
            animals: Vec::new(),
            pickups: Vec::new(),
            backpacks: Vec::new(),
            particles: Vec::new(),
            projectiles: Vec::new(),
            next_id,
            time: 0.0,
            spawn,
            seed,
            traps_armed: Vec::new(),
        };
        // initial animals near spawn
        let mut arng = Rng::new(seed ^ 0xABCDEF);
        for _ in 0..26 {
            let sp = loop {
                let x = spawn.x + arng.range(-120.0, 120.0);
                let z = spawn.z + arng.range(-120.0, 120.0);
                let h = map.height_at(x, z);
                if h > 1.0 && ((x - spawn.x).powi(2) + (z - spawn.z).powi(2)).sqrt() > 22.0 {
                    let r = arng.f();
                    let s = if r < 0.3 { Species::Boar } else if r < 0.55 { Species::Stag } else if r < 0.77 { Species::Wolf } else if r < 0.87 { Species::Bear } else { Species::Chicken };
                    break Some((s, x, h, z));
                }
                if arng.f() < 0.02 {
                    break None;
                }
            };
            if let Some((s, x, h, z)) = sp {
                w.spawn_animal(s, V3::new(x, h, z));
            }
        }
        // small ruins (stone walls with a doorway) to break up the wilderness
        for (rx, rz) in [(w.spawn.x + 42.0, w.spawn.z + 38.0), (w.spawn.x - 66.0, w.spawn.z - 55.0), (w.spawn.x + 96.0, w.spawn.z - 88.0)] {
            let base_h = map.height_at(rx, rz);
            if base_h < 1.0 {
                continue;
            }
            for (ox, oz, piece, yaw) in [
                (0.0f32, -6.0f32, Piece::Wall, 0.0f32),
                (6.0, -6.0, Piece::Wall, 0.0),
                (0.0, 6.0, Piece::Wall, 0.0),
                (6.0, 6.0, Piece::Doorway, 0.0),
                (-6.0, 0.0, Piece::Wall, std::f32::consts::FRAC_PI_2),
                (6.0, 0.0, Piece::Wall, std::f32::consts::FRAC_PI_2),
                (0.0, -6.0, Piece::Wall, std::f32::consts::FRAC_PI_2),
                (0.0, 6.0, Piece::Wall, std::f32::consts::FRAC_PI_2),
            ] {
                let x = rx + ox;
                let z = rz + oz;
                let y = map.height_at(x, z);
                if y < 0.6 {
                    continue;
                }
                let grade = if rng.f() < 0.65 { 1 } else { 2 };
                let id = w.new_id();
                w.buildings.push(Building { id, piece, pos: V3::new(x, y, z), yaw, grade, hp: Piece::grade_hp(grade, piece), max_hp: Piece::grade_hp(grade, piece), flash: 0.0 });
            }
            // loot inside the ruin
            for _ in 0..3 {
                let x = rx + rng.range(-3.0, 3.0);
                let z = rz + rng.range(-3.0, 3.0);
                let y = map.height_at(x, z);
                if y < 0.5 { continue; }
                let id = w.new_id();
                let barrel = rng.f() < 0.5;
                w.nodes.push(Node {
                    id,
                    kind: if barrel { NodeKind::Barrel } else { NodeKind::Crate },
                    pos: V3::new(x, y, z),
                    model: if barrel { "barrel" } else { "crate" },
                    scale: 1.0,
                    yaw: rng.range(0.0, 6.28),
                    hp: 80.0,
                    max_hp: 80.0,
                    alive: true,
                    shake: 0.0,
                    respawn: 0.0,
                    radius: 0.5,
                    ore: 0,
                    ore_left: 0.0,
                    looted: false,
                });
            }
        }
        w
    }

    pub fn spawn_animal(&mut self, s: Species, pos: V3) -> u32 {
        let (_, scale, hp, _, _, _, _) = s.info();
        let id = self.next_id;
        self.next_id += 1;
        self.animals.push(Animal {
            id,
            species: s,
            pos,
            yaw: 0.0,
            hp,
            max_hp: hp,
            state: AiState::Wander,
            target: pos,
            timer: 0.0,
            attack_cd: 0.0,
            flash: 0.0,
            size: scale,
            speed_now: 0.0,
            vocal: 0.0,
            walk_phase: 0.0,
        });
        id
    }

    pub fn new_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id - 1
    }

    pub fn nodes_near(&self, x: f32, z: f32, r: f32) -> Vec<usize> {
        let mut out = Vec::new();
        let r2 = r * r;
        let c0 = ((x - r) / CELL).floor() as i32;
        let c1 = ((x + r) / CELL).floor() as i32;
        let d0 = ((z - r) / CELL).floor() as i32;
        let d1 = ((z + r) / CELL).floor() as i32;
        for cz in d0..=d1 {
            for cx in c0..=c1 {
                if let Some(v) = self.grid.get(&(cx, cz)) {
                    for &i in v {
                        let n = &self.nodes[i as usize];
                        if n.alive || n.kind == NodeKind::Tree || n.kind == NodeKind::Rock {
                            let dx = n.pos.x - x;
                            let dz = n.pos.z - z;
                            if dx * dx + dz * dz <= r2 + 4.0 {
                                out.push(i as usize);
                            }
                        }
                    }
                }
            }
        }
        out
    }

    pub fn particle_burst(&mut self, pos: V3, n: usize, col: [f32; 4], speed: f32, life: f32, size: f32, grav: f32, kind: u8, rng: &mut Rng) {
        for _ in 0..n {
            if self.particles.len() > 900 {
                break;
            }
            let dx = rng.range(-1.0, 1.0);
            let dy = rng.range(-0.2, 1.0);
            let dz = rng.range(-1.0, 1.0);
            self.particles.push(Particle {
                pos: pos.add(V3::new(rng.range(-0.15, 0.15), rng.range(-0.1, 0.1), rng.range(-0.15, 0.15))),
                vel: V3::new(dx * speed, dy * speed * 1.2, dz * speed),
                life: life * rng.range(0.6, 1.1),
                max: life,
                size: size * rng.range(0.7, 1.25),
                col,
                grav,
                kind,
                rot: rng.range(0.0, 6.28),
                layer: 9,
            });
        }
    }

    pub fn add_pickup(&mut self, item: usize, count: u32, cond: f32, pos: V3, vel: V3) -> u32 {
        let id = self.new_id();
        self.pickups.push(Pickup { id, item, count, cond, pos, vel, age: 0.0, dropped_by_player: false, owned: false });
        id
    }
}

fn keyhash(x: i32, y: i32, s: u32) -> f32 {
    let mut n = (x as u32).wrapping_mul(374761393).wrapping_add((y as u32).wrapping_mul(668265263)).wrapping_add(s.wrapping_mul(982451653));
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    ((n ^ (n >> 16)) & 0xFFFFFF) as f32 / 16777216.0
}

/// Hit-test helpers shared by build placement and collision.
pub fn building_wall_box(b: &Building) -> (Vec3MinMax, f32) {
    let s = b.piece.size();
    let (hx, hy, hz) = match b.piece {
        Piece::Wall | Piece::Doorway | Piece::Window => (s * 0.5, 3.0, 0.12),
        Piece::Foundation => (s * 0.5, 0.3, s * 0.5),
        Piece::FoundationTri => (s * 0.5, 0.3, s * 0.25),
        Piece::Floor => (s * 0.5, 0.15, s * 0.5),
        Piece::FloorTri => (s * 0.5, 0.15, s * 0.25),
        Piece::Ramp => (s * 0.5, 0.15, s * 0.5),
        Piece::Roof => (s * 0.5, 0.15, s * 0.5),
        Piece::Steps => (s * 0.5, 0.75, s * 0.5),
    };
    let _ = hx;
    let _ = hy;
    let _ = hz;
    (Vec3MinMax { min: V3::ZERO, max: V3::ZERO }, 0.0)
}

pub struct Vec3MinMax {
    pub min: V3,
    pub max: V3,
}
