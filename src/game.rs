//! Core gameplay: movement, collision, gathering, combat, building, crafting, AI, saving.

#![allow(dead_code)]

use crate::data::*;
use crate::math::*;
use crate::*;
use crate::world::*;

pub const DAY_LEN: f32 = 840.0;
pub const GRAVITY: f32 = 24.0;
pub const REACH: f32 = 7.0;

pub use crate::loot::LootSource;

impl App {
    pub fn add_event(&mut self, text: &str, col: [f32; 3]) {
        self.events.push(Toast { text: text.to_string(), t: 0.0, col });
        if self.events.len() > 7 {
            self.events.remove(0);
        }
    }

    pub fn update(&mut self, dt: f32) {
        // toasts & events tick in every screen
        for t in self.player.toasts.iter_mut() {
            t.t += dt;
        }
        self.player.toasts.retain(|t| t.t < 3.5);
        for t in self.events.iter_mut() {
            t.t += dt;
        }
        self.events.retain(|t| t.t < 2.6);
        match self.screen {
            Screen::Menu => self.update_menu(dt),
            Screen::Game => self.update_game(dt),
        }
    }

    fn update_menu(&mut self, dt: f32) {
        self.menu_angle += dt * 0.06;
        self.game_time += dt;
        // keep the world alive behind the menu (slowly)
        self.update_animals(dt);
        self.update_particles(dt);
        self.time_of_day += dt / DAY_LEN * 0.35;
        if self.time_of_day > 1.0 {
            self.time_of_day -= 1.0;
        }
    }

    fn update_game(&mut self, dt: f32) {
        self.game_time += dt;
        // day cycle
        self.time_of_day += dt / DAY_LEN;
        if self.time_of_day >= 1.0 {
            self.time_of_day -= 1.0;
            self.day += 1;
        }
        let dt_scale = if self.player.dead { 0.35 } else { 1.0 };
        let wdt = dt * dt_scale;
        // ambient loops
        let night = self.sky_params().4;
        let wind_vol = if self.player.pos.y > 20.0 { 0.4 } else { 0.22 + night * 0.08 };
        self.audio.play_loop("wind", wind_vol, 1);
        let mut near_fire = false;
        for d in &self.world.deployables {
            if d.lit && d.pos.dist(self.player.pos) < 9.0 {
                near_fire = true;
            }
        }
        if near_fire {
            self.audio.play_loop("fire", 0.35, 2);
        } else {
            self.audio.stop_tag(2);
        }

        if self.player.dead {
            self.player.respawn_t += dt;
            self.update_animals(wdt);
            self.update_particles(wdt);
            self.update_pickups(wdt);
            self.update_deployables(wdt);
            self.update_projectiles(wdt);
            self.player.flash = (self.player.flash - dt * 2.0).max(0.0);
            return;
        }

        // global keys while playing
        let inp = self.plat.input();
        if self.paused {
            if inp.hit(0x1B) {
                self.paused = false;
                self.audio.play("click", 0.4);
            }
            // still let the UI buttons work; world sim runs at a crawl while paused
            self.update_particles(dt * 0.2);
            return;
        }
        if inp.hit(0x1B) {
            // ESC
            if self.inv_open || self.craft_open || self.map_open || self.help_open || self.loot.is_some() {
                self.close_overlays();
                self.audio.play("close", 0.4);
            } else {
                self.paused = !self.paused;
                self.audio.play("open", 0.4);
            }
        }
        if !self.any_overlay() {
            if inp.hit(0x09) || inp.hit('Q' as usize - 32) {
                // Tab or Q -> crafting
                self.craft_open = !self.craft_open;
                self.audio.play("open", 0.4);
                self.plat.set_capture(!self.any_overlay());
            }
            if inp.hit('I' as usize - 32) || inp.hit('E' as usize - 32) && self.loot.is_none() && inp.down(0x10) {
                // I only (E is interact)
                if inp.hit('I' as usize - 32) {
                    self.inv_open = !self.inv_open;
                    self.audio.play("open", 0.4);
                    self.plat.set_capture(!self.any_overlay());
                }
            }
            if inp.hit('M' as usize - 32) {
                self.map_open = !self.map_open;
                self.audio.play("open", 0.4);
                self.plat.set_capture(!self.any_overlay());
            }
            if inp.hit(0x70) {
                // F1 -> help
                self.help_open = !self.help_open;
                self.plat.set_capture(!self.any_overlay());
            }
            if inp.hit(0x72) || inp.hit(0x78) {
                self.show_fps = !self.show_fps;
            }
            if inp.hit(0x75) {
                self.debug = !self.debug;
            }
            if inp.hit(0x74) && false {
                // reserved
            }
            if inp.hit(0x77) {
                self.player.third_person = !self.player.third_person;
            }
            if inp.hit(0x71) {
                // F2 save
                self.save_game();
                self.add_event("GAME SAVED", [0.6, 1.0, 0.6]);
            }
            if inp.hit(0x76) {
                // F3 load
                if self.has_save() {
                    self.load_game();
                    self.add_event("GAME LOADED", [0.6, 0.9, 1.0]);
                } else {
                    self.add_event("NO SAVE FOUND", [1.0, 0.7, 0.5]);
                }
            }
        }
        self.plat.set_capture(!self.any_overlay());
        self.update_player(wdt);

        // autosave every 45 seconds
        self.save_timer += dt;
        if self.save_timer > 45.0 && !self.player.dead {
            self.save_timer = 0.0;
            self.save_game();
        }
        // periodic save-banner fade
        self.saved_flash = (self.saved_flash - dt).max(0.0);

        // world sim
        self.update_animals(wdt);
        self.update_nodes(wdt);
        self.update_deployables(wdt);
        self.update_projectiles(wdt);
        self.update_pickups(wdt);
        self.update_particles(wdt);
        // spawn animals far away when population is low
        self.spawn_animals_t += wdt;
        if self.spawn_animals_t > 6.0 {
            self.spawn_animals_t = 0.0;
            if self.world.animals.len() < 26 {
                let map = &self.data.map;
                let a = self.rng.range(0.0, std::f32::consts::TAU);
                let r = self.rng.range(90.0, 190.0);
                let x = self.world.spawn.x + a.cos() * r + self.rng.range(-10.0, 10.0);
                let z = self.world.spawn.z + a.sin() * r + self.rng.range(-10.0, 10.0);
                let h = map.height_at(x, z);
                if h > 1.0 && x.abs() < 330.0 && z.abs() < 330.0 {
                    let r2 = self.rng.f();
                    let s = if r2 < 0.3 { Species::Boar } else if r2 < 0.55 { Species::Stag } else if r2 < 0.78 { Species::Wolf } else if r2 < 0.86 { Species::Bear } else { Species::Chicken };
                    self.world.spawn_animal(s, V3::new(x, h, z));
                }
            }
        }
    }

    fn update_player(&mut self, dt: f32) {
        // --- overlays block look & movement
        if !self.any_overlay() {
            let inp = self.plat.input();
            let sens = 0.0024;
            self.player.yaw = wrap_angle(self.player.yaw + inp.dx * sens);
            self.player.pitch = clamp(self.player.pitch - inp.dy * sens, -1.45, 1.45);
            for i in 0..6usize {
                if inp.hit('1' as usize + i) {
                    self.player.active = i;
                    self.player.reload_t = 0.0;
                    self.player.use_t = 0.0;
                    self.audio.play("click", 0.25);
                }
            }
            if self.wheel != 0.0 {
                let w = if self.wheel > 0.0 { 1 } else { -1 };
                self.player.active = ((self.player.active as i32 + w + 6) % 6) as usize;
                self.player.reload_t = 0.0;
                self.player.use_t = 0.0;
                self.audio.play("click", 0.2);
            }
        }
        let inp_keys: Vec<bool> = {
            let inp = self.plat.input();
            vec![
                !self.any_overlay() && inp.down('W' as usize),
                !self.any_overlay() && inp.down('S' as usize),
                !self.any_overlay() && inp.down('A' as usize),
                !self.any_overlay() && inp.down('D' as usize),
                !self.any_overlay() && (inp.down(0xA0) || inp.down(0xA1)),
                !self.any_overlay() && inp.down(0xA2),
                !self.any_overlay() && inp.hit(0x20),
            ]
        };
        let (w, s, a, d, sprint, crouch, jump) = (inp_keys[0], inp_keys[1], inp_keys[2], inp_keys[3], inp_keys[4], inp_keys[5], inp_keys[6]);
        let ads_in = {
            let inp = self.plat.input();
            inp.buttons[1] && !self.any_overlay()
        };
        // work on a local copy of the player so &self helpers can be called freely
        let mut p = std::mem::replace(&mut self.player, Player::new(&self.data, V3::ZERO).0);
        p.crouch = crouch;
        let (sy, cy) = p.yaw.sin_cos();
        let fwd = V3::new(sy, 0.0, cy);
        let right = V3::new(cy, 0.0, -sy);
        let mut wish = V3::ZERO;
        if w { wish = wish.add(fwd); }
        if s { wish = wish.sub(fwd); }
        if d { wish = wish.add(right); }
        if a { wish = wish.sub(right); }
        if wish.len() > 0.01 { wish = wish.norm(); }
        p.sprint = sprint && w && !crouch && p.food > 30.0 && !p.ads_gun;
        let mut speed = 4.3f32;
        if p.crouch { speed = 2.1; } else if p.sprint { speed = 6.6; }
        if p.ads > 0.5 { speed *= 0.62; }
        if p.in_water { speed *= 0.62; }
        let target = wish.mul(speed);
        let accel = if p.on_ground { 34.0 } else { 9.0 };
        let dv = target.sub(V3::new(p.vel.x, 0.0, p.vel.z));
        let step = accel * dt;
        let dvlen = dv.len();
        let hvel = if dvlen > step { V3::new(p.vel.x, 0.0, p.vel.z).add(dv.mul(step / dvlen)) } else { target };
        p.vel.x = hvel.x;
        p.vel.z = hvel.z;
        let pos = p.pos;
        let (support, water_depth) = self.support_height(pos.x, pos.z, pos.y);
        let was_in_water = pos.y < -0.2 && water_depth > 0.6;
        if jump && p.on_ground && !p.crouch {
            p.vel.y = 7.8;
            p.on_ground = false;
            if p.water > 2.0 { p.water -= 1.0; }
        }
        p.vel.y -= GRAVITY * dt;
        if was_in_water {
            if p.pos.y < -0.85 { p.vel.y += 26.0 * dt; }
            p.vel.y *= 1.0 - (2.6 * dt).min(0.8);
            if jump { p.vel.y = 4.2; }
        }
        let mut new_y = p.pos.y + p.vel.y * dt;
        let nx = p.pos.x + p.vel.x * dt;
        let nz = p.pos.z + p.vel.z * dt;
        let (cx, cz) = self.collide_walls(p.pos, nx, nz, 0.34, p.pos.y);
        let mut nx2 = cx;
        let mut nz2 = cz;
        let (support, water_depth) = self.support_height(nx2, nz2, p.pos.y);
        let mut fall_dmg = 0.0f32;
        if new_y <= support + 0.01 || (p.on_ground && support - p.pos.y <= 0.5) {
            if new_y <= support + 0.001 {
                if !p.on_ground && p.vel.y < -14.0 && !(water_depth > 0.6 && support < -0.5) {
                    fall_dmg = (-p.vel.y - 14.0) * 4.5;
                }
                new_y = support;
                p.vel.y = 0.0;
                p.on_ground = true;
            } else if p.on_ground {
                if support < p.pos.y - 0.05 {
                    p.on_ground = false;
                } else if support > p.pos.y + 0.01 {
                    new_y = support;
                    p.vel.y = 0.0;
                }
            }
        } else {
            p.on_ground = false;
        }
        let min_h = self.data.map.height_at(nx2, nz2);
        if new_y < min_h {
            new_y = min_h;
            p.vel.y = p.vel.y.max(0.0);
            p.on_ground = true;
        }
        let lim = 480.0;
        nx2 = clamp(nx2, -lim, lim);
        nz2 = clamp(nz2, -lim, lim);
        p.pos = V3::new(nx2, new_y, nz2);
        p.in_water = water_depth > 0.55 && p.pos.y < -0.25;
        if self.data.map.height_at(nx2, nz2) < -8.0 {
            let to_c = V3::new(-nx2, 0.0, -nz2).norm();
            p.vel.x += to_c.x * 6.0 * dt;
            p.vel.z += to_c.z * 6.0 * dt;
        }
        let hs = (p.vel.x * p.vel.x + p.vel.z * p.vel.z).sqrt();
        if p.on_ground && hs > 0.5 {
            p.step_phase += dt * hs * 1.7;
            p.bob = (p.step_phase * 2.0).sin() * 0.035 * (hs / 5.0).min(1.0);
        } else {
            p.bob *= 1.0 - (dt * 8.0).min(1.0);
        }
        if p.swing_t > 0.0 { p.swing_t = (p.swing_t - dt * 3.6).max(0.0); }
        p.flash = (p.flash - dt * 3.0).max(0.0);
        p.hit_marker = (p.hit_marker - dt * 3.0).max(0.0);
        p.recoil = (p.recoil - dt * 6.0).max(0.0);
        // classic sticky recoil: only slowly settles after the burst stops
        if self.game_time - p.last_shot > 0.24 {
            let k = (dt * 2.0).min(1.0) * 0.45;
            p.recoil_pitch -= p.recoil_pitch * k;
            p.recoil_yaw -= p.recoil_yaw * k;
        }
        p.recoil_bloom = (p.recoil_bloom - dt * 1.4).max(0.0);
        p.ads = (p.ads + if ads_in { dt * 7.0 } else { -dt * 8.0 }).clamp(0.0, 1.0);
        self.player = p;
        let is_gun = self.player.held().and_then(|s| self.data.items.get(s.item)).map(|d| d.is_ranged() && d.dmg_kind == "gun").unwrap_or(false);
        self.player.ads_gun = is_gun;
        if fall_dmg > 0.0 {
            self.hurt_player_direct(fall_dmg, "FALL");
        }
        // reload progress
        if self.player.reload_t > 0.0 {
            self.player.reload_t -= dt;
            if self.player.reload_t <= 0.0 {
                self.player.reload_t = 0.0;
                self.finish_reload();
            }
        }
        // consumable use progress
        if self.player.use_t > 0.0 {
            self.player.use_t -= dt;
            if self.player.use_t <= 0.0 {
                self.player.use_t = 0.0;
                self.finish_consumable();
            }
        }
        // --- metabolism
        let mut hurt_amt = 0.0f32;
        let night = self.sky_params().4;
        let p = &mut self.player;
        if !p.dead {
            let drain = if p.sprint { 1.5 } else { 1.0 };
            p.food = (p.food - dt * 0.42 * drain).max(0.0);
            p.water = (p.water - dt * 0.56 * drain).max(0.0);
            if p.food <= 0.0 || p.water <= 0.0 {
                hurt_amt = dt * 1.8;
                p.killed_by = "STARVATION".to_string();
            } else if p.food > 180.0 && p.water > 180.0 && p.hp < p.max_hp && self.game_time - p.last_damage_t > 5.0 {
                p.hp = (p.hp + dt * 1.4).min(p.max_hp);
            }
            let cold = night > 0.6 && !near_fire_placeholder(&self.world, p.pos);
            if cold && p.hp > 10.0 {
                p.hp -= dt * 0.22;
            }
        }
        if hurt_amt > 0.0 {
            self.hurt_player_direct(hurt_amt, "STARVATION");
        }
        if self.player.hp <= 0.0 && !self.player.dead {
            self.kill_player();
        }
    }

    pub fn ads_input(&self) -> bool {
        unsafe {
            let inp = crate::platform::G_INPUT.as_ref();
            inp.map(|i| i.buttons[1]).unwrap_or(false) && !self.any_overlay()
        }
    }

    /// Returns (ground height at x,z given feet height, water depth at x,z)
    pub fn support_height(&self, x: f32, z: f32, feet_y: f32) -> (f32, f32) {
        let map = &self.data.map;
        let th = map.height_at(x, z);
        let mut best = th;
        // building surfaces that can be walked on
        let max_step = 0.55;
        for b in &self.world.buildings {
            let top = match b.piece {
                Piece::Foundation | Piece::FoundationTri | Piece::Floor | Piece::FloorTri | Piece::Roof => Some((self.piece_top(b, x, z), b.pos.x, b.pos.z, 1.55)),
                Piece::Ramp => Some((self.piece_top(b, x, z), b.pos.x, b.pos.z, 1.6)),
                Piece::Steps => Some((self.piece_top(b, x, z), b.pos.x, b.pos.z, 1.55)),
                _ => None,
            };
            if let Some((top, bx, bz, r)) = top {
                let dx = x - bx;
                let dz = z - bz;
                if dx * dx + dz * dz <= r * r + 0.2 {
                    if top <= feet_y + max_step + 0.35 && top > best {
                        best = top;
                    }
                }
            }
        }
        // deployables: crates etc. are low obstacles - don't stand on them
        let depth = -th + if th < 0.0 { 0.0 } else { 0.0 };
        (best, if th < 0.0 { -th } else { 0.0 })
    }

    /// top surface Y for walkable pieces, plus ramp/steps interpolation
    pub fn piece_top(&self, b: &Building, x: f32, z: f32) -> f32 {
        match b.piece {
            Piece::Foundation | Piece::FoundationTri | Piece::Floor | Piece::FloorTri | Piece::Roof => b.pos.y,
            Piece::Ramp => {
                let lx = x - b.pos.x;
                let lz = z - b.pos.z;
                let (sy, cy) = b.yaw.sin_cos();
                // local z = rotate by -yaw: lz' = -lx*sy + lz*cy ... using rot_y(yaw) forward=(sin,0,cos)
                let local_z = -lx * sy + lz * cy;
                let t = clamp((local_z + 1.5) / 3.0, 0.0, 1.0);
                b.pos.y + t * 3.0
            }
            Piece::Steps => {
                let lx = x - b.pos.x;
                let lz = z - b.pos.z;
                let (sy, cy) = b.yaw.sin_cos();
                let local_z = -lx * sy + lz * cy;
                let t = clamp((local_z + 1.5) / 3.0, 0.0, 0.9999);
                let stepi = (t * 6.0).floor();
                b.pos.y + (stepi + 1.0) * 0.5
            }
            _ => b.pos.y + 3.0,
        }
    }

    /// Slide the player circle against wall-type pieces and solid deployables (doors, boxes).
    pub fn collide_walls(&self, old: V3, nx: f32, nz: f32, radius: f32, feet_y: f32) -> (f32, f32) {
        let mut x = nx;
        let mut z = nz;
        for _pass in 0..2 {
            for b in &self.world.buildings {
                let solid_wall = matches!(b.piece, Piece::Wall | Piece::Window);
                if !solid_wall {
                    continue;
                }
                if feet_y > b.pos.y + 2.85 || feet_y + 1.7 < b.pos.y {
                    continue;
                }
                // segment along local X, length 3, centred on b.pos
                let (sy, cy) = b.yaw.sin_cos();
                let hx = V3::new(cy, 0.0, -sy); // local +X in world
                let ax = b.pos.x - hx.x * 1.5;
                let az = b.pos.z - hx.z * 1.5;
                let bx = b.pos.x + hx.x * 1.5;
                let bz = b.pos.z + hx.z * 1.5;
                let (px, pz) = push_out_of_segment(x, z, ax, az, bx, bz, radius + 0.1);
                x = px;
                z = pz;
            }
            // solid deployables (boxes, doors, workbenches, furnaces)
            for d in &self.world.deployables {
                let it = &self.data.items[d.item];
                let (hx, hz, top) = deploy_collider(&it.short);
                if hx <= 0.0 {
                    continue;
                }
                if feet_y > d.pos.y + top - 0.05 {
                    continue;
                }
                let (ox, oz) = push_out_of_box(x, z, d.pos.x, d.pos.z, d.yaw, hx + radius, hz + radius);
                x = ox;
                z = oz;
            }
            // trees & rocks block a little
            for i in self.world.nodes_near(x, z, 2.2) {
                let n = &self.world.nodes[i];
                if n.alive && matches!(n.kind, NodeKind::Tree | NodeKind::Rock | NodeKind::Barrel | NodeKind::Crate) {
                    let r = n.radius + radius;
                    let dx = x - n.pos.x;
                    let dz = z - n.pos.z;
                    let d2 = dx * dx + dz * dz;
                    if d2 < r * r && d2 > 1e-6 {
                        let d = d2.sqrt();
                        // only collide if the obstacle's base is near the player's feet
                        if (n.pos.y - feet_y).abs() < 2.0 {
                            x = n.pos.x + dx / d * r;
                            z = n.pos.z + dz / d * r;
                        }
                    }
                }
            }
        }
        let _ = old;
        (x, z)
    }

    // ------------------------------------------------------------ interaction & items
    pub fn update_held_actions(&mut self, dt: f32) {
        let _ = dt;
        if self.any_overlay() || self.player.dead {
            self.ghost = None;
            return;
        }
        // E interact
        let inp = self.plat.input();
        if inp.hit('E' as usize) {
            self.interact();
        }
        let held = self.player.held();
        let held_def = held.map(|s| self.data.items[s.item].clone());
        // building planner ghost
        if let Some(d) = &held_def {
            if d.short == "building.planner" {
                self.update_ghost();
            } else {
                self.ghost = None;
            }
        } else {
            self.ghost = None;
        }
        let lmb = inp.b_pressed[0];
        let lmb_down = inp.buttons[0];
        let rmb = inp.b_pressed[1];
        if let Some(d) = held_def {
            if d.short == "building.planner" {
                if lmb {
                    self.place_building();
                }
                if rmb {
                    self.build_piece = next_piece(self.build_piece);
                    self.audio.play("click", 0.3);
                }
                return;
            }
            if d.short == "hammer" {
                if lmb && self.player.swing_t <= 0.0 {
                    self.player.swing_t = 1.0;
                    self.player.swing_kind = 0;
                    self.audio.play("swing", 0.5);
                    self.hammer_action();
                }
                return;
            }
            if d.is_ranged() {
                // reload key
                if inp.hit('R' as usize) {
                    self.start_reload();
                }
                if d.is_explosive() {
                    if lmb {
                        self.throw_item(true);
                    }
                    if rmb {
                        self.throw_item(false);
                    }
                    return;
                }
                let auto = matches!(d.short.as_str(), "rifle.ak" | "rifle.lr300" | "rifle.m39" | "smg.mp5" | "smg.2" | "smg.thompson" | "lmg.m249" | "pistol.m92" | "pistol.nailgun");
                if (auto && lmb_down) || (!auto && lmb) {
                    self.try_fire();
                }
                if rmb {
                    // quick reload
                    self.start_reload();
                }
                return;
            }
            if d.is_melee() {
                if lmb && self.player.swing_t <= 0.0 {
                    self.melee_swing(&d, 0);
                }
                if rmb && self.player.swing_t <= 0.0 && d.dmg > 0.0 {
                    // throw the weapon (rock / spear / hatchet) — consistent with the data's "thrown" attack
                    self.throw_item(false);
                }
                return;
            }
            if d.is_consumable() {
                if (lmb || rmb) && self.player.use_t <= 0.0 {
                    self.begin_consumable();
                }
                return;
            }
            if d.kind == Kind::Deploy {
                if lmb {
                    self.player.swing_kind = 2;
                    self.player.swing_t = 1.0;
                    self.place_deployable();
                }
            }
        }
    }

    pub fn hammer_action(&mut self) {
        if let Some(bi) = self.aim_building(5.0) {
            let b = &self.world.buildings[bi];
            if b.grade < 4 {
                let (it_short, amt) = b.piece.upgrade_cost(b.grade + 1);
                if let Some(it) = self.data.id(it_short) {
                    if self.player.count(it) >= amt {
                        self.player.remove_item(it, amt);
                        let nb = &mut self.world.buildings[bi];
                        nb.grade += 1;
                        nb.max_hp = Piece::grade_hp(nb.grade, nb.piece);
                        nb.hp = nb.max_hp;
                        nb.flash = 1.0;
                        self.audio.play("upgrade", 0.6);
                        let p = self.world.buildings[bi].pos;
                        self.world.particle_burst(p.add(V3::new(0.0, 0.3, 0.0)), 8, [0.9, 0.85, 0.6, 0.9], 2.0, 0.5, 0.07, 9.0, 1, &mut self.rng);
                        self.add_event(&format!("UPGRADED TO {} (-{} {})", grade_name(self.world.buildings[bi].grade).to_uppercase(), amt, self.data.items[it].name.to_uppercase()), [0.8, 1.0, 0.7]);
                        return;
                    } else {
                        self.player.toast(&format!("NEED {} {}", amt, self.data.items[it].name), [1.0, 0.6, 0.5]);
                    }
                }
            }
            let b = &mut self.world.buildings[bi];
            if b.hp < b.max_hp {
                b.hp = (b.hp + b.max_hp * 0.35).min(b.max_hp);
                b.flash = 0.6;
                self.audio.play("hitmetal", 0.4);
            }
        }
    }

    pub fn begin_consumable(&mut self) {
        let Some(slot) = self.player.held() else { return };
        let d = self.data.items[slot.item].clone();
        if d.heal > 0.0 && d.heal_time > 1.05 {
            self.player.use_t = d.heal_time;
            self.player.using_item = slot.item;
            self.player.swing_kind = 2;
            self.player.swing_t = 1.0;
            self.audio.play("heal", 0.5);
        } else {
            self.finish_consumable();
        }
    }

    pub fn finish_consumable(&mut self) {
        let item = if self.player.using_item != usize::MAX { self.player.using_item } else {
            match self.player.held() {
                Some(s) => s.item,
                None => return,
            }
        };
        self.player.using_item = usize::MAX;
        let d = self.data.items[item].clone();
        if self.player.count(item) == 0 {
            return;
        }
        let p = &mut self.player;
        if d.heal > 0.0 {
            p.hp = (p.hp + d.heal).min(p.max_hp);
            p.bleed = 0.0;
        }
        if d.food > 0.0 {
            p.food = (p.food + d.food).min(1000.0);
        }
        if d.water > 0.0 {
            p.water = (p.water + d.water).min(1000.0);
        }
        // special effects from raw data
        let short = d.short.as_str();
        if short == "antiradpills" || short == "blood" {
        } else if short == "water" || short == "waterjug" || short == "smallwaterbottle" {
            p.water = (p.water + 100.0).min(1000.0);
        } else if short == "can.beans" || short == "can.tuna" || short == "chocolate" || short == "chocholate" || short == "granolabar" || short == "apple" || short == "mushroom" || short == "corn" || short == "potato" || short == "pumpkin" {
            p.food = (p.food + 40.0).min(1000.0);
        }
        // spoiled food hurts a bit
        if short.ends_with(".spoiled") || short == "apple.spoiled" {
            p.hp = (p.hp - 2.0).max(1.0);
        }
        let name = d.name.clone();
        self.player.remove_item(item, 1);
        if d.water >= d.food && d.water > 0.0 {
            self.audio.play("drink", 0.5);
        } else {
            self.audio.play("eat", 0.5);
        }
        self.add_event(&format!("USED {}", name.to_uppercase()), [0.85, 0.95, 0.8]);
        let eye = self.eye_pos();
        self.world.particle_burst(eye.add(V3::new(0.0, -0.2, 0.0)), 4, [0.7, 0.9, 0.6, 0.8], 1.0, 0.5, 0.05, 2.0, 0, &mut self.rng);
    }

    // ------------------------------------------------------------ guns
    fn weapon_ammo(&self, d: &ItemDef) -> Option<usize> {
        if d.ammo.is_empty() {
            return None;
        }
        self.data.id(&d.ammo)
    }

    pub fn start_reload(&mut self) {
        if self.player.reload_t > 0.0 || self.player.use_t > 0.0 {
            return;
        }
        let Some(slot) = self.player.held() else { return };
        let d = self.data.items[slot.item].clone();
        if !d.is_ranged() || d.magazine == 0 {
            return;
        }
        let Some(ammo) = self.weapon_ammo(&d) else { return };
        let Some(hi) = self.player.held_index() else { return };
        let mag = self.mags[hi];
        let in_mag = if mag.0 == ammo as i32 { mag.1 as u32 } else { 0 };
        if in_mag >= d.magazine {
            return;
        }
        if self.player.count(ammo) == 0 {
            if self.player.reload_t <= 0.0 {
                self.player.toast(&format!("NO {}", self.data.items[ammo].name.to_uppercase()), [1.0, 0.7, 0.5]);
            }
            return;
        }
        self.player.reload_t = d.reload_time;
        self.player.swing_kind = 2;
        self.audio.play("reload", 0.5);
    }

    pub fn finish_reload(&mut self) {
        let Some(slot) = self.player.held() else { return };
        let d = self.data.items[slot.item].clone();
        if !d.is_ranged() || d.magazine == 0 {
            return;
        }
        let Some(ammo) = self.weapon_ammo(&d) else { return };
        let Some(hi) = self.player.held_index() else { return };
        let mut cur = if self.mags[hi].0 == ammo as i32 { self.mags[hi].1 as u32 } else { 0 };
        let need = d.magazine.saturating_sub(cur);
        let have = self.player.count(ammo);
        let take = need.min(have);
        if take > 0 {
            self.player.remove_item(ammo, take);
            cur += take;
            self.mags[hi] = (ammo as i32, cur as i32);
        }
    }

    /// OldRust-style fixed recoil patterns: mostly vertical, alternating sideways, stickier when
    /// firing fast. Compensation is the player's job (pull down / counter the sway).
    pub fn apply_recoil(&mut self, d: &ItemDef) {
        let short = d.short.as_str();
        let (v, h, run) = match short {
            "rifle.ak" => (1.15, 0.50, 3usize),
            "rifle.lr300" => (0.85, 0.55, 2),
            "rifle.m39" => (1.0, 0.40, 3),
            "rifle.semiauto" => (1.7, 0.30, 1),
            "rifle.bolt" => (2.6, 0.15, 1),
            "rifle.l96" => (2.8, 0.12, 1),
            "lmg.m249" => (1.35, 0.65, 4),
            "smg.mp5" => (0.75, 0.42, 2),
            "smg.2" => (0.9, 0.5, 2),
            "smg.thompson" => (0.95, 0.55, 3),
            "pistol.semiauto" => (1.8, 0.25, 1),
            "pistol.python" => (3.0, 0.2, 1),
            "pistol.revolver" => (2.2, 0.2, 1),
            "pistol.m92" => (1.5, 0.3, 1),
            "pistol.nailgun" => (0.7, 0.4, 2),
            "shotgun.double" => (4.2, 0.2, 1),
            "shotgun.pump" => (4.0, 0.2, 1),
            "shotgun.spas12" => (2.2, 0.35, 2),
            "shotgun.waterpipe" => (4.5, 0.25, 1),
            "pistol.eoka" => (4.5, 0.2, 1),
            "bow.hunting" | "bow.compound" | "crossbow" => (1.6, 0.15, 1),
            _ => (1.2, 0.3, 2),
        };
        if self.player.last_shot <= 0.0 || self.game_time - self.player.last_shot > 0.35 {
            self.player.pattern_i = 0;
        }
        self.player.last_shot = self.game_time;
        let i = self.player.pattern_i;
        self.player.pattern_i += 1;
        // vertical: strong at first, tapering as the pattern goes on
        let mut p = v * (1.0 - (i as f32 * 0.012).min(0.32));
        // horizontal: alternating runs
        let mut y = 0.0;
        if i >= 2 {
            let dir = if (i / run) % 2 == 0 { 1.0 } else { -1.0 };
            y = h * dir * (0.55 + self.rng.f() * 0.6);
        }
        // modifiers
        let mut scale = 1.0;
        if self.player.crouch { scale *= 0.72; }
        scale *= 1.0 - self.player.ads * 0.35;
        if !self.player.on_ground { scale *= 1.15; }
        p *= scale;
        y *= scale;
        let rad = std::f32::consts::PI / 180.0;
        self.player.recoil_pitch = (self.player.recoil_pitch + p * rad).min(0.85);
        self.player.recoil_yaw = (self.player.recoil_yaw + y * rad).clamp(-0.45, 0.45);
        self.player.recoil_bloom = (self.player.recoil_bloom + 1.0).min(6.0);
    }

    pub fn try_fire(&mut self) {
        let Some(slot) = self.player.held() else { return };
        let d = self.data.items[slot.item].clone();
        let Some(hi) = self.player.held_index() else { return };
        if self.player.reload_t > 0.0 {
            return;
        }
        if self.player.fire_cd > 0.0 {
            return;
        }
        let Some(ammo) = self.weapon_ammo(&d) else { return };
        // ensure magazine bookkeeping
        if self.mags.len() <= hi {
            self.mags.resize(36, (-1, 0));
        }
        if self.mags[hi].0 != ammo as i32 {
            self.mags[hi] = (ammo as i32, 0);
        }
        if self.mags[hi].1 <= 0 {
            self.start_reload();
            if self.player.reload_t <= 0.0 {
                // no ammo
                self.audio.play("click", 0.3);
                self.player.fire_cd = 0.25;
            }
            return;
        }
        self.mags[hi].1 -= 1;
        self.player.fire_cd = d.repeat_delay;
        self.player.swing_kind = 1;
        self.player.swing_t = 1.0;
        self.player.recoil = (self.player.recoil + 0.012).min(0.05);
        self.apply_recoil(&d);
        let spread = if self.player.crouch { 0.35 } else { 1.0 } * (1.0 - self.player.ads * 0.55);
        let shots = if d.short.starts_with("shotgun") && d.short != "shotgun.spas12" || d.short == "shotgun.spas12" { 9 } else if d.short == "pistol.eoka" { 8 } else { 1 };
        let eye = self.eye_pos();
        let fwd = self.forward();
        let right = self.right();
        let up = right.cross(fwd).norm();
        let origin = eye.add(fwd.mul(0.45)).sub(up.mul(0.08));
        let single = d.dmg / shots as f32;
        for si in 0..shots {
            let mut dir = fwd;
            if shots > 1 {
                let a = si as f32 / shots as f32 * std::f32::consts::TAU + self.rng.range(0.0, 0.6);
                let r = self.rng.range(0.02, 0.075) * spread;
                dir = fwd.add(right.mul(a.cos() * r)).add(up.mul(a.sin() * r)).norm();
            } else if spread > 0.05 {
                let r = 0.008 * spread;
                dir = fwd.add(right.mul(self.rng.range(-r, r))).add(up.mul(self.rng.range(-r, r))).norm();
            }
            if d.model == "bow" || d.model == "crossbow" {
                // physical arrow
                self.world.projectiles.push(Projectile {
                    pos: origin, vel: dir.mul(d.speed), life: 9.0, dmg: single, radius: 0.12, kind: 0, fuse: 0.0, item: slot.item, owner_player: true, stuck: false,
                });
            } else if d.model == "tube" {
                // rocket / grenade launcher
                self.world.projectiles.push(Projectile {
                    pos: origin, vel: dir.mul(50.0), life: 8.0, dmg: single, radius: 0.25, kind: 1, fuse: 0.0, item: slot.item, owner_player: true, stuck: false,
                });
            } else {
                // hitscan
                self.hitscan(origin, dir, single, d.dmg_kind == "gun");
            }
        }
        // muzzle particles
        let col = [1.0, 0.85, 0.45, 1.0];
        self.world.particle_burst(origin.add(fwd.mul(0.25)), 3, col, 1.4, 0.12, 0.045, 0.0, 0, &mut self.rng);
        // sound
        let snd = match d.short.as_str() {
            "rifle.ak" | "rifle.lr300" | "rifle.m39" => ["ak1", "ak2", "ak3", "ak4"][self.rng.int(4) as usize],
            "rifle.semiauto" | "rifle.bolt" => "ar1",
            "rifle.l96" => "sniper1",
            "lmg.m249" => "ak2",
            "smg.mp5" | "smg.2" | "smg.thompson" => "smg1",
            "pistol.python" => "revolver1",
            "pistol.revolver" => "revolver1",
            "pistol.semiauto" | "pistol.m92" | "pistol.nailgun" => "pistol1",
            "pistol.eoka" | "shotgun.waterpipe" | "shotgun.pump" | "shotgun.double" | "shotgun.spas12" => ["shotgun1", "shotgun2"][self.rng.int(2) as usize],
            "bow.hunting" | "bow.compound" | "crossbow" => "hunting1",
            "rocket.launcher" | "multiplegrenadelauncher" => "boom",
            _ => "pistol1",
        };
        self.audio.play(snd, 0.55);
        let _ = &d.wclass;
    }

    pub fn forward(&self) -> V3 {
        let (sy, cy) = (self.player.yaw + self.player.recoil_yaw).sin_cos();
        let (sp, cp) = (self.player.pitch + self.player.recoil_pitch).sin_cos();
        V3::new(sy * cp, sp, cy * cp)
    }
    pub fn right(&self) -> V3 {
        let (sy, cy) = self.player.yaw.sin_cos();
        V3::new(cy, 0.0, -sy)
    }

    /// Hitscan ray: damage the first thing hit.
    pub fn hitscan(&mut self, origin: V3, dir: V3, dmg: f32, gun: bool) {
        let max_d = 260.0;
        let mut hit_pos: Option<(f32, V3)> = None;
        // animals
        let mut best_t = max_d;
        let mut kind = 0u8; // 1 animal, 2 node, 3 building, 4 deployable
        let mut hit_idx = 0usize;
        for (i, a) in self.world.animals.iter().enumerate() {
            if a.state == AiState::Dead {
                continue;
            }
            let c = a.pos.add(V3::new(0.0, 0.8 * a.size, 0.0));
            let r = 0.75 * a.size;
            if let Some(t) = ray_sphere(origin, dir, c, r) {
                if t < best_t {
                    best_t = t;
                    kind = 1;
                    hit_idx = i;
                }
            }
        }
        // nodes
        for i in self.world.nodes_near(origin.x + dir.x * 12.0, origin.z + dir.z * 12.0, 60.0) {
            let n = &self.world.nodes[i];
            if !n.alive {
                continue;
            }
            let c = n.pos.add(V3::new(0.0, if n.kind == NodeKind::Tree { 1.6 * n.scale } else { 0.6 * n.scale }, 0.0));
            let r = match n.kind {
                NodeKind::Tree => 0.55 * n.scale,
                NodeKind::Rock => 0.95 * n.scale,
                _ => 0.45,
            };
            if let Some(t) = ray_sphere(origin, dir, c, r) {
                if t < best_t {
                    best_t = t;
                    kind = 2;
                    hit_idx = i;
                }
            }
        }
        // buildings
        for (i, b) in self.world.buildings.iter().enumerate() {
            if let Some(t) = ray_building(origin, dir, b) {
                if t < best_t {
                    best_t = t;
                    kind = 3;
                    hit_idx = i;
                }
            }
        }
        // deployables
        for (i, d) in self.world.deployables.iter().enumerate() {
            let c = d.pos.add(V3::new(0.0, 0.7, 0.0));
            if let Some(t) = ray_obb(origin, dir, c, V3::new(0.6, 0.8, 0.6), d.yaw) {
                if t < best_t {
                    best_t = t;
                    kind = 4;
                    hit_idx = i;
                }
            }
        }
        // terrain
        if let Some(t) = self.ray_terrain(origin, dir, 1.0, max_d) {
            if t < best_t {
                best_t = t;
                kind = 0;
            }
        }
        if best_t >= max_d {
            return;
        }
        let hp = origin.add(dir.mul(best_t));
        hit_pos = Some((best_t, hp));
        if let Some((_, p)) = hit_pos {
            match kind {
                1 => {
                    let a = &self.world.animals[hit_idx];
                    let mult = if a.state == AiState::Dead { 1.0 } else { 1.0 };
                    let _ = mult;
                    self.damage_animal(hit_idx, dmg, origin, gun);
                    self.player.hit_marker = 1.0;
                }
                2 => {
                    // shooting trees/rocks only does small damage; rocks can be broken with guns lightly
                    let n = &mut self.world.nodes[hit_idx];
                    if n.kind != NodeKind::Tree {
                        n.shake = 1.0;
                        self.world.particle_burst(p, 4, [0.72, 0.72, 0.74, 1.0], 2.0, 0.4, 0.05, 9.0, 1, &mut self.rng);
                    }
                }
                3 => {
                    self.damage_building(hit_idx, dmg * 0.5);
                    self.world.buildings[hit_idx].flash = 0.7;
                    self.world.particle_burst(p, 5, [0.8, 0.78, 0.7, 1.0], 2.2, 0.4, 0.05, 9.0, 1, &mut self.rng);
                    self.player.hit_marker = 1.0;
                }
                4 => {
                    self.damage_deployable(hit_idx, dmg * 0.6);
                    self.world.particle_burst(p, 5, [0.8, 0.78, 0.7, 1.0], 2.2, 0.4, 0.05, 9.0, 1, &mut self.rng);
                    self.player.hit_marker = 1.0;
                }
                _ => {
                    self.world.particle_burst(p, 5, [0.75, 0.7, 0.58, 1.0], 2.0, 0.4, 0.06, 9.0, 1, &mut self.rng);
                }
            }
        }
    }

    pub fn ray_terrain(&self, origin: V3, dir: V3, step: f32, max_d: f32) -> Option<f32> {
        let map = &self.data.map;
        let mut t = 0.0f32;
        let mut prev_above = origin.y > map.height_at(origin.x, origin.z);
        while t < max_d {
            let nt = t + step;
            let p = origin.add(dir.mul(nt));
            if p.y > 70.0 {
                t = nt;
                prev_above = true;
                continue;
            }
            let h = map.height_at(p.x, p.z);
            let above = p.y > h;
            if above != prev_above || !above {
                // refine by bisection
                let mut lo = t;
                let mut hi = nt;
                for _ in 0..8 {
                    let mid = (lo + hi) * 0.5;
                    let pm = origin.add(dir.mul(mid));
                    if pm.y > map.height_at(pm.x, pm.z) {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                return Some((lo + hi) * 0.5);
            }
            prev_above = above;
            t = nt;
            if p.x.abs() > map.world * 0.52 || p.z.abs() > map.world * 0.52 {
                break;
            }
        }
        None
    }

    // ------------------------------------------------------------ melee & throwing
    pub fn melee_swing(&mut self, d: &ItemDef, _kind: u8) {
        self.player.swing_t = 1.0;
        self.player.swing_kind = 0;
        self.audio.play("swing", 0.45);
        let reach = 2.7;
        let eye = self.eye_pos();
        let fwd = self.forward();
        let mut hit_any = false;
        // animals
        let mut best: Option<(f32, usize)> = None;
        for (i, a) in self.world.animals.iter().enumerate() {
            if a.state == AiState::Dead {
                continue;
            }
            let to = a.pos.add(V3::new(0.0, 0.5, 0.0)).sub(eye);
            let dist = to.len();
            if dist < reach + 0.8 * a.size {
                let dot = to.norm().dot(fwd);
                if dot > 0.55 || dist < 1.4 {
                    if best.map(|b| dist < b.0).unwrap_or(true) {
                        best = Some((dist, i));
                    }
                }
            }
        }
        if let Some((_, i)) = best {
            self.damage_animal(i, d.dmg, eye, false);
            self.player.hit_marker = 1.0;
            hit_any = true;
            let ap = self.world.animals[i].pos;
            self.world.particle_burst(ap.add(V3::new(0.0, 0.8, 0.0)), 5, [0.75, 0.12, 0.12, 1.0], 2.2, 0.4, 0.05, 9.0, 0, &mut self.rng);
        }
        if hit_any {
            self.player.damage_held(0.6);
            return;
        }
        // nodes
        let mut best_n: Option<(f32, usize)> = None;
        for i in self.world.nodes_near(self.player.pos.x, self.player.pos.z, 4.5) {
            let n = &self.world.nodes[i];
            if !n.alive {
                continue;
            }
            let c = n.pos.add(V3::new(0.0, if n.kind == NodeKind::Tree { 1.3 * n.scale } else { 0.55 * n.scale }, 0.0));
            let to = c.sub(eye);
            let dist = to.len();
            let r = match n.kind {
                NodeKind::Tree => 0.6 * n.scale,
                NodeKind::Rock => 0.95 * n.scale,
                _ => 0.5,
            };
            if dist < reach + r {
                let dot = to.norm().dot(fwd);
                if dot > 0.35 || dist < 1.7 {
                    if best_n.map(|b| dist < b.0).unwrap_or(true) {
                        best_n = Some((dist, i));
                    }
                }
            }
        }
        if let Some((_, i)) = best_n {
            self.gather_node(i, d);
            self.player.damage_held(0.7);
            return;
        }
        // buildings
        if let Some(bi) = self.aim_building(3.4) {
            let dmg = d.dmg.max(8.0) * 0.5;
            self.damage_building(bi, dmg);
            self.world.buildings[bi].flash = 0.7;
            let bp = self.world.buildings[bi].pos.add(V3::new(0.0, 1.0, 0.0));
            self.world.particle_burst(bp, 4, [0.8, 0.75, 0.65, 1.0], 1.8, 0.4, 0.05, 9.0, 1, &mut self.rng);
            self.audio.play("hit", 0.5);
            self.player.damage_held(0.7);
            return;
        }
        // deployables (melee can pick up / hit; ignore)
    }

    pub fn gather_node(&mut self, ni: usize, d: &ItemDef) {
        let (tool_wood, tool_stone, tool_ore) = tool_yield(&d.short, d.is_melee() || d.kind == Kind::Tool);
        let mut n = self.world.nodes[ni].clone();
        let mut events: Vec<(String, [f32; 3])> = Vec::new();
        match n.kind {
            NodeKind::Tree => {
                let amount = (tool_wood as f32).max(2.0);
                let dmg = amount.max(10.0);
                n.hp -= dmg;
                n.shake = 1.0;
                let wood = self.data.id("wood").unwrap();
                let give = amount as u32;
                self.give_or_drop(wood, give, 0.0, n.pos.add(V3::new(0.0, 1.2, 0.0)));
                let snd = if tool_wood >= 20 { "chop" } else { "hit" };
                self.audio.play(snd, 0.55);
                let c = if n.model.starts_with("tree_pine") { [0.26, 0.42, 0.22, 1.0] } else { [0.42, 0.3, 0.16, 1.0] };
                self.world.particle_burst(n.pos.add(V3::new(0.0, 1.2 * n.scale, 0.0)), 6, c, 2.4, 0.6, 0.07, 7.0, 1, &mut self.rng);
                if n.hp <= 0.0 {
                    n.alive = false;
                    n.looted = true;
                    n.respawn = 360.0;
                    let extra = (n.max_hp * 0.45) as u32;
                    self.give_or_drop(wood, extra, 0.0, n.pos.add(V3::new(0.0, 1.0, 0.0)));
                    if self.rng.f() < 0.35 {
                        if let Some(seed) = self.data.id("seed.hemp") {
                            self.give_or_drop(seed, 1, 0.0, n.pos);
                        }
                    }
                    self.world.particle_burst(n.pos.add(V3::new(0.0, 2.5 * n.scale, 0.0)), 18, [0.34, 0.5, 0.25, 1.0], 4.0, 1.2, 0.1, 5.0, 1, &mut self.rng);
                    self.audio.play("chop", 0.7);
                    events.push((format!("+{} WOOD (TREE FELLED)", give + extra), [0.85, 0.75, 0.5]));
                }
            }
            NodeKind::Rock => {
                let dmg = tool_stone.max(8) as f32;
                n.hp -= dmg;
                n.shake = 1.0;
                let stones = self.data.id("stones").unwrap();
                let give = ((tool_stone as f32) * 0.9).max(6.0) as u32;
                self.give_or_drop(stones, give, 0.0, n.pos.add(V3::new(0.0, 0.8, 0.0)));
                if n.ore != 0 && n.ore_left > 0.0 {
                    let ore_short = match n.ore { 1 => "metal.ore", 2 => "sulfur.ore", _ => "hq.metal.ore" };
                    if let Some(oi) = self.data.id(ore_short) {
                        let ore_gain = ((tool_ore as f32) * 0.8).ceil().max(4.0) as u32;
                        let gain = ore_gain.min(n.ore_left.ceil() as u32);
                        n.ore_left -= gain as f32;
                        if gain > 0 {
                            self.give_or_drop(oi, gain, 0.0, n.pos.add(V3::new(0.0, 0.8, 0.0)));
                        }
                        if n.ore_left <= 0.0 {
                            n.ore = 0;
                        }
                    }
                }
                let snd = "hitrock";
                self.audio.play(snd, 0.55);
                let oc = match n.ore { 1 => [0.85, 0.68, 0.5, 1.0], 2 => [0.95, 0.9, 0.35, 1.0], 3 => [0.7, 0.7, 0.95, 1.0], _ => [0.72, 0.72, 0.74, 1.0] };
                self.world.particle_burst(n.pos.add(V3::new(0.0, 0.7 * n.scale, 0.0)), 7, oc, 2.6, 0.5, 0.06, 9.0, 1, &mut self.rng);
                if n.hp <= 0.0 {
                    n.alive = false;
                    n.looted = true;
                    n.respawn = 420.0;
                    if n.ore != 0 && n.ore_left > 0.0 {
                        let ore_short = match n.ore { 1 => "metal.ore", 2 => "sulfur.ore", _ => "hq.metal.ore" };
                        if let Some(oi) = self.data.id(ore_short) {
                            self.give_or_drop(oi, n.ore_left.ceil() as u32, 0.0, n.pos);
                        }
                    }
                    let extra = 30 + (n.scale * 25.0) as u32;
                    self.give_or_drop(stones, extra, 0.0, n.pos);
                    self.audio.play("hitrock", 0.7);
                    events.push((format!("+{} STONES", extra), [0.8, 0.8, 0.8]));
                }
            }
            NodeKind::Hemp => {
                self.audio.play("swing", 0.4);
                n.alive = false;
                n.respawn = 150.0;
                let cloth = self.data.id("cloth").unwrap();
                let n_give = 10 + (self.rng.int(8));
                self.give_or_drop(cloth, n_give, 0.0, n.pos);
                if let Some(pf) = self.data.id("plantfiber") {
                    self.give_or_drop(pf, 6, 0.0, n.pos);
                }
                if let Some(sd) = self.data.id("seed.hemp") {
                    if self.rng.f() < 0.5 {
                        self.give_or_drop(sd, 1, 0.0, n.pos);
                    }
                }
                self.world.particle_burst(n.pos.add(V3::new(0.0, 0.5, 0.0)), 8, [0.42, 0.58, 0.3, 1.0], 2.2, 0.6, 0.06, 6.0, 1, &mut self.rng);
                events.push((format!("+{} CLOTH", n_give), [0.8, 0.9, 0.7]));
            }
            NodeKind::Bush => {
                self.audio.play("swing", 0.35);
                n.hp -= 20.0;
                if n.hp <= 0.0 {
                    n.alive = false;
                    n.respawn = 140.0;
                    let r = self.rng.int(3);
                    if let Some(bi) = self.data.id("blue.berry") {
                        self.give_or_drop(bi, 2 + r, 0.0, n.pos);
                    }
                    if let Some(bi) = self.data.id("black.berry") {
                        self.give_or_drop(bi, 1 + r, 0.0, n.pos);
                    }
                }
                self.world.particle_burst(n.pos.add(V3::new(0.0, 0.4, 0.0)), 6, [0.36, 0.5, 0.3, 1.0], 2.0, 0.5, 0.06, 7.0, 1, &mut self.rng);
            }
            NodeKind::Barrel | NodeKind::Crate => {
                let dmg = d.dmg.max(12.0) * 1.6;
                self.damage_node_loot(ni, dmg);
            }
        }
        if events.is_empty() {
            self.world.nodes[ni] = n;
        } else {
            self.world.nodes[ni] = n;
            for (e, c) in events {
                self.add_event(&e, c);
            }
        }
    }

    pub fn damage_node_loot(&mut self, ni: usize, dmg: f32) {
        let n = self.world.nodes[ni].clone();
        {
            let nb = &mut self.world.nodes[ni];
            nb.hp -= dmg;
            nb.shake = 1.0;
        }
        self.audio.play("hitmetal", 0.5);
        self.world.particle_burst(n.pos.add(V3::new(0.0, 0.6, 0.0)), 5, [0.8, 0.75, 0.6, 1.0], 2.4, 0.4, 0.05, 9.0, 1, &mut self.rng);
        if self.world.nodes[ni].hp <= 0.0 {
            let nb = &mut self.world.nodes[ni];
            nb.alive = false;
            nb.respawn = 300.0;
            self.audio.play("hit", 0.7);
            self.world.particle_burst(n.pos.add(V3::new(0.0, 0.5, 0.0)), 14, [0.7, 0.68, 0.6, 1.0], 3.4, 0.7, 0.08, 8.0, 1, &mut self.rng);
            let mut loot: Vec<(&str, u32)> = Vec::new();
            if n.kind == NodeKind::Barrel {
                loot.push(("scrap", 4 + self.rng.int(8)));
                loot.push(("lowgradefuel", 2 + self.rng.int(5)));
                if self.rng.f() < 0.35 { loot.push(("gears", 1)); }
                if self.rng.f() < 0.3 { loot.push(("metalpipe", 1 + self.rng.int(2))); }
                if self.rng.f() < 0.3 { loot.push(("cloth", 4 + self.rng.int(6))); }
                if self.rng.f() < 0.25 { loot.push(("ammo.pistol", 4 + self.rng.int(8))); }
            } else {
                loot.push(("wood", 20 + self.rng.int(30)));
                if self.rng.f() < 0.6 { loot.push(("scrap", 2 + self.rng.int(6))); }
                if self.rng.f() < 0.4 { loot.push(("cloth", 6 + self.rng.int(10))); }
                if self.rng.f() < 0.4 { loot.push(("metal.fragments", 8 + self.rng.int(15))); }
                if self.rng.f() < 0.3 { loot.push(("gears", 1)); }
                if self.rng.f() < 0.25 { loot.push(("sewingkit", 1)); }
                if self.rng.f() < 0.25 { loot.push(("ammo.rifle", 4 + self.rng.int(10))); }
                if self.rng.f() < 0.15 { loot.push(("lowgradefuel", 3 + self.rng.int(6))); }
                if self.rng.f() < 0.12 { loot.push(("techparts", 1)); }
                if self.rng.f() < 0.12 { loot.push(("metalspring", 1)); }
            }
            for (sn, cnt) in loot {
                if let Some(i) = self.data.id(sn) {
                    let pos = n.pos.add(V3::new(self.rng.range(-0.6, 0.6), 0.9, self.rng.range(-0.6, 0.6)));
                    let id = self.world.add_pickup(i, cnt, 0.0, pos, V3::new(self.rng.range(-1.8, 1.8), 3.5, self.rng.range(-1.8, 1.8)));
                    for pk in self.world.pickups.iter_mut() {
                        if pk.id == id {
                            pk.owned = true;
                            pk.age = 0.0;
                        }
                    }
                }
            }
        }
    }

    pub fn give_or_drop(&mut self, item: usize, count: u32, cond: f32, from: V3) {
        if count == 0 {
            return;
        }
        let left = self.player.add_item(&self.data, item, count, cond);
        if left > 0 {
            let pos = V3::new(self.player.pos.x + self.rng.range(-0.4, 0.4), self.player.pos.y + 1.0, self.player.pos.z + self.rng.range(-0.4, 0.4));
            let _ = from;
            let id = self.world.add_pickup(item, left, cond, pos, V3::new(self.rng.range(-1.5, 1.5), 3.2, self.rng.range(-1.5, 1.5)));
            for pk in self.world.pickups.iter_mut() {
                if pk.id == id {
                    pk.owned = true;
                    pk.age = 0.0;
                }
            }
        }
    }

    pub fn throw_item(&mut self, is_explosive: bool) {
        let Some(slot) = self.player.held() else { return };
        let d = self.data.items[slot.item].clone();
        let Some(hi) = self.player.held_index() else { return };
        let eye = self.eye_pos();
        let fwd = self.forward();
        let charge = if is_explosive { d.short.starts_with("explosive") } else { false };
        if charge {
            // satchel / timed charge: toss a short distance, lands & detonates on fuse
            let origin = eye.add(fwd.mul(0.6));
            let vel = fwd.mul(7.0).add(V3::new(0.0, 2.2, 0.0));
            let fuse = if d.short == "explosive.timed" { 3.0 } else { 6.0 };
            self.world.projectiles.push(Projectile { pos: origin, vel, life: fuse + 0.5, dmg: d.dmg, radius: 6.0, kind: 2, fuse, item: slot.item, owner_player: true, stuck: false });
            self.player.remove_item(slot.item, 1);
            self.player.swing_kind = 2;
            self.player.swing_t = 1.0;
            self.audio.play("swing", 0.5);
            return;
        }
        if d.is_explosive() {
            // direct throw (F1 / beancan): flies, explodes on impact
            let origin = eye.add(fwd.mul(0.6));
            let vel = fwd.mul(16.0).add(V3::new(0.0, 3.0, 0.0)).add(V3::new(self.player.vel.x, 0.0, self.player.vel.z));
            let radius = if d.short == "grenade.beancan" { 3.0 } else { 4.0 };
            self.world.projectiles.push(Projectile { pos: origin, vel, life: 6.0, dmg: d.dmg, radius, kind: 2, fuse: 3.0, item: slot.item, owner_player: true, stuck: false });
            self.player.remove_item(slot.item, 1);
            self.player.swing_kind = 2;
            self.player.swing_t = 1.0;
            self.audio.play("swing", 0.5);
            return;
        }
        // throw the equipped tool/weapon (rock, spear, hatchet...)
        let origin = eye.add(fwd.mul(0.5));
        let vel = fwd.mul(d.speed.max(18.0)).add(V3::new(0.0, 1.6, 0.0)).add(V3::new(self.player.vel.x, 0.0, self.player.vel.z));
        self.world.projectiles.push(Projectile { pos: origin, vel, life: 8.0, dmg: d.dmg.max(10.0), radius: 0.3, kind: 3, fuse: 0.0, item: slot.item, owner_player: true, stuck: false });
        // remove 1 from inventory (if last one, hotbar entry clears)
        self.player.remove_item(slot.item, 1);
        self.player.swing_kind = 2;
        self.player.swing_t = 1.0;
        self.audio.play("swing", 0.55);
        let _ = hi;
    }

    // ------------------------------------------------------------ damage & death
    pub fn damage_animal(&mut self, idx: usize, dmg: f32, from: V3, _gun: bool) {
        let (species, pos, dead) = {
            let a = &self.world.animals[idx];
            (a.species, a.pos, a.state == AiState::Dead)
        };
        if dead {
            return;
        }
        let (_, _, _, _, _, _, snd) = species.info();
        let (flee_only, aggro) = match species {
            Species::Boar | Species::Stag | Species::Chicken => (true, 0.0),
            Species::Wolf | Species::Bear => (false, 28.0),
        };
        let mut died = false;
        {
            let a = &mut self.world.animals[idx];
            a.hp -= dmg;
            a.flash = 1.0;
            let to_p = V3::new(from.x - pos.x, 0.0, from.z - pos.z);
            if a.hp <= 0.0 {
                a.state = AiState::Dead;
                a.timer = 0.0;
                died = true;
            } else if flee_only {
                let d = if to_p.len() > 0.01 { to_p.norm() } else { V3::new(1.0, 0.0, 0.0) };
                a.state = AiState::Flee;
                a.target = V3::new(a.pos.x - d.x * 14.0, 0.0, a.pos.z - d.z * 14.0);
                a.timer = 6.0;
            } else {
                // aggro: chase the player
                a.state = AiState::Chase;
                let _ = aggro;
            }
        }
        self.audio.play(snd, 0.5);
        self.world.particle_burst(pos.add(V3::new(0.0, 0.8, 0.0)), 4, [0.7, 0.1, 0.1, 1.0], 2.2, 0.4, 0.05, 9.0, 0, &mut self.rng);
        if died {
            self.kill_animal(idx);
        }
    }

    pub fn kill_animal(&mut self, idx: usize) {
        let (species, pos) = {
            let a = &self.world.animals[idx];
            (a.species, a.pos)
        };
        self.player.kills += 1;
        self.player.xp += match species { Species::Bear => 20.0, Species::Wolf => 12.0, Species::Boar | Species::Stag => 8.0, Species::Chicken => 2.0 };
        let meat_short = species.meat();
        let meat = self.data.id(meat_short);
        let mut drops: Vec<(usize, u32)> = Vec::new();
        let (n_meat, n_fat, n_cloth, n_leather, n_bone) = match species {
            Species::Boar => (5 + self.rng.int(3), 2 + self.rng.int(2), 4 + self.rng.int(3), 0, 2),
            Species::Wolf => (4 + self.rng.int(3), 2 + self.rng.int(2), 3 + self.rng.int(4), 0, 2),
            Species::Bear => (9 + self.rng.int(5), 4 + self.rng.int(4), 8 + self.rng.int(6), 2 + self.rng.int(3), 4),
            Species::Stag => (7 + self.rng.int(5), 2 + self.rng.int(3), 5 + self.rng.int(4), 1 + self.rng.int(3), 4),
            Species::Chicken => (1, 0, 2 + self.rng.int(2), 0, 0),
        };
        if let Some(m) = meat {
            drops.push((m, n_meat));
        }
        if let Some(i) = self.data.id("fat.animal") {
            drops.push((i, n_fat));
        }
        if let Some(i) = self.data.id("cloth") {
            drops.push((i, n_cloth));
        }
        if let Some(i) = self.data.id("leather") {
            drops.push((i, n_leather));
        }
        if let Some(i) = self.data.id("bone.fragments") {
            drops.push((i, n_bone));
        }
        if let Some(i) = self.data.id("skull.wolf") {
            if matches!(species, Species::Wolf | Species::Bear) && self.rng.f() < 0.3 {
                drops.push((i, 1));
            }
        }
        for (item, count) in drops {
            if count == 0 {
                continue;
            }
            let d = self.data.items[item].clone();
            let id = self.world.add_pickup(item, count, d.cond_max, V3::new(pos.x + self.rng.range(-0.3, 0.3), pos.y + 0.7, pos.z + self.rng.range(-0.3, 0.3)), V3::new(self.rng.range(-2.0, 2.0), 3.6, self.rng.range(-2.0, 2.0)));
            for pk in self.world.pickups.iter_mut() {
                if pk.id == id {
                    pk.owned = true;
                    pk.age = 0.0;
                }
            }
        }
        self.world.particle_burst(pos.add(V3::new(0.0, 0.7, 0.0)), 12, [0.6, 0.1, 0.1, 1.0], 3.0, 0.7, 0.07, 8.0, 0, &mut self.rng);
        self.add_event(&format!("KILLED {} (+{} XP)", species.name().to_uppercase(), match species { Species::Bear => 20, Species::Wolf => 12, Species::Boar | Species::Stag => 8, Species::Chicken => 2 }), [1.0, 0.85, 0.55]);
    }

    fn hurt_player(&mut self, dmg: f32, src: &str) {
        let prot = self.player.armor_protect(&self.data);
        let real = dmg * (1.0 - prot);
        self.hurt_player_direct(real, src);
    }
    fn hurt_player_direct(&mut self, dmg: f32, src: &str) {
        if self.player.dead || self.debug {
            return;
        }
        let p = &mut self.player;
        p.hp -= dmg;
        p.flash = 1.0;
        p.last_damage_t = self.game_time;
        if p.hp < 0.0 {
            p.hp = 0.0;
        }
        p.killed_by = src.to_string();
    }
    pub fn receive_animal_hit(&mut self, dmg: f32, name: &str) {
        self.audio.play("hurt", 0.55);
        self.player.flash = 1.0;
        self.hurt_player(dmg, name);
        if self.player.hp <= 0.0 && !self.player.dead {
            self.kill_player();
        }
    }

    pub fn kill_player(&mut self) {
        let pos = self.player.pos;
        let ground = self.data_ground(pos.x, pos.z);
        let p = &mut self.player;
        p.dead = true;
        p.respawn_t = 0.0;
        p.hp = 0.0;
        // drop a backpack with everything
        let mut items = Vec::new();
        for s in p.inv.iter() {
            if !s.is_empty() {
                items.push((s.item, s.count, s.cond));
            }
        }
        for b in p.bar.iter() {
            let _ = b;
        }
        if !items.is_empty() {
            let id = self.world.new_id();
            self.world.backpacks.push(Backpack { id, pos: V3::new(pos.x, ground + 0.1, pos.z), age: 0.0, items });
        }
        for i in 0..36 {
            p.inv[i] = Slot::empty();
        }
        p.bar = [usize::MAX; 6];
        p.sync_bar();
        p.death_marker = Some(DeathMarker { pos, t: self.game_time });
        p.craft.clear();
        self.audio.play("death", 0.6);
        self.plat.set_capture(false);
        self.close_overlays_silent();
    }

    fn data_ground(&self, x: f32, z: f32) -> f32 {
        self.data.map.height_at(x, z).max(0.0)
    }

    pub fn close_overlays_silent(&mut self) {
        self.inv_open = false;
        self.craft_open = false;
        self.map_open = false;
        self.loot = None;
        self.help_open = false;
        if let Some(sl) = self.cursor_item.take() {
            // drop cursor item on the ground
            let pos = V3::new(self.player.pos.x, self.player.pos.y + 1.0, self.player.pos.z);
            let id = self.world.add_pickup(sl.item, sl.count, sl.cond, pos, V3::new(self.rng.range(-1.0, 1.0), 2.5, self.rng.range(-1.0, 1.0)));
            for pk in self.world.pickups.iter_mut() {
                if pk.id == id {
                    pk.owned = true;
                }
            }
        }
    }

    pub fn respawn(&mut self) {
        let p = &mut self.player;
        let sp = p.spawn_pos;
        let y = self.data.map.height_at(sp.x, sp.z).max(0.5);
        p.pos = V3::new(sp.x, y + 0.1, sp.z);
        p.vel = V3::ZERO;
        p.hp = p.max_hp;
        p.food = 350.0;
        p.water = 350.0;
        p.dead = false;
        p.respawn_t = 0.0;
        p.bleed = 0.0;
        p.flash = 0.0;
        for i in 0..36 {
            p.inv[i] = Slot::empty();
        }
        p.bar = [usize::MAX; 6];
        let rock = self.data.id("rock").unwrap_or(0);
        let torch = self.data.id("torch").unwrap_or(0);
        p.inv[0] = Slot::new(rock, 1, 100.0);
        p.inv[1] = Slot::new(torch, 1, 50.0);
        p.bar[0] = rock;
        p.bar[1] = torch;
        p.active = 0;
        p.spawn_pos = V3::new(sp.x, y, sp.z);
        self.mags = vec![(-1, 0); 36];
        self.plat.set_capture(true);
        self.audio.play("pickup", 0.5);
    }

    // ------------------------------------------------------------ geometry queries
    pub fn aim_building(&self, max_dist: f32) -> Option<usize> {
        let o = self.eye_pos();
        // allow a slight downward bias when close
        let dir = self.forward();
        let mut best: Option<(f32, usize)> = None;
        for (i, b) in self.world.buildings.iter().enumerate() {
            if let Some(t) = ray_building(o, dir, b) {
                if t <= max_dist && best.map(|x| t < x.0).unwrap_or(true) {
                    best = Some((t, i));
                }
            }
        }
        best.map(|x| x.1)
    }

    /// Terrain/build target for placing pieces.
    pub fn build_aim(&self) -> (V3, Option<usize>) {
        let o = self.eye_pos();
        let dir = self.forward();
        // 1) building hit
        let mut best_b: Option<(f32, usize)> = None;
        for (i, b) in self.world.buildings.iter().enumerate() {
            if let Some(t) = ray_building(o, dir, b) {
                if t <= REACH && best_b.map(|x| t < x.0).unwrap_or(true) {
                    best_b = Some((t, i));
                }
            }
        }
        // 2) terrain hit
        let th = self.ray_terrain(o, dir, 0.25, REACH);
        match (best_b, th) {
            (Some((tb, i)), Some(tt)) if tt < tb => (o.add(dir.mul(tt)), None),
            (Some((tb, i)), _) => (o.add(dir.mul(tb)), Some(i)),
            (None, Some(tt)) => (o.add(dir.mul(tt)), None),
            (None, None) => {
                let flat = V3::new(dir.x, 0.0, dir.z);
                let d = if flat.len() > 0.01 { flat.norm() } else { V3::new(0.0, 0.0, 1.0) };
                let tgt = self.player.pos.add(d.mul(4.5));
                let y = self.data.map.height_at(tgt.x, tgt.z).max(self.player.pos.y - 1.0);
                (V3::new(tgt.x, y, tgt.z), None)
            }
        }
    }

    pub fn update_ghost(&mut self) {
        let (hit, hit_b) = self.build_aim();
        let piece = self.build_piece;
        let cell = |x: f32, z: f32| V3::new((x / 3.0).round() * 3.0, 0.0, (z / 3.0).round() * 3.0);
        let mut pos;
        let mut yaw = 0.0f32;
        match piece {
            Piece::Foundation | Piece::FoundationTri => {
                let c = cell(hit.x, hit.z);
                let y = self.terrain_cell_max(c.x, c.z);
                pos = V3::new(c.x, y, c.z);
                // foundations can't float far above existing terrain
            }
            Piece::Floor | Piece::FloorTri => {
                let c = cell(hit.x, hit.z);
                let y = if let Some(bi) = hit_b {
                    self.piece_top(&self.world.buildings[bi], hit.x, hit.z)
                } else {
                    self.terrain_cell_max(c.x, c.z)
                };
                pos = V3::new(c.x, y, c.z);
            }
            Piece::Ramp | Piece::Roof | Piece::Steps => {
                let c = cell(hit.x, hit.z);
                let y = if let Some(bi) = hit_b {
                    self.piece_top(&self.world.buildings[bi], hit.x, hit.z)
                } else {
                    self.terrain_cell_max(c.x, c.z)
                };
                pos = V3::new(c.x, y, c.z);
                yaw = ((self.player.yaw + std::f32::consts::FRAC_PI_4) / std::f32::consts::FRAC_PI_2).floor() * std::f32::consts::FRAC_PI_2;
            }
            _ => {
                // walls on cell edges
                let ix = (hit.x / 3.0).round();
                let iz = (hit.z / 3.0).round();
                let xw = (ix - 0.5) * 3.0;
                let xe = (ix + 0.5) * 3.0;
                let zn = (iz - 0.5) * 3.0;
                let zs = (iz + 0.5) * 3.0;
                let dw = (hit.x - xw).abs();
                let de = (hit.x - xe).abs();
                let dn = (hit.z - zn).abs();
                let ds = (hit.z - zs).abs();
                let m = dw.min(de).min(dn).min(ds);
                let (wx, wz, along_z) = if m == dw {
                    (xw, iz * 3.0, true)
                } else if m == de {
                    (xe, iz * 3.0, true)
                } else if m == dn {
                    (ix * 3.0, zn, false)
                } else {
                    (ix * 3.0, zs, false)
                };
                yaw = if along_z { std::f32::consts::FRAC_PI_2 } else { 0.0 };
                // choose level: nearest floor level around the aim height
                let level = self.choose_wall_level(wx, wz, hit.y);
                pos = V3::new(wx, level, wz);
            }
        }
        let _ = &mut pos;
        // dedupe check
        let mut exists = false;
        for b in &self.world.buildings {
            if b.piece == piece && b.pos.dist(pos) < 1.2 {
                if matches!(piece, Piece::Wall | Piece::Doorway | Piece::Window) {
                    let same_orient = (wrap_angle(b.yaw - yaw)).abs() < 0.3;
                    if same_orient && (b.pos.y - pos.y).abs() < 0.5 {
                        exists = true;
                    }
                } else {
                    exists = true;
                }
            }
        }
        let (it_short, amt) = piece.base_cost();
        let it = self.data.id(it_short).unwrap_or(0);
        let valid = !exists && self.player.count(it) >= amt;
        self.ghost = Some(Ghost { piece, pos, yaw, valid, cost_item: it, cost: amt, replace_idx: -1 });
    }

    pub fn terrain_cell_max(&self, cx: f32, cz: f32) -> f32 {
        let map = &self.data.map;
        let mut m = f32::MIN;
        for dx in [-1.45f32, 0.0, 1.45] {
            for dz in [-1.45f32, 0.0, 1.45] {
                m = m.max(map.height_at(cx + dx, cz + dz));
            }
        }
        m
    }

    pub fn choose_wall_level(&self, wx: f32, wz: f32, aim_y: f32) -> f32 {
        let mut cands: Vec<f32> = Vec::new();
        cands.push(self.data.map.height_at(wx, wz).max(0.0));
        for b in &self.world.buildings {
            if b.pos.xz_dist(wx, wz) < 4.2 {
                if matches!(b.piece, Piece::Foundation | Piece::FoundationTri | Piece::Floor | Piece::FloorTri) {
                    cands.push(b.pos.y);
                }
            }
        }
        // choose the candidate whose wall midpoint is nearest the aim height
        cands.into_iter().min_by(|a, b| ((*a + 1.4) - aim_y).abs().partial_cmp(&((*b + 1.4) - aim_y).abs()).unwrap()).unwrap_or(0.0)
    }

    pub fn place_building(&mut self) {
        let Some(g) = self.ghost.clone() else { return };
        if !g.valid {
            if self.player.count(g.cost_item) < g.cost {
                self.player.toast(&format!("NEED {} {}", g.cost, self.data.items[g.cost_item].name.to_uppercase()), [1.0, 0.6, 0.5]);
                self.audio.play("click", 0.25);
            }
            return;
        }
        self.player.remove_item(g.cost_item, g.cost);
        let id = self.world.new_id();
        let hp = Piece::grade_hp(0, g.piece);
        self.world.buildings.push(Building { id, piece: g.piece, pos: g.pos, yaw: g.yaw, grade: 0, hp, max_hp: hp, flash: 1.0 });
        self.audio.play("place", 0.55);
        self.world.particle_burst(g.pos.add(V3::new(0.0, 0.3, 0.0)), 6, [0.8, 0.72, 0.58, 0.9], 1.8, 0.5, 0.06, 8.0, 1, &mut self.rng);
        self.player.swing_kind = 2;
        self.player.swing_t = 0.8;
        self.update_ghost();
    }

    pub fn damage_building(&mut self, bi: usize, dmg: f32) {
        let mult = match self.world.buildings[bi].grade { 0 => 2.0, 1 => 1.0, 2 => 0.6, 3 => 0.35, _ => 0.2 };
        let b = &mut self.world.buildings[bi];
        b.hp -= dmg * mult;
        if b.hp <= 0.0 {
            let pos = b.pos;
            let piece = b.piece;
            let yaw = b.yaw;
            let grade = b.grade;
            self.world.buildings.remove(bi);
            self.audio.play("hit", 0.6);
            self.world.particle_burst(pos.add(V3::new(0.0, 0.8, 0.0)), 16, [0.75, 0.7, 0.6, 1.0], 3.2, 0.8, 0.09, 8.0, 1, &mut self.rng);
            // refund 50% of the base cost
            let (sn, amt) = piece.base_cost();
            if let Some(it) = self.data.id(sn) {
                let _ = (yaw, grade, amt);
                self.give_or_drop(it, (amt / 2).max(1), 0.0, pos);
            }
        }
    }

    pub fn damage_deployable(&mut self, di: usize, dmg: f32) {
        let d = &mut self.world.deployables[di];
        d.hp -= dmg;
        if d.hp <= 0.0 {
            let item = d.item;
            let pos = d.pos;
            let flash_items = d.items.clone();
            self.world.deployables.remove(di);
            // return stored items
            for (it, cnt) in flash_items {
                if cnt > 0 {
                    let id = self.world.add_pickup(it, cnt, 0.0, V3::new(pos.x, pos.y + 0.5, pos.z), V3::new(self.rng.range(-1.5, 1.5), 3.0, self.rng.range(-1.5, 1.5)));
                    for pk in self.world.pickups.iter_mut() {
                        if pk.id == id { pk.owned = true; pk.age = 0.0; }
                    }
                }
            }
            self.audio.play("hit", 0.6);
            self.world.particle_burst(pos.add(V3::new(0.0, 0.5, 0.0)), 14, [0.75, 0.68, 0.55, 1.0], 3.0, 0.7, 0.08, 8.0, 1, &mut self.rng);
            self.give_or_drop(item, 1, 0.0, pos);
        }
    }

    // ------------------------------------------------------------ deployables
    pub fn place_deployable(&mut self) {
        let Some(slot) = self.player.held() else { return };
        let d = self.data.items[slot.item].clone();
        // find a spot on terrain or floor in front of the player
        let (hit, hit_b) = self.build_aim();
        let mut y = self.data.map.height_at(hit.x, hit.z);
        if let Some(bi) = hit_b {
            let b = &self.world.buildings[bi];
            if matches!(b.piece, Piece::Foundation | Piece::FoundationTri | Piece::Floor | Piece::FloorTri | Piece::Roof) {
                y = self.piece_top(b, hit.x, hit.z);
            }
        }
        if y < 0.05 {
            self.player.toast("CAN'T PLACE IN WATER", [1.0, 0.7, 0.5]);
            return;
        }
        let max_range = 6.0;
        let mut pos = V3::new(hit.x, y, hit.z);
        if pos.dist(self.player.pos.add(V3::new(0.0, 1.0, 0.0))) > max_range + 1.0 {
            let f = self.forward();
            let flat = V3::new(f.x, 0.0, f.z);
            let dirn = if flat.len() > 0.01 { flat.norm() } else { V3::new(0.0, 0.0, 1.0) };
            let p = self.player.pos.add(dirn.mul(2.6));
            pos = V3::new(p.x, self.data.map.height_at(p.x, p.z).max(0.05), p.z);
        }
        // keep distance from the player and other deployables
        for other in &self.world.deployables {
            if other.pos.dist2(pos) < 0.7 * 0.7 {
                let away = pos.sub(other.pos);
                let dirn = if away.len() > 0.01 { away.norm() } else { V3::new(1.0, 0.0, 0.0) };
                pos = pos.add(dirn.mul(0.9));
                pos.y = self.data.map.height_at(pos.x, pos.z).max(0.05);
            }
        }
        let yaw = (self.player.yaw + std::f32::consts::PI).atan2(0.0) * 0.0 + self.player.yaw;
        let id = self.world.new_id();
        let max_hp = if d.cond_max > 1.0 { d.cond_max } else { 100.0 };
        // preserve furnace/box content of a workbench tier
        let level = match d.short.as_str() { "workbench1" => 1, "workbench2" => 2, "workbench3" => 3, _ => 0 };
        self.world.deployables.push(Deployable {
            id, item: slot.item, pos, yaw, hp: max_hp, max_hp, lit: false, fuel: 0.0, open: false,
            items: Vec::new(), prog: 0.0, flash: 1.0, out: Vec::new(), level,
        });
        self.player.remove_item(slot.item, 1);
        self.audio.play("place", 0.55);
        self.world.particle_burst(pos.add(V3::new(0.0, 0.2, 0.0)), 6, [0.8, 0.75, 0.6, 0.9], 1.6, 0.5, 0.06, 8.0, 1, &mut self.rng);
        self.add_event(&format!("PLACED {}", d.name.to_uppercase()), [0.85, 0.95, 0.75]);
    }

    pub fn update_deployables(&mut self, dt: f32) {
        let mut near_wb = 0u8;
        let mut near_fire = false;
        let ppos = self.player.pos;
        for d in self.world.deployables.iter_mut() {
            d.flash = (d.flash - dt * 3.0).max(0.0);
            let it = &self.data.items[d.item];
            let short = it.short.as_str();
            let dist = d.pos.dist(ppos);
            if dist < 4.5 {
                match short {
                    "workbench1" => near_wb = near_wb.max(1),
                    "workbench2" => near_wb = near_wb.max(2),
                    "workbench3" => near_wb = near_wb.max(3),
                    _ => {}
                }
            }
            if short == "campfire" || short == "furnace" || short == "furnace.large" || short == "fireplace.stone" || short == "bbq" {
                let is_campfire = short == "campfire" || short == "fireplace.stone" || short == "bbq";
                if d.lit {
                    if dist < 6.0 {
                        near_fire = true;
                    }
                    // fuel burn
                    d.fuel -= dt;
                    if d.fuel <= 0.0 {
                        d.fuel = 0.0;
                        d.lit = false;
                    } else if d.fuel < 1.0 && !d.items.is_empty() {
                        // auto-feed fuel from storage
                        if let Some(pi) = d.items.iter().position(|(i, c)| *c > 0 && self.data.items[*i].fuel) {
                            d.items[pi].1 -= 1;
                            d.fuel += if is_campfire { 8.0 } else { 12.0 };
                            if d.items[pi].1 == 0 { d.items.remove(pi); }
                        }
                    }
                    // smelting / cooking
                    let rate = if short == "furnace" { 0.55 } else if short == "furnace.large" { 0.4 } else { 0.80 };
                    d.prog += dt;
                    if d.prog >= rate {
                        d.prog = 0.0;
                        if let Some(pi) = d.items.iter().position(|(i, c)| *c > 0 && smelt_recipe(&self.data.items[*i].short).is_some()) {
                            let in_item = d.items[pi].0;
                            let (out_short, out_n) = smelt_recipe(&self.data.items[in_item].short).unwrap();
                            // campfires only cook food
                            if is_campfire && !self.data.items[in_item].short.contains("meat") && !self.data.items[in_item].short.starts_with("fish") && in_item != self.data.id("chicken.raw").unwrap_or(usize::MAX) {
                                d.prog = rate;
                            } else {
                                d.items[pi].1 -= 1;
                                if d.items[pi].1 == 0 { d.items.remove(pi); }
                                if let Some(oi) = self.data.id(out_short) {
                                    add_to_vec(&mut d.out, oi, out_n);
                                }
                            }
                        }
                    }
                }
            }
            if let Some(it) = self.data.items.get(d.item) {
                let _ = it;
            }
        }
        self.player.near_workbench = near_wb;
        self.player.near_campfire = near_fire;
    }

    pub fn update_nodes(&mut self, dt: f32) {
        for n in self.world.nodes.iter_mut() {
            if n.shake > 0.0 {
                n.shake = (n.shake - dt * 4.0).max(0.0);
            }
            if !n.alive && n.respawn > 0.0 {
                n.respawn -= dt;
                if n.respawn <= 0.0 {
                    n.alive = true;
                    if n.kind == NodeKind::Rock {
                        n.hp = n.max_hp;
                        n.looted = false;
                        // ore partially regenerates
                        if n.ore != 0 {
                            n.ore_left = match n.ore { 1 => 140.0, 2 => 120.0, _ => 60.0 };
                        }
                    } else if n.kind == NodeKind::Tree {
                        n.hp = n.max_hp;
                        n.looted = false;
                    } else {
                        n.hp = n.max_hp;
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------ projectiles
    pub fn update_projectiles(&mut self, dt: f32) {
        let mut i = 0;
        let mut explosions: Vec<(V3, f32, f32)> = Vec::new();
        let mut pending_animal_hits: Vec<(usize, f32, V3, bool)> = Vec::new();
        let mut pending_building_hits: Vec<(usize, f32)> = Vec::new();
        let map = &self.data.map;
        while i < self.world.projectiles.len() {
            let pr = self.world.projectiles[i];
            let mut pr = pr;
            let mut remove = false;
            pr.life -= dt;
            let gravity = match pr.kind { 0 => 12.0, 1 => 1.5, 2 => 14.0, _ => 18.0 };
            pr.vel.y -= gravity * dt;
            if pr.kind == 2 {
                pr.fuse -= dt;
                if pr.fuse <= 0.0 {
                    explosions.push((pr.pos, pr.dmg, pr.radius.max(3.0)));
                    remove = true;
                }
            }
            if !remove {
                let steps = 4;
                let sdt = dt / steps as f32;
                for _ in 0..steps {
                    let np = pr.pos.add(pr.vel.mul(sdt));
                    // terrain
                    let h = map.height_at(np.x, np.z);
                    if np.y <= h {
                        if pr.kind == 2 {
                            explosions.push((np, pr.dmg, pr.radius.max(3.0)));
                            remove = true;
                        } else if pr.kind == 0 {
                            // stick in ground briefly
                            pr.stuck = true;
                            pr.pos = V3::new(np.x, h + 0.05, np.z);
                            pr.vel = V3::ZERO;
                            pr.life = pr.life.min(8.0);
                        } else if pr.kind == 1 {
                            explosions.push((np, pr.dmg, pr.radius.max(4.0)));
                            remove = true;
                        } else {
                            // thrown tool lands: drop as pickup
                            if let Some(it) = self.data.items.get(pr.item) {
                                let d = it.clone();
                                let id = self.world.add_pickup(pr.item, 1, d.cond_max, V3::new(np.x, h + 0.3, np.z), V3::ZERO);
                                for pk in self.world.pickups.iter_mut() { if pk.id == id { pk.owned = true; pk.age = 0.0; } }
                            }
                            remove = true;
                        }
                        break;
                    }
                    // animals
                    if pr.kind != 2 && pr.life < 7.9 {
                        let mut hit_a: Option<usize> = None;
                        for (ai, a) in self.world.animals.iter().enumerate() {
                            if a.state == AiState::Dead {
                                continue;
                            }
                            let c = a.pos.add(V3::new(0.0, 0.7 * a.size, 0.0));
                            if np.dist(c) < 0.6 * a.size + pr.radius {
                                hit_a = Some(ai);
                                break;
                            }
                        }
                        if let Some(ai) = hit_a {
                            if pr.kind == 1 {
                                explosions.push((np, pr.dmg, pr.radius.max(3.5)));
                            } else {
                                pending_animal_hits.push((ai, pr.dmg, pr.pos, pr.kind == 0));
                            }
                            remove = true;
                            break;
                        }
                        // buildings
                        let mut hit_b: Option<(usize, f32)> = None;
                        {
                            let dnorm = pr.vel.norm();
                            for (bi, b) in self.world.buildings.iter().enumerate() {
                                if b.pos.dist2(np) > 12.0 {
                                    continue;
                                }
                                if let Some(t) = ray_building(pr.pos, dnorm, b) {
                                    if t < pr.vel.len() * sdt + 0.4 {
                                        hit_b = Some((bi, t));
                                    }
                                }
                            }
                        }
                        if let Some((bi, _)) = hit_b {
                            if pr.kind == 0 || pr.kind == 3 {
                                pending_building_hits.push((bi, pr.dmg * 0.4));
                                remove = true;
                                break;
                            } else {
                                explosions.push((np, pr.dmg, pr.radius.max(3.5)));
                                remove = true;
                                break;
                            }
                        }
                    }
                    pr.pos = np;
                }
            }
            if pr.kind == 0 || pr.kind == 3 {
                // arrow/tool trail particles occasionally
            }
            if remove || pr.life <= 0.0 {
                if pr.kind == 2 && pr.fuse <= 0.0 && !explosions.iter().any(|e| e.0.dist(pr.pos) < 0.5) {
                    explosions.push((pr.pos, pr.dmg, pr.radius.max(3.0)));
                }
                self.world.projectiles.remove(i);
            } else {
                self.world.projectiles[i] = pr;
                i += 1;
            }
        }
        for (ai, dmg, from, is_arrow) in pending_animal_hits {
            if ai < self.world.animals.len() {
                self.damage_animal(ai, dmg, from, is_arrow);
            }
        }
        for (bi, dmg) in pending_building_hits {
            if bi < self.world.buildings.len() {
                self.damage_building(bi, dmg);
                if bi < self.world.buildings.len() {
                    self.world.buildings[bi].flash = 0.6;
                }
            }
        }
        for (pos, dmg, radius) in explosions {
            self.explode(pos, dmg, radius);
        }
    }

    pub fn explode(&mut self, pos: V3, dmg: f32, radius: f32) {
        self.audio.play("boom", 0.85);
        self.world.particle_burst(pos, 36, [1.0, 0.62, 0.22, 1.0], 7.0, 0.9, 0.14, 4.0, 0, &mut self.rng);
        self.world.particle_burst(pos, 22, [0.35, 0.33, 0.32, 1.0], 4.5, 1.4, 0.2, -0.5, 0, &mut self.rng);
        self.world.particle_burst(pos, 14, [0.6, 0.52, 0.4, 1.0], 6.0, 1.0, 0.08, 9.0, 1, &mut self.rng);
        // animals
        let mut kills: Vec<(usize, f32)> = Vec::new();
        for (i, a) in self.world.animals.iter().enumerate() {
            if a.state == AiState::Dead {
                continue;
            }
            let d = a.pos.add(V3::new(0.0, 0.6, 0.0)).dist(pos);
            if d < radius + 1.0 {
                let f = (1.0 - d / (radius + 1.0)).clamp(0.2, 1.0);
                kills.push((i, dmg * (0.5 + 1.3 * f)));
            }
        }
        for (i, dd) in kills {
            self.damage_animal(i, dd, pos, true);
        }
        // buildings
        let nb = self.world.buildings.len();
        let mut bd: Vec<(usize, f32)> = Vec::new();
        for i in 0..nb {
            let b = &self.world.buildings[i];
            let c = b.pos.add(V3::new(0.0, 1.2, 0.0));
            let d = c.dist(pos);
            if d < radius + 1.9 {
                // check for cover: a wall between the blast and the target reduces damage
                let f = (1.0 - (d / (radius + 2.0)).min(0.9));
                bd.push((i, dmg * f));
            }
        }
        bd.sort_by(|a, b| b.0.cmp(&a.0));
        for (i, dd) in bd {
            if i < self.world.buildings.len() {
                self.damage_building(i, dd);
                if i < self.world.buildings.len() {
                    self.world.buildings[i].flash = 1.0;
                }
            }
        }
        // deployables
        let nd = self.world.deployables.len();
        let mut dd_list: Vec<(usize, f32)> = Vec::new();
        for i in 0..nd {
            let d = self.world.deployables[i].pos.dist(pos);
            if d < radius + 1.5 {
                dd_list.push((i, dmg * (1.0 - d / (radius + 2.0)).max(0.25)));
            }
        }
        dd_list.sort_by(|a, b| b.0.cmp(&a.0));
        for (i, dd) in dd_list {
            if i < self.world.deployables.len() {
                self.damage_deployable(i, dd);
            }
        }
        // nodes: barrels/crates
        let near = self.world.nodes_near(pos.x, pos.z, radius + 2.0);
        let mut nl: Vec<(usize, f32)> = Vec::new();
        for i in near {
            let n = &self.world.nodes[i];
            if n.alive && matches!(n.kind, NodeKind::Barrel | NodeKind::Crate) && n.pos.dist(pos) < radius + 1.0 {
                nl.push((i, dmg));
            }
        }
        for (i, dd) in nl {
            if i < self.world.nodes.len() && self.world.nodes[i].alive {
                self.damage_node_loot(i, dd);
            }
        }
        // player
        let pd = self.player.pos.add(V3::new(0.0, 0.9, 0.0)).dist(pos);
        if pd < radius {
            let d = dmg * (1.0 - pd / radius).max(0.2) * 0.35;
            self.audio.play("hurt", 0.5);
            self.receive_animal_hit(d, "EXPLOSION");
        }
    }

    // ------------------------------------------------------------ animals AI
    pub fn update_animals(&mut self, dt: f32) {
        let map = &self.data.map;
        let ppos = self.player.pos;
        let p_alive = !self.player.dead && self.screen == Screen::Game;
        let n = self.world.animals.len();
        let mut hits: Vec<(f32, &'static str)> = Vec::new();
        for i in 0..n {
            let (species, pos, yaw, mut state, mut timer, mut attack_cd, mut flash, size, mut speed_now, mut walk_phase) = {
                let a = &self.world.animals[i];
                (a.species, a.pos, a.yaw, a.state, a.timer, a.attack_cd, a.flash, a.size, a.speed_now, a.walk_phase)
            };
            let (_, _, hp_max, walk, run, dmg, snd) = species.info();
            let _ = hp_max;
            flash = (flash - dt * 4.0).max(0.0);
            attack_cd = (attack_cd - dt).max(0.0);
            if state == AiState::Dead {
                timer += dt;
                if timer > 4.0 {
                    self.world.animals.swap_remove(i);
                    // note: order changes; handled by break+re-loop below
                    self.update_animals(dt);
                    return;
                }
                let a = &mut self.world.animals[i];
                a.timer = timer;
                a.flash = flash;
                continue;
            }
            let to_p = V3::new(ppos.x - pos.x, 0.0, ppos.z - pos.z);
            let dist_p = to_p.len();
            let (flee_only, aggro_r, atk_r) = match species {
                Species::Boar | Species::Stag | Species::Chicken => (true, 0.0, 0.0),
                Species::Wolf => (false, 30.0, 2.4),
                Species::Bear => (false, 24.0, 2.9),
            };
            // state transitions
            if p_alive && !flee_only && dist_p < aggro_r && state != AiState::Flee {
                if state != AiState::Chase {
                    state = AiState::Chase;
                }
            }
            let mut target = { let a = &self.world.animals[i]; a.target };
            match state {
                AiState::Wander => {
                    timer -= dt;
                    if timer <= 0.0 || V3::new(target.x - pos.x, 0.0, target.z - pos.z).len() < 0.8 {
                        for _ in 0..6 {
                            let a = self.rng.range(0.0, std::f32::consts::TAU);
                            let r = self.rng.range(4.0, 16.0);
                            let tx = pos.x + a.cos() * r;
                            let tz = pos.z + a.sin() * r;
                            let th = map.height_at(tx, tz);
                            if th > 0.9 && tx.abs() < 340.0 && tz.abs() < 340.0 {
                                target = V3::new(tx, 0.0, tz);
                                break;
                            }
                        }
                        timer = self.rng.range(3.0, 8.0);
                        // occasional vocal
                        if self.rng.f() < 0.08 && dist_p < 40.0 {
                            self.audio.play(snd, 0.18);
                        }
                    }
                    let d = V3::new(target.x - pos.x, 0.0, target.z - pos.z);
                    let dl = d.len();
                    if dl > 0.3 {
                        let dirn = d.mul(1.0 / dl);
                        let sp = walk;
                        let np = pos.add(dirn.mul(sp * dt));
                        let nh = map.height_at(np.x, np.z);
                        if nh > 0.8 {
                            self.world.animals[i].pos = V3::new(np.x, nh, np.z);
                        } else {
                            timer = 0.0;
                        }
                        let want_yaw = dirn.x.atan2(dirn.z);
                        let dy = wrap_angle(want_yaw - yaw);
                        self.world.animals[i].yaw = yaw + clamp(dy, -2.0 * dt, 2.0 * dt);
                        speed_now = sp;
                        walk_phase += dt * sp * 1.8;
                    } else {
                        speed_now = 0.0;
                    }
                }
                AiState::Flee => {
                    timer -= dt;
                    let d = V3::new(target.x - pos.x, 0.0, target.z - pos.z);
                    let dl = d.len();
                    if dl > 0.6 && timer > 0.0 {
                        let dirn = d.mul(1.0 / dl);
                        let np = pos.add(dirn.mul(run * dt));
                        let nh = map.height_at(np.x, np.z);
                        if nh > 0.8 {
                            self.world.animals[i].pos = V3::new(np.x, nh, np.z);
                        } else {
                            // turn along shore
                            target = V3::new(pos.x - dirn.z * 8.0 + pos.x, 0.0, pos.z + dirn.x * 8.0 + pos.z);
                            self.world.animals[i].target = target;
                        }
                        let want_yaw = dirn.x.atan2(dirn.z);
                        let dy = wrap_angle(want_yaw - yaw);
                        self.world.animals[i].yaw = yaw + clamp(dy, -6.0 * dt, 6.0 * dt);
                        speed_now = run;
                        walk_phase += dt * run * 1.8;
                    } else if timer <= 0.0 {
                        self.world.animals[i].state = AiState::Wander;
                        self.world.animals[i].timer = 0.0;
                    } else {
                        // reached safe distance; keep fleeing timer but idle
                        speed_now = 0.0;
                    }
                }
                AiState::Chase => {
                    if !p_alive || dist_p > aggro_r * 1.6 {
                        state = AiState::Wander;
                        timer = 0.0;
                        speed_now = 0.0;
                    } else if dist_p > atk_r {
                        let dirn = to_p.mul(1.0 / dist_p.max(0.01));
                        let sp = run;
                        let np = pos.add(dirn.mul(sp * dt));
                        let nh = map.height_at(np.x, np.z);
                        self.world.animals[i].pos = V3::new(np.x, nh.max(0.5), np.z);
                        let want_yaw = dirn.x.atan2(dirn.z);
                        let dy = wrap_angle(want_yaw - yaw);
                        self.world.animals[i].yaw = yaw + clamp(dy, -7.0 * dt, 7.0 * dt);
                        speed_now = sp;
                        walk_phase += dt * sp * 1.8;
                        if self.rng.f() < 0.006 && dist_p < 18.0 {
                            self.audio.play(snd, 0.3);
                        }
                    } else {
                        // attack
                        let want_yaw = to_p.x.atan2(to_p.z);
                        let dy = wrap_angle(want_yaw - yaw);
                        self.world.animals[i].yaw = yaw + clamp(dy, -8.0 * dt, 8.0 * dt);
                        speed_now = 0.0;
                        if attack_cd <= 0.0 {
                            attack_cd = 1.5;
                            hits.push((dmg, match species { Species::Wolf => "WOLF", _ => "BEAR" }));
                            let a = &mut self.world.animals[i];
                            a.attack_cd = attack_cd;
                            a.walk_phase = walk_phase;
                            a.flash = flash;
                            a.state = state;
                            a.target = target;
                            // lunge animation via walk_phase burst
                        }
                    }
                }
                AiState::Attack => {}
                AiState::Dead => {}
            }
            let a = &mut self.world.animals[i];
            a.timer = timer.max(0.0);
            a.attack_cd = attack_cd;
            a.flash = flash;
            a.state = state;
            a.target = target;
            a.speed_now = speed_now;
            a.walk_phase = walk_phase;
            a.yaw = wrap_angle(a.yaw);
        }
        for (dmg, name) in hits {
            if !self.player.dead && self.screen == Screen::Game {
                self.receive_animal_hit(dmg, name);
            }
        }
        // remove dead bodies after their timer
        let mut i = 0;
        while i < self.world.animals.len() {
            let a = &self.world.animals[i];
            if a.state == AiState::Dead && a.timer > 4.0 {
                self.world.animals.remove(i);
            } else {
                i += 1;
            }
        }
    }

    // ------------------------------------------------------------ pickups, particles
    pub fn update_pickups(&mut self, dt: f32) {
        let map = &self.data.map;
        let ppos = self.player.pos;
        let mut i = 0;
        let mut took: Vec<(usize, u32, f32)> = Vec::new();
        while i < self.world.pickups.len() {
            let mut pk = self.world.pickups[i].clone();
            pk.age += dt;
            // despawn old
            if pk.age > 240.0 {
                self.world.pickups.remove(i);
                continue;
            }
            let h = map.height_at(pk.pos.x, pk.pos.z).max(0.05);
            if pk.pos.y > h + 0.01 || pk.vel.y > 0.01 {
                pk.vel.y -= 18.0 * dt;
                pk.pos = pk.pos.add(pk.vel.mul(dt));
                if pk.pos.y <= h {
                    pk.pos.y = h;
                    pk.vel.y = -pk.vel.y * 0.25;
                    if pk.vel.y.abs() < 1.0 {
                        pk.vel.y = 0.0;
                        pk.vel = V3::ZERO;
                    }
                    pk.vel.x *= 0.6;
                    pk.vel.z *= 0.6;
                }
            }
            // magnet toward player when close
            let to = V3::new(ppos.x - pk.pos.x, ppos.y + 0.9 - pk.pos.y, ppos.z - pk.pos.z);
            let d = to.len();
            let can_take = !pk.dropped_by_player || pk.age > 1.0;
            let take_r = if pk.owned && pk.age > 0.25 { 1.8 } else { 0.0 };
            if take_r > 0.0 && d < take_r + 2.5 && self.screen == Screen::Game && !self.player.dead {
                pk.pos.x += to.x * dt * 5.0 * (1.0 - (d / 5.0).clamp(0.0, 0.9));
                pk.pos.z += to.z * dt * 5.0 * (1.0 - (d / 5.0).clamp(0.0, 0.9));
            }
            if can_take && pk.owned && pk.age > 0.2 && d < 1.7 && self.screen == Screen::Game && !self.player.dead {
                let before = pk.count;
                let leftover = self.player.add_item(&self.data, pk.item, pk.count, pk.cond);
                let taken = before - leftover;
                if taken > 0 {
                    self.audio.play("pickup", 0.35);
                    let name = self.data.items[pk.item].name.clone();
                    self.player.toast(&format!("+{} {}", taken, name.to_uppercase()), [0.85, 0.92, 0.75]);
                    if leftover == 0 {
                        self.world.pickups.remove(i);
                        continue;
                    } else {
                        pk.count = leftover;
                    }
                }
            }
            let _ = &mut took;
            self.world.pickups[i] = pk;
            i += 1;
        }
        // backpacks despawn after 12 minutes
        for bp in self.world.backpacks.iter_mut() {
            bp.age += dt;
        }
        self.world.backpacks.retain(|b| b.age < 720.0);
    }

    pub fn update_particles(&mut self, dt: f32) {
        let mut i = 0;
        while i < self.world.particles.len() {
            let p = &mut self.world.particles[i];
            p.life -= dt;
            if p.life <= 0.0 {
                self.world.particles.remove(i);
                continue;
            }
            p.vel.y -= p.grav * dt;
            p.pos = p.pos.add(p.vel.mul(dt));
            // ground collide for debris
            if p.kind == 1 {
                let h = self.data.map.height_at(p.pos.x, p.pos.z);
                if p.pos.y < h + 0.03 {
                    p.pos.y = h + 0.03;
                    p.vel.y = -p.vel.y * 0.3;
                    p.vel.x *= 0.6;
                    p.vel.z *= 0.6;
                }
            }
            p.rot += dt * 2.0;
            i += 1;
        }
    }

    // ------------------------------------------------------------ interact (E)
    pub fn interact(&mut self) {
        if self.player.dead {
            return;
        }
        let ppos = self.player.pos;
        let fwd = self.forward();
        let eye = self.eye_pos();
        // 1) backpacks
        let mut best: Option<(f32, u32)> = None;
        for bp in &self.world.backpacks {
            let d = bp.pos.dist(ppos);
            if d < 2.6 && best.map(|b| d < b.0).unwrap_or(true) {
                best = Some((d, bp.id));
            }
        }
        if let Some((_, id)) = best {
            self.loot = Some(LootSource::Backpack(id));
            self.loot_show_self = true;
            self.audio.play("open", 0.45);
            return;
        }
        // 2) deployables: find the one looked at / close to
        let mut best: Option<(f32, usize, u8)> = None; // (score, index, action 0 loot-container 1 toggle-door 2 ignite 3 sleep)
        for (i, d) in self.world.deployables.iter().enumerate() {
            let it = &self.data.items[d.item];
            let short = it.short.as_str();
            let c = d.pos.add(V3::new(0.0, 0.6, 0.0));
            let to = c.sub(eye);
            let dist = to.len();
            if dist > 4.2 {
                continue;
            }
            let dot = to.norm().dot(fwd);
            let action: u8 = match short {
                "campfire" | "furnace" | "furnace.large" | "fireplace.stone" | "bbq" => 1,
                "box.wooden" | "box.wooden.large" | "locker" | "fridge" | "vending.machine" | "cupboard.tool" | "stash.small" => 0,
                "door.hinged.wood" | "door.hinged.metal" | "door.hinged.toptier" | "door.double.hinged.wood" | "door.double.hinged.metal" | "door.double.hinged.toptier" => 1,
                "sleepingbag" | "bed" => 2,
                "workbench1" | "workbench2" | "workbench3" => 3,
                _ => 4,
            };
            if dot > 0.55 || dist < 2.2 {
                let score = dist - dot * 2.0;
                if best.map(|b| score < b.0).unwrap_or(true) {
                    best = Some((score, i, action));
                }
            }
        }
        if let Some((_, i, action)) = best {
            let it_short = self.data.items[self.world.deployables[i].item].short.clone();
            match action {
                0 => {
                    if it_short == "cupboard.tool" {
                        let p = self.world.deployables[i].pos;
                        self.add_event("TOOL CUPBOARD AUTHORIZED - RESPAWN POINT SET", [0.8, 0.95, 0.75]);
                        self.audio.play("beep", 0.5);
                        self.world.deployables[i].flash = 1.0;
                        self.set_spawn_near(p);
                    } else {
                        self.loot = Some(LootSource::Storage(i));
                        self.loot_show_self = true;
                        self.audio.play("open", 0.45);
                    }
                    return;
                }
                1 => {
                    let is_door = it_short.contains("door");
                    if is_door {
                        let d = &mut self.world.deployables[i];
                        d.open = !d.open;
                        self.audio.play("door", 0.5);
                    } else {
                        // ignite / open furnace UI
                        let d = &mut self.world.deployables[i];
                        if d.items.iter().any(|(it, c)| *c > 0 && self.data.items[*it].fuel) || d.fuel > 1.0 {
                            if d.fuel <= 1.0 && !d.lit {
                                if let Some(pi) = d.items.iter().position(|(it, c)| *c > 0 && self.data.items[*it].fuel) {
                                    d.items[pi].1 -= 1;
                                    if d.items[pi].1 == 0 { d.items.remove(pi); }
                                    d.fuel += 12.0;
                                }
                            }
                            d.lit = !d.lit;
                            self.audio.play(if d.lit { "fire" } else { "close" }, 0.4);
                        }
                        self.loot = Some(LootSource::Furnace(i));
                        self.loot_show_self = true;
                        self.audio.play("open", 0.4);
                    }
                    return;
                }
                2 => {
                    let p = self.world.deployables[i].pos;
                    self.set_spawn_near(p);
                    self.add_event("RESPAWN POINT SET", [0.8, 0.95, 0.75]);
                    self.audio.play("beep", 0.45);
                    self.world.deployables[i].flash = 1.0;
                    return;
                }
                3 => {
                    self.craft_open = true;
                    self.plat.set_capture(false);
                    self.audio.play("open", 0.4);
                    return;
                }
                _ => {
                    self.player.toast("NOTHING TO DO", [0.8, 0.8, 0.8]);
                }
            }
        }
    }

    fn set_spawn_near(&mut self, p: V3) {
        let x = p.x + 0.8;
        let z = p.z + 0.8;
        let y = self.data.map.height_at(x, z).max(0.5);
        self.player.spawn_pos = V3::new(x, y, z);
    }

    // ------------------------------------------------------------ saving
    pub fn has_save(&self) -> bool {
        self.save_path.exists()
    }

    pub fn save_game(&mut self) {
        let mut s = String::new();
        s.push_str("OLDGAME_SAVE 1\n");
        s.push_str(&format!("time {} {} {}\n", self.time_of_day, self.day, self.game_time));
        let sp = self.player.spawn_pos;
        s.push_str(&format!("spawn {} {} {}\n", sp.x, sp.y, sp.z));
        let p = &self.player;
        s.push_str(&format!("player {} {} {} {} {} {} {} {} {}\n", p.pos.x, p.pos.y, p.pos.z, p.yaw, p.pitch, p.hp, p.food, p.water, p.max_hp));
        s.push_str(&format!("bar {}\n", p.bar.iter().map(|v| if *v == usize::MAX { "-1".to_string() } else { v.to_string() }).collect::<Vec<_>>().join(" ")));
        s.push_str(&format!("gear {} {} {} {} {} {}\n", p.gear[0] as i64, p.gear_cond[0], p.gear[1] as i64, p.gear_cond[1], p.gear[2] as i64, p.gear_cond[2]));
        let mut blu: Vec<String> = p.blueprints.iter().map(|v| v.to_string()).collect();
        blu.sort();
        s.push_str(&format!("blu {}\n", blu.join(" ")));
        for (i, sl) in p.inv.iter().enumerate() {
            if !sl.is_empty() {
                s.push_str(&format!("inv {} {} {} {}\n", i, sl.item, sl.count, sl.cond));
            }
        }
        for (i, m) in self.mags.iter().enumerate() {
            if m.0 >= 0 && m.1 > 0 {
                s.push_str(&format!("mag {} {} {}\n", i, m.0, m.1));
            }
        }
        for b in &self.world.buildings {
            s.push_str(&format!("bld {} {} {} {} {} {} {} {}\n", b.id, b.piece.key(), b.pos.x, b.pos.y, b.pos.z, b.yaw, b.grade, b.hp));
        }
        for d in &self.world.deployables {
            let items: Vec<String> = d.items.iter().map(|(i, c)| format!("{}:{}", i, c)).collect();
            let out: Vec<String> = d.out.iter().map(|(i, c)| format!("{}:{}", i, c)).collect();
            s.push_str(&format!("dep {} {} {} {} {} {} {} {} {} {} {} {} {}\n", d.id, d.item, d.pos.x, d.pos.y, d.pos.z, d.yaw, d.hp, if d.lit { 1 } else { 0 }, d.fuel, d.level, if d.open { 1 } else { 0 }, items.join(","), out.join(",")));
        }
        for pk in &self.world.pickups {
            if pk.owned {
                s.push_str(&format!("pick {} {} {} {} {} {} {}\n", pk.item, pk.count, pk.cond, pk.pos.x, pk.pos.y, pk.pos.z, pk.age));
            }
        }
        for b in &self.world.backpacks {
            let items: Vec<String> = b.items.iter().map(|(i, c, cd)| format!("{}:{}:{}", i, c, cd)).collect();
            s.push_str(&format!("bag {} {} {} {} {} {}\n", b.id, b.pos.x, b.pos.y, b.pos.z, b.age, items.join(",")));
        }
        s.push_str(&format!("xp {} {}\n", self.player.xp, self.player.kills));
        s.push_str("end\n");
        let _ = std::fs::write(&self.save_path, s);
        self.save_timer = 0.0;
        self.saved_flash = 2.5;
    }

    pub fn load_game(&mut self) {
        let Ok(text) = std::fs::read_to_string(&self.save_path) else { return };
        // reset world, keep seed
        self.world = World::new(&self.data, 0x0D_1D_6A_3E_u64);
        let spawn = self.world.spawn;
        let (mut p, rec) = Player::new(&self.data, spawn);
        self.recipes = rec;
        self.mags = vec![(-1, 0); 36];
        for line in text.lines() {
            let c: Vec<&str> = line.split_whitespace().collect();
            if c.is_empty() {
                continue;
            }
            let f = |i: usize| -> f32 { c.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0) };
            match c[0] {
                "time" => {
                    self.time_of_day = f(1);
                    self.day = c.get(2).and_then(|v| v.parse().ok()).unwrap_or(1);
                    self.game_time = f(3);
                }
                "spawn" => {
                    p.spawn_pos = V3::new(f(1), f(2), f(3));
                }
                "player" => {
                    p.pos = V3::new(f(1), f(2), f(3));
                    p.yaw = f(4);
                    p.pitch = f(5);
                    p.hp = f(6);
                    p.food = f(7);
                    p.water = f(8);
                    p.max_hp = f(9).max(100.0);
                }
                "bar" => {
                    for i in 0..6 {
                        let v: i64 = c.get(i + 1).and_then(|v| v.parse().ok()).unwrap_or(-1);
                        p.bar[i] = if v < 0 { usize::MAX } else { v as usize };
                    }
                }
                "gear" => {
                    for i in 0..3 {
                        let v: i64 = c.get(1 + i * 2).and_then(|v| v.parse().ok()).unwrap_or(-1);
                        p.gear[i] = if v < 0 { usize::MAX } else { v as usize };
                        p.gear_cond[i] = f(2 + i * 2);
                    }
                }
                "blu" => {
                    p.blueprints.clear();
                    for v in &c[1..] {
                        if let Ok(i) = v.parse::<usize>() {
                            p.blueprints.insert(i);
                        }
                    }
                }
                "inv" => {
                    let idx: usize = c[1].parse().unwrap_or(99);
                    if idx < 36 {
                        let item: usize = c[2].parse().unwrap_or(0);
                        let count: u32 = c[3].parse().unwrap_or(0);
                        if item < self.data.items.len() {
                            p.inv[idx] = Slot::new(item, count, f(4));
                        }
                    }
                }
                "mag" => {
                    let idx: usize = c.get(1).and_then(|v| v.parse().ok()).unwrap_or(99);
                    if idx < 36 {
                        self.mags[idx] = (c.get(2).and_then(|v| v.parse().ok()).unwrap_or(-1), c.get(3).and_then(|v| v.parse().ok()).unwrap_or(0));
                    }
                }
                "bld" => {
                    let piece = Piece::from_key(c.get(2).copied().unwrap_or("foundation"));
                    let grade = c.get(7).and_then(|v| v.parse::<u8>().ok()).unwrap_or(0);
                    self.world.buildings.push(Building {
                        id: c.get(1).and_then(|v| v.parse().ok()).unwrap_or(0),
                        piece,
                        pos: V3::new(f(3), f(4), f(5)),
                        yaw: f(6),
                        grade,
                        hp: f(8),
                        max_hp: Piece::grade_hp(grade, piece),
                        flash: 0.0,
                    });
                }
                "dep" => {
                    let item: usize = c.get(2).and_then(|v| v.parse().ok()).unwrap_or(0);
                    if item >= self.data.items.len() {
                        continue;
                    }
                    let max_hp = self.data.items[item].cond_max.max(100.0);
                    let mut items = Vec::new();
                    let mut out = Vec::new();
                    if let Some(s) = c.get(12) {
                        parse_pairs(s, &mut items);
                    }
                    if let Some(s) = c.get(13) {
                        parse_pairs(s, &mut out);
                    }
                    self.world.deployables.push(Deployable {
                        id: c.get(1).and_then(|v| v.parse().ok()).unwrap_or(0),
                        item,
                        pos: V3::new(f(3), f(4), f(5)),
                        yaw: f(6),
                        hp: f(7),
                        max_hp,
                        lit: c.get(8).map(|v| *v == "1").unwrap_or(false),
                        fuel: f(9),
                        level: c.get(10).and_then(|v| v.parse().ok()).unwrap_or(0),
                        open: c.get(11).map(|v| *v == "1").unwrap_or(false),
                        items,
                        prog: 0.0,
                        flash: 0.0,
                        out,
                    });
                }
                "pick" => {
                    let item: usize = c.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
                    if item < self.data.items.len() {
                        let id = self.world.new_id();
                        self.world.pickups.push(Pickup { id, item, count: c.get(2).and_then(|v| v.parse().ok()).unwrap_or(1), cond: f(3), pos: V3::new(f(4), f(5), f(6)), vel: V3::ZERO, age: f(7), dropped_by_player: false, owned: true });
                    }
                }
                "bag" => {
                    let mut items = Vec::new();
                    if let Some(s) = c.get(6) {
                        for part in s.split(',') {
                            let q: Vec<&str> = part.split(':').collect();
                            if q.len() >= 3 {
                                items.push((q[0].parse().unwrap_or(0), q[1].parse().unwrap_or(1), q[2].parse().unwrap_or(0.0)));
                            }
                        }
                    }
                    self.world.backpacks.push(Backpack { id: c.get(1).and_then(|v| v.parse().ok()).unwrap_or(0), pos: V3::new(f(2), f(3), f(4)), age: f(5), items });
                }
                "xp" => {
                    p.xp = f(1);
                    p.kills = c.get(2).and_then(|v| v.parse().ok()).unwrap_or(0);
                }
                _ => {}
            }
        }
        p.sync_bar();
        self.player = p;
        self.screen = Screen::Game;
        self.plat.set_capture(true);
    }
}

// ------------------------------------------------------------ free functions / helpers
fn parse_pairs(s: &str, out: &mut Vec<(usize, u32)>) {
    for part in s.split(',') {
        let mut it = part.split(':');
        if let (Some(a), Some(b)) = (it.next(), it.next()) {
            if let (Ok(i), Ok(c)) = (a.parse::<usize>(), b.parse::<u32>()) {
                out.push((i, c));
            }
        }
    }
}

fn add_to_vec(v: &mut Vec<(usize, u32)>, item: usize, n: u32) {
    for e in v.iter_mut() {
        if e.0 == item {
            e.1 += n;
            return;
        }
    }
    v.push((item, n));
}

pub fn smelt_recipe(short: &str) -> Option<(&'static str, u32)> {
    match short {
        "metal.ore" => Some(("metal.fragments", 1)),
        "sulfur.ore" => Some(("sulfur", 1)),
        "hq.metal.ore" => Some(("metal.refined", 1)),
        "wood" => Some(("charcoal", 1)),
        "fat.animal" => Some(("lowgradefuel", 1)),
        "bearmeat" => Some(("bearmeat.cooked", 1)),
        "bearmeat.cooked" => Some(("bearmeat.cooked", 1)),
        "deermeat.raw" => Some(("deermeat.cooked", 1)),
        "meat.boar" => Some(("meat.pork.cooked", 1)),
        "chicken.raw" => Some(("chicken.cooked", 1)),
        "wolfmeat.raw" => Some(("wolfmeat.cooked", 1)),
        "horsemeat.raw" => Some(("horsemeat.cooked", 1)),
        "humanmeat.raw" => Some(("humanmeat.cooked", 1)),
        "fish.raw" => Some(("fish.cooked", 1)),
        "fish.troutsmall" => Some(("fish.cooked", 1)),
        "fish.minnows" => Some(("fish.cooked", 1)),
        _ => None,
    }
}

fn tool_yield(short: &str, is_tool: bool) -> (u32, u32, u32) {
    // (wood per hit, stone per hit, ore per hit)
    if !is_tool {
        return (2, 2, 0);
    }
    match short {
        "rock" => (10, 14, 8),
        "torch" => (2, 2, 1),
        "stonehatchet" => (26, 4, 3),
        "hatchet" => (32, 5, 4),
        "stone.pickaxe" => (10, 16, 18),
        "pickaxe" => (12, 20, 28),
        "jackhammer" => (20, 30, 45),
        "chainsaw" => (45, 5, 3),
        "salvaged.axe" => (36, 6, 5),
        "icepick.salvaged" => (8, 14, 30),
        "sickle" => (8, 4, 2),
        _ => (6, 6, 4),
    }
}

pub fn next_piece(p: Piece) -> Piece {
    match p {
        Piece::Foundation => Piece::FoundationTri,
        Piece::FoundationTri => Piece::Wall,
        Piece::Wall => Piece::Doorway,
        Piece::Doorway => Piece::Window,
        Piece::Window => Piece::Floor,
        Piece::Floor => Piece::FloorTri,
        Piece::FloorTri => Piece::Ramp,
        Piece::Ramp => Piece::Roof,
        Piece::Roof => Piece::Steps,
        Piece::Steps => Piece::Foundation,
    }
}

pub fn deploy_collider(short: &str) -> (f32, f32, f32) {
    // half extents (x, z), height of solid part
    if short.contains("door.hinged") || short.contains("door.double.hinged") {
        return (1.5, 0.16, 3.0);
    }
    match short {
        "box.wooden" => (0.56, 0.44, 0.9),
        "box.wooden.large" | "locker" | "fridge" | "vending.machine" => (0.62, 0.5, 1.6),
        "furnace" => (0.62, 0.62, 1.5),
        "furnace.large" => (1.3, 1.0, 1.6),
        "workbench1" | "workbench2" | "workbench3" => (0.95, 0.5, 0.95),
        "cupboard.tool" => (0.46, 0.34, 2.0),
        "sleepingbag" | "bed" => (0.0, 0.0, 0.0),
        "campfire" => (0.0, 0.0, 0.0),
        "bbq" | "furnace" => (0.6, 0.5, 1.2),
        _ => (0.4, 0.4, 0.8),
    }
}

fn near_fire_placeholder(world: &World, pos: V3) -> bool {
    for d in &world.deployables {
        if d.lit && d.pos.dist(pos) < 12.0 {
            return true;
        }
    }
    pos.y > 20.0 && false
}

// ------------------------------------------------------------ collision helpers
fn push_out_of_segment(px: f32, pz: f32, ax: f32, az: f32, bx: f32, bz: f32, radius: f32) -> (f32, f32) {
    let abx = bx - ax;
    let abz = bz - az;
    let len2 = abx * abx + abz * abz;
    if len2 < 1e-6 {
        return (px, pz);
    }
    // extend the segment slightly at both ends so corners are covered
    let t = (((px - ax) * abx + (pz - az) * abz) / len2).clamp(-0.05, 1.05);
    let cx = ax + abx * t;
    let cz = az + abz * t;
    let dx = px - cx;
    let dz = pz - cz;
    let d2 = dx * dx + dz * dz;
    if d2 < radius * radius && d2 > 1e-9 {
        let d = d2.sqrt();
        return (cx + dx / d * radius, cz + dz / d * radius);
    }
    (px, pz)
}

fn push_out_of_box(px: f32, pz: f32, bx: f32, bz: f32, yaw: f32, hx: f32, hz: f32) -> (f32, f32) {
    let (sy, cy) = yaw.sin_cos();
    let dx = px - bx;
    let dz = pz - bz;
    // local coords
    let lx = dx * cy - dz * sy;
    let lz = dx * sy + dz * cy;
    if lx.abs() < hx && lz.abs() < hz {
        // push out along the smaller penetration
        let ox = hx - lx.abs();
        let oz = hz - lz.abs();
        let (nlx, nlz) = if ox < oz { (lx.signum() * hx, lz) } else { (lx, lz.signum() * hz) };
        // back to world
        let wx = nlx * cy + nlz * sy;
        let wz = -nlx * sy + nlz * cy;
        return (bx + wx, bz + wz);
    }
    (px, pz)
}

// ------------------------------------------------------------ ray helpers
pub fn ray_sphere(o: V3, d: V3, c: V3, r: f32) -> Option<f32> {
    let oc = o.sub(c);
    let b = oc.dot(d);
    let cc = oc.dot(oc) - r * r;
    let disc = b * b - cc;
    if disc < 0.0 {
        return None;
    }
    let s = disc.sqrt();
    let t = -b - s;
    if t > 0.0 {
        Some(t)
    } else {
        let t2 = -b + s;
        if t2 > 0.0 {
            Some(t2)
        } else {
            None
        }
    }
}

pub fn ray_obb(o: V3, d: V3, center: V3, half: V3, yaw: f32) -> Option<f32> {
    let (sy, cy) = yaw.sin_cos();
    let rel = o.sub(center);
    // world -> local (rotate by -yaw around Y): local_x = x*cos - z*sin ; local_z = x*sin + z*cos
    let lo = V3::new(rel.x * cy - rel.z * sy, rel.y, rel.x * sy + rel.z * cy);
    let ld = V3::new(d.x * cy - d.z * sy, d.y, d.x * sy + d.z * cy);
    let mut tmin = 0.0f32;
    let mut tmax = 1e9f32;
    for (i, (oc, dc, h)) in [(lo.x, ld.x, half.x), (lo.y, ld.y, half.y), (lo.z, ld.z, half.z)].iter().enumerate() {
        let _ = i;
        let (oc, dc, h) = (*oc, *dc, *h);
        if dc.abs() < 1e-8 {
            if oc < -h || oc > h {
                return None;
            }
        } else {
            let mut t1 = (-h - oc) / dc;
            let mut t2 = (h - oc) / dc;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    if tmin > 0.02 {
        Some(tmin)
    } else if tmax > 0.02 {
        Some(tmax)
    } else {
        None
    }
}

pub fn ray_building(o: V3, d: V3, b: &Building) -> Option<f32> {
    match b.piece {
        Piece::Wall => ray_obb(o, d, V3::new(b.pos.x, b.pos.y + 1.5, b.pos.z), V3::new(1.55, 1.5, 0.16), b.yaw),
        Piece::Doorway => {
            // two posts + lintel
            let (sy, cy) = b.yaw.sin_cos();
            let hx = V3::new(cy, 0.0, -sy);
            let mut best: Option<f32> = None;
            for (off, hy, hh) in [(-1.2f32, 1.5f32, 1.5f32), (1.2, 1.5, 1.5), (0.0, 2.68, 0.32)] {
                let c = V3::new(b.pos.x + hx.x * off, b.pos.y + hy, b.pos.z + hx.z * off);
                let half = if off == 0.0 { V3::new(0.9, hh, 0.16) } else { V3::new(0.32, hh, 0.16) };
                if let Some(t) = ray_obb(o, d, c, half, b.yaw) {
                    if best.map(|x| t < x).unwrap_or(true) {
                        best = Some(t);
                    }
                }
            }
            best
        }
        Piece::Window => {
            let (sy, cy) = b.yaw.sin_cos();
            let hx = V3::new(cy, 0.0, -sy);
            let mut best: Option<f32> = None;
            for (off, hy, hh, hw) in [(-1.2f32, 1.5f32, 1.5f32, 0.3f32), (1.2, 1.5, 1.5, 0.3), (0.0, 2.7, 0.3, 0.9), (0.0, 0.45, 0.45, 0.9)] {
                let c = V3::new(b.pos.x + hx.x * off, b.pos.y + hy, b.pos.z + hx.z * off);
                if let Some(t) = ray_obb(o, d, c, V3::new(hw, hh, 0.16), b.yaw) {
                    if best.map(|x| t < x).unwrap_or(true) {
                        best = Some(t);
                    }
                }
            }
            best
        }
        Piece::Foundation => ray_obb(o, d, V3::new(b.pos.x, b.pos.y - 0.17, b.pos.z), V3::new(1.5, 0.17, 1.5), 0.0),
        Piece::FoundationTri => ray_obb(o, d, V3::new(b.pos.x, b.pos.y - 0.17, b.pos.z), V3::new(1.5, 0.17, 1.5), 0.0),
        Piece::Floor => ray_obb(o, d, V3::new(b.pos.x, b.pos.y - 0.1, b.pos.z), V3::new(1.5, 0.1, 1.5), 0.0),
        Piece::FloorTri => ray_obb(o, d, V3::new(b.pos.x, b.pos.y - 0.13, b.pos.z), V3::new(1.5, 0.13, 1.5), 0.0),
        Piece::Roof => ray_obb(o, d, V3::new(b.pos.x, b.pos.y + 0.4, b.pos.z), V3::new(1.5, 0.7, 1.5), b.yaw),
        Piece::Ramp => {
            // approximate with a rotated slab: sample 4 stacked boxes
            let mut best: Option<f32> = None;
            let (sy, cy) = b.yaw.sin_cos();
            let hz = V3::new(sy, 0.0, cy);
            for i in 0..4 {
                let t = (i as f32 + 0.5) / 4.0;
                let c = V3::new(b.pos.x + hz.x * (t - 0.5) * 3.0, b.pos.y + t * 3.0 + 0.12, b.pos.z + hz.z * (t - 0.5) * 3.0);
                if let Some(tt) = ray_obb(o, d, c, V3::new(1.5, 0.42, 0.45), b.yaw) {
                    if best.map(|x| tt < x).unwrap_or(true) {
                        best = Some(tt);
                    }
                }
            }
            best
        }
        Piece::Steps => ray_obb(o, d, V3::new(b.pos.x, b.pos.y + 1.5, b.pos.z), V3::new(1.5, 1.5, 1.5), b.yaw),
    }
}

trait XZ {
    fn xz_dist(&self, x: f32, z: f32) -> f32;
}
impl XZ for V3 {
    fn xz_dist(&self, x: f32, z: f32) -> f32 {
        ((self.x - x) * (self.x - x) + (self.z - z) * (self.z - z)).sqrt()
    }
}
