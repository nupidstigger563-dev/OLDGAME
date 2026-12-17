//! OLDGAME — an open-world survival sandbox in Rust.
//! Entry point, window setup and the main loop live here; gameplay is in game.rs,
//! rendering in render.rs, menus/HUD in ui.rs.

#![allow(dead_code)]

mod data;
mod game;
mod gentbl;
mod gl;
mod inv;
mod loot;
mod math;
mod models;
mod platform;
mod render;
mod ui;
mod world;

use data::*;
use gl::*;
use inv::*;
use math::*;
use models::ModelLib;
use platform::*;
use std::path::PathBuf;
use std::time::Instant;
use world::*;

pub const VH: f32 = 720.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Menu,
    Game,
}

pub use loot::LootSource;

#[derive(Clone, Copy, Debug)]
pub struct Ghost {
    pub piece: Piece,
    pub pos: V3,
    pub yaw: f32,
    pub valid: bool,
    pub cost_item: usize,
    pub cost: u32,
    pub replace_idx: i32,
}

pub struct App {
    pub plat: Platform,
    pub data: Data,
    pub audio: Audio,
    pub r: Renderer,
    pub gpu: Vec<GpuMesh>,
    pub models: ModelLib,
    pub tex_base: f32,
    pub layer_next: u32,
    pub world: World,
    pub player: Player,
    pub recipes: Vec<Recipe>,
    pub rng: Rng,
    pub screen: Screen,
    pub menu_page: u8,
    pub paused: bool,
    pub time_of_day: f32,
    pub day: u32,
    pub inv_open: bool,
    pub craft_open: bool,
    pub map_open: bool,
    pub loot: Option<LootSource>,
    pub loot_show_self: bool,
    pub build_piece: Piece,
    pub ghost: Option<Ghost>,
    pub cursor_item: Option<Slot>,
    pub cursor_cond: f32,
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub mclick: bool,
    pub mrclick: bool,
    pub mdown: bool,
    pub ui_click: bool,
    pub wheel: f32,
    pub ui_want_wheel: f32,
    pub scroll_craft: f32,
    pub scroll_inv: f32,
    pub scroll_loot: f32,
    pub hover_tip: Option<(Vec<String>, f32, f32)>,
    pub ghost_icon: Option<(usize, u32)>, // item index, state
    pub terrain: Vec<GpuMesh>,
    pub water: GpuMesh,
    pub debug_tri: Option<GpuMesh>,
    pub vw: f32,
    pub scale: f32,
    pub asset_dir: PathBuf,
    pub save_path: PathBuf,
    pub menu_angle: f32,
    pub frame: u64,
    pub fps: f32,
    pub show_fps: bool,
    pub help_open: bool,
    pub debug: bool,
    pub pending_exit: bool,
    pub loot_sel: usize,
    pub crafting_filter: u8,
    pub game_time: f32,
    pub auto_smelt: bool,
    pub ui_hover_slot: i32,
    pub inv_click_handled: bool,
    pub spawn_animals_t: f32,
    pub pause_t: f32,
    pub furnace_flash: f32,
    pub events: Vec<Toast>,
    pub mags: Vec<(i32, i32)>,
    pub save_timer: f32,
    pub saved_flash: f32,
    pub craft_detail: Option<usize>,
    pub ui_inside_list: bool,
}

fn data_dir() -> PathBuf {
    if let Ok(p) = std::env::current_dir() {
        if p.join("assets").join("data.tsv").exists() {
            return p.join("assets");
        }
        if p.join("OLDGAME_RUST").join("assets").join("data.tsv").exists() {
            return p.join("OLDGAME_RUST").join("assets");
        }
        if let Some(par) = p.parent() {
            if p.join("OLDGAME.exe").exists() && par.join("assets").join("data.tsv").exists() {
                return par.join("assets");
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("assets").join("data.tsv").exists() {
                return dir.join("assets");
            }
            if let Some(par) = dir.parent() {
                if par.join("assets").join("data.tsv").exists() {
                    return par.join("assets");
                }
                if par.join("OLDGAME_RUST").join("assets").join("data.tsv").exists() {
                    return par.join("OLDGAME_RUST").join("assets");
                }
                if let Some(gp) = par.parent() {
                    if gp.join("OLDGAME_RUST").join("assets").join("data.tsv").exists() {
                        return gp.join("OLDGAME_RUST").join("assets");
                    }
                }
            }
        }
    }
    PathBuf::from("assets")
}

fn save_location() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("assets").join("data.tsv").exists() {
                return dir.join("savegame.txt");
            }
            if let Some(par) = dir.parent() {
                if par.join("OLDGAME_RUST").join("assets").join("data.tsv").exists() {
                    return par.join("OLDGAME_RUST").join("savegame.txt");
                }
            }
        }
    }
    if let Ok(p) = std::env::current_dir() {
        if p.join("OLDGAME_RUST").join("assets").join("data.tsv").exists() {
            return p.join("OLDGAME_RUST").join("savegame.txt");
        }
        if p.join("assets").join("data.tsv").exists() {
            return p.join("savegame.txt");
        }
    }
    PathBuf::from("savegame.txt")
}

impl App {
    pub fn new() -> Result<App, String> {
        let asset_dir = data_dir();
        let data = Data::load(&asset_dir)?;
        // test/automation modes via env: OLDGAME_AUTO=menu|game (auto start), OLDGAME_CAP=2 (message-driven look), OLDGAME_STARTPOS=x,y,z,yaw
        let auto = std::env::var("OLDGAME_AUTO").unwrap_or_default();
        let capmode: u32 = std::env::var("OLDGAME_CAP").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        let plat = Platform { hwnd: std::ptr::null_mut(), hdc: std::ptr::null_mut(), hglrc: std::ptr::null_mut(), width: 0, height: 0, core: false, gl_version: String::new(), gl_renderer: String::new(), last_time: 0.0, freq: 1, start_time: 0.0, cursor_locked: false, cursor_center: (0, 0), mouse_x: 0.0, mouse_y: 0.0 };
        let mut plat = plat;
        plat.open("OLDGAME", 1280, 720)?;
        let size = plat.width as f32;
        let (r, mut gpu) = Renderer::new(&data.icons, data.icon_size, data.icon_count)?;
        let icon_count = data.icon_count;
        let mut r = r;
        // register procedural textures
        let texs = models::make_textures();
        let icon_size = data.icon_size;
        let layers: Vec<(Vec<u8>, u32, bool)> = texs.iter().map(|(_n, d, sz)| (d.clone(), *sz, true)).collect();
        if let Ok(pth) = std::env::var("OLDGAME_TEXNAMES") {
            let _ = std::fs::write(pth, texs.iter().map(|t| t.0.clone()).collect::<Vec<_>>().join(","));
        }
        let base = r.add_texture_layers(&layers)?;
        let tex_base = base as f32;
        let _ = icon_size;
        let _ = icon_count;
        let layer_next = base + texs.len() as u32;
        let mut models = ModelLib::new(&mut gpu);
        gl::register_static_models(&mut gpu, &mut models.ids);
        r.set_ui_size(1280.0, 720.0);
        // terrain
        let (terrain, water) = render::build_terrain(&data, tex_base, &mut gpu);
        let debug_tri = {
            let mut mb = gl::MeshBuilder::new();
            let c = [1.0f32, 0.0, 1.0, 1.0];
            mb.tri(V3::new(-30.0, 4.0, 8.0), V3::new(30.0, 4.0, 8.0), V3::new(0.0, 20.0, 8.0), c, 9.0);
            let id = mb.upload(&mut gpu);
            Some(gpu[id].clone_mesh())
        };
        let mut audio = Audio::new();
        audio.load_dir(&asset_dir.join("sfx"));
        let seed = 0x0D_1D_6A_3E_u64;
        let world = World::new(&data, seed);
        let spawn = world.spawn;
        let (player, recipes) = Player::new(&data, spawn);
        let save_path = save_location();
        let app = App {
            plat,
            data,
            audio,
            r,
            gpu,
            models,
            tex_base,
            layer_next,
            world,
            player,
            recipes,
            rng: Rng::new(0xC0FFEE),
            screen: Screen::Menu,
            menu_page: 0,
            paused: false,
            time_of_day: 0.30,
            day: 1,
            inv_open: false,
            craft_open: false,
            map_open: false,
            loot: None,
            loot_show_self: true,
            build_piece: Piece::Foundation,
            ghost: None,
            cursor_item: None,
            cursor_cond: 0.0,
            mouse_x: 0.0,
            mouse_y: 0.0,
            mclick: false,
            mrclick: false,
            mdown: false,
            ui_click: false,
            wheel: 0.0,
            ui_want_wheel: 0.0,
            scroll_craft: 0.0,
            scroll_inv: 0.0,
            scroll_loot: 0.0,
            hover_tip: None,
            ghost_icon: None,
            terrain,
            water,
            debug_tri,
            vw: 1280.0,
            scale: 1.0,
            asset_dir,
            save_path,
            menu_angle: 0.6,
            frame: 0,
            fps: 60.0,
            show_fps: false,
            help_open: false,
            debug: false,
            pending_exit: false,
            loot_sel: 0,
            crafting_filter: 0,
            game_time: 0.0,
            auto_smelt: true,
            ui_hover_slot: -1,
            inv_click_handled: false,
            spawn_animals_t: 0.0,
            pause_t: 0.0,
            furnace_flash: 0.0,
            events: Vec::new(),
            mags: vec![(-1, 0); 36],
            save_timer: 0.0,
            saved_flash: 0.0,
            craft_detail: None,
            ui_inside_list: false,
        };
        let mut app = app;
        if capmode != 0 {
            app.plat.set_capmode(capmode);
        }
        if auto == "game" {
            app.start_new_game();
            if capmode == 2 {
                app.plat.set_capmode(capmode);
            }
            if let Ok(sp) = std::env::var("OLDGAME_STARTPOS") {
                let v: Vec<f32> = sp.split(',').filter_map(|x| x.parse().ok()).collect();
                if v.len() >= 3 {
                    app.player.pos = V3::new(v[0], v[1], v[2]);
                    app.player.spawn_pos = V3::new(v[0], v[1], v[2]);
                }
                if v.len() >= 4 {
                    app.player.yaw = v[3];
                }
                if v.len() >= 5 {
                    app.player.pitch = v[4];
                }
            }
            if let Ok(tp) = std::env::var("OLDGAME_TIME") {
                if let Ok(t) = tp.parse::<f32>() {
                    app.time_of_day = t;
                }
            }
            if let Ok(fl) = std::env::var("OLDGAME_GIVE") {
                // OLDGAME_GIVE="rifle.ak=1,ammo.rifle=120,workbench1=1"
                let items: Vec<(String, u32)> = fl.split(',').filter_map(|p| p.split_once('=').map(|(a, b)| (a.to_string(), b.parse().unwrap_or(1)))).collect();
                for (sn, n) in items {
                    if let Some(i) = app.data.id(&sn) {
                        let cm = app.data.items[i].cond_max;
                        let p = &mut app.player;
                        p.add_item(&app.data, i, n, cm);
                    }
                }
                // surface the first given weapon on the bar for convenience
                let weapon = app.player.inv.iter().position(|sl| !sl.is_empty() && app.data.items[sl.item].is_ranged());
                if let Some(i) = weapon {
                    let item = app.player.inv[i].item;
                    app.player.bar[5] = item;
                }
                app.player.sync_bar();
            }
            if let Ok(b) = std::env::var("OLDGAME_BUILD") {
                app.test_build(&b);
            }
        }
        Ok(app)
    }

    pub fn test_build(&mut self, script: &str) {
        // semi-colon separated entries "piece:x,y,z:yaw[:grade]" for automated layout tests
        for ent in script.split(';') {
            let c: Vec<&str> = ent.split(':').collect();
            if c.len() < 3 {
                continue;
            }
            let piece = Piece::from_key(c[0]);
            let coords: Vec<f32> = c[1].split(',').filter_map(|v| v.parse().ok()).collect();
            if coords.len() < 3 {
                continue;
            }
            let yaw = c.get(2).and_then(|v| v.parse().ok()).unwrap_or(0.0);
            let grade = c.get(3).and_then(|v| v.parse().ok()).unwrap_or(0);
            let id = self.world.new_id();
            self.world.buildings.push(Building {
                id,
                piece,
                pos: V3::new(coords[0], coords[1], coords[2]),
                yaw,
                grade,
                hp: Piece::grade_hp(grade, piece),
                max_hp: Piece::grade_hp(grade, piece),
                flash: 0.0,
            });
        }
    }

    pub fn start_new_game(&mut self) {
        self.world = World::new(&self.data, 0x0D_1D_6A_3E_u64);
        let spawn = self.world.spawn;
        let (p, rec) = Player::new(&self.data, spawn);
        self.player = p;
        self.recipes = rec;
        self.time_of_day = 0.30;
        self.day = 1;
        self.game_time = 0.0;
        self.screen = Screen::Game;
        self.menu_page = 0;
        self.mags = vec![(-1, 0); 36];
        self.events.clear();
        self.save_timer = 0.0;
        self.give_starter_kit();
        self.plat.set_capture(true);
        self.audio.play("click", 0.5);
    }

    fn give_starter_kit(&mut self) {
        // A small quality-of-life starter kit on top of the rock & torch (documented in README)
        let data = &self.data;
        let mut give = |p: &mut Player, sn: &str, n: u32| {
            if let Some(i) = data.id(sn) {
                p.add_item(data, i, n, data.items[i].cond_max);
            }
        };
        let mut p = std::mem::replace(&mut self.player, Player::new(&self.data, V3::ZERO).0);
        give(&mut p, "stones", 60);
        give(&mut p, "wood", 200);
        give(&mut p, "cloth", 30);
        give(&mut p, "apple", 3);
        give(&mut p, "bandage", 2);
        give(&mut p, "arrow.wooden", 24);
        give(&mut p, "building.planner", 1);
        give(&mut p, "hammer", 1);
        give(&mut p, "sleepingbag", 1);
        give(&mut p, "scrap", 25);
        // quick-access bar for the starter items
        if let Some(i) = self.data.id("building.planner") {
            p.bar[2] = i;
        }
        if let Some(i) = self.data.id("hammer") {
            p.bar[3] = i;
        }
        if let Some(i) = self.data.id("bandage") {
            p.bar[4] = i;
        }
        self.player = p;
    }

    pub fn close_overlays(&mut self) {
        if let Some(sl) = self.cursor_item.take() {
            self.player.add_item(&self.data, sl.item, sl.count, sl.cond);
        }
        self.inv_open = false;
        self.craft_open = false;
        self.map_open = false;
        self.loot = None;
        self.help_open = false;
    }

    pub fn any_overlay(&self) -> bool {
        self.inv_open || self.craft_open || self.map_open || self.loot.is_some() || self.paused || self.help_open
    }

    pub fn run(&mut self) {
        let mut last = Instant::now();
        loop {
            self.frame += 1;
            self.plat.pump();
            let dt_raw = self.plat.begin_frame();
            let dt = dt_raw.clamp(0.0, 0.05);
            let _ = last;
            let _ = dt_raw;
            // fps smoothing
            let inst = 1.0 / dt_raw.max(0.0001);
            self.fps = self.fps * 0.92 + inst * 0.08;
            last = Instant::now();

            self.gather_input();
            self.render_ui();
            if self.screen == Screen::Game && !self.any_overlay() && !self.ui_click {
                self.update_held_actions(dt);
            }
            self.update(dt);
            self.render();
            if self.frame % 30 == 0 {
                let mut dbg = String::new();
                dbg.push_str(&format!("frame {}\n", self.frame));
                dbg.push_str(&format!("terrain_chunks {}\n", self.terrain.len()));
                dbg.push_str(&format!("gpu_meshes {}\n", self.gpu.len()));
                dbg.push_str(&format!("camera {:?} yaw {} pitch {}\n", self.player.pos, self.player.yaw, self.player.pitch));
                dbg.push_str(&format!("gl_error {}\n", unsafe { crate::platform::glGetError() }));
                dbg.push_str(&format!("textures {} tex_base {} locs tex={} layer={} unlit={} mvp={}\n", self.r.layers, self.tex_base, self.r.wu.tex, self.r.wu.layer_offset, self.r.wu.unlit, self.r.wu.mvp));
                dbg.push_str(&format!("save_path {:?}\n", self.save_path));
                dbg.push_str(&format!("decor {} tuft_id {:?} shadow_id {:?}\n", self.world.decor.len(), self.models.ids.get("tuft"), self.models.ids.get("blobshadow")));
                {
                    let fc = self.build_frame();
                    let clip = fc.vp.transform_point(V3::new(0.0, 8.0, 0.0));
                    dbg.push_str(&format!("clip(0,8,0) {:?}\n", clip));
                    dbg.push_str(&format!("vp {:?}\n", fc.vp.m));
                }
                unsafe {
                    if let Some(inp) = crate::platform::G_INPUT.as_ref() {
                        dbg.push_str(&format!("inp dx {} dy {} mx {} my {} cap {}\n", inp.dx, inp.dy, inp.mx, inp.my, crate::platform::capmode()));
                    }
                }
                if let Ok(pth) = std::env::var("OLDGAME_DEBUGFILE") {
                    let _ = std::fs::write(pth, dbg);
                }
            }
            self.r.flush_ui(self.plat.width, self.plat.height);
            self.plat.swap();
            let inp = self.plat.input();
            inp.end_frame();
            self.mclick = false;
            self.mrclick = false;
            self.ui_want_wheel = 0.0;
            self.hover_tip = None;
            self.ui_click = false;
            self.ghost_icon = None;
            if self.pending_exit || inp.quit {
                if self.screen == Screen::Game {
                    self.save_game();
                }
                break;
            }
        }
    }

    fn gather_input(&mut self) {
        let w = self.plat.width as f32;
        let h = self.plat.height as f32;
        self.scale = (h / VH).max(0.25);
        self.vw = w / self.scale;
        self.r.set_ui_size(self.vw, VH);
        let (mx, my) = self.plat.raw_mouse();
        self.mouse_x = mx / self.scale;
        self.mouse_y = my / self.scale;
        let inp = self.plat.input();
        self.mclick = inp.b_pressed[0];
        self.mrclick = inp.b_pressed[1];
        self.mdown = inp.buttons[0];
        self.wheel = 0.0;
    }
}

fn main() {
    let mut app = match App::new() {
        Ok(a) => a,
        Err(e) => {
            platform::message_box("OLDGAME - startup error", &e);
            return;
        }
    };
    app.run();
}
