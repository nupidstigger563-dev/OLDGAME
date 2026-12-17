//! Terrain generation, world drawing (sky, terrain, water, entities, buildings, particles),
//! and the first-person view-model renderer.

#![allow(non_snake_case, unused_unsafe)]

use crate::gl::*;
use crate::math::*;
use crate::models::*;
use crate::platform::*;
use crate::world::*;
use crate::*;

pub const TERRAIN_RES: usize = 192;

pub fn build_terrain(data: &Data, tex_base: f32, gpu: &mut Vec<GpuMesh>) -> (Vec<GpuMesh>, GpuMesh) {
    // tex_base is the array-texture layer index of the first procedural layer (ground = tex_base + 9)
    // grid over the whole map
    let n = TERRAIN_RES;
    let world = data.map.world;
    // the mapped heightfield covers the middle of `world`; extrapolate the cell size so the grid
    // spans the full world using the heightfield's coordinate mapping
    let origin_x = -world * 0.5;
    let origin_z = -world * 0.5;
    let step = world / n as f32;
    // cell size of the height map
    let cell = data.map.world / (data.map.size - 1) as f32;
    let _ = cell;
    // height AT uses x / world + 0.5 => world coordinate span equals the heightfield span.
    // The grid therefore covers the exact same span as the heightfield.
    let hw = data.map.world * 0.5;
    let step = data.map.world / n as f32;
    let origin = -hw;

    // sample heights + colours
    let mut hs = vec![0.0f32; (n + 1) * (n + 1)];
    for j in 0..=n {
        for i in 0..=n {
            let x = origin + i as f32 * step;
            let z = origin + j as f32 * step;
            hs[j * (n + 1) + i] = data.map.height_at(x, z);
        }
    }
    let _ = (origin_x, origin_z);
    let vps = (n / 16).max(8); // vertices per chunk side
    let chunks = n / vps;
    let mut meshes = Vec::new();
    for cz in 0..chunks {
        for cx in 0..chunks {
            let mut mb = MeshBuilder::new();
            let mut idx_map: Vec<u32> = vec![0; (vps + 1) * (vps + 1)];
            for j in 0..=vps {
                for i in 0..=vps {
                    let gi = cx * vps + i;
                    let gj = cz * vps + j;
                    let x = origin + gi as f32 * step;
                    let z = origin + gj as f32 * step;
                    let h = hs[gj * (n + 1) + gi];
                    // normal
                    let hx = hs[gj * (n + 1) + gi.min(n - 1) + 1] - hs[gj * (n + 1) + gi.saturating_sub(1).max(0)];
                    let hz = hs[(gj + 1).min(n) * (n + 1) + gi] - hs[gj.saturating_sub(1) * (n + 1) + gi];
                    let nrm = V3::new(-hx, 2.0 * step, -hz).norm();
                    // colour by height / noise
                    let hsh = ((x * 0.021).sin() * 0.5 + (z * 0.017).cos() * 0.5) * 0.5 + 0.5;
                    let hsh2 = ((x * 0.07 + 1.3).sin() * (z * 0.061).cos()) * 0.5 + 0.5;
                    let mut col = [1.0f32, 1.0, 1.0, 1.0];
                    if h < 0.6 {
                        col = [0.76, 0.70, 0.50, 1.0];
                    } else if h < 1.9 {
                        let t = smooth(0.6, 1.9, h);
                        col = [lerp(0.76, 0.42, t), lerp(0.70, 0.55, t), lerp(0.50, 0.28, t), 1.0];
                    } else {
                        // grass shades
                        let g = 0.82 + hsh * 0.24 + (hsh2 - 0.5) * 0.16;
                        col = [0.33 * g, 0.46 * g, 0.22 * g, 1.0];
                        // rock/dirt on steep slopes / high altitude
                        if nrm.y < 0.82 || h > 28.0 {
                            let t = clamp((0.86 - nrm.y) / 0.2, 0.0, 1.0).max(smooth(26.0, 38.0, h));
                            let rc = [0.44, 0.42, 0.40];
                            col = [lerp(col[0], rc[0], t), lerp(col[1], rc[1], t), lerp(col[2], rc[2], t), 1.0];
                        }
                        if h > 40.0 {
                            let t = smooth(40.0, 48.0, h);
                            col = [lerp(col[0], 0.86, t), lerp(col[1], 0.90, t), lerp(col[2], 0.94, t), 1.0];
                        }
                    }
                    // small dithering for a less flat look
                    let d = 0.94 + hsh2 * 0.12;
                    col[0] *= d;
                    col[1] *= d;
                    col[2] *= d;
                    // ground layer (procedural, neutral); uLayerOffset adds the base
                    let layer = 9.0;
                    let id = mb.vert(V3::new(x, h, z), nrm, col, [x * 0.55, z * 0.55], layer);
                    idx_map[j * (vps + 1) + i] = id;
                }
            }
            for j in 0..vps {
                for i in 0..vps {
                    let a = idx_map[j * (vps + 1) + i];
                    let b = idx_map[j * (vps + 1) + i + 1];
                    let c = idx_map[(j + 1) * (vps + 1) + i];
                    let d = idx_map[(j + 1) * (vps + 1) + i + 1];
                    mb.idx.extend_from_slice(&[a, c, b, b, c, d]);
                }
            }
            if cx == 0 && cz == 0 {
                if let Ok(p) = std::env::var("OLDGAME_TERRDBG") {
                    let mut out = String::new();
                    out.push_str(&format!("verts {} idx {}\n", mb.v.len(), mb.idx.len()));
                    for k in 0..(mb.v.len() / VSTRIDE).min(6) {
                        let o = k * VSTRIDE;
                        out.push_str(&format!("{:?}\n", &mb.v[o..o + VSTRIDE]));
                    }
                    out.push_str(&format!("idx {:?}\n", &mb.idx[..mb.idx.len().min(12)]));
                    let _ = std::fs::write(p, out);
                }
            }
            let id = mb.upload(gpu);
            meshes.push(gpu[id].clone_mesh());
        }
    }
    // water plane
    let mut wb = MeshBuilder::new();
    let w = hw * 1.6;
    let y = 0.0;
    let col = [0.16, 0.42, 0.52, 0.86];
    let layer = 9.0;
    let _ = tex_base;
    let mut p = |x: f32, z: f32| wb.vert(V3::new(x, y, z), V3::UP, col, [0.0, 0.0], layer);
    let a = p(-w, -w);
    let b = p(w, -w);
    let c = p(w, w);
    let d = p(-w, w);
    wb.idx.extend_from_slice(&[a, c, b, a, d, c]);
    let wid = wb.upload(gpu);
    let water = gpu[wid].clone_mesh();
    (meshes, water)
}

impl GpuMesh {
    pub fn clone_mesh(&self) -> GpuMesh {
        GpuMesh { vao: self.vao, vbo: self.vbo, ibo: self.ibo, indices: self.indices, vertices: self.vertices }
    }
}

pub struct FrameCtx {
    pub sun_dir: V3,
    pub sun_col: V3,
    pub ambient: V3,
    pub fog_col: V3,
    pub fog_density: f32,
    pub view: M4,
    pub proj: M4,
    pub vp: M4,
    pub cam_pos: V3,
    pub night: f32,
    pub light_pos: V3,
    pub light_col: V3,
    pub time: f32,
}

impl App {
    pub fn sky_params(&self) -> (V3, V3, V3, V3, f32) {
        // returns sun_dir, sun_col, ambient, horizon/zenith blend handled by caller
        let t = self.time_of_day; // 0..1 day
        // sun angle: sunrise at 0.05, noon 0.30, sunset 0.58, night 0.62..0.95
        let day01 = if t < 0.6 {
            t / 0.6
        } else {
            (t - 0.6) / 0.4
        };
        let a = if t < 0.6 {
            std::f32::consts::PI * day01
        } else {
            std::f32::consts::PI * (1.0 + day01)
        };
        // sun travels east -> west: x = cos(a), y = sin(a), slight z tilt
        let mut sd = V3::new(a.cos() * 0.9, a.sin(), 0.35).norm();
        if t >= 0.6 {
            // moon is the light source at night: fixed high position
            sd = V3::new(-0.35, 0.62, -0.7).norm();
        }
        let elev = sd.y.clamp(0.0, 1.0);
        // warm low sun, neutral high sun
        let warm = V3::new(1.0, 0.66, 0.40);
        let noon = V3::new(1.0, 0.97, 0.90);
        let sc = warm.lerp(noon, smooth(0.05, 0.45, elev));
        let dayness = smooth(-0.08, 0.15, a.sin()) * if t < 0.6 { 1.0 } else { 0.0 };
        let sun_col = sc.mul(0.80 * dayness + 0.07);
        let night_amb = V3::new(0.07, 0.10, 0.18);
        let day_amb = V3::new(0.26, 0.30, 0.36);
        let amb = night_amb.lerp(day_amb, dayness);
        let _ = dayness_to_horizon;
        (sd, sun_col, amb, V3::new(dayness, dayness, dayness), 1.0 - dayness)
    }

    pub fn build_frame(&self) -> FrameCtx {
        let (sun_dir, sun_col, ambient, dayness, night) = self.sky_params();
        let _ = dayness;
        // horizon colour depends on dayness and sun height
        let day_h = V3::new(0.54, 0.68, 0.86);
        let dusk_h = V3::new(0.90, 0.48, 0.28);
        let night_h = V3::new(0.04, 0.06, 0.12);
        let d01 = (1.0 - night).clamp(0.0, 1.0);
        let horizon = night_h.lerp(dusk_h, smooth(0.0, 0.5, d01)).lerp(day_h, smooth(0.45, 0.95, d01));
        let p = &self.player;
        let eye = self.eye_pos();
        let aspect = self.plat.width as f32 / self.plat.height.max(1) as f32;
        let fov = (78.0f32.to_radians()) * (1.0 - 0.16 * p.ads);
        let proj = M4::perspective(fov, aspect, 0.08, 900.0);
        let view = if self.screen == Screen::Menu || p.third_person {
            if self.screen == Screen::Menu {
                let a = self.menu_angle;
                let center = V3::new(p.pos.x, self.data.map.height_at(p.pos.x, p.pos.z) + 2.0, p.pos.z);
                let eye = center.add(V3::new(a.sin() * 26.0, 11.0, a.cos() * 26.0));
                M4::look_at(eye, center.add(V3::new(0.0, 3.0, 0.0)), V3::UP)
            } else {
                let fwd = V3::new(p.yaw.sin(), 0.0, p.yaw.cos());
                let eye = p.pos.add(V3::new(0.0, 1.55, 0.0)).sub(fwd.mul(4.2)).add(V3::new(0.0, 0.8, 0.0));
                V3::new(0.0, 0.0, 0.0);
                let _ = fwd;
                let target = p.pos.add(V3::new(0.0, 1.4, 0.0));
                M4::look_at(eye, target, V3::UP)
            }
        } else {
            let (sy, cy) = (p.yaw + p.recoil_yaw).sin_cos();
            let (sp, cp) = (p.pitch + p.recoil_pitch).sin_cos();
            let fwd = V3::new(sy * cp, sp, cy * cp);
            M4::look_at(eye, eye.add(fwd), V3::UP)
        };
        let vp = proj.mul(&view);
        let fog_density = 0.0038 + night * 0.0016;
        FrameCtx {
            sun_dir,
            sun_col,
            ambient,
            fog_col: horizon,
            fog_density,
            view,
            proj,
            vp,
            cam_pos: if self.screen == Screen::Menu {
                let a = self.menu_angle;
                let p = &self.player;
                let center = V3::new(p.pos.x, self.data.map.height_at(p.pos.x, p.pos.z) + 2.0, p.pos.z);
                center.add(V3::new(a.sin() * 26.0, 11.0, a.cos() * 26.0))
            } else {
                self.eye_pos()
            },
            night,
            light_pos: if self.player.held().and_then(|s| self.data.items.get(s.item)).map(|d| d.short == "torch").unwrap_or(false) { self.eye_pos() } else { V3::new(0.0, -100.0, 0.0) },
            light_col: if self.player.held().and_then(|s| self.data.items.get(s.item)).map(|d| d.short == "torch").unwrap_or(false) { V3::new(1.6, 1.15, 0.6) } else { V3::ZERO },
            time: self.game_time,
        }
    }

    pub fn eye_pos(&self) -> V3 {
        let p = &self.player;
        let mut y = 1.66;
        if p.crouch {
            y = 1.15;
        }
        p.pos.add(V3::new(0.0, y + p.bob, 0.0))
    }

    pub fn render(&mut self) {
        let fc = self.build_frame();
        unsafe {
            glViewport(0, 0, self.plat.width, self.plat.height);
            glClearColor(fc.fog_col.x, fc.fog_col.y, fc.fog_col.z, 1.0);
            glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
            // sky
            glDisable(GL_DEPTH_TEST);
            glDisable(GL_CULL_FACE);
            GL_USE_PROGRAM.unwrap()(self.r.sky_prog);
            let inv_vp = invert(&fc.vp);
            set_m4(self.r.sky_prog, "uInvVP", &inv_vp);
            set_v3(self.r.sky_prog, "uCamPos", fc.cam_pos);
            let zenith_day = V3::new(0.16, 0.34, 0.66);
            let zenith_night = V3::new(0.015, 0.025, 0.07);
            let zenith = zenith_night.lerp(zenith_day, (1.0 - fc.night).clamp(0.0, 1.0));
            let horizon = fc.fog_col;
            set_v3(self.r.sky_prog, "uZenith", zenith);
            set_v3(self.r.sky_prog, "uHorizon", horizon);
            set_v3(self.r.sky_prog, "uSunDir", fc.sun_dir);
            set_v3(self.r.sky_prog, "uSunCol", fc.sun_col);
            set_f(self.r.sky_prog, "uNight", fc.night);
            set_f(self.r.sky_prog, "uTime", fc.time);
            bind_vertex_array(self.r.empty_vao);
            glDrawArrays(GL_TRIANGLES, 0, 3);
            bind_vertex_array(0);

            // world
            glEnable(GL_DEPTH_TEST);
            glDepthFunc(GL_LESS);
            glDepthMask(1);
            glEnable(GL_CULL_FACE);
            glCullFace(GL_BACK);
            glFrontFace(GL_CCW);
            GL_USE_PROGRAM.unwrap()(self.r.world_prog);
            let p = self.r.world_prog;
            GL_ACTIVE_TEXTURE.unwrap()(GL_TEXTURE0);
            GL_BIND_TEXTURE.unwrap()(GL_TEXTURE_2D_ARRAY, self.r.array_tex);
            GL_UNIFORM1I.unwrap()(self.r.wu.tex, 0);
            GL_UNIFORM_MATRIX4FV.unwrap()(self.r.wu.mvp, 1, 0, fc.vp.m.as_ptr());
            GL_UNIFORM3F.unwrap()(self.r.wu.sun_dir, fc.sun_dir.x, fc.sun_dir.y, fc.sun_dir.z);
            GL_UNIFORM3F.unwrap()(self.r.wu.sun_col, fc.sun_col.x, fc.sun_col.y, fc.sun_col.z);
            GL_UNIFORM3F.unwrap()(self.r.wu.ambient, fc.ambient.x, fc.ambient.y, fc.ambient.z);
            GL_UNIFORM3F.unwrap()(self.r.wu.fog_col, fc.fog_col.x, fc.fog_col.y, fc.fog_col.z);
            GL_UNIFORM1F.unwrap()(self.r.wu.fog_density, fc.fog_density);
            GL_UNIFORM3F.unwrap()(self.r.wu.cam_pos, fc.cam_pos.x, fc.cam_pos.y, fc.cam_pos.z);
            GL_UNIFORM4F.unwrap()(self.r.wu.tint, 1.0, 1.0, 1.0, 1.0);
            GL_UNIFORM3F.unwrap()(self.r.wu.light_pos, fc.light_pos.x, fc.light_pos.y, fc.light_pos.z);
            GL_UNIFORM3F.unwrap()(self.r.wu.light_col, fc.light_col.x, fc.light_col.y, fc.light_col.z);
            GL_UNIFORM1F.unwrap()(self.r.wu.time, fc.time);
            GL_UNIFORM1F.unwrap()(self.r.wu.water, 0.0);
            GL_UNIFORM1F.unwrap()(self.r.wu.fog_on, 1.0);
            GL_UNIFORM1I.unwrap()(self.r.wu.layer_offset, self.tex_base as i32);
            let ident = M4::identity();
            GL_UNIFORM_MATRIX4FV.unwrap()(self.r.wu.model, 1, 0, ident.m.as_ptr());
            let _ = p;

            // terrain (cull chunks by distance to the player)
            let cpos = self.player.pos;
            glDisable(GL_CULL_FACE);
            if let Ok(v) = std::env::var("OLDGAME_UNLIT") {
                let f = v.parse::<f32>().unwrap_or(1.0);
                GL_UNIFORM1F.unwrap()(self.r.wu.unlit, f);
            }
            for m in &self.terrain {
                self.r.draw_mesh(m);
            }
            GL_UNIFORM1F.unwrap()(self.r.wu.unlit, 0.0);
            glEnable(GL_CULL_FACE);

            // entities
            self.draw_world_entities(&fc);
            // grass, ferns and shadows are blended on top of the opaque pass
            self.draw_ground_decor();

            // water last (transparent)
            glEnable(GL_BLEND);
            glBlendFuncSep(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA);
            glDepthMask(0);
            GL_UNIFORM1F.unwrap()(self.r.wu.water, 1.0);
            GL_UNIFORM_MATRIX4FV.unwrap()(self.r.wu.model, 1, 0, ident.m.as_ptr());
            self.r.draw_mesh(&self.water);
            glDepthMask(1);
            glDisable(GL_BLEND);
            GL_UNIFORM1F.unwrap()(self.r.wu.water, 0.0);

            // view model
            if self.screen == Screen::Game && !self.player.dead && !self.player.third_person {
                self.draw_viewmodel(&fc);
            }
            let _ = cpos;
            bind_vertex_array(0);
        }
    }

    pub fn set_model(&self, m: &M4) {
        unsafe { GL_UNIFORM_MATRIX4FV.unwrap()(self.r.wu.model, 1, 0, m.m.as_ptr()) }
    }
    pub fn set_tint(&self, t: [f32; 4]) {
        unsafe { GL_UNIFORM4F.unwrap()(self.r.wu.tint, t[0], t[1], t[2], t[3]) }
    }

    fn draw_ground_decor(&self) {
        let cam = self.player.pos;
        let ids = &self.models.ids;
        let Some(&tuft) = ids.get("tuft") else { return };
        let Some(&shadow) = ids.get("blobshadow") else { return };
        unsafe {
            glEnable(GL_BLEND);
            glBlendFuncSep(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA);
            glDepthMask(0);
            glDisable(GL_CULL_FACE);
            if std::env::var("OLDGAME_TUFTMAGENTA").is_ok() {
                GL_UNIFORM1F.unwrap()(self.r.wu.unlit, 1.0);
            }
            // procedural grass tufts on a hash grid
            if std::env::var("OLDGAME_TUFTZERO").is_ok() {
                GL_UNIFORM1I.unwrap()(self.r.wu.layer_offset, 0);
            }
            if let Ok(v) = std::env::var("OLDGAME_TUFTHARD") {
                let l: f32 = v.parse().unwrap_or(695.0);
                if l < -0.5 {
                    GL_UNIFORM1F.unwrap()(self.r.wu.unlit, 6.0);
                } else if l < 0.0 {
                    GL_UNIFORM1F.unwrap()(self.r.wu.unlit, 4.0);
                } else {
                    GL_UNIFORM1F.unwrap()(self.r.wu.unlit, 3.0);
                    GL_UNIFORM1F.unwrap()(self.r.wu.debug_layer, l);
                }
            }
            let mut cur_layer = 0i32;
            GL_GET_UNIFORMIV.unwrap()(self.r.world_prog, self.r.wu.layer_offset, &mut cur_layer);
            let mut drawn = 0u32;
            let step = 1.7f32;
            let r = 34.0f32;
            let ix0 = ((cam.x - r) / step).floor() as i32;
            let ix1 = ((cam.x + r) / step).floor() as i32;
            let iz0 = ((cam.z - r) / step).floor() as i32;
            let iz1 = ((cam.z + r) / step).floor() as i32;
            for iz in iz0..=iz1 {
                for ix in ix0..=ix1 {
                    let hsh = hash3(ix, iz, 17);
                    if hsh > 0.62 {
                        continue;
                    }
                    let x = ix as f32 * step + hash3(ix, iz, 3) * step;
                    let z = iz as f32 * step + hash3(ix, iz, 5) * step;
                    let biome = self.data.map.biome(x, z);
                    let density = match biome { 2 => 0.62, 3 => 0.55, 4 => 0.12, 1 => 0.05, _ => 0.0 };
                    if hsh > density * 0.62 {
                        continue;
                    }
                    let y = self.data.map.height_at(x, z);
                    if y < 0.4 {
                        continue;
                    }
                    let s = 0.75 + hash3(ix, iz, 9) * 0.7;
                    let m = M4::trs(V3::new(x, y + 0.03, z), hash3(ix, iz, 11) * 6.28, 0.0, 0.0, V3::new(s, s, s));
                    self.set_model(&m);
                    self.set_tint([1.0, 1.0, 1.0, 1.0]);
                    let mut rb = [0.0f32; 4];
                    GL_GET_UNIFORMFV.unwrap()(self.r.world_prog, self.r.wu.tint, rb.as_mut_ptr());
                    if drawn == 0 {
                        if let Ok(pth) = std::env::var("OLDGAME_TUFTDBG") {
                            let _ = std::fs::write(pth, format!("tint {:?} loc {}", rb, self.r.wu.tint));
                        }
                    }
                    self.r.draw_mesh(&self.gpu[tuft]);
                    drawn += 1;
                }
            }
            // placed decor (ferns, logs, mushrooms)
            for d in &self.world.decor {
                if d.pos.dist2(cam) > 70.0 * 70.0 { continue; }
                let name = match d.kind { 0 => "tuft", 1 => "fern", 2 => "log", _ => "mushroom" };
                if let Some(&id) = ids.get(name) {
                    let y = self.data.map.height_at(d.pos.x, d.pos.z);
                    let m = M4::trs(V3::new(d.pos.x, y - 0.03, d.pos.z), d.yaw, 0.0, 0.0, V3::splat(d.scale));
                    self.set_model(&m);
                    self.set_tint([1.0, 1.0, 1.0, 1.0]);
                    self.r.draw_mesh(&self.gpu[id]);
                }
            }
            // blob shadows under nodes / animals / player
            let sx = 1.0;
            let shadow_at = |pos: V3, size: f32, stretch: f32| {
                let m = M4::trs(V3::new(pos.x, self.data.map.height_at(pos.x, pos.z) + 0.03, pos.z), 0.0, 0.0, 0.0, V3::new(size * stretch, 1.0, size));
                self.set_model(&m);
                self.set_tint([1.0, 1.0, 1.0, 1.0]);
                self.r.draw_mesh(&self.gpu[shadow]);
            };
            for n in &self.world.nodes {
                if !n.alive || n.pos.dist2(cam) > 45.0 * 45.0 { continue; }
                if matches!(n.kind, crate::world::NodeKind::Tree) {
                    shadow_at(n.pos, 1.6 * n.scale, 1.0);
                } else if matches!(n.kind, crate::world::NodeKind::Rock) {
                    shadow_at(n.pos, 1.2 * n.scale, 1.0);
                }
            }
            for a in &self.world.animals {
                if a.state != crate::world::AiState::Dead && a.pos.dist2(cam) < 50.0 * 50.0 {
                    shadow_at(a.pos, 0.9 * a.size, 1.2);
                }
            }
            if !self.player.dead {
                shadow_at(self.player.pos, 0.55, 1.0);
            }
            let _ = sx;
            if let Ok(pth) = std::env::var("OLDGAME_TUFTDBG") {
                let _ = std::fs::write(pth, format!("drawn {} cells cam {:?} layer_uniform {} err {}", drawn, cam, cur_layer, glGetError()));
            }
            glDepthMask(1);
            glEnable(GL_CULL_FACE);
            glDisable(GL_BLEND);
            GL_UNIFORM1F.unwrap()(self.r.wu.unlit, 0.0);
        }
    }

    fn draw_world_entities(&self, fc: &FrameCtx) {
        let cam = self.player.pos;
        let dist2 = |p: V3| p.dist2(cam);
        let model_ids = &self.models.ids;
        let draw = |name: &str, m: &M4, tint: [f32; 4]| {
            if let Some(id) = model_ids.get(name) {
                self.set_model(m);
                self.set_tint(tint);
                self.r.draw_mesh(&self.gpu[*id]);
            }
        };
        let tex = self.tex_base;
        // --- nature nodes
        for n in &self.world.nodes {
            if dist2(n.pos) > 260.0 * 260.0 {
                continue;
            }
            let alive = n.alive;
            if !alive && !matches!(n.kind, NodeKind::Tree | NodeKind::Rock) {
                continue;
            }
            match n.kind {
                NodeKind::Tree => {
                    if n.looted && !alive {
                        // stump: draw tiny scaled trunk
                        let m = M4::trs(n.pos, n.yaw, 0.0, 0.0, V3::new(n.scale, n.scale * 0.25, n.scale));
                        draw("tree_pine_s", &m, [1.0, 1.0, 1.0, 1.0]);
                    } else {
                        let sway = if n.shake > 0.0 { (n.shake * 40.0).sin() * 0.05 * n.shake } else { 0.0 };
                        let m = M4::trs(n.pos, n.yaw, sway, sway * 0.5, V3::splat(n.scale));
                        draw(n.model, &m, [1.0, 1.0, 1.0, 1.0]);
                    }
                }
                NodeKind::Rock => {
                    if !alive && n.looted {
                        continue;
                    }
                    let s = if alive { n.scale } else { n.scale * (0.35 + 0.65 * (n.hp / n.max_hp).max(0.0)) };
                    let tint = match n.ore {
                        1 => [1.0, 0.82, 0.70, 1.0],
                        2 => [1.15, 1.08, 0.45, 1.0],
                        3 => [0.95, 0.88, 1.15, 1.0],
                        _ => [1.0, 1.0, 1.0, 1.0],
                    };
                    let m = M4::trs(n.pos, n.yaw, 0.0, 0.0, V3::splat(s));
                    draw("rock", &m, tint);
                }
                NodeKind::Hemp | NodeKind::Bush => {
                    if !alive {
                        continue;
                    }
                    let m = M4::trs(n.pos, n.yaw, 0.0, 0.0, V3::splat(n.scale));
                    draw(n.model, &m, [1.0, 1.0, 1.0, 1.0]);
                }
                NodeKind::Barrel | NodeKind::Crate => {
                    if !alive {
                        continue;
                    }
                    let m = M4::trs(n.pos, n.yaw, 0.0, 0.0, V3::splat(n.scale));
                    draw(n.model, &m, [1.0, 1.0, 1.0, 1.0]);
                }
            }
        }
        // --- buildings
        for b in &self.world.buildings {
            if dist2(b.pos) > 240.0 * 240.0 {
                continue;
            }
            draw_building(&self.r, &self.gpu, model_ids, b, tex);
        }
        // --- deployables
        for d in &self.world.deployables {
            if dist2(d.pos) > 220.0 * 220.0 {
                continue;
            }
            let flash = d.flash;
            let it = &self.data.items[d.item];
            let short = it.short.as_str();
            let name = match short {
                "campfire" => "campfire",
                "furnace" | "furnace.large" => "furnace",
                "box.wooden" | "box.wooden.large" => "box",
                "sleepingbag" | "bed" => "bag",
                "workbench1" | "workbench2" | "workbench3" => "workbench",
                "cupboard.tool" => "cupboard",
                "door.hinged.wood" | "door.hinged.metal" | "door.hinged.toptier" | "door.double.hinged.wood" | "door.double.hinged.metal" | "door.double.hinged.toptier" => "door",
                _ => "deploy",
            };
            let tint = [1.0 + flash, 1.0 + flash * 0.8, 1.0 + flash * 0.6, 1.0];
            let m = M4::trs(d.pos, d.yaw, 0.0, 0.0, V3::splat(1.0));
            draw(&format!("dep_{name}"), &m, tint);
            // fire particles are drawn later
        }
        // --- animals
        for a in &self.world.animals {
            if a.state == AiState::Dead {
                continue;
            }
            if dist2(a.pos) > 200.0 * 200.0 {
                continue;
            }
            let (model, _, _, _, _, _, _) = a.species.info();
            let bobv = (a.walk_phase * 2.0).sin() * 0.04 * (a.speed_now / 4.0).min(1.0);
            let m = M4::trs(a.pos.add(V3::new(0.0, bobv, 0.0)), a.yaw, 0.0, 0.0, V3::splat(a.size));
            draw(model, &m, [1.0 + a.flash, 1.0 + a.flash * 0.7, 1.0 + a.flash * 0.6, 1.0]);
        }
        // --- pickups
        for pk in &self.world.pickups {
            let t = self.world.time;
            let bobv = (t * 2.5 + pk.id as f32).sin() * 0.08 + 0.35;
            let pos = V3::new(pk.pos.x, pk.pos.y + bobv, pk.pos.z);
            let it = &self.data.items[pk.item];
            let name = pickup_model(it);
            let spin = t * 1.6 + pk.id as f32;
            let m = M4::trs(pos, spin, 0.25, 0.0, V3::splat(1.1));
            draw(name, &m, [1.0, 1.0, 1.0, 1.0]);
        }
        // --- backpacks
        for bp in &self.world.backpacks {
            let m = M4::trs(bp.pos, bp.id as f32, 0.0, 0.0, V3::new(1.2, 1.2, 1.2));
            draw("dep_bag", &m, [0.75, 0.65, 0.5, 1.0]);
        }
        // --- projectiles
        for pr in &self.world.projectiles {
            let dir = pr.vel.norm();
            let yaw = dir.x.atan2(dir.z);
            let pitch = -dir.y.asin();
            let name = match pr.kind {
                0 => "gun_tool",
                1 => "gun_rock",
                _ => "gun_ball",
            };
            let m = M4::trs(pr.pos, yaw, pitch, 0.0, V3::splat(if pr.kind == 1 { 2.2 } else { 0.7 }));
            draw(name, &m, [1.0, 1.0, 1.0, 1.0]);
        }
        // --- particles (billboard quads / tiny cubes)
        // cubes
        for pt in &self.world.particles {
            if pt.kind == 1 {
                let s = pt.size * (pt.life / pt.max).max(0.2);
                let m = M4::trs(pt.pos, pt.rot + pt.life * 3.0, pt.rot, 0.0, V3::new(s, s, s).mul(1.0));
                self.set_model(&m);
                self.set_tint(pt.col);
                self.r.draw_mesh(&self.gpu[self.models.ids["cube_unit"]]);
            }
        }
        let _ = fc;
    }
}

pub fn pickup_model(it: &crate::data::ItemDef) -> &'static str {
    if it.is_ranged() || it.is_melee() {
        match it.model.as_str() {
            "ak" => "gun_ak",
            "rifle" => "gun_rifle",
            "shotgun" => "gun_shotgun",
            "pistol" => "gun_pistol",
            "tube" => "gun_tube",
            "bow" => "gun_bow",
            "crossbow" => "gun_crossbow",
            "ball" => "gun_ball",
            "rock" => "gun_rock",
            "tool" => "gun_tool",
            _ => "dep_crate",
        }
    } else if it.kind == crate::data::Kind::Ammo {
        "dep_crate"
    } else if it.kind == crate::data::Kind::Food || it.kind == crate::data::Kind::Med {
        "dep_crate_small"
    } else {
        "dep_crate_small"
    }
}

fn hash3(x: i32, z: i32, s: u32) -> f32 {
    let mut n = (x as u32).wrapping_mul(374761393).wrapping_add((z as u32).wrapping_mul(668265263)).wrapping_add(s.wrapping_mul(982451653));
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    ((n ^ (n >> 16)) & 0xFFFFFF) as f32 / 16777216.0
}

pub fn draw_building(r: &crate::gl::Renderer, gpu: &[GpuMesh], models: &std::collections::HashMap<String, usize>, b: &Building, _tex: f32) {
    let s = b.piece.size();
    let tint_base: [f32; 4] = match b.grade {
        0 => [0.58, 0.48, 0.34, 1.0],
        1 => [0.66, 0.50, 0.32, 1.0],
        2 => [0.58, 0.58, 0.58, 1.0],
        3 => [0.48, 0.52, 0.58, 1.0],
        _ => [0.42, 0.42, 0.45, 1.0],
    };
    let fl = b.flash;
    let tint = [tint_base[0] + fl, tint_base[1] + fl * 0.8, tint_base[2] + fl * 0.6, 1.0];
    let (name, ox, oy, oz, sx, sy, sz) = match b.piece {
        Piece::Foundation => ("pc_foundation", 0.0, 0.0, 0.0, 1.0, 1.0, 1.0),
        Piece::FoundationTri => ("pc_tri", 0.0, 0.0, 0.0, 1.0, 1.0, 1.0),
        Piece::Floor => ("pc_floor", 0.0, 0.0, 0.0, 1.0, 1.0, 1.0),
        Piece::FloorTri => ("pc_tri_floor", 0.0, 0.0, 0.0, 1.0, 1.0, 1.0),
        Piece::Wall => ("pc_wall", 0.0, 0.0, 0.0, 1.0, 1.0, 1.0),
        Piece::Doorway => ("pc_doorway", 0.0, 0.0, 0.0, 1.0, 1.0, 1.0),
        Piece::Window => ("pc_window", 0.0, 0.0, 0.0, 1.0, 1.0, 1.0),
        Piece::Ramp => ("pc_ramp", 0.0, 0.0, 0.0, 1.0, 1.0, 1.0),
        Piece::Roof => ("pc_roof", 0.0, 0.0, 0.0, 1.0, 1.0, 1.0),
        Piece::Steps => ("pc_steps", 0.0, 0.0, 0.0, 1.0, 1.0, 1.0),
    };
    let _ = (ox, oy, oz, sx, sy, sz, s);
    if let Some(id) = models.get(name) {
        let m = M4::trs(b.pos, b.yaw, 0.0, 0.0, V3::ONE);
        unsafe {
            GL_UNIFORM_MATRIX4FV.unwrap()(r.wu.model, 1, 0, m.m.as_ptr());
            GL_UNIFORM4F.unwrap()(r.wu.tint, tint[0], tint[1], tint[2], tint[3]);
        }
        r.draw_mesh(&gpu[*id]);
    }
}

fn set_v3(prog: u32, name: &str, v: V3) {
    unsafe {
        let c = std::ffi::CString::new(name).unwrap();
        let l = GL_GET_UNIFORM_LOCATION.unwrap()(prog, c.as_ptr());
        GL_UNIFORM3F.unwrap()(l, v.x, v.y, v.z);
    }
}
fn set_f(prog: u32, name: &str, v: f32) {
    unsafe {
        let c = std::ffi::CString::new(name).unwrap();
        let l = GL_GET_UNIFORM_LOCATION.unwrap()(prog, c.as_ptr());
        GL_UNIFORM1F.unwrap()(l, v);
    }
}
fn set_m4(prog: u32, name: &str, m: &M4) {
    unsafe {
        let c = std::ffi::CString::new(name).unwrap();
        let l = GL_GET_UNIFORM_LOCATION.unwrap()(prog, c.as_ptr());
        GL_UNIFORM_MATRIX4FV.unwrap()(l, 1, 0, m.m.as_ptr());
    }
}

pub fn glBlendFuncSep(s: u32, d: u32, s2: u32, d2: u32) {
    unsafe { GL_BLEND_FUNC_SEPARATE.unwrap()(s, d, s2, d2) }
}

/// General 4x4 inverse.
pub fn invert(m: &M4) -> M4 {
    let a = &m.m;
    let mut inv = [0.0f32; 16];
    inv[0] = a[5] * a[10] * a[15] - a[5] * a[11] * a[14] - a[9] * a[6] * a[15] + a[9] * a[7] * a[14] + a[13] * a[6] * a[11] - a[13] * a[7] * a[10];
    inv[4] = -a[4] * a[10] * a[15] + a[4] * a[11] * a[14] + a[8] * a[6] * a[15] - a[8] * a[7] * a[14] - a[12] * a[6] * a[11] + a[12] * a[7] * a[10];
    inv[8] = a[4] * a[9] * a[15] - a[4] * a[11] * a[13] - a[8] * a[5] * a[15] + a[8] * a[7] * a[13] + a[12] * a[5] * a[11] - a[12] * a[7] * a[9];
    inv[12] = -a[4] * a[9] * a[14] + a[4] * a[10] * a[13] + a[8] * a[5] * a[14] - a[8] * a[6] * a[13] - a[12] * a[5] * a[10] + a[12] * a[6] * a[9];
    inv[1] = -a[1] * a[10] * a[15] + a[1] * a[11] * a[14] + a[9] * a[2] * a[15] - a[9] * a[3] * a[14] - a[13] * a[2] * a[11] + a[13] * a[3] * a[10];
    inv[5] = a[0] * a[10] * a[15] - a[0] * a[11] * a[14] - a[8] * a[2] * a[15] + a[8] * a[3] * a[14] + a[12] * a[2] * a[11] - a[12] * a[3] * a[10];
    inv[9] = -a[0] * a[9] * a[15] + a[0] * a[11] * a[13] + a[8] * a[1] * a[15] - a[8] * a[3] * a[13] - a[12] * a[1] * a[11] + a[12] * a[3] * a[9];
    inv[13] = a[0] * a[9] * a[14] - a[0] * a[10] * a[13] - a[8] * a[1] * a[14] + a[8] * a[2] * a[13] + a[12] * a[1] * a[10] - a[12] * a[2] * a[9];
    inv[2] = a[1] * a[6] * a[15] - a[1] * a[7] * a[14] - a[5] * a[2] * a[15] + a[5] * a[3] * a[14] + a[13] * a[2] * a[7] - a[13] * a[3] * a[6];
    inv[6] = -a[0] * a[6] * a[15] + a[0] * a[7] * a[14] + a[4] * a[2] * a[15] - a[4] * a[3] * a[14] - a[12] * a[2] * a[7] + a[12] * a[3] * a[6];
    inv[10] = a[0] * a[5] * a[15] - a[0] * a[7] * a[13] - a[4] * a[1] * a[15] + a[4] * a[3] * a[13] + a[12] * a[1] * a[7] - a[12] * a[3] * a[5];
    inv[14] = -a[0] * a[5] * a[14] + a[0] * a[6] * a[13] + a[4] * a[1] * a[14] - a[4] * a[2] * a[13] - a[12] * a[1] * a[6] + a[12] * a[2] * a[5];
    inv[3] = -a[1] * a[6] * a[11] + a[1] * a[7] * a[10] + a[5] * a[2] * a[11] - a[5] * a[3] * a[10] - a[9] * a[2] * a[7] + a[9] * a[3] * a[6];
    inv[7] = a[0] * a[6] * a[11] - a[0] * a[7] * a[10] - a[4] * a[2] * a[11] + a[4] * a[3] * a[10] + a[8] * a[2] * a[7] - a[8] * a[3] * a[6];
    inv[11] = -a[0] * a[5] * a[11] + a[0] * a[7] * a[9] + a[4] * a[1] * a[11] - a[4] * a[3] * a[9] - a[8] * a[1] * a[7] + a[8] * a[3] * a[5];
    inv[15] = a[0] * a[5] * a[10] - a[0] * a[6] * a[9] - a[4] * a[1] * a[10] + a[4] * a[2] * a[9] + a[8] * a[1] * a[6] - a[8] * a[2] * a[5];
    let mut det = a[0] * inv[0] + a[1] * inv[4] + a[2] * inv[8] + a[3] * inv[12];
    if det.abs() < 1e-12 {
        det = 1.0;
    }
    det = 1.0 / det;
    for i in 0..16 {
        inv[i] *= det;
    }
    M4 { m: inv }
}

/// 0..1 value for horizon blending helper
fn dayness_to_horizon(d: f32) -> f32 {
    d
}

// ------------------------------------------------------------ view model
impl App {
    pub fn draw_viewmodel(&mut self, _fc: &FrameCtx) {
        let p = &self.player;
        let Some(slot) = p.held() else { return };
        let it = &self.data.items[slot.item];
        if it.kind == crate::data::Kind::Deploy || it.is_consumable() {
            // hold a small generic item? draw nothing
            if it.kind == crate::data::Kind::Deploy {
                // show item so placement has a held representation: none
                return;
            }
        }
        let gname = match it.model.as_str() {
            "ak" => "gun_ak".to_string(),
            "rifle" => "gun_rifle".to_string(),
            "shotgun" => "gun_shotgun".to_string(),
            "pistol" => "gun_pistol".to_string(),
            "tube" => "gun_tube".to_string(),
            "bow" => "gun_bow".to_string(),
            "crossbow" => "gun_crossbow".to_string(),
            "ball" => "gun_ball".to_string(),
            "rock" => "gun_rock".to_string(),
            "tool" => "gun_tool".to_string(),
            _ => {
                if it.short == "building.planner" || it.short == "hammer" || it.short == "stonehatchet" || it.short == "pickaxe" || it.short == "stone.pickaxe" || it.short == "hatchet" {
                    "gun_tool".to_string()
                } else if it.is_melee() {
                    "gun_blade".to_string()
                } else if it.is_gun() || it.is_explosive() {
                    "gun_ak".to_string()
                } else {
                    "gun_rock".to_string()
                }
            }
        };
        let Some(&mid) = self.models.ids.get(&gname) else { return };
        let aspect = self.plat.width as f32 / self.plat.height.max(1) as f32;
        let fov = (62.0f32.to_radians()) * (1.0 - 0.2 * p.ads);
        let proj = M4::perspective(fov, aspect, 0.01, 20.0);
        // viewmodel transform: identity view, model in camera space
        let mut base_pos = V3::new(0.26, -0.30, -0.78);
        let mut scale = 0.85f32;
        if it.model == "pistol" {
            base_pos = V3::new(0.22, -0.25, -0.62);
            scale = 1.0;
        } else if it.model == "rock" {
            base_pos = V3::new(0.27, -0.33, -0.62);
            scale = 1.0;
        } else if it.model == "tool" || it.is_melee() {
            base_pos = V3::new(0.3, -0.38, -0.7);
            scale = 1.0;
            if it.model != "tool" {
                // blades / spears already have proper shape via gun_blade
            }
        } else if it.model == "tube" || it.model == "bow" || it.model == "crossbow" {
            base_pos = V3::new(0.3, -0.28, -0.55);
            scale = 1.0;
        }
        // ads: move toward centre
        base_pos = base_pos.lerp(V3::new(0.0, -0.155, -0.42), p.ads);
        // Bob when moving
        let t = self.game_time;
        let speed = (p.vel.x * p.vel.x + p.vel.z * p.vel.z).sqrt();
        let bob = if p.on_ground { (t * 9.0).sin() * 0.012 * (speed / 5.0).min(1.0) } else { 0.0 };
        let bobx = if p.on_ground { (t * 4.5).sin() * 0.012 * (speed / 5.0).min(1.0) } else { 0.0 };
        // Swing animation
        base_pos = base_pos.add(V3::new(0.0, p.recoil_pitch * 0.30, p.recoil_yaw * 0.25));
        let sw = p.swing_t;
        let sp = p.swing_kind;
        let mut swing_rot = 0.0f32;
        let mut swing_off = V3::ZERO;
        if sw > 0.0 {
            let d = 1.0 - sw;
            let k = (d * std::f32::consts::PI).sin();
            match sp {
                0 => {
                    // melee/tool
                    swing_rot = k * -1.3;
                    swing_off = V3::new(k * -0.18, k * -0.02, k * -0.22);
                }
                1 => {
                    // firing kick
                    swing_off = V3::new(0.0, k * 0.02, k * 0.1);
                    swing_rot = k * 0.1;
                }
                _ => {
                    // deploy / eat
                    swing_off = V3::new(0.0, k * -0.08, k * -0.05);
                    swing_rot = k * 0.25;
                }
            }
        }
        if p.reload_t > 0.0 && it.is_ranged() && it.magazine > 0 {
            let frac = 1.0 - p.reload_t / it.reload_time.max(0.3);
            let k = (frac * std::f32::consts::PI).sin();
            swing_off = swing_off.add(V3::new(0.0, k * -0.16, k * 0.02));
            swing_rot += k * 0.5;
        }
        let pos = base_pos.add(V3::new(bobx + swing_off.x, bob + swing_off.y, swing_off.z));
        let yaw = 0.0f32;
        let pitch = 0.0f32 + swing_rot * 0.6 + (it.model == "pistol").then(|| 0.0).unwrap_or(0.0);
        let roll = swing_rot * 0.4;
        let m = M4::translate(pos.x, pos.y, pos.z).mul(&M4::rot_y(yaw)).mul(&M4::rot_x(pitch)).mul(&M4::rot_z(roll)).mul(&M4::scale(scale, scale, scale));
        let mvp = proj.mul(&m);
        unsafe {
            glClear(GL_DEPTH_BUFFER_BIT);
            glEnable(GL_DEPTH_TEST);
            GL_USE_PROGRAM.unwrap()(self.r.world_prog);
            GL_UNIFORM_MATRIX4FV.unwrap()(self.r.wu.mvp, 1, 0, mvp.m.as_ptr());
            GL_UNIFORM_MATRIX4FV.unwrap()(self.r.wu.model, 1, 0, ident_ref().m.as_ptr());
            GL_UNIFORM3F.unwrap()(self.r.wu.cam_pos, 0.0, 0.0, 0.0);
            GL_UNIFORM3F.unwrap()(self.r.wu.sun_dir, 0.3, 0.9, 0.3);
            let amb = self.sky_params().2;
            GL_UNIFORM3F.unwrap()(self.r.wu.sun_col, 0.55, 0.52, 0.46);
            GL_UNIFORM3F.unwrap()(self.r.wu.ambient, amb.x * 1.5 + 0.10, amb.y * 1.5 + 0.10, amb.z * 1.5 + 0.10);
            GL_UNIFORM1F.unwrap()(self.r.wu.fog_on, 0.0);
            GL_UNIFORM1F.unwrap()(self.r.wu.water, 0.0);
            GL_UNIFORM4F.unwrap()(self.r.wu.tint, 1.0, 1.0, 1.0, 1.0);
            GL_UNIFORM3F.unwrap()(self.r.wu.light_pos, 0.0, -100.0, 0.0);
            GL_UNIFORM3F.unwrap()(self.r.wu.light_col, 0.0, 0.0, 0.0);
            glDisable(GL_CULL_FACE);
            self.r.draw_mesh(&self.gpu[mid]);
        }
    }
}

fn ident_ref() -> &'static M4 {
    static IDENT: M4 = M4 { m: [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0] };
    &IDENT
}
