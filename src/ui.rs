//! Immediate-mode UI: main menu, HUD, inventory, crafting, loot containers, map, help, death & pause screens.

#![allow(dead_code)]

use crate::data::*;
use crate::inv::*;
use crate::loot::LootSource;
use crate::*;
use crate::world::*;

pub const C_BG: [f32; 4] = [0.085, 0.09, 0.10, 0.93];
pub const C_PANEL: [f32; 4] = [0.13, 0.14, 0.155, 0.96];
pub const C_SLOT: [f32; 4] = [0.19, 0.20, 0.22, 0.95];
pub const C_SLOT_HI: [f32; 4] = [0.27, 0.29, 0.32, 0.98];
pub const C_BORDER: [f32; 4] = [0.36, 0.38, 0.42, 1.0];
pub const C_TEXT: [f32; 4] = [0.93, 0.92, 0.86, 1.0];
pub const C_DIM: [f32; 4] = [0.62, 0.64, 0.62, 1.0];
pub const C_ACCENT: [f32; 4] = [0.88, 0.62, 0.28, 1.0];
pub const C_GOOD: [f32; 4] = [0.55, 0.82, 0.45, 1.0];
pub const C_BAD: [f32; 4] = [0.92, 0.42, 0.34, 1.0];

fn mix4(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t), lerp(a[3], b[3], t)]
}
fn a3(c: [f32; 4]) -> [f32; 3] {
    [c[0], c[1], c[2]]
}

impl App {
    // -------------------------------------------------------------- primitives
    pub fn u_rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: [f32; 4]) {
        self.r.rect(x, y, w, h, col);
    }
    pub fn u_panel(&mut self, x: f32, y: f32, w: f32, h: f32, col: [f32; 4]) {
        self.r.rect(x, y, w, h, col);
        self.r.rect_outline(x + 0.5, y + 0.5, w - 1.0, h - 1.0, C_BORDER, 1.0);
    }
    pub fn u_text(&mut self, x: f32, y: f32, scale: f32, s: &str, col: [f32; 4]) {
        self.r.text(x, y, scale, s, col);
    }
    pub fn u_ctext(&mut self, cx: f32, y: f32, scale: f32, s: &str, col: [f32; 4]) {
        self.r.text_center(cx, y, scale, s, col);
    }
    pub fn u_text_shadow(&mut self, x: f32, y: f32, scale: f32, s: &str, col: [f32; 4]) {
        self.r.text(x + scale, y + scale, scale, s, [0.0, 0.0, 0.0, col[3] * 0.7]);
        self.r.text(x, y, scale, s, col);
    }
    fn inside(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        self.mouse_x >= x && self.mouse_x <= x + w && self.mouse_y >= y && self.mouse_y <= y + h
    }
    /// Draws a button and returns true if clicked. Consumes the click.
    pub fn u_button(&mut self, x: f32, y: f32, w: f32, h: f32, label: &str, enabled: bool, accent: bool) -> bool {
        let hov = enabled && self.inside(x, y, w, h);
        let base = if accent { [0.62, 0.42, 0.18, 0.96] } else { C_PANEL };
        let col = if !enabled { [0.12, 0.12, 0.13, 0.8] } else if hov { mix4(base, [0.5, 0.48, 0.4, 1.0], 0.35) } else { base };
        self.r.rect(x, y, w, h, col);
        self.r.rect_outline(x + 0.5, y + 0.5, w - 1.0, h - 1.0, if hov { C_ACCENT } else { C_BORDER }, 1.0);
        let tc = if enabled { C_TEXT } else { [0.45, 0.45, 0.45, 1.0] };
        let sc = 2.0;
        let tw = Renderer::text_width(sc, label);
        self.r.text(x + w * 0.5 - tw * 0.5, y + h * 0.5 - 7.0 * sc * 0.5 - 1.0, sc, label, tc);
        if hov && self.mclick {
            self.mclick = false;
            self.ui_click = true;
            self.audio.play("click", 0.35);
            return true;
        }
        false
    }
    fn u_bar(&mut self, x: f32, y: f32, w: f32, h: f32, frac: f32, col: [f32; 4]) {
        self.r.rect(x, y, w, h, [0.06, 0.065, 0.07, 0.9]);
        let f = frac.clamp(0.0, 1.0);
        self.r.rect(x + 1.0, y + 1.0, (w - 2.0) * f, h - 2.0, col);
        self.r.rect_outline(x + 0.5, y + 0.5, w - 1.0, h - 1.0, [0.0, 0.0, 0.0, 0.8], 1.0);
    }
    fn slot_box(&mut self, x: f32, y: f32, s: f32, hover: bool, border: Option<[f32; 4]>) {
        self.r.rect(x, y, s, s, if hover { C_SLOT_HI } else { C_SLOT });
        self.r.rect_outline(x + 0.5, y + 0.5, s - 1.0, s - 1.0, border.unwrap_or(C_BORDER), if hover { 1.5 } else { 1.0 });
    }
    fn draw_slot_contents(&mut self, x: f32, y: f32, s: f32, item: usize, count: u32, cond: f32, cond_max: f32) {
        if item >= self.data.items.len() || count == 0 {
            return;
        }
        let icon = self.data.items[item].icon;
        let pad = (s * 0.08).max(2.0);
        self.r.icon(x + pad, y + pad, s - pad * 2.0, icon, [1.0, 1.0, 1.0, 1.0]);
        if count > 1 {
            let txt = format!("{count}");
            let sc = 1.5;
            let tw = Renderer::text_width(sc, &txt);
            let tx = x + s - tw - 3.0;
            let ty = y + s - 7.0 * sc - 3.0;
            self.r.text(tx + 1.0, ty + 1.0, sc, &txt, [0.0, 0.0, 0.0, 0.85]);
            self.r.text(tx, ty, sc, &txt, C_TEXT);
        }
        if cond_max > 1.0 && cond > 0.0 {
            let frac = (cond / cond_max).clamp(0.0, 1.0);
            let bw = s - 8.0;
            self.r.rect(x + 4.0, y + s - 6.0, bw, 3.0, [0.05, 0.05, 0.05, 0.9]);
            let col = if frac > 0.5 { C_GOOD } else if frac > 0.2 { C_ACCENT } else { C_BAD };
            self.r.rect(x + 4.0, y + s - 6.0, bw * frac, 3.0, col);
        }
    }
    fn tooltip(&mut self, x: f32, y: f32, item: usize, count: u32, cond: f32) {
        if item >= self.data.items.len() {
            return;
        }
        let d = self.data.items[item].clone();
        let mut lines: Vec<(String, [f32; 4])> = Vec::new();
        lines.push((d.name.to_uppercase(), C_ACCENT));
        if d.kind == Kind::Weapon || d.kind == Kind::Tool {
            lines.push((format!("{}  DMG {}", d.kind.label().to_uppercase(), d.dmg.round()), C_TEXT));
            if d.magazine > 0 {
                lines.push((format!("MAG {}  RELOAD {:.1}S", d.magazine, d.reload_time), C_DIM));
            }
        } else {
            lines.push((d.kind.label().to_uppercase(), C_DIM));
        }
        if count > 1 {
            lines.push((format!("x{count}"), C_TEXT));
        }
        if d.cond_max > 1.0 {
            lines.push((format!("CONDITION {:.0}/{:.0}", cond.max(0.0), d.cond_max), C_DIM));
        }
        if d.heal > 0.0 {
            lines.push((format!("+{:.0} HEALTH", d.heal), C_GOOD));
        }
        if d.food > 0.0 {
            lines.push((format!("+{:.0} FOOD", d.food), C_GOOD));
        }
        if d.water > 0.0 {
            lines.push((format!("+{:.0} WATER", d.good_water()), C_GOOD));
        }
        for (l, _) in lines.iter().enumerate() { let _ = l; }
        let desc = wrap_text(&d.desc, 44);
        for dl in desc.iter().take(5) {
            lines.push((dl.clone(), C_TEXT));
        }
        if d.craftable && !d.ingredients.is_empty() {
            let ing: Vec<String> = d.ingredients.iter().map(|(s, a)| format!("{} {}", a, self.data.get(s).map(|x| x.name.to_uppercase()).unwrap_or_else(|| s.to_uppercase()))).collect();
            lines.push((format!("CRAFT: {}", ing.join("  ")), C_DIM));
        }
        let lh = 10.5;
        let maxw = lines.iter().map(|(l, _)| Renderer::text_width(1.3, l)).fold(0.0f32, f32::max);
        let w = maxw + 16.0;
        let h = lines.len() as f32 * lh + 14.0;
        let mut tx = x + 14.0;
        let mut ty = y + 14.0;
        if tx + w > self.vw - 4.0 {
            tx = (self.vw - w - 4.0).max(4.0);
        }
        if ty + h > VH - 4.0 {
            ty = (VH - h - 4.0).max(4.0);
        }
        // draw last so it sits on top: collect and draw immediately (called at end of slot handling).
        self.r.rect(tx, ty, w, h, [0.06, 0.065, 0.075, 0.97]);
        self.r.rect_outline(tx + 0.5, ty + 0.5, w - 1.0, h - 1.0, C_BORDER, 1.0);
        for (i, (l, c)) in lines.iter().enumerate() {
            self.r.text(tx + 8.0, ty + 7.0 + i as f32 * lh, 1.3, l, *c);
        }
    }

    // -------------------------------------------------------------- loot helpers
    fn loot_len(&self, src: LootSource, out: bool) -> usize {
        match src {
            LootSource::Storage(i) => self.world.deployables.get(i).map(|d| if out { 0 } else { 4 }).unwrap_or(0),
            LootSource::Furnace(i) => self.world.deployables.get(i).map(|d| if out { d.out.len().max(6) } else { 12 }).unwrap_or(0),
            LootSource::Backpack(id) => self.world.backpacks.iter().find(|b| b.id == id).map(|b| if out { 0 } else { b.items.len() }).unwrap_or(0),
        }
    }
    fn loot_cap(&self, src: LootSource) -> usize {
        match src {
            LootSource::Storage(i) => self.world.deployables.get(i).map(|d| storage_cap(&self.data.items[d.item].short)).unwrap_or(0),
            LootSource::Furnace(_) => 12,
            LootSource::Backpack(_) => 36,
        }
    }
    fn loot_name(&self, src: LootSource) -> String {
        match src {
            LootSource::Storage(i) | LootSource::Furnace(i) => self.world.deployables.get(i).map(|d| self.data.items[d.item].name.to_uppercase()).unwrap_or_default(),
            LootSource::Backpack(_) => "BACKPACK".to_string(),
        }
    }
    fn loot_get(&self, src: LootSource, out: bool, idx: usize) -> Option<(usize, u32)> {
        match src {
            LootSource::Storage(i) => {
                let d = self.world.deployables.get(i)?;
                if out { None } else { d.items.get(idx).copied() }
            }
            LootSource::Furnace(i) => {
                let d = self.world.deployables.get(i)?;
                if out { d.out.get(idx).copied() } else { d.items.get(idx).copied() }
            }
            LootSource::Backpack(id) => {
                let b = self.world.backpacks.iter().find(|b| b.id == id)?;
                if out { None } else { b.items.get(idx).map(|(i, c, _)| (*i, *c)) }
            }
        }
    }
    fn loot_cond(&self, src: LootSource, idx: usize, out: bool) -> f32 {
        match src {
            LootSource::Backpack(id) => {
                if out { return 0.0; }
                self.world.backpacks.iter().find(|b| b.id == id).and_then(|b| b.items.get(idx)).map(|x| x.2).unwrap_or(0.0)
            }
            _ => 0.0,
        }
    }
    fn loot_take(&mut self, src: LootSource, out: bool, idx: usize, half: bool) -> Option<Slot> {
        match src {
            LootSource::Storage(i) => {
                let d = self.world.deployables.get_mut(i)?;
                if out || idx >= d.items.len() { return None; }
                let (item, cnt) = d.items[idx];
                let take = if half { (cnt + 1) / 2 } else { cnt };
                d.items[idx].1 -= take;
                if d.items[idx].1 == 0 { d.items.remove(idx); }
                Some(Slot::new(item, take, if self.data.items[item].cond_max > 1.0 { self.data.items[item].cond_max } else { 0.0 }))
            }
            LootSource::Furnace(i) => {
                let d = self.world.deployables.get_mut(i)?;
                let v = if out { &mut d.out } else { &mut d.items };
                if idx >= v.len() { return None; }
                let (item, cnt) = v[idx];
                let take = if half { (cnt + 1) / 2 } else { cnt };
                v[idx].1 -= take;
                if v[idx].1 == 0 { v.remove(idx); }
                Some(Slot::new(item, take, 0.0))
            }
            LootSource::Backpack(id) => {
                let bi = self.world.backpacks.iter().position(|b| b.id == id)?;
                let b = &mut self.world.backpacks[bi];
                if out || idx >= b.items.len() { return None; }
                let (item, cnt, cond) = b.items[idx];
                let take = if half { (cnt + 1) / 2 } else { cnt };
                b.items[idx].1 -= take;
                if b.items[idx].1 == 0 { b.items.remove(idx); }
                // remove empty backpacks lazily
                Some(Slot::new(item, take, cond))
            }
        }
    }
    /// Put as much of `slot` as fits into the loot container; returns the remainder.
    fn loot_put(&mut self, src: LootSource, out: bool, mut slot: Slot) -> Slot {
        if slot.is_empty() { return slot; }
        let stack = self.data.items[slot.item].stack.max(1);
        let is_cond = self.data.items[slot.item].cond_max > 1.0;
        match src {
            LootSource::Storage(i) => {
                let cap = self.loot_cap(src);
                let d = match self.world.deployables.get_mut(i) { Some(d) => d, None => return slot };
                if !out && !is_cond {
                    for e in d.items.iter_mut() {
                        if e.0 == slot.item && e.1 < stack {
                            let add = (stack - e.1).min(slot.count);
                            e.1 += add; slot.count -= add;
                            if slot.count == 0 { break; }
                        }
                    }
                }
                while slot.count > 0 && d.items.len() < cap {
                    let add = stack.min(slot.count);
                    d.items.push((slot.item, add));
                    slot.count -= add;
                }
            }
            LootSource::Furnace(i) => {
                let short = self.data.items[slot.item].short.clone();
                let is_ok = if out { false } else { smeltable_now(&short) || self.data.items[slot.item].fuel };
                let d = match self.world.deployables.get_mut(i) { Some(d) => d, None => return slot };
                if !is_ok { return slot; }
                if !is_cond {
                    for e in d.items.iter_mut() {
                        if e.0 == slot.item && e.1 < stack {
                            let add = (stack - e.1).min(slot.count);
                            e.1 += add; slot.count -= add;
                            if slot.count == 0 { break; }
                        }
                    }
                }
                while slot.count > 0 && d.items.len() < 12 {
                    let add = stack.min(slot.count);
                    d.items.push((slot.item, add));
                    slot.count -= add;
                }
            }
            LootSource::Backpack(id) => {
                let Some(bi) = self.world.backpacks.iter().position(|b| b.id == id) else { return slot };
                let b = &mut self.world.backpacks[bi];
                let cond = slot.cond;
                while slot.count > 0 && b.items.len() < 36 {
                    let add = stack.min(slot.count);
                    b.items.push((slot.item, add, cond));
                    slot.count -= add;
                }
            }
        }
        if slot.count == 0 { Slot::empty() } else { slot }
    }

    // -------------------------------------------------------------- main UI dispatch
    pub fn render_ui(&mut self) {
        match self.screen {
            Screen::Menu => self.ui_menu(),
            Screen::Game => self.ui_game(),
        }
        if std::env::var("OLDGAME_TEXVIEW").is_ok() {
            // debug: show raw array layers (695 tuft, 697 shadow) as UI cards
            self.r.rect(20.0, 60.0, 300.0, 160.0, [0.1, 0.1, 0.1, 1.0]);
            self.r.icon(30.0, 70.0, 140.0, 696, [1.0, 1.0, 1.0, 1.0]);
            self.r.icon(190.0, 70.0, 140.0, 698, [1.0, 1.0, 1.0, 1.0]);
        }
        // cursor item follows the mouse
        if let Some(sl) = self.cursor_item {
            let it = sl.item;
            let cm = self.data.items.get(it).map(|d| d.cond_max).unwrap_or(0.0);
            let icon = self.data.items.get(it).map(|d| d.icon).unwrap_or(0);
            self.r.icon(self.mouse_x - 20.0, self.mouse_y - 20.0, 40.0, icon, [1.0, 1.0, 1.0, 0.9]);
            let _ = (cm, it);
            if sl.count > 1 {
                let txt = format!("{}", sl.count);
                self.r.text(self.mouse_x + 8.0, self.mouse_y + 6.0, 1.5, &txt, C_TEXT);
            }
        }
    }

    fn ui_menu(&mut self) {
        let vw = self.vw;
        // dim gradient over 3D scene
        self.r.rect(0.0, 0.0, vw, VH, [0.02, 0.025, 0.03, 0.35]);
        self.r.rect(0.0, 0.0, vw * 0.42, VH, [0.03, 0.035, 0.04, 0.55]);
        let lx = (vw * 0.07).max(30.0);
        if self.menu_page == 0 {
            // title block
            let title = "OLDGAME";
            let sc = 6.0;
            self.r.text(lx + 4.0, 154.0, sc, title, [0.0, 0.0, 0.0, 0.7]);
            self.r.text(lx, 150.0, sc, title, C_ACCENT);
            self.r.rect(lx, 208.0, 420.0, 3.0, C_ACCENT);
            self.r.text(lx + 2.0, 224.0, 1.8, "OPEN-WORLD SURVIVAL  /  LEGACY EDITION", C_TEXT);
            self.r.text(lx + 2.0, 246.0, 1.3, "GATHER  BUILD  CRAFT  RAID  SURVIVE", C_DIM);
            let bw = 300.0;
            let bh = 44.0;
            let mut by = 320.0;
            let gap = 54.0;
            if self.u_button(lx, by, bw, bh, "PLAY", true, true) {
                self.start_new_game();
                return;
            }
            by += gap;
            if self.has_save() {
                if self.u_button(lx, by, bw, bh, "CONTINUE", true, false) {
                    self.load_game();
                    self.close_overlays_silent();
                    self.plat.set_capture(true);
                    self.audio.play("click", 0.4);
                    return;
                }
            } else {
                self.u_button(lx, by, bw, bh, "CONTINUE", false, false);
            }
            by += gap;
            if self.has_save() {
                // smaller row: new game resets save
                // (kept simple: PLAY always starts fresh)
            }
            if self.u_button(lx, by, bw, bh, "CONTROLS", true, false) {
                self.menu_page = 1;
            }
            by += gap;
            if self.u_button(lx, by, bw, bh, "QUIT", true, false) {
                self.pending_exit = true;
            }
            by += gap + 12.0;
            self.r.text(lx + 2.0, by, 1.2, "VERSION 1.0.0  /  SAVE: AUTOMATIC", [0.5, 0.52, 0.5, 1.0]);
            // footer tip
            let tip = "TIP: HOLD RIGHT MOUSE TO AIM DOWN SIGHTS. PRESS F1 IN GAME FOR CONTROLS.";
            self.r.text(lx + 2.0, VH - 26.0, 1.2, tip, [0.62, 0.6, 0.52, 1.0]);
        } else {
            self.r.text(lx, 100.0, 4.0, "CONTROLS", C_ACCENT);
            let lines = controls_lines();
            for (i, (k, v)) in lines.iter().enumerate() {
                let y = 160.0 + i as f32 * 22.0;
                if y > VH - 80.0 {
                    break;
                }
                self.r.text(lx, y, 1.5, k, C_ACCENT);
                self.r.text(lx + 210.0, y, 1.5, v, C_TEXT);
            }
            if self.u_button(lx, VH - 66.0, 220.0, 40.0, "BACK", true, false) {
                self.menu_page = 0;
            }
        }
        // right side: world tag
        self.r.text(vw - 110.0, 24.0, 1.3, "SEED 216125758", [0.7, 0.7, 0.65, 0.7]);
    }

    fn ui_game(&mut self) {
        let vw = self.vw;
        let pdead = self.player.dead;
        // ---------- HUD (hidden under full-screen menus)
        if !pdead {
            self.ui_hud(vw);
        }
        // ---------- overlays
        if self.help_open {
            self.ui_help(vw);
        } else if self.inv_open || self.loot.is_some() {
            self.ui_inventory(vw);
        } else if self.craft_open {
            self.ui_crafting(vw);
        } else if self.map_open {
            self.ui_map(vw);
        } else if self.paused {
            self.ui_pause(vw);
        }
        if pdead {
            self.ui_death(vw);
        }
        // toasts (always on top, but only when no panel overlaps bottom-left)
        self.ui_toasts(vw);
    }

    fn ui_hud(&mut self, vw: f32) {
        // damage / heal flash vignette
        let fl = self.player.flash;
        if fl > 0.01 {
            let a = fl.min(1.0) * 0.55;
            let n = 8;
            for i in 0..n {
                let t = i as f32 / n as f32;
                self.r.rect(0.0, 0.0, vw, 46.0 * (1.0 - t) + 8.0, [0.7, 0.05, 0.03, a * (1.0 - t)]);
                self.r.rect(0.0, VH - (46.0 * (1.0 - t) + 8.0), vw, 46.0 * (1.0 - t) + 8.0, [0.7, 0.05, 0.03, a * (1.0 - t)]);
            }
        }
        // crosshair
        let cx = vw * 0.5;
        let cy = VH * 0.5;
        if !self.inv_open && !self.craft_open && !self.map_open && self.loot.is_none() && !self.paused && !self.help_open {
            let gap = 4.0 + self.player.recoil * 300.0 + self.player.recoil_bloom * 1.6 + self.player.hit_marker * 2.0;
            let len = if self.player.ads > 0.5 { 3.0 } else { 8.0 };
            let col = if self.player.hit_marker > 0.05 { [1.0, 0.45, 0.35, 0.95] } else { [0.95, 0.95, 0.9, 0.85] };
            self.r.rect(cx - gap - len, cy - 1.0, len, 2.0, col);
            self.r.rect(cx + gap, cy - 1.0, len, 2.0, col);
            self.r.rect(cx - 1.0, cy - gap - len, 2.0, len, col);
            self.r.rect(cx - 1.0, cy + gap, 2.0, len, col);
            self.r.rect(cx - 1.0, cy - 1.0, 2.0, 2.0, col);
        }
        // top-left: day + time
        let hour = ((self.time_of_day * 24.0 + 6.0) % 24.0) as u32;
        let minute = (((self.time_of_day * 24.0 + 6.0) % 1.0) * 60.0) as u32;
        let clock = format!("DAY {}   {:02}:{:02}", self.day, hour, minute);
        self.r.text(18.0, 16.0, 1.7, &clock, [0.92, 0.9, 0.82, 0.9]);
        if self.show_fps || self.debug {
            let fps = format!("{} FPS  POS {:.0},{:.0},{:.0}  ENT {}", self.fps as i32, self.player.pos.x, self.player.pos.y, self.player.pos.z, self.world.animals.len());
            self.r.text(18.0, 36.0, 1.2, &fps, [0.7, 0.75, 0.7, 0.85]);
        }
        // top-right hint
        let hint = "F1 HELP   TAB CRAFT   I INVENTORY   M MAP   ESC MENU";
        let hw = Renderer::text_width(1.15, hint);
        self.r.text(vw - hw - 16.0, 16.0, 1.15, hint, [0.8, 0.8, 0.75, 0.55]);
        if self.saved_flash > 0.0 {
            let a = self.saved_flash.min(1.0);
            self.r.text(vw - hw - 16.0, 34.0, 1.3, "GAME SAVED", [0.7, 0.9, 0.6, a]);
        }
        // bottom-left status: HP, food, water
        let bx = 22.0;
        let bh = VH - 110.0;
        // hp
        let hp_frac = self.player.hp / self.player.max_hp.max(1.0);
        self.r.text(bx, bh - 4.0, 1.3, "HEALTH", [0.85, 0.8, 0.75, 0.9]);
        self.u_bar(bx, bh + 10.0, 210.0, 14.0, hp_frac, if hp_frac > 0.35 { [0.62, 0.78, 0.45, 1.0] } else { [0.85, 0.35, 0.3, 1.0] });
        let hp_txt = format!("{} / {}", self.player.hp.ceil() as i32, self.player.max_hp as i32);
        self.r.text(bx + 7.0, bh + 13.0, 1.25, &hp_txt, [0.06, 0.08, 0.06, 0.95]);
        // food & water
        let ffrac = self.player.food / 500.0;
        let wfrac = self.player.water / 500.0;
        self.r.text(bx, bh + 34.0, 1.05, "FOOD", [0.85, 0.8, 0.7, 0.85]);
        self.u_bar(bx, bh + 46.0, 100.0, 10.0, ffrac, [0.86, 0.6, 0.3, 1.0]);
        self.r.text(bx + 110.0, bh + 34.0, 1.05, "WATER", [0.8, 0.84, 0.9, 0.85]);
        self.u_bar(bx + 110.0, bh + 46.0, 100.0, 10.0, wfrac, [0.38, 0.62, 0.86, 1.0]);
        // armor indicator
        let mut armor_n = 0;
        for i in 0..3 {
            if self.player.gear[i] != usize::MAX {
                armor_n += 1;
            }
        }
        if armor_n > 0 {
            self.r.text(bx, bh + 62.0, 1.05, &format!("ARMOR {}/3 PIECES", armor_n), [0.7, 0.76, 0.8, 0.8]);
        }
        if self.player.near_workbench > 0 {
            self.r.text(bx, bh - 20.0, 1.05, &format!("WORKBENCH LVL {} IN RANGE", self.player.near_workbench), [0.8, 0.72, 0.4, 0.85]);
        }

        // hotbar (bottom centre)
        let n = 6;
        let s = 56.0;
        let gap = 6.0;
        let total = n as f32 * s + (n as f32 - 1.0) * gap;
        let hx = (vw - total) * 0.5;
        let hy = VH - s - 18.0;
        for i in 0..n {
            let x = hx + i as f32 * (s + gap);
            let sel = i == self.player.active;
            self.slot_box(x, hy, s, false, if sel { Some(C_ACCENT) } else { None });
            if sel {
                self.r.rect(x, hy - 4.0, s, 3.0, C_ACCENT);
            }
            let item = self.player.bar[i];
            if item != usize::MAX && item < self.data.items.len() {
                let slot = self.player.inv.iter().copied().find(|sl| !sl.is_empty() && sl.item == item);
                if let Some(sl) = slot {
                    let cm = self.data.items[item].cond_max;
                    self.draw_slot_contents(x, hy, s, item, sl.count, sl.cond, cm);
                    // ammo counter for guns
                    let d = self.data.items[item].clone();
                    if d.is_ranged() && d.magazine > 0 {
                        if let Some(hi) = self.player.held_index() {
                            if i == self.player.active {
                                let mag = if hi < self.mags.len() && self.mags[hi].0 == d.ammo_id(&self.data) as i32 { self.mags[hi].1 } else { 0 };
                                let txt = format!("{}/{}", mag.max(0), self.player.count(d.ammo_id(&self.data)));
                                let tw = Renderer::text_width(1.35, &txt);
                                self.r.text(x + s * 0.5 - tw * 0.5, hy - 16.0, 1.35, &txt, C_TEXT);
                            }
                        }
                    }
                }
            }
            let num = format!("{}", i + 1);
            self.r.text(x + 4.0, hy + 3.0, 1.1, &num, [0.75, 0.75, 0.7, 0.75]);
        }

        // held item name + description
        if let Some(sl) = self.player.held() {
            let d = self.data.items[sl.item].clone();
            let sc = 1.45;
            let tw = Renderer::text_width(sc, &d.name);
            self.r.text(cx - tw * 0.5 + 1.0, hy - 54.0 + 1.0, sc, &d.name, [0.0, 0.0, 0.0, 0.8]);
            self.r.text(cx - tw * 0.5, hy - 54.0, sc, &d.name, C_TEXT);
            if d.short == "building.planner" {
                let bt = format!("PIECE: {}   [RMB SWITCH]   [LMB PLACE]", self.build_piece.name().to_uppercase());
                let bw = Renderer::text_width(1.25, &bt);
                self.r.text(cx - bw * 0.5, hy - 74.0, 1.25, &bt, C_ACCENT);
            } else if d.short == "hammer" {
                let bt = "LOOK AT A BUILDING PIECE AND LEFT-CLICK TO UPGRADE";
                let bw = Renderer::text_width(1.1, &bt);
                self.r.text(cx - bw * 0.5, hy - 74.0, 1.1, &bt, C_DIM);
            } else if d.is_ranged() && self.player.reload_t > 0.0 {
                let bt = "RELOADING...";
                let bw = Renderer::text_width(1.25, &bt);
                self.r.text(cx - bw * 0.5, hy - 74.0, 1.25, &bt, C_ACCENT);
            } else if self.player.use_t > 0.0 && d.short != "bandage" && d.short != "largemedkit" {
                let bt = format!("USING {}...", d.name.to_uppercase());
                let bw = Renderer::text_width(1.2, &bt);
                self.r.text(cx - bw * 0.5, hy - 74.0, 1.2, &bt, C_DIM);
            }
        }
        // using progress bar above hotbar centre
        if self.player.use_t > 0.0 && self.player.using_item != usize::MAX {
            let total = self.data.items[self.player.using_item].heal_time.max(0.3);
            let frac = 1.0 - (self.player.use_t / total).clamp(0.0, 1.0);
            self.u_bar(cx - 90.0, hy - 30.0, 180.0, 10.0, frac, C_GOOD);
        }

        // building ghost info
        if let Some(g) = self.ghost {
            let txt = if g.valid {
                format!("{}   {} WOOD", g.piece.name().to_uppercase(), g.cost)
            } else if self.player.count(g.cost_item) < g.cost {
                format!("{}   NEED {} {}", g.piece.name().to_uppercase(), g.cost, self.data.items[g.cost_item].name.to_uppercase())
            } else {
                format!("{}   BLOCKED", g.piece.name().to_uppercase())
            };
            let tw = Renderer::text_width(1.4, &txt);
            let col = if g.valid { C_TEXT } else { C_BAD };
            self.r.rect(cx - tw * 0.5 - 10.0, cy + 44.0, tw + 20.0, 22.0, [0.05, 0.055, 0.06, 0.75]);
            self.r.text(cx - tw * 0.5, cy + 50.0, 1.4, &txt, col);
        }

        // interaction prompt (E)
        if let Some((name, action)) = self.interact_prompt() {
            let txt = format!("[E] {} {}", action, name.to_uppercase());
            let tw = Renderer::text_width(1.4, &txt);
            self.r.rect(cx - tw * 0.5 - 10.0, cy + 70.0, tw + 20.0, 24.0, [0.05, 0.055, 0.06, 0.78]);
            self.r.text(cx - tw * 0.5, cy + 77.0, 1.4, &txt, C_GOOD);
        }
        // event feed (top-left below clock)
        let mut y = 62.0;
        for ev in &self.events {
            let a = (1.0 - (ev.t - 2.0).clamp(0.0, 0.8) / 0.8).clamp(0.0, 1.0);
            self.r.text(20.0, y, 1.35, &ev.text, [ev.col[0], ev.col[1], ev.col[2], a]);
            y += 18.0;
        }
    }

    fn interact_prompt(&self) -> Option<(String, &'static str)> {
        if self.player.dead {
            return None;
        }
        let ppos = self.player.pos;
        let fwd = self.forward();
        let eye = self.eye_pos();
        for bp in &self.world.backpacks {
            if bp.pos.dist(ppos) < 2.6 {
                return Some(("BACKPACK".to_string(), "OPEN"));
            }
        }
        let mut best: Option<(f32, String, &'static str)> = None;
        for d in &self.world.deployables {
            let short = self.data.items[d.item].short.as_str();
            let c = d.pos.add(V3::new(0.0, 0.6, 0.0));
            let to = c.sub(eye);
            let dist = to.len();
            if dist > 4.2 {
                continue;
            }
            let dot = to.norm().dot(fwd);
            if dot > 0.55 || dist < 2.2 {
                let (name, action): (String, &'static str) = match short {
                    "campfire" => ("CAMP FIRE".to_string(), "USE"),
                    "furnace" | "furnace.large" | "bbq" | "fireplace.stone" => (self.data.items[d.item].name.clone(), "USE"),
                    "box.wooden" | "box.wooden.large" | "locker" | "fridge" | "vending.machine" => (self.data.items[d.item].name.clone(), "OPEN"),
                    "cupboard.tool" => ("TOOL CUPBOARD".to_string(), "AUTHORIZE"),
                    "sleepingbag" | "bed" => (self.data.items[d.item].name.clone(), "SLEEP / SET SPAWN"),
                    "workbench1" | "workbench2" | "workbench3" => (self.data.items[d.item].name.clone(), "CRAFT"),
                    s if s.contains("door") => (self.data.items[d.item].name.clone(), if d.open { "CLOSE" } else { "OPEN" }),
                    _ => continue,
                };
                let score = dist - dot * 2.0;
                if best.as_ref().map(|b| score < b.0).unwrap_or(true) {
                    best = Some((score, name, action));
                }
            }
        }
        best.map(|b| (b.1, b.2))
    }

    fn ui_toasts(&mut self, _vw: f32) {
        // player toasts appear just above the hotbar
        let toasts: Vec<Toast> = self.player.toasts.clone();
        let n = toasts.len();
        for (i, t) in toasts.iter().enumerate() {
            let y = VH - 200.0 - (n - 1 - i) as f32 * 20.0;
            let a = (1.0 - (t.t - 2.6).clamp(0.0, 0.9) / 0.9).clamp(0.0, 1.0);
            let tw = Renderer::text_width(1.4, &t.text);
            self.r.text(self.vw * 0.5 - tw * 0.5, y, 1.4, &t.text, [t.col[0], t.col[1], t.col[2], a]);
        }
    }

    // -------------------------------------------------------------- inventory / loot
    fn ui_inventory(&mut self, vw: f32) {
        let ins = self.inv_open || self.craft_open;
        let (pw, ph) = (1180.0f32.min(vw - 40.0), 620.0f32);
        let px = (vw - pw) * 0.5;
        let py = (VH - ph) * 0.5;
        self.r.rect(0.0, 0.0, vw, VH, [0.02, 0.025, 0.03, 0.55]);
        self.u_panel(px, py, pw, ph, C_BG);
        // draw the grid FIRST so that tooltips (rendered later, on top) are not overdrawn
        let title = "INVENTORY";
        self.r.text(px + 20.0, py + 16.0, 2.2, title, C_ACCENT);
        let close_hint = "ESC / I TO CLOSE";
        let hw = Renderer::text_width(1.2, close_hint);
        self.r.text(px + pw - hw - 18.0, py + 22.0, 1.2, close_hint, C_DIM);

        // ---------- left: gear + self grid
        let mut hover: Option<(usize, u32, f32, f32, f32)> = None; // item,count,cond,x,y
        let gx = px + 20.0;
        let gy = py + 56.0;
        let gs = 56.0;
        // gear slots
        self.r.text(gx, gy, 1.2, "GEAR", C_DIM);
        let gear_labels = ["HEAD", "CHEST", "LEGS"];
        for i in 0..3 {
            let x = gx + i as f32 * (gs + 8.0);
            let y = gy + 16.0;
            let hov = self.inside(x, y, gs, gs);
            self.slot_box(x, y, gs, hov, Some([0.45, 0.4, 0.3, 1.0]));
            if self.player.gear[i] != usize::MAX {
                let it = self.player.gear[i];
                let cm = self.data.items[it].cond_max;
                self.draw_slot_contents(x, y, gs, it, 1, self.player.gear_cond[i], cm);
                if hov && self.cursor_item.is_none() {
                    hover = Some((it, 1, self.player.gear_cond[i], x + gs, y));
                }
            } else {
                let lw = Renderer::text_width(1.0, gear_labels[i]);
                self.r.text(x + gs * 0.5 - lw * 0.5, y + gs * 0.5 - 4.0, 1.0, gear_labels[i], [0.5, 0.5, 0.48, 0.8]);
            }
            if hov && self.mclick {
                self.mclick = false;
                if self.cursor_item.is_some() {
                    let cur = self.cursor_item.take().unwrap();
                    // swap into gear if compatible
                    if can_wear(&self.data.items[cur.item], i) {
                        let old = Slot::new(self.player.gear[i], 1, self.player.gear_cond[i]);
                        self.player.gear[i] = cur.item;
                        self.player.gear_cond[i] = if cur.cond > 0.0 { cur.cond } else { self.data.items[cur.item].cond_max };
                        if old.item != usize::MAX {
                            self.cursor_item = Some(old);
                        }
                    } else {
                        self.cursor_item = Some(cur);
                    }
                } else if self.player.gear[i] != usize::MAX {
                    let it = self.player.gear[i];
                    let s = Slot::new(it, 1, self.player.gear_cond[i]);
                    self.player.gear[i] = usize::MAX;
                    self.cursor_item = Some(s);
                }
            } else if hov && self.mrclick {
                self.mrclick = false;
                if self.player.gear[i] != usize::MAX {
                    let it = self.player.gear[i];
                    let s = Slot::new(it, 1, self.player.gear_cond[i]);
                    self.player.gear[i] = usize::MAX;
                    self.player.add_item(&self.data, s.item, s.count, s.cond);
                }
            }
        }
        // inventory grid 6 x 6
        let iy0 = gy + 16.0 + gs + 30.0;
        self.r.text(gx, iy0 - 18.0, 1.2, "ITEMS", C_DIM);
        for i in 0..36 {
            let col = i % 6;
            let row = i / 6;
            let x = gx + col as f32 * (gs + 6.0);
            let y = iy0 + row as f32 * (gs + 6.0);
            let hov = self.inside(x, y, gs, gs);
            let sl = self.player.inv[i];
            // highlight items that fit in gear slots
            self.slot_box(x, y, gs, hov, None);
            if !sl.is_empty() {
                let cm = self.data.items[sl.item].cond_max;
                self.draw_slot_contents(x, y, gs, sl.item, sl.count, sl.cond, cm);
                if hov && self.cursor_item.is_none() {
                    hover = Some((sl.item, sl.count, sl.cond, x + gs, y));
                }
            }
            // quick equip hint for armor in inventory
            if hov && !sl.is_empty() && self.cursor_item.is_none() {
                let d = &self.data.items[sl.item];
                if d.is_weapon_or_tool() {
                    let hint = "CLICK TO QUICK-EQUIP";
                    let tw = Renderer::text_width(1.0, hint);
                    self.r.text(x + gs * 0.5 - tw * 0.5, y - 12.0, 1.0, hint, C_ACCENT);
                }
            }
            if hov && self.mclick && !self.inv_click_handled {
                self.inv_click_handled = true;
                self.mclick = false;
                if self.cursor_item.is_none() {
                    let sl = self.player.inv[i];
                    if !sl.is_empty() {
                        // whole stack by default; half stacks with right click
                        self.cursor_item = Some(sl);
                        self.player.inv[i] = Slot::empty();
                    }
                } else {
                    let cur = self.cursor_item.take().unwrap();
                    let dst = self.player.inv[i];
                    if dst.is_empty() {
                        self.player.inv[i] = cur;
                    } else if dst.item == cur.item && self.data.items[cur.item].stack > 1 {
                        let stack = self.data.items[cur.item].stack;
                        let space = stack - dst.count;
                        let move_n = space.min(cur.count);
                        self.player.inv[i].count += move_n;
                        let rem = cur.count - move_n;
                        if rem > 0 {
                            self.cursor_item = Some(Slot::new(cur.item, rem, cur.cond));
                        }
                    } else {
                        self.player.inv[i] = cur;
                        self.cursor_item = Some(dst);
                    }
                }
                self.player.sync_bar();
            } else if hov && self.mrclick && self.cursor_item.is_none() && !self.inv_click_handled {
                self.mrclick = false;
                self.inv_click_handled = true;
                let sl = self.player.inv[i];
                if !sl.is_empty() {
                    // right-click: use / consume / equip armor
                    let d = self.data.items[sl.item].clone();
                    if d.kind == Kind::Attire {
                        let sloti = attire_slot(&d.short);
                        if self.player.gear[sloti] == usize::MAX {
                            self.player.gear[sloti] = sl.item;
                            self.player.gear_cond[sloti] = if sl.cond > 0.0 { sl.cond } else { d.cond_max };
                            self.player.remove_item(sl.item, 1);
                        }
                    } else if d.is_consumable() {
                        // eat one directly
                        self.player.remove_item(sl.item, 1);
                        if d.heal > 0.0 { self.player.hp = (self.player.hp + d.heal).min(self.player.max_hp); }
                        if d.food > 0.0 { self.player.food = (self.player.food + d.food).min(1000.0); }
                        if d.water > 0.0 { self.player.water = (self.player.water + d.water.max(60.0)).min(1000.0); }
                        self.audio.play("eat", 0.4);
                    } else if d.is_weapon_or_tool() || d.short == "building.planner" {
                        self.player.equip(sl.item);
                        self.audio.play("click", 0.3);
                    } else if d.kind == Kind::Deploy {
                        // put in hotbar
                        self.player.equip(sl.item);
                        self.audio.play("click", 0.3);
                    }
                }
            }
        }
        // ---------- right: loot panel or quick info
        let rx = gx + 6.0 * (gs + 6.0) + 26.0;
        let rw = px + pw - rx - 20.0;
        if self.loot.is_some() {
            self.ui_loot_panel(rx, py + 52.0, rw, ph - 72.0, gs);
        } else {
            // quick craft hints panel
            self.r.text(rx, py + 60.0, 1.4, "QUICK CRAFT", C_ACCENT);
            self.r.text(rx, py + 82.0, 1.1, "PRESS TAB FOR THE FULL RECIPE LIST", C_DIM);
            let mut y = py + 112.0;
            let list: Vec<usize> = self.recipes.iter().filter(|r| self.player.blueprints.contains(&r.item)).take(9).map(|r| r.item).collect();
            for it in list {
                let d = self.data.items[it].clone();
                let can = self.can_craft(it, false);
                let x = rx + ((y - (py + 112.0)) as usize % 3) as f32 * 0.0;
                let _ = x;
                let (rr, cc) = {
                    let k = ((y - (py + 112.0)) / 84.0) as usize;
                    (k / 2, k % 2)
                };
                let bx = rx + cc as f32 * 230.0;
                let by = py + 112.0 + rr as f32 * 84.0;
                if by > py + ph - 70.0 {
                    break;
                }
                let hov = self.inside(bx, by, 220.0, 76.0);
                self.r.rect(bx, by, 220.0, 76.0, if hov { C_SLOT_HI } else { C_SLOT });
                self.r.rect_outline(bx + 0.5, by + 0.5, 219.0, 75.0, if hov { C_ACCENT } else { C_BORDER }, 1.0);
                self.r.icon(bx + 6.0, by + 8.0, 44.0, d.icon, if can { [1.0, 1.0, 1.0, 1.0] } else { [0.5, 0.5, 0.5, 1.0] });
                self.r.text(bx + 56.0, by + 10.0, 1.15, &truncate(&d.name.to_uppercase(), 20), if can { C_TEXT } else { C_DIM });
                let ing: Vec<String> = d.ingredients.iter().take(3).map(|(s, a)| format!("{}{}", a, short_tag(&self.data, s))).collect();
                self.r.text(bx + 56.0, by + 28.0, 1.0, &ing.join(" "), if can { C_GOOD } else { C_BAD });
                self.r.text(bx + 56.0, by + 46.0, 1.0, &format!("CRAFT x{}", d.craft_out), [0.7, 0.72, 0.75, 0.9]);
                if hov && self.mclick {
                    self.mclick = false;
                    if can {
                        self.player.craft.push(CraftJob { item: it, count: d.craft_out, done: 0, progress: 0.0 });
                        self.audio.play("click", 0.3);
                    } else {
                        self.player.toast("MISSING INGREDIENTS", [1.0, 0.6, 0.5]);
                    }
                }
                let _ = (y, &mut y);
            }
            // stats
            let sy = py + ph - 62.0;
            self.r.text(rx, sy, 1.15, &format!("KILLS {}   XP {:.0}   BLUEPRINTS {}/{}", self.player.kills, self.player.xp, self.player.blueprints.len(), self.recipes.len()), C_DIM);
        }
        // draw tooltip last
        if let Some((item, count, cond, tx, ty)) = hover {
            if self.cursor_item.is_none() {
                self.tooltip(tx, ty, item, count, cond);
            }
        }
        // dropping an item outside panels: right click on empty backdrop (not needed; keep cursor)
        self.inv_click_handled = false;
        let _ = (ins, py + ph);
    }

    fn ui_loot_panel(&mut self, x: f32, y: f32, w: f32, h: f32, gs: f32) {
        let Some(src) = self.loot else { return };
        let title = self.loot_name(src);
        self.r.text(x, y, 1.8, &title, C_ACCENT);
        if let LootSource::Furnace(i) = src {
            if let Some(d) = self.world.deployables.get(i) {
                let status = if d.lit { "BURNING" } else { "OFF" };
                self.r.text(x + 250.0, y + 6.0, 1.2, &format!("FUEL {:.0}S  {}", d.fuel, status), if d.lit { C_GOOD } else { C_DIM });
                let frac = (d.fuel / 60.0).clamp(0.0, 1.0);
                self.u_bar(x + 450.0, y + 7.0, 120.0, 9.0, frac, [0.9, 0.55, 0.25, 1.0]);
                if let Some(dd) = self.world.deployables.get(i) {
                    let itname = self.data.items[dd.item].name.to_uppercase();
                    let _ = itname;
                }
            }
        }
        let cols = 6usize;
        let mut hover: Option<(usize, u32, f32, f32, f32)> = None;
        // main slots
        let n = self.loot_cap(src);
        let gx = x;
        let gy = y + 34.0;
        let show_out = matches!(src, LootSource::Furnace(_));
        let main_cap = if show_out { 12 } else { n.min(36) };
        for i in 0..main_cap {
            let col = i % cols;
            let row = i / cols;
            let sx = gx + col as f32 * (gs + 5.0);
            let sy = gy + row as f32 * (gs + 5.0);
            let hov = self.inside(sx, sy, gs, gs);
            self.slot_box(sx, sy, gs, hov, None);
            if let Some((item, cnt)) = self.loot_get(src, false, i) {
                let cm = self.data.items.get(item).map(|d| d.cond_max).unwrap_or(0.0);
                let cd = self.loot_cond(src, i, false);
                self.draw_slot_contents(sx, sy, gs, item, cnt, if cd > 0.0 { cd } else { cm }, cm);
                if hov && self.cursor_item.is_none() {
                    hover = Some((item, cnt, cd, sx + gs, sy));
                }
            }
            if hov && self.mclick && !self.inv_click_handled {
                self.mclick = false;
                self.inv_click_handled = true;
                if self.cursor_item.is_none() {
                    self.cursor_item = self.loot_take(src, false, i, false);
                } else {
                    let cur = self.cursor_item.take().unwrap();
                    let rem = self.loot_put(src, false, cur);
                    if !rem.is_empty() {
                        self.cursor_item = Some(rem);
                    }
                }
            } else if hov && self.mrclick && self.cursor_item.is_none() && !self.inv_click_handled {
                self.mrclick = false;
                self.inv_click_handled = true;
                self.cursor_item = self.loot_take(src, false, i, true);
            } else if hov && self.mrclick && self.cursor_item.is_some() && !self.inv_click_handled {
                // right click deposits just 1
                self.mrclick = false;
                self.inv_click_handled = true;
                let cur = self.cursor_item.take().unwrap();
                let one = Slot::new(cur.item, 1, cur.cond);
                let rem = self.loot_put(src, false, one);
                if rem.is_empty() {
                    if cur.count > 1 {
                        self.cursor_item = Some(Slot::new(cur.item, cur.count - 1, cur.cond));
                    }
                } else {
                    self.cursor_item = Some(cur);
                }
            }
        }
        let mut below = gy + ((main_cap + cols - 1) / cols) as f32 * (gs + 5.0) + 8.0;
        if matches!(src, LootSource::Furnace(_)) {
            // fuel / input label
            self.r.text(gx, gy - 14.0, 1.05, "ORE / WOOD / MEAT / FUEL", C_DIM);
        }
        if show_out {
            self.r.text(gx, below, 1.3, "OUTPUT", C_ACCENT);
            below += 16.0;
            for i in 0..6 {
                let sx = gx + i as f32 * (gs + 5.0);
                let sy = below;
                let hov = self.inside(sx, sy, gs, gs);
                self.slot_box(sx, sy, gs, hov, Some([0.45, 0.4, 0.28, 1.0]));
                if let Some((item, cnt)) = self.loot_get(src, true, i) {
                    let cm = self.data.items.get(item).map(|d| d.cond_max).unwrap_or(0.0);
                    self.draw_slot_contents(sx, sy, gs, item, cnt, cm, cm);
                    if hov && self.cursor_item.is_none() {
                        hover = Some((item, cnt, 0.0, sx + gs, sy));
                    }
                }
                if hov && self.mclick && !self.inv_click_handled && self.cursor_item.is_none() {
                    self.mclick = false;
                    self.inv_click_handled = true;
                    self.cursor_item = self.loot_take(src, true, i, false);
                }
            }
            below += gs + 10.0;
        }
        // buttons
        if matches!(src, LootSource::Furnace(_)) {
            let bi = match src { LootSource::Furnace(i) => i, _ => 0 };
            let lit = self.world.deployables.get(bi).map(|d| d.lit).unwrap_or(false);
            if self.u_button(gx, below, 150.0, 34.0, if lit { "EXTINGUISH" } else { "IGNITE" }, true, false) {
                if let Some(d) = self.world.deployables.get_mut(bi) {
                    if !d.lit {
                        if d.items.iter().any(|(it, c)| *c > 0 && self.data.items[*it].fuel) || d.fuel > 1.0 {
                            if d.fuel <= 1.0 {
                                if let Some(pi) = d.items.iter().position(|(it, c)| *c > 0 && self.data.items[*it].fuel) {
                                    d.items[pi].1 -= 1;
                                    if d.items[pi].1 == 0 { d.items.remove(pi); }
                                    d.fuel += 12.0;
                                }
                            }
                            d.lit = true;
                            self.audio.play("fire", 0.4);
                        }
                    } else {
                        d.lit = false;
                        self.audio.play("close", 0.4);
                    }
                }
            }
            if self.u_button(gx + 160.0, below, 190.0, 34.0, "TAKE ALL OUTPUT", true, false) {
                let mut all: Vec<(usize, u32)> = Vec::new();
                if let Some(d) = self.world.deployables.get_mut(bi) {
                    all = std::mem::take(&mut d.out);
                }
                for (it, c) in all {
                    self.give_or_drop(it, c, 0.0, self.player.pos);
                }
                self.audio.play("pickup", 0.4);
            }
            if self.smelt_hint(bi).is_some() {
                let hint = self.smelt_hint(bi).unwrap();
                self.r.text(gx, below + 44.0, 1.1, &hint, C_DIM);
            }
        }
        // loot all button for storage/backpacks
        if !matches!(src, LootSource::Furnace(_)) {
            if self.u_button(gx, below + 6.0, 160.0, 34.0, "TAKE ALL", true, true) {
                let mut guard = 0;
                while let Some(_) = self.loot_get(src, false, 0) {
                    match self.loot_take(src, false, 0, false) {
                        Some(sl) => {
                            let left = self.player.add_item(&self.data, sl.item, sl.count, sl.cond);
                            if left > 0 {
                                self.loot_put(src, false, Slot::new(sl.item, left, sl.cond));
                                break;
                            }
                        }
                        None => break,
                    }
                    guard += 1;
                    if guard > 200 { break; }
                }
                self.audio.play("pickup", 0.45);
            }
        }
        // close button
        if self.u_button(x + w - 110.0, y + h - 40.0, 110.0, 34.0, "CLOSE", true, false) {
            self.close_overlays();
        }
        // hints
        self.r.text(x, y + h - 28.0, 1.05, "LMB MOVE STACK   RMB SPLIT / DEPOSIT ONE", [0.6, 0.6, 0.56, 0.8]);
        let _ = (w, h);
        if let Some((item, count, cond, tx, ty)) = hover {
            if self.cursor_item.is_none() {
                self.tooltip(tx, ty, item, count, cond);
            }
        }
    }

    fn smelt_hint(&self, bi: usize) -> Option<String> {
        let d = self.world.deployables.get(bi)?;
        // find the next item that will be processed
        for (it, _) in &d.items {
            let sh = &self.data.items[*it].short;
            if let Some((out, n)) = crate::game::smelt_recipe(sh) {
                if let Some(o) = self.data.get(out) {
                    return Some(format!("SMELTING: {} -> {} x{}", self.data.items[*it].name.to_uppercase(), o.name.to_uppercase(), n));
                }
            }
        }
        None
    }

    // -------------------------------------------------------------- crafting
    fn ui_crafting(&mut self, vw: f32) {
        let (pw, ph) = (1180.0f32.min(vw - 40.0), 640.0f32);
        let px = (vw - pw) * 0.5;
        let py = (VH - ph) * 0.5;
        self.r.rect(0.0, 0.0, vw, VH, [0.02, 0.025, 0.03, 0.55]);
        self.u_panel(px, py, pw, ph, C_BG);
        self.r.text(px + 20.0, py + 14.0, 2.2, "CRAFTING", C_ACCENT);
        let wb = self.player.near_workbench;
        let wbt = match wb { 0 => "NO WORKBENCH", 1 => "WORKBENCH LVL 1", 2 => "WORKBENCH LVL 2", _ => "WORKBENCH LVL 3" };
        let tw = Renderer::text_width(1.3, wbt);
        self.r.text(px + 220.0, py + 22.0, 1.3, wbt, if wb > 0 { C_GOOD } else { C_DIM });
        let hint = "TAB / ESC TO CLOSE";
        let hw = Renderer::text_width(1.2, hint);
        self.r.text(px + pw - hw - 18.0, py + 22.0, 1.2, hint, C_DIM);
        let _ = tw;

        // ----- left: recipe list
        let lx = px + 16.0;
        let ly = py + 56.0;
        let lw = 540.0;
        let lh = ph - 76.0;
        self.r.rect(lx, ly, lw, lh, [0.10, 0.105, 0.115, 0.9]);
        // filter tabs
        let tabs = ["ALL", "TOOLS", "WEAPONS", "GEAR", "BUILD", "MISC"];
        let mut tx = lx + 6.0;
        for (i, t) in tabs.iter().enumerate() {
            let tw = Renderer::text_width(1.15, t) + 14.0;
            let hov = self.inside(tx, ly + 6.0, tw, 22.0);
            let sel = self.crafting_filter as usize == i;
            self.r.rect(tx, ly + 6.0, tw, 22.0, if sel { C_ACCENT } else if hov { C_SLOT_HI } else { C_SLOT });
            self.r.text(tx + 7.0, ly + 12.0, 1.15, t, if sel { [0.1, 0.08, 0.05, 1.0] } else { C_TEXT });
            if hov && self.mclick {
                self.mclick = false;
                self.crafting_filter = i as u8;
                self.scroll_craft = 0.0;
            }
            tx += tw + 4.0;
        }
        // list area
        let ax = lx + 6.0;
        let ay = ly + 34.0;
        let aw = lw - 12.0;
        let ah = lh - 40.0;
        let list = self.filtered_recipes();
        let row_h = 54.0;
        let max_scroll = ((list.len() as f32 * row_h - ah) / row_h).max(0.0);
        if self.inside(lx, ly, lw, lh) {
            let w = self.plat.input().wheel;
            if w != 0.0 {
                self.scroll_craft = (self.scroll_craft - w * 2.5).clamp(0.0, max_scroll);
            }
        }
        self.scroll_craft = self.scroll_craft.clamp(0.0, max_scroll);
        self.ui_inside_list = self.inside(ax, ay, aw, ah);
        self.r.push_clip(ax, ay, aw, ah);
        let first = self.scroll_craft.floor() as usize;
        let frac = self.scroll_craft - first as f32;
        let mut hover_item: Option<usize> = None;
        for vi in 0..(ah / row_h).ceil() as usize + 2 {
            let ri = first + vi;
            if ri >= list.len() {
                break;
            }
            let it = list[ri];
            let d = self.data.items[it].clone();
            let ry = ay + vi as f32 * row_h - frac * row_h;
            let y = ry;
            let hov = self.inside(ax, ay, aw, ah) && self.inside(ax, ry, aw, row_h - 2.0);
            let known = self.player.blueprints.contains(&it);
            let can = self.can_craft(it, false);
            let bg = if hov { C_SLOT_HI } else if (ri % 2) == 0 { [0.14, 0.15, 0.165, 0.9] } else { [0.12, 0.13, 0.145, 0.9] };
            self.r.rect(ax, ry, aw, row_h - 2.0, bg);
            if hov {
                self.r.rect_outline(ax + 0.5, ry + 0.5, aw - 1.0, row_h - 3.0, C_ACCENT, 1.0);
                hover_item = Some(it);
            }
            let tint = if known { [1.0, 1.0, 1.0, 1.0] } else { [0.35, 0.35, 0.4, 1.0] };
            self.r.icon(ax + 6.0, ry + 4.0, 42.0, d.icon, tint);
            let name_col = if known { C_TEXT } else { C_DIM };
            self.r.text(ax + 56.0, ry + 6.0, 1.4, &truncate(&d.name.to_uppercase(), 28), name_col);
            if !known {
                let cost = format!("BLUEPRINT  {} SCRAP + RESOURCES", 0);
                let _ = cost;
                let unlock_cost: Vec<String> = d.ingredients.iter().map(|(s, a)| format!("{}{}", a, short_tag(&self.data, s))).collect();
                self.r.text(ax + 56.0, ry + 25.0, 1.05, &format!("LOCKED - PAY {} TO UNLOCK", unlock_cost.join(" ")), [0.8, 0.68, 0.4, 0.95]);
                if d.workbench > wb {
                    self.r.text(ax + 56.0, ry + 39.0, 1.0, &format!("NEEDS WORKBENCH LVL {}", d.workbench), C_DIM);
                }
            } else {
                // ingredient list with colour per have/missing
                let mut ix = ax + 56.0;
                let iy = ry + 25.0;
                for (s, a) in d.ingredients.iter().take(3) {
                    let have = self.data.id(s).map(|i| self.player.count(i)).unwrap_or(0);
                    let txt = format!("{} {}", a, short_tag(&self.data, s).trim());
                    let col = if have >= *a { C_GOOD } else { C_BAD };
                    self.r.text(ix, iy, 1.05, &txt, col);
                    ix += Renderer::text_width(1.05, &txt) + 10.0;
                }
                if d.ingredients.len() > 2 {
                    let txt = format!("x{}", d.craft_out);
                    self.r.text(ax + 56.0, ry + 39.0, 1.0, &txt, C_DIM);
                } else if d.craft_out > 1 {
                    let txt = format!("x{}", d.craft_out);
                    self.r.text(ax + 56.0, ry + 39.0, 1.0, &txt, C_DIM);
                }
                if d.workbench > wb {
                    let txt = format!("WB LVL {}", d.workbench);
                    let tw = Renderer::text_width(1.0, &txt);
                    self.r.text(ax + aw - tw - 8.0, ry + 39.0, 1.0, &txt, [0.8, 0.68, 0.4, 0.95]);
                } else {
                    let txt = format!("{:.0}S", d.craft_time);
                    let tw = Renderer::text_width(1.0, &txt);
                    self.r.text(ax + aw - tw - 8.0, ry + 39.0, 1.0, &txt, C_DIM);
                }
            }
            if hov && self.mclick && self.ui_inside_list {
                self.mclick = false;
                if !known {
                    self.try_unlock(it);
                } else if self.can_craft(it, false) {
                    // add to queue (max 12)
                    if self.player.craft.len() < 12 {
                        self.player.craft.push(CraftJob { item: it, count: d.craft_out, done: 0, progress: 0.0 });
                        self.audio.play("click", 0.3);
                    }
                } else {
                    if d.workbench > wb {
                        self.player.toast(&format!("NEEDS WORKBENCH LVL {}", d.workbench), [1.0, 0.7, 0.5]);
                    } else {
                        self.player.toast("MISSING INGREDIENTS", [1.0, 0.6, 0.5]);
                    }
                }
            }
        }
        self.r.pop_clip();
        // scrollbar
        if max_scroll > 0.0 {
            let sbh = (ah / (list.len() as f32 * row_h) * ah).max(24.0);
            let sby = ay + (self.scroll_craft / max_scroll) * (ah - sbh);
            self.r.rect(ax + aw - 4.0, ay, 4.0, ah, [0.08, 0.08, 0.09, 0.7]);
            self.r.rect(ax + aw - 4.0, sby, 4.0, sbh, C_BORDER);
        }
        let _ = hover_item;

        // ----- right: detail + queue
        let rx = lx + lw + 14.0;
        let rw = px + pw - rx - 16.0;
        // selected = hovered row's item, or first known recipe; we recompute a "detail" item from last hovered via filter list pos
        let detail: Option<usize> = self.craft_detail.or(list.first().copied());
        if self.inside(lx + 6.0, ay, aw, ah) {
            // set detail based on wheel/hover position is complex; use the item under the cursor
            if let Some(it) = self.item_under_craft_cursor(&list, ax, ay, aw, ah, row_h, first, frac) {
                self.craft_detail = Some(it);
            }
        }
        self.craft_detail = self.craft_detail.or(list.first().copied());
        let detail = self.craft_detail;
        if let Some(it) = detail {
            let d = self.data.items[it].clone();
            self.r.rect(rx, ly, rw, 272.0, [0.10, 0.105, 0.115, 0.9]);
            self.r.icon(rx + 14.0, ly + 14.0, 72.0, d.icon, [1.0, 1.0, 1.0, 1.0]);
            self.r.text(rx + 96.0, ly + 18.0, 1.9, &truncate(&d.name.to_uppercase(), 24), C_ACCENT);
            let kl = d.kind.label().to_uppercase();
            self.r.text(rx + 96.0, ly + 42.0, 1.1, &kl, C_DIM);
            if d.dmg > 0.0 {
                let st = if d.is_gun() { format!("DMG {:.0}  MAG {}  RATE {:.2}S", d.dmg, d.magazine, d.repeat_delay) } else { format!("DMG {:.0}", d.dmg) };
                self.r.text(rx + 96.0, ly + 58.0, 1.1, &st, C_TEXT);
            }
            if d.cond_max > 1.0 {
                self.r.text(rx + 96.0, ly + 74.0, 1.1, &format!("DURABILITY {:.0}", d.cond_max), C_DIM);
            }
            if d.heal > 0.0 {
                self.r.text(rx + 96.0, ly + 90.0, 1.1, &format!("HEALS {:.0}", d.heal), C_GOOD);
            }
            if d.food > 0.0 {
                self.r.text(rx + 96.0, ly + 90.0, 1.1, &format!("FOOD +{:.0}", d.food), C_GOOD);
            }
            if d.water > 0.0 {
                self.r.text(rx + 96.0, ly + 106.0, 1.1, &format!("WATER +{:.0}", d.water), C_GOOD);
            }
            // description
            let desc = wrap_text(&d.desc, 62);
            let mut dy = ly + 96.0;
            if d.heal > 0.0 || d.food > 0.0 || d.water > 0.0 {
                dy += 16.0;
            }
            for l in desc.iter().take(5) {
                self.r.text(rx + 14.0, dy, 1.1, l, C_TEXT);
                dy += 15.0;
            }
            // ingredients
            let iy = ly + 202.0;
            self.r.text(rx + 14.0, iy, 1.2, "REQUIRES", C_DIM);
            let mut iy2 = iy + 18.0;
            for (s, a) in d.ingredients.iter() {
                let have = self.data.id(s).map(|i| self.player.count(i)).unwrap_or(0);
                let nm = self.data.get(s).map(|x| x.name.to_uppercase()).unwrap_or_else(|| s.to_uppercase());
                let col = if have >= *a { C_GOOD } else { C_BAD };
                self.r.text(rx + 18.0, iy2, 1.15, &format!("{}/{} {}", have.min(*a), a, nm), col);
                iy2 += 15.0;
                if iy2 > ly + 276.0 {
                    break;
                }
            }
            // actions under the card
            let ay2 = ly + 282.0;
            let known = self.player.blueprints.contains(&it);
            if !known {
                if self.u_button(rx, ay2, rw, 36.0, "UNLOCK BLUEPRINT", true, true) {
                    self.try_unlock(it);
                }
                self.r.text(rx + 4.0, ay2 + 42.0, 1.05, "UNLOCKING CONSUMES THE LISTED RESOURCES.", C_DIM);
            } else {
                let can = self.can_craft(it, false);
                if self.u_button(rx, ay2, rw, 36.0, &format!("CRAFT  x{}", d.craft_out), can, true) {
                    if self.player.craft.len() < 12 {
                        self.player.craft.push(CraftJob { item: it, count: d.craft_out, done: 0, progress: 0.0 });
                        self.audio.play("click", 0.3);
                    }
                }
                let wb_ok = d.workbench <= wb;
                self.r.text(rx + 4.0, ay2 + 42.0, 1.05, &format!("TIME {:.0}S   WORKBENCH LVL {}", d.craft_time, d.workbench), if wb_ok { C_DIM } else { C_BAD });
            }
            // queue
            let qy = ay2 + 66.0;
            self.r.text(rx + 2.0, qy, 1.3, "QUEUE", C_ACCENT);
            if self.player.craft.is_empty() {
                self.r.text(rx + 2.0, qy + 20.0, 1.05, "NOTHING IN THE QUEUE", [0.55, 0.55, 0.53, 0.9]);
            }
            let jobs = self.player.craft.clone();
            for (ji, job) in jobs.iter().enumerate() {
                if ji >= 5 {
                    break;
                }
                let jy = qy + 18.0 + ji as f32 * 30.0;
                let jd = &self.data.items[job.item];
                self.r.rect(rx, jy, rw, 26.0, [0.16, 0.17, 0.185, 0.95]);
                self.r.icon(rx + 3.0, jy + 2.0, 22.0, jd.icon, [1.0, 1.0, 1.0, 1.0]);
                self.r.text(rx + 30.0, jy + 7.0, 1.05, &truncate(&jd.name.to_uppercase(), 22), C_TEXT);
                let frac = (job.progress / jd.craft_time.max(0.1)).clamp(0.0, 1.0);
                let bw = 100.0;
                let bx = rx + rw - bw - 44.0;
                self.r.rect(bx, jy + 10.0, bw, 7.0, [0.06, 0.06, 0.07, 0.9]);
                self.r.rect(bx, jy + 10.0, bw * frac, 7.0, C_ACCENT);
                let nx = rx + rw - 38.0;
                let hov = self.inside(nx, jy + 3.0, 34.0, 20.0);
                self.r.rect(nx, jy + 3.0, 34.0, 20.0, if hov { C_BAD } else { [0.3, 0.2, 0.18, 0.9] });
                self.r.text(nx + 9.0, jy + 8.0, 1.1, "X", C_TEXT);
                if hov && self.mclick {
                    self.mclick = false;
                    self.player.craft.remove(ji);
                }
            }
        }
    }

    fn item_under_craft_cursor(&self, list: &[usize], ax: f32, ay: f32, aw: f32, ah: f32, row_h: f32, first: usize, frac: f32) -> Option<usize> {
        if !self.inside(ax, ay, aw, ah) {
            return None;
        }
        // during the UI render pass self.mouse_x/y reflect the live cursor
        let rel = (self.mouse_y - ay + frac * row_h) / row_h;
        if rel < 0.0 {
            return None;
        }
        let idx = first + rel.floor() as usize;
        list.get(idx).copied()
    }

    fn filtered_recipes(&self) -> Vec<usize> {
        let f = self.crafting_filter;
        self.recipes
            .iter()
            .map(|r| r.item)
            .filter(|&i| {
                let d = &self.data.items[i];
                match f {
                    1 => d.kind == Kind::Tool || d.short == "building.planner",
                    2 => d.is_weapon_or_tool() && d.dmg > 0.0 || d.short.contains("explosive") || d.short.starts_with("ammo.") || d.short.starts_with("arrow."),
                    3 => d.kind == Kind::Attire || d.kind == Kind::Med || d.short.contains("armor") || d.short.contains("helmet") || d.short.contains("jacket") || d.short.contains("kilt") || d.short.contains("mask"),
                    4 => d.kind == Kind::Deploy || d.short.starts_with("door.") || d.short.starts_with("lock.") || d.short.starts_with("barricade") || d.short.starts_with("workbench") || d.short.starts_with("box."),
                    5 => d.kind == Kind::Res || d.kind == Kind::Food || d.kind == Kind::Ammo,
                    _ => true,
                }
            })
            .collect()
    }

    // -------------------------------------------------------------- unlocking
    pub fn try_unlock(&mut self, item: usize) {
        let d = self.data.items[item].clone();
        if self.player.near_workbench == 0 {
            self.player.toast("NEED A WORKBENCH TO UNLOCK BLUEPRINTS", [1.0, 0.7, 0.5]);
            return;
        }
        if self.player.blueprints.contains(&item) {
            return;
        }
        let mut all = true;
        for (s, a) in &d.ingredients {
            let have = self.data.id(s).map(|i| self.player.count(i)).unwrap_or(0);
            if have < *a {
                all = false;
                break;
            }
        }
        if !all {
            self.player.toast("MISSING RESOURCES TO UNLOCK", [1.0, 0.6, 0.5]);
            return;
        }
        for (s, a) in &d.ingredients {
            if let Some(i) = self.data.id(s) {
                self.player.remove_item(i, *a);
            }
        }
        self.player.blueprints.insert(item);
        self.player.toast(&format!("UNLOCKED {}", d.name.to_uppercase()), [0.7, 0.95, 0.65]);
        self.audio.play("upgrade", 0.5);
    }

    pub fn can_craft(&self, item: usize, ignore_wb: bool) -> bool {
        let d = &self.data.items[item];
        if !ignore_wb && d.workbench > self.player.near_workbench {
            return false;
        }
        self.has_ingredients(item, 0)
    }

    pub fn has_ingredients(&self, item: usize, extra: u32) -> bool {
        let d = &self.data.items[item];
        for (s, a) in &d.ingredients {
            let have = self.data.id(s).map(|i| self.player.count(i)).unwrap_or(0);
            if have + extra < *a {
                return false;
            }
        }
        true
    }

    // -------------------------------------------------------------- map
    fn ui_map(&mut self, vw: f32) {
        let size = 560.0f32.min(VH - 80.0);
        let px = (vw - size - 200.0) * 0.5;
        let py = (VH - size) * 0.5;
        self.r.rect(0.0, 0.0, vw, VH, [0.02, 0.025, 0.03, 0.6]);
        self.u_panel(px - 12.0, py - 30.0, size + 240.0, size + 46.0, C_BG);
        self.r.text(px, py - 22.0, 1.8, "ISLAND MAP", C_ACCENT);
        // draw map as grid of tiles from heightmap
        let n = 56;
        let map = &self.data.map;
        let half = self.world.spawn.x.abs().max(300.0) * 1.0 + 40.0;
        let half = 340.0f32.max(half * 0.0 + 340.0);
        let cell = size / n as f32;
        let o = ((self.game_time * 0.0 + self.frame as f32 * 0.0) as f32);
        let _ = o;
        // blinking animation for player marker: use real time
        let t = self.plat.now() as f32;
        for j in 0..n {
            for i in 0..n {
                let wx = (i as f32 + 0.5) / n as f32 * 2.0 * half - half;
                let wz = (j as f32 + 0.5) / n as f32 * 2.0 * half - half;
                let h = map.height_at(wx, wz);
                let col = if h < 0.2 {
                    [0.16, 0.30, 0.46, 1.0]
                } else if h < 1.6 {
                    [0.76, 0.70, 0.5, 1.0]
                } else if h > 44.0 {
                    [0.92, 0.93, 0.96, 1.0]
                } else if h > 32.0 {
                    [0.58, 0.58, 0.6, 1.0]
                } else if h > 12.0 {
                    [0.36, 0.48, 0.32, 1.0]
                } else {
                    [0.38, 0.54, 0.32, 1.0]
                };
                // blocky (keep each cell square)
                self.r.rect(px + i as f32 * cell, py + j as f32 * cell, cell + 0.5, cell + 0.5, col);
            }
        }
        self.r.rect_outline(px - 1.0, py - 1.0, size + 2.0, size + 2.0, C_BORDER, 2.0);
        let to_map = |wx: f32, wz: f32| -> (f32, f32) {
            (px + (wx / half * 0.5 + 0.5) * size, py + (wz / half * 0.5 + 0.5) * size)
        };
        // markers: deployables (respawn), death
        for d in &self.world.deployables {
            let short = self.data.items[d.item].short.as_str();
            if short == "sleepingbag" || short == "bed" || short == "cupboard.tool" {
                let (mx, my) = to_map(d.pos.x, d.pos.z);
                self.r.rect(mx - 3.0, my - 3.0, 6.0, 6.0, [0.3, 0.8, 0.95, 1.0]);
            }
        }
        if let Some(dm) = self.player.death_marker.clone() {
            let (mx, my) = to_map(dm.pos.x, dm.pos.z);
            self.r.rect(mx - 3.0, my - 3.0, 6.0, 6.0, C_BAD);
            self.r.rect(mx - 1.0, my - 8.0, 2.0, 16.0, C_BAD);
        }
        // animals nearby (optional, subtle)
        for a in &self.world.animals {
            if a.pos.dist(self.player.pos) < 110.0 && a.state != AiState::Dead {
                let (mx, my) = to_map(a.pos.x, a.pos.z);
                self.r.rect(mx - 1.5, my - 1.5, 3.0, 3.0, [0.85, 0.85, 0.8, 0.7]);
            }
        }
        // player marker + view cone
        let p = &self.player;
        let (mx, my) = to_map(p.pos.x, p.pos.z);
        let pulse = 4.0 + (t * 4.0).sin() * 1.2;
        self.r.rect(mx - pulse, my - pulse, pulse * 2.0, pulse * 2.0, [1.0, 0.85, 0.3, 0.95]);
        let (sy, cy) = p.yaw.sin_cos();
        self.r.rect(mx + sy * 10.0 - 1.0, my + cy * 10.0 - 1.0, 2.0, 2.0, [1.0, 0.9, 0.4, 0.9]);
        // right info
        let ix = px + size + 20.0;
        let mut iy = py + 8.0;
        self.r.text(ix, iy, 1.25, &format!("POS {:.0}, {:.0}", p.pos.x, p.pos.z), C_TEXT); iy += 24.0;
        self.r.text(ix, iy, 1.1, &format!("HEIGHT {:.0}M", p.pos.y), C_DIM); iy += 18.0;
        self.r.text(ix, iy, 1.1, "YELLOW  YOU", C_ACCENT); iy += 16.0;
        self.r.text(ix, iy, 1.1, "BLUE  RESPAWN", [0.4, 0.8, 0.95, 1.0]); iy += 16.0;
        self.r.text(ix, iy, 1.1, "RED  DEATH", C_BAD); iy += 16.0;
        self.r.text(ix, iy, 1.1, "WHITE  ANIMALS", C_DIM); iy += 26.0;
        self.r.text(ix, iy, 1.1, &format!("ANIMALS {}", self.world.animals.len()), C_DIM); iy += 16.0;
        self.r.text(ix, iy, 1.1, &format!("BUILDINGS {}", self.world.buildings.len()), C_DIM); iy += 16.0;
        self.r.text(ix, iy, 1.1, &format!("KILLS {}", p.kills), C_DIM); iy += 30.0;
        self.r.text(ix, iy, 1.05, "M / ESC TO CLOSE", C_DIM);
    }

    // -------------------------------------------------------------- help
    fn ui_help(&mut self, vw: f32) {
        let (pw, ph) = (900.0f32.min(vw - 40.0), 610.0);
        let px = (vw - pw) * 0.5;
        let py = (VH - ph) * 0.5;
        self.r.rect(0.0, 0.0, vw, VH, [0.02, 0.025, 0.03, 0.6]);
        self.u_panel(px, py, pw, ph, C_BG);
        self.r.text(px + 22.0, py + 16.0, 2.2, "CONTROLS", C_ACCENT);
        let lines = controls_lines();
        let half = (lines.len() + 1) / 2;
        for (i, (k, v)) in lines.iter().enumerate() {
            let col = i / half;
            let row = i % half;
            let x = px + 22.0 + col as f32 * (pw * 0.5);
            let y = py + 60.0 + row as f32 * 21.0;
            self.r.text(x, y, 1.3, k, C_ACCENT);
            self.r.text(x + 132.0, y, 1.3, v, C_TEXT);
        }
        self.r.text(px + 22.0, py + ph - 74.0, 1.1, "TIP: CRAFT A WORKBENCH (100 WOOD + 50 STONES... SEE TAB) TO UNLOCK BLUEPRINTS.", C_DIM);
        self.r.text(px + 22.0, py + ph - 56.0, 1.1, "BUILDING PLAN: RMB CYCLES PIECE - LMB PLACES - HAMMER UPGRADES TWIG > WOOD > STONE > METAL > ARMORED.", C_DIM);
        if self.u_button(px + pw - 150.0, py + ph - 44.0, 130.0, 32.0, "CLOSE", true, false) {
            self.help_open = false;
        }
    }

    // -------------------------------------------------------------- pause
    fn ui_pause(&mut self, vw: f32) {
        self.r.rect(0.0, 0.0, vw, VH, [0.02, 0.025, 0.03, 0.6]);
        let (pw, ph) = (420.0, 480.0);
        let px = (vw - pw) * 0.5;
        let py = (VH - ph) * 0.5;
        self.u_panel(px, py, pw, ph, C_BG);
        self.r.text(px + 24.0, py + 20.0, 2.6, "PAUSED", C_ACCENT);
        let mut y = py + 80.0;
        let bw = pw - 48.0;
        let bh = 44.0;
        if self.u_button(px + 24.0, y, bw, bh, "RESUME", true, true) {
            self.paused = false;
            self.audio.play("click", 0.4);
        }
        y += 56.0;
        if self.u_button(px + 24.0, y, bw, bh, "SAVE GAME", true, false) {
            self.save_game();
            self.add_event("GAME SAVED", [0.6, 1.0, 0.6]);
        }
        y += 56.0;
        if self.u_button(px + 24.0, y, bw, bh, "LOAD LAST SAVE", self.has_save(), false) {
            self.load_game();
            self.close_overlays_silent();
            self.paused = false;
            self.plat.set_capture(true);
            self.add_event("GAME LOADED", [0.6, 0.9, 1.0]);
        }
        y += 56.0;
        if self.u_button(px + 24.0, y, bw, bh, "MAIN MENU", true, false) {
            self.save_game();
            self.close_overlays_silent();
            self.paused = false;
            self.screen = Screen::Menu;
            self.menu_page = 0;
            self.plat.set_capture(false);
        }
        y += 56.0;
        if self.u_button(px + 24.0, y, bw, bh, "QUIT TO DESKTOP", true, false) {
            self.pending_exit = true;
        }
        self.r.text(px + 24.0, py + ph - 30.0, 1.1, "PROGRESS IS SAVED AUTOMATICALLY EVERY 45 SECONDS.", C_DIM);
    }

    // -------------------------------------------------------------- death
    fn ui_death(&mut self, vw: f32) {
        let t = self.player.respawn_t;
        self.r.rect(0.0, 0.0, vw, VH, [0.08, 0.01, 0.01, (0.55 + 0.25 * (t * 2.0).sin().abs().min(0.3)).min(0.75)]);
        let cy = VH * 0.5;
        self.r.text_center(vw * 0.5, cy - 130.0, 5.0, "YOU DIED", [0.92, 0.28, 0.22, 1.0]);
        let by = self.player.killed_by.clone();
        self.r.text_center(vw * 0.5, cy - 58.0, 1.6, &format!("KILLED BY {}", by.to_uppercase()), C_TEXT);
        let st = format!("SURVIVED {} DAYS   /   {} KILLS", self.day, self.player.kills);
        self.r.text_center(vw * 0.5, cy - 30.0, 1.3, &st, C_DIM);
        self.r.text_center(vw * 0.5, cy - 12.0, 1.1, "A BACKPACK WITH YOUR ITEMS WAS DROPPED WHERE YOU FELL", [0.8, 0.7, 0.55, 0.9]);
        let bw = 280.0;
        let bx = vw * 0.5 - bw * 0.5;
        if t > 0.8 {
            if self.u_button(bx, cy + 30.0, bw, 48.0, "RESPAWN", true, true) {
                self.respawn();
            }
        } else {
            self.u_panel(bx, cy + 30.0, bw, 48.0, [0.12, 0.09, 0.09, 0.9]);
            self.r.text_center(vw * 0.5, cy + 47.0, 1.3, "RESPAWNING...", C_DIM);
        }
        if self.u_button(bx, cy + 92.0, bw, 40.0, "MAIN MENU", true, false) {
            self.close_overlays_silent();
            self.save_game();
            self.screen = Screen::Menu;
            self.menu_page = 0;
            self.plat.set_capture(false);
        }
    }
}

// -------------------------------------------------------------- helpers
pub fn wrap_text(s: &str, width: usize) -> Vec<String> {
    let mut out = Vec::new();
    for para in s.split('\n') {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            if cur.len() + word.len() + 1 > width && !cur.is_empty() {
                out.push(cur.clone());
                cur.clear();
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        if !cur.is_empty() {
            out.push(cur);
        }
    }
    out
}

pub fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let t: String = s.chars().take(n.saturating_sub(2)).collect();
        format!("{t}..")
    }
}

pub fn short_tag(data: &Data, short: &str) -> String {
    let n = data.get(short).map(|d| d.name.to_uppercase()).unwrap_or_else(|| short.to_uppercase());
    let first = n.split_whitespace().next().unwrap_or("").to_string();
    if first.len() > 7 {
        format!("{} ", &first[..6])
    } else {
        first
    }
}

pub fn storage_cap(short: &str) -> usize {
    match short {
        "box.wooden" => 18,
        "box.wooden.large" => 48,
        "locker" => 24,
        "fridge" => 24,
        "vending.machine" => 30,
        "cupboard.tool" => 24,
        "stash.small" => 12,
        _ => 18,
    }
}

pub fn can_wear(d: &ItemDef, slot: usize) -> bool {
    if d.kind != Kind::Attire {
        return false;
    }
    attire_slot(&d.short) == slot
}

pub fn attire_slot(short: &str) -> usize {
    // 0 head, 1 chest, 2 legs
    if short.contains("helmet") || short.contains("hat") || short.contains("mask") || short.contains("headwrap") || short.contains("cap") || short.contains("facemask") || short.contains("sunglasses") || short.contains("head") || short.contains("bandana") || short.contains("balaclava") || short.contains("hoodie") || short.contains("poncho") || short.contains("suit") || short.contains("beard") || short.contains("wreath") || short.contains("ears") || short.contains("onesie") {
        if short == "hazmatsuit" || short.contains("jacket") || short.contains("shirt") || short.contains("tshirt") || short == "hoodie" || short == "jumpsuit.suit" || short.contains("onesie") {
            1
        } else {
            0
        }
    } else if short.contains("pants") || short.contains("kilt") || short.contains("trousers") || short.contains("shorts") || short.contains("skirt") || short.contains("boots") || short.contains("shoes") {
        if short.contains("boots") || short.contains("shoes") {
            2
        } else {
            2
        }
    } else {
        1
    }
}

fn smeltable_now(short: &str) -> bool {
    crate::game::smelt_recipe(short).is_some() && short != "wood" || short == "wood"
}

impl ItemDef {
    pub fn good_water(&self) -> f32 {
        if self.short == "water" || self.short == "waterjug" || self.short == "smallwaterbottle" {
            100.0
        } else {
            self.water
        }
    }
    pub fn is_weapon_or_tool(&self) -> bool {
        self.kind == Kind::Weapon || self.kind == Kind::Tool
    }
    pub fn ammo_id(&self, data: &Data) -> usize {
        data.id(&self.ammo).unwrap_or(0)
    }
}

pub fn controls_lines() -> Vec<(&'static str, &'static str)> {
    vec![
        ("W A S D", "MOVE"),
        ("MOUSE", "LOOK AROUND"),
        ("LEFT CLICK", "ATTACK / USE / PLACE / FIRE"),
        ("RIGHT CLICK", "AIM DOWN SIGHTS / RELOAD / THROW / SWITCH BUILD PIECE"),
        ("SPACE", "JUMP"),
        ("LEFT SHIFT", "SPRINT"),
        ("LEFT CTRL", "CROUCH"),
        ("E", "INTERACT (OPEN - LOOT - LIGHT - SLEEP - AUTHORIZE)"),
        ("R", "RELOAD"),
        ("1 - 6", "SELECT HOTBAR SLOT"),
        ("MOUSE WHEEL", "CYCLE HOTBAR"),
        ("TAB / Q", "CRAFTING"),
        ("I", "INVENTORY"),
        ("M", "ISLAND MAP"),
        ("ESC", "PAUSE MENU"),
        ("F1", "THIS HELP"),
        ("F2 / F4", "SAVE GAME"),
        ("F3", "LOAD LAST SAVE"),
        ("F5", "TOGGLE THIRD PERSON"),
        ("F6 / F7", "TOGGLE FPS COUNTER / DEBUG INFO"),
        ("IN INVENTORY", "LMB PICK UP / PLACE - RMB USE - QUICK EQUIP"),
        ("IN CRAFTING", "CLICK A KNOWN RECIPE TO QUEUE IT"),
        ("IN CONTAINERS", "LMB MOVE STACK - RMB SPLIT OR DEPOSIT ONE"),
    ]
}
