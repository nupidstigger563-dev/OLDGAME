//! Procedural low-poly models for entities, held view-models and nature props.

use crate::gl::*;
use crate::math::*;
use std::collections::HashMap;

pub const L_BARK: f32 = 0.0;
pub const L_LEAF: f32 = 1.0;
pub const L_ROCK: f32 = 2.0;
pub const L_METAL: f32 = 3.0;
pub const L_WOOD: f32 = 4.0;
pub const L_STONE: f32 = 5.0;
pub const L_SKIN: f32 = 6.0;
pub const L_CLOTH: f32 = 7.0;
pub const L_ARN: f32 = 8.0;

pub struct ModelLib {
    pub ids: HashMap<String, usize>,
}

fn col(r: f32, g: f32, b: f32) -> [f32; 4] {
    [r, g, b, 1.0]
}

fn add_tree_pine(mb: &mut MeshBuilder, scale: f32) {
    // slightly leaning trunk with root flares
    let lean = 0.28 * scale;
    mb.cylinder(V3::new(0.0, 0.0, 0.0), -0.6 * scale, 2.2 * scale, 0.26 * scale, 0.19 * scale, 7, col(0.33, 0.26, 0.19), L_BARK, false);
    mb.limb(V3::new(0.0, 2.1 * scale, 0.0), V3::new(lean, 6.5 * scale, lean * 0.6), 0.19 * scale, 0.07 * scale, 7, col(0.35, 0.27, 0.20), L_BARK);
    for k in 0..5 {
        let a = k as f32 / 5.0 * std::f32::consts::TAU;
        mb.limb(V3::new(0.0, 0.1, 0.0), V3::new(a.sin() * 0.8 * scale, 0.1, a.cos() * 0.8 * scale), 0.14 * scale, 0.03 * scale, 5, col(0.30, 0.23, 0.16), L_BARK);
    }
    // irregular conical boughs built from layered discs
    let base = V3::new(lean * 0.4, 0.0, lean * 0.25);
    let greens = [(0.20, 0.34, 0.15), (0.24, 0.40, 0.18), (0.17, 0.30, 0.13), (0.27, 0.43, 0.20)];
    for i in 0..7 {
        let y = (3.4 + i as f32 * 0.95) * scale;
        let cy = base.y + y;
        let r = (2.1 - i as f32 * 0.26) * scale;
        let c = greens[i % 4];
        let off = V3::new(base.x + (i as f32 * 1.7).sin() * 0.25 * scale, cy, base.z + (i as f32 * 2.3).cos() * 0.25 * scale);
        mb.cylinder(off, -0.3 * scale, 0.4 * scale, r, r * 0.5, 9, col(c.0, c.1, c.2), L_LEAF, true);
        // needle skirt
        for k in 0..11 {
            let a = k as f32 / 11.0 * std::f32::consts::TAU;
            let b = (k + 1) as f32 / 11.0 * std::f32::consts::TAU;
            let p0 = V3::new(off.x + a.sin() * r, off.y - 0.35 * scale, off.z + a.cos() * r);
            let p1 = V3::new(off.x + b.sin() * r, off.y - 0.35 * scale, off.z + b.cos() * r);
            let tip = V3::new(off.x + a.sin() * r * 1.2, off.y - 0.75 * scale, off.z + a.cos() * r * 1.2);
            mb.tri(p0, p1, tip, col(c.0 * 0.8, c.1 * 0.8, c.2 * 0.8), L_LEAF);
        }
    }
    // crown tuft
    mb.cylinder(V3::new(base.x, 9.9 * scale, base.z), 0.0, 1.0 * scale, 0.45 * scale, 0.02, 8, col(0.24, 0.40, 0.18), L_LEAF, false);
}

fn add_tree_oak(mb: &mut MeshBuilder, scale: f32) {
    mb.cylinder(V3::ZERO, -0.6 * scale, 3.2 * scale, 0.36 * scale, 0.24 * scale, 7, col(0.33, 0.26, 0.19), L_BARK, false);
    for k in 0..4 {
        let a = k as f32 / 4.0 * std::f32::consts::TAU + 0.4;
        mb.limb(V3::new(0.0, 0.1, 0.0), V3::new(a.sin() * 0.9 * scale, 0.1, a.cos() * 0.9 * scale), 0.13 * scale, 0.02 * scale, 5, col(0.30, 0.23, 0.16), L_BARK);
    }
    // spreading limbs
    for k in 0..4 {
        let a = k as f32 / 4.0 * std::f32::consts::TAU + 0.7;
        let mid = V3::new(a.sin() * 1.3 * scale, 3.9 * scale, a.cos() * 1.3 * scale);
        let end = V3::new(a.sin() * 2.2 * scale, 4.9 * scale, a.cos() * 2.2 * scale);
        mb.limb(V3::new(0.0, 2.5 * scale, 0.0), mid, 0.15 * scale, 0.09 * scale, 6, col(0.34, 0.27, 0.19), L_BARK);
        mb.limb(mid, end, 0.09 * scale, 0.04 * scale, 5, col(0.34, 0.27, 0.19), L_BARK);
    }
    // uneven canopy: many small dark/light clumps
    let mk = [(0.0, 5.1, 0.0, 2.1, 0), (1.5, 4.6, 0.7, 1.5, 1), (-1.4, 4.9, -0.7, 1.6, 2), (0.4, 4.2, -1.4, 1.4, 1), (-0.5, 4.3, 1.5, 1.4, 0), (1.9, 5.4, -0.4, 1.2, 2), (-2.0, 5.0, 0.3, 1.3, 1), (0.8, 5.9, -1.0, 1.3, 0), (-0.9, 5.8, 1.0, 1.2, 2)];
    for (i, (x, y, z, r, tone)) in mk.iter().enumerate() {
        let g = match tone { 0 => 0.40, 1 => 0.50, _ => 0.33 };
        let rr = r * (0.85 + (i as f32 * 1.3).sin() * 0.12);
        mb.sphere(V3::new(x * scale, y * scale, z * scale), V3::new(rr * scale, rr * scale * 0.75, rr * scale), 5, 8, col(0.30 * g + 0.03, g, 0.20 * g), L_LEAF);
    }
}

fn add_dead_tree(mb: &mut MeshBuilder, scale: f32) {
    mb.cylinder(V3::ZERO, -0.5 * scale, 3.8 * scale, 0.26 * scale, 0.11 * scale, 7, col(0.31, 0.26, 0.21), L_BARK, false);
    for k in 0..5 {
        let a = k as f32 / 5.0 * 5.1;
        let y = (1.4 + k as f32 * 0.55) * scale;
        mb.limb(V3::new(0.0, y, 0.0), V3::new(a.sin() * 1.6 * scale, y + 1.0 * scale, a.cos() * 1.4 * scale), 0.08 * scale, 0.01, 5, col(0.30, 0.25, 0.20), L_BARK);
    }
}

fn add_fern(mb: &mut MeshBuilder) {
    // three crossed alpha cards
    for k in 0..3 {
        let a = k as f32 / 3.0 * std::f32::consts::PI;
        let d = V3::new(a.sin(), 0.0, a.cos());
        let side = V3::new(d.z, 0.0, -d.x);
        let h = 0.75;
        mb.quad(d.mul(-0.55).add(V3::new(0.0, 0.0, 0.0)), d.mul(0.55), d.mul(0.55).add(V3::new(0.0, h, 0.0)).sub(side.mul(0.1)), d.mul(-0.55).add(V3::new(0.0, h, 0.0)).add(side.mul(0.1)), [1.0, 1.0, 1.0, 1.0], [0.0, 0.0, 1.0, 1.0], 11.0);
    }
}

fn add_tuft(mb: &mut MeshBuilder) {
    for k in 0..2 {
        let a = k as f32 / 2.0 * std::f32::consts::PI;
        let d = V3::new(a.sin(), 0.0, a.cos());
        mb.quad(d.mul(-0.45), d.mul(0.45), d.mul(0.35).add(V3::new(0.0, 0.55, 0.0)), d.mul(-0.35).add(V3::new(0.0, 0.55, 0.0)), [1.0, 1.0, 1.0, 1.0], [0.0, 0.0, 1.0, 1.0], 10.0);
    }
}

fn add_log(mb: &mut MeshBuilder) {
    mb.cylinder(V3::new(0.0, 0.0, -0.9), 0.0, 1.8, 0.22, 0.19, 8, col(0.35, 0.28, 0.20), L_BARK, true);
    mb.box_rot_y(V3::new(-0.5, 0.1, 0.4), V3::new(0.5, 0.1, 0.1), 0.5, col(0.33, 0.26, 0.19), L_BARK);
}

fn add_mushroom(mb: &mut MeshBuilder) {
    for k in 0..3 {
        let a = k as f32 * 2.1;
        let x = a.sin() * 0.22;
        let z = a.cos() * 0.22;
        mb.cylinder(V3::new(x, 0.0, z), 0.0, 0.16, 0.035, 0.03, 5, col(0.92, 0.90, 0.82), L_SKIN, false);
        mb.sphere(V3::new(x, 0.19, z), V3::new(0.13, 0.08, 0.13), 3, 6, col(0.72, 0.24, 0.16), L_SKIN);
    }
}

fn add_blobshadow(mb: &mut MeshBuilder) {
    mb.quad(V3::new(-0.5, 0.0, -0.5), V3::new(0.5, 0.0, -0.5), V3::new(0.5, 0.0, 0.5), V3::new(-0.5, 0.0, 0.5), [0.0, 0.0, 0.0, 0.55], [0.0, 0.0, 1.0, 1.0], 12.0);
}

fn add_rock(mb: &mut MeshBuilder) {
    // chunky faceted boulder
    let c = [(0.60, 0.60, 0.62), (0.55, 0.56, 0.58), (0.64, 0.62, 0.60)];
    mb.sphere(V3::new(0.0, 0.55, 0.0), V3::new(1.05, 0.95, 0.92), 4, 7, col(c[0].0, c[0].1, c[0].2), L_ROCK);
    mb.sphere(V3::new(0.75, 0.25, 0.35), V3::new(0.6, 0.5, 0.55), 3, 6, col(c[1].0, c[1].1, c[1].2), L_ROCK);
    mb.sphere(V3::new(-0.55, 0.25, -0.45), V3::new(0.62, 0.48, 0.6), 3, 6, col(c[2].0, c[2].1, c[2].2), L_ROCK);
    // ore veins (slightly raised tinted chunks)
    mb.sphere(V3::new(0.35, 0.95, 0.5), V3::new(0.34, 0.26, 0.3), 3, 6, col(1.35, 1.25, 1.1), L_ROCK);
    mb.sphere(V3::new(-0.45, 0.72, 0.55), V3::new(0.30, 0.24, 0.26), 3, 6, col(0.85, 0.82, 0.78), L_ROCK);
    mb.sphere(V3::new(0.1, 0.48, -0.92), V3::new(0.26, 0.24, 0.22), 3, 6, col(1.2, 1.1, 0.95), L_ROCK);
}

fn add_hemp(mb: &mut MeshBuilder) {
    for i in 0..5 {
        let ox = (i as f32 * 1.7).sin() * 0.18;
        let oz = (i as f32 * 2.3).cos() * 0.18;
        let h = 0.7 + (i as f32 * 0.37).sin() * 0.15;
        mb.limb(V3::new(ox, 0.0, oz), V3::new(ox * 1.6, h, oz * 1.6), 0.03, 0.02, 4, col(0.35, 0.55, 0.25), L_LEAF);
        mb.sphere(V3::new(ox * 1.6, h + 0.04, oz * 1.6), V3::new(0.12, 0.12, 0.12), 3, 5, col(0.58, 0.72, 0.32), L_LEAF);
    }
}

fn add_berry_bush(mb: &mut MeshBuilder) {
    mb.sphere(V3::new(0.0, 0.45, 0.0), V3::new(0.75, 0.5, 0.72), 4, 7, col(0.32, 0.52, 0.26), L_LEAF);
    mb.sphere(V3::new(0.45, 0.38, 0.25), V3::new(0.5, 0.4, 0.5), 3, 6, col(0.36, 0.56, 0.28), L_LEAF);
    mb.sphere(V3::new(-0.4, 0.4, -0.3), V3::new(0.5, 0.42, 0.48), 3, 6, col(0.30, 0.50, 0.25), L_LEAF);
    // berries
    for i in 0..6 {
        let a = i as f32 * 1.05;
        let x = a.cos() * 0.6;
        let z = a.sin() * 0.6;
        let y = 0.4 + (i % 3) as f32 * 0.15;
        mb.sphere(V3::new(x, y, z), V3::splat(0.09), 2, 5, col(0.85, 0.18, 0.22), L_LEAF);
    }
}

fn add_barrel(mb: &mut MeshBuilder) {
    let rust = col(0.52, 0.34, 0.22);
    mb.cylinder(V3::ZERO, 0.0, 1.05, 0.36, 0.36, 10, rust, L_METAL, true);
    mb.cylinder(V3::ZERO, 0.28, 0.36, 0.385, 0.385, 10, col(0.40, 0.26, 0.17), L_METAL, false);
    mb.cylinder(V3::ZERO, 0.72, 0.80, 0.385, 0.385, 10, col(0.40, 0.26, 0.17), L_METAL, false);
    mb.cylinder(V3::ZERO, 1.02, 1.07, 0.33, 0.33, 10, col(0.44, 0.30, 0.2), L_METAL, true);
}

fn add_crate(mb: &mut MeshBuilder) {
    let c = col(0.58, 0.46, 0.30);
    mb.box_(V3::new(0.0, 0.42, 0.0), V3::new(0.42, 0.42, 0.42), c, L_WOOD);
    let d = col(0.42, 0.32, 0.20);
    // frame edges
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            mb.box_(V3::new(sx * 0.42, 0.42, sz * 0.42), V3::new(0.05, 0.44, 0.05), d, L_WOOD);
        }
    }
    mb.box_(V3::new(0.0, 0.84, 0.0), V3::new(0.46, 0.04, 0.46), d, L_WOOD);
    mb.box_(V3::new(0.0, 0.02, 0.0), V3::new(0.46, 0.03, 0.46), d, L_WOOD);
}

fn add_hemp_bag(mb: &mut MeshBuilder) {
    // burlap sleeping bag roll
    mb.box_(V3::new(0.0, 0.12, 0.0), V3::new(0.42, 0.12, 0.95), col(0.62, 0.54, 0.38), L_CLOTH);
    mb.box_(V3::new(0.0, 0.26, 0.0), V3::new(0.36, 0.05, 0.9), col(0.70, 0.62, 0.45), L_CLOTH);
    mb.cylinder(V3::new(0.0, 0.14, -0.98), 0.0, 0.2, 0.2, 0.2, 8, col(0.55, 0.48, 0.34), L_CLOTH, true);
}

fn add_humanoid(mb: &mut MeshBuilder) {
    // origin at feet, ~1.8m tall
    let skin = col(0.78, 0.60, 0.48);
    let shirt = col(0.55, 0.47, 0.36);
    let pants = col(0.36, 0.34, 0.32);
    // legs
    mb.box_(V3::new(-0.13, 0.42, 0.0), V3::new(0.085, 0.42, 0.10), pants, L_CLOTH);
    mb.box_(V3::new(0.13, 0.42, 0.0), V3::new(0.085, 0.42, 0.10), pants, L_CLOTH);
    mb.box_(V3::new(-0.13, 0.04, 0.04), V3::new(0.09, 0.05, 0.15), col(0.22, 0.2, 0.18), L_CLOTH);
    mb.box_(V3::new(0.13, 0.04, 0.04), V3::new(0.09, 0.05, 0.15), col(0.22, 0.2, 0.18), L_CLOTH);
    // torso
    mb.box_(V3::new(0.0, 1.07, 0.0), V3::new(0.22, 0.30, 0.13), shirt, L_CLOTH);
    mb.box_(V3::new(0.0, 1.33, 0.0), V3::new(0.30, 0.10, 0.15), shirt, L_CLOTH);
    // arms
    mb.box_(V3::new(-0.36, 1.08, 0.0), V3::new(0.075, 0.30, 0.085), shirt, L_CLOTH);
    mb.box_(V3::new(0.36, 1.08, 0.0), V3::new(0.075, 0.30, 0.085), shirt, L_CLOTH);
    mb.box_(V3::new(-0.36, 0.78, 0.0), V3::new(0.065, 0.10, 0.075), skin, L_SKIN);
    mb.box_(V3::new(0.36, 0.78, 0.0), V3::new(0.065, 0.10, 0.075), skin, L_SKIN);
    // head
    mb.sphere(V3::new(0.0, 1.60, 0.0), V3::new(0.15, 0.17, 0.15), 5, 8, skin, L_SKIN);
    mb.sphere(V3::new(0.0, 1.68, -0.02), V3::new(0.16, 0.12, 0.16), 4, 8, col(0.28, 0.20, 0.14), L_CLOTH);
    // eyes
    mb.box_(V3::new(-0.055, 1.61, 0.14), V3::new(0.025, 0.02, 0.02), col(0.08, 0.08, 0.1), L_METAL);
    mb.box_(V3::new(0.055, 1.61, 0.14), V3::new(0.025, 0.02, 0.02), col(0.08, 0.08, 0.1), L_METAL);
}

fn add_boar(mb: &mut MeshBuilder) {
    let fur = col(0.42, 0.30, 0.22);
    mb.sphere(V3::new(0.0, 0.62, 0.0), V3::new(0.36, 0.34, 0.62), 5, 8, fur, L_ARN);
    mb.sphere(V3::new(0.0, 0.68, 0.62), V3::new(0.25, 0.24, 0.28), 4, 7, col(0.46, 0.33, 0.24), L_ARN);
    mb.sphere(V3::new(0.0, 0.60, 0.9), V3::new(0.13, 0.11, 0.15), 3, 6, col(0.55, 0.40, 0.32), L_ARN);
    mb.box_(V3::new(-0.09, 0.92, 0.66), V3::new(0.06, 0.09, 0.04), col(0.36, 0.26, 0.2), L_ARN);
    mb.box_(V3::new(0.09, 0.92, 0.66), V3::new(0.06, 0.09, 0.04), col(0.36, 0.26, 0.2), L_ARN);
    for x in [-0.22f32, 0.22] {
        mb.box_(V3::new(x, 0.32, 0.38), V3::new(0.07, 0.32, 0.08), col(0.3, 0.22, 0.17), L_ARN);
        mb.box_(V3::new(x, 0.32, -0.38), V3::new(0.08, 0.32, 0.09), col(0.3, 0.22, 0.17), L_ARN);
    }
    mb.limb(V3::new(0.0, 0.66, -0.6), V3::new(0.0, 0.7, -0.82), 0.04, 0.03, 5, fur, L_ARN);
}

fn add_wolf(mb: &mut MeshBuilder) {
    let fur = col(0.52, 0.52, 0.56);
    mb.sphere(V3::new(0.0, 0.72, 0.0), V3::new(0.25, 0.28, 0.62), 5, 8, fur, L_ARN);
    mb.sphere(V3::new(0.0, 0.90, 0.60), V3::new(0.20, 0.22, 0.26), 4, 7, col(0.58, 0.58, 0.62), L_ARN);
    mb.sphere(V3::new(0.0, 0.84, 0.86), V3::new(0.10, 0.09, 0.16), 3, 6, col(0.35, 0.35, 0.4), L_ARN);
    mb.box_(V3::new(-0.11, 1.10, 0.56), V3::new(0.05, 0.10, 0.04), fur, L_ARN);
    mb.box_(V3::new(0.11, 1.10, 0.56), V3::new(0.05, 0.10, 0.04), fur, L_ARN);
    for x in [-0.16f32, 0.16] {
        for z in [0.38f32, -0.38] {
            mb.box_(V3::new(x, 0.38, z), V3::new(0.055, 0.40, 0.06), col(0.44, 0.44, 0.48), L_ARN);
        }
    }
    mb.limb(V3::new(0.0, 0.78, -0.58), V3::new(0.0, 0.55, -0.95), 0.07, 0.04, 5, fur, L_ARN);
}

fn add_bear(mb: &mut MeshBuilder) {
    let fur = col(0.30, 0.22, 0.17);
    mb.sphere(V3::new(0.0, 0.95, 0.0), V3::new(0.55, 0.55, 0.80), 6, 9, fur, L_ARN);
    mb.sphere(V3::new(0.0, 1.35, 0.72), V3::new(0.34, 0.32, 0.36), 5, 8, col(0.34, 0.25, 0.19), L_ARN);
    mb.sphere(V3::new(0.0, 1.28, 1.03), V3::new(0.17, 0.14, 0.15), 3, 7, col(0.46, 0.36, 0.28), L_ARN);
    mb.sphere(V3::new(-0.25, 1.62, 0.66), V3::new(0.11, 0.11, 0.08), 3, 6, fur, L_ARN);
    mb.sphere(V3::new(0.25, 1.62, 0.66), V3::new(0.11, 0.11, 0.08), 3, 6, fur, L_ARN);
    for x in [-0.34f32, 0.34] {
        for z in [0.45f32, -0.45] {
            mb.cylinder(V3::new(x, 0.0, z), 0.0, 0.62, 0.17, 0.21, 7, col(0.27, 0.20, 0.15), L_ARN, true);
        }
    }
}

fn add_stag(mb: &mut MeshBuilder) {
    let fur = col(0.56, 0.42, 0.28);
    mb.sphere(V3::new(0.0, 1.05, 0.0), V3::new(0.30, 0.34, 0.70), 5, 8, fur, L_ARN);
    mb.limb(V3::new(0.0, 1.15, 0.55), V3::new(0.0, 1.70, 0.80), 0.13, 0.10, 6, fur, L_ARN);
    mb.sphere(V3::new(0.0, 1.76, 0.90), V3::new(0.14, 0.15, 0.24), 4, 7, col(0.60, 0.46, 0.32), L_ARN);
    // antlers
    for s in [-1.0f32, 1.0] {
        mb.limb(V3::new(s * 0.08, 1.88, 0.84), V3::new(s * 0.32, 2.35, 0.70), 0.035, 0.02, 5, col(0.82, 0.76, 0.62), L_BARK);
        mb.limb(V3::new(s * 0.18, 2.10, 0.78), V3::new(s * 0.48, 2.20, 0.95), 0.025, 0.015, 5, col(0.82, 0.76, 0.62), L_BARK);
        mb.limb(V3::new(s * 0.27, 2.28, 0.72), V3::new(s * 0.24, 2.52, 0.88), 0.022, 0.012, 5, col(0.82, 0.76, 0.62), L_BARK);
    }
    for x in [-0.18f32, 0.18] {
        for z in [0.42f32, -0.42] {
            mb.box_(V3::new(x, 0.52, z), V3::new(0.055, 0.52, 0.06), col(0.45, 0.34, 0.22), L_ARN);
        }
    }
    mb.sphere(V3::new(0.0, 1.15, -0.72), V3::new(0.09, 0.12, 0.08), 3, 5, col(0.9, 0.88, 0.82), L_ARN);
}

fn add_chicken(mb: &mut MeshBuilder) {
    let white = col(0.92, 0.90, 0.86);
    mb.sphere(V3::new(0.0, 0.38, 0.0), V3::new(0.20, 0.22, 0.28), 4, 7, white, L_ARN);
    mb.sphere(V3::new(0.0, 0.60, 0.22), V3::new(0.11, 0.13, 0.12), 3, 6, white, L_ARN);
    mb.sphere(V3::new(0.0, 0.60, 0.36), V3::new(0.04, 0.035, 0.07), 3, 5, col(0.95, 0.72, 0.2), L_ARN);
    mb.box_(V3::new(0.0, 0.75, 0.22), V3::new(0.04, 0.05, 0.06), col(0.9, 0.25, 0.2), L_ARN);
    mb.box_(V3::new(-0.07, 0.10, 0.0), V3::new(0.025, 0.14, 0.025), col(0.95, 0.72, 0.2), L_ARN);
    mb.box_(V3::new(0.07, 0.10, 0.0), V3::new(0.025, 0.14, 0.025), col(0.95, 0.72, 0.2), L_ARN);
}

// ------------------------------------------------------------------- weapons
fn gun_common(mb: &mut MeshBuilder, body: f32, barrel: f32, stock: bool, wood: bool, mag: bool) {
    let metal = if wood { col(0.32, 0.33, 0.36) } else { col(0.24, 0.25, 0.27) };
    let woodc = col(0.55, 0.36, 0.20);
    let bc = if wood { woodc } else { metal };
    mb.box_(V3::new(0.0, 0.0, 0.0), V3::new(0.045, 0.055, body), bc, if wood { L_WOOD } else { L_METAL });
    mb.cylinder(V3::new(0.0, 0.02, 0.0), 0.0, barrel, 0.022, 0.02, 8, metal, L_METAL, true);
    // simple rotation: barrel along Z via limb
    mb.limb(V3::new(0.0, 0.02, body * 0.7), V3::new(0.0, 0.02, body * 0.7 + barrel), 0.022, 0.019, 8, metal, L_METAL);
    mb.box_(V3::new(0.0, -0.10, -0.02), V3::new(0.035, 0.09, 0.05), metal, L_METAL); // grip
    mb.box_(V3::new(0.0, -0.085, body * 0.35), V3::new(0.03, 0.075, 0.07), metal, L_METAL); // foregrip
    if stock {
        mb.box_(V3::new(0.0, -0.02, -body - 0.16), V3::new(0.038, 0.06, 0.20), bc, if wood { L_WOOD } else { L_METAL });
        mb.box_(V3::new(0.0, 0.0, -body * 0.7), V3::new(0.03, 0.035, 0.15), bc, if wood { L_WOOD } else { L_METAL });
    }
    if mag {
        mb.box_(V3::new(0.0, -0.13, 0.06), V3::new(0.03, 0.09, 0.05), metal, L_METAL);
    }
}

fn add_gun(mb: &mut MeshBuilder, kind: &str) {
    match kind {
        "ak" => {
            gun_common(mb, 0.42, 0.42, true, true, true);
            mb.box_(V3::new(0.0, -0.2, 0.02), V3::new(0.028, 0.10, 0.055), col(0.20, 0.21, 0.23), L_METAL);
            mb.box_(V3::new(0.0, 0.075, 0.30), V3::new(0.012, 0.03, 0.02), col(0.2, 0.2, 0.22), L_METAL);
        }
        "rifle" => {
            gun_common(mb, 0.50, 0.52, true, true, false);
            mb.cylinder(V3::ZERO, -0.03, 0.10, 0.012, 0.012, 6, col(0.2, 0.2, 0.22), L_METAL, false);
            mb.box_rot_y(V3::new(0.0, 0.085, 0.02), V3::new(0.02, 0.02, 0.07), 0.0, col(0.18, 0.18, 0.2), L_METAL);
        }
        "shotgun" => {
            gun_common(mb, 0.46, 0.50, true, true, false);
            mb.limb(V3::new(0.0, -0.035, 0.30), V3::new(0.0, -0.035, 0.86), 0.027, 0.027, 8, col(0.24, 0.25, 0.27), L_METAL);
            mb.box_(V3::new(0.0, -0.02, 0.42), V3::new(0.048, 0.03, 0.14), col(0.5, 0.33, 0.18), L_WOOD);
        }
        "pistol" => {
            mb.box_(V3::new(0.0, 0.0, 0.05), V3::new(0.035, 0.055, 0.16), col(0.24, 0.25, 0.27), L_METAL);
            mb.box_(V3::new(0.0, -0.11, -0.04), V3::new(0.032, 0.10, 0.05), col(0.72, 0.72, 0.75), L_METAL);
            mb.box_(V3::new(0.0, -0.11, -0.04), V3::new(0.038, 0.115, 0.058), col(0.25, 0.35, 0.45), L_METAL);
            mb.box_(V3::new(0.0, -0.03, 0.07), V3::new(0.02, 0.02, 0.04), col(0.16, 0.16, 0.18), L_METAL);
        }
        "tube" => {
            mb.cylinder(V3::ZERO, 0.0, 0.0, 0.0, 0.0, 4, col(0.2, 0.2, 0.2), L_METAL, false);
            mb.limb(V3::new(0.0, 0.0, -0.55), V3::new(0.0, 0.0, 0.62), 0.078, 0.085, 10, col(0.38, 0.42, 0.34), L_METAL);
            mb.limb(V3::new(0.0, 0.0, -0.6), V3::new(0.0, 0.0, -0.68), 0.09, 0.09, 10, col(0.25, 0.26, 0.24), L_METAL);
            mb.box_(V3::new(0.0, -0.11, -0.05), V3::new(0.032, 0.09, 0.05), col(0.22, 0.22, 0.22), L_METAL);
            mb.box_(V3::new(0.0, -0.10, 0.24), V3::new(0.03, 0.075, 0.05), col(0.22, 0.22, 0.22), L_METAL);
            mb.sphere(V3::new(0.0, 0.13, 0.05), V3::new(0.035, 0.05, 0.07), 3, 6, col(0.2, 0.2, 0.2), L_METAL);
        }
        "bow" => {
            // vertical-ish curved bow in the XY plane, string along Z-ish; simple arc of limbs
            let woodc = col(0.52, 0.36, 0.20);
            let mut prev = V3::new(0.0, -0.55, 0.06);
            for i in 1..=10 {
                let t = i as f32 / 10.0;
                let ang = (t - 0.5) * 2.2;
                let p = V3::new(0.0, ang.sin() * -0.58, 0.06 + (1.0 - ang.cos()) * 0.22);
                mb.limb(prev, p, 0.022, 0.022, 6, woodc, L_WOOD);
                prev = p;
            }
            mb.limb(V3::new(0.0, -0.58, 0.065), V3::new(0.0, 0.58, 0.065), 0.006, 0.006, 4, col(0.9, 0.9, 0.86), L_METAL);
        }
        "crossbow" => {
            let woodc = col(0.45, 0.32, 0.2);
            mb.box_(V3::new(0.0, 0.0, 0.0), V3::new(0.035, 0.035, 0.42), woodc, L_WOOD);
            mb.box_(V3::new(0.0, 0.0, 0.36), V3::new(0.34, 0.025, 0.03), col(0.32, 0.34, 0.36), L_METAL);
            mb.box_(V3::new(0.0, 0.03, 0.36), V3::new(0.005, 0.005, 0.42), col(0.8, 0.8, 0.76), L_METAL);
            mb.box_(V3::new(0.0, -0.08, -0.1), V3::new(0.03, 0.08, 0.05), woodc, L_WOOD);
        }
        "rock" => {
            mb.sphere(V3::new(0.0, 0.02, 0.0), V3::new(0.09, 0.085, 0.11), 4, 6, col(0.58, 0.58, 0.6), L_ROCK);
        }
        "ball" => {
            mb.sphere(V3::ZERO, V3::splat(0.07), 4, 7, col(0.36, 0.38, 0.32), L_METAL);
            mb.box_(V3::new(0.0, 0.07, 0.0), V3::new(0.025, 0.02, 0.025), col(0.3, 0.3, 0.3), L_METAL);
        }
        _ => {
            // generic tool / melee weapon: stick + head
            mb.limb(V3::new(0.0, -0.32, 0.0), V3::new(0.0, 0.28, 0.0), 0.022, 0.026, 6, col(0.5, 0.36, 0.22), L_WOOD);
            if kind == "spear" {
                mb.box_(V3::new(0.0, 0.36, 0.0), V3::new(0.03, 0.10, 0.012), col(0.6, 0.6, 0.64), L_METAL);
            } else if kind == "blade" {
                mb.box_(V3::new(0.0, 0.38, 0.0), V3::new(0.045, 0.22, 0.012), col(0.35, 0.37, 0.4), L_METAL);
            } else {
                mb.box_rot_y(V3::new(0.0, 0.28, 0.02), V3::new(0.09, 0.05, 0.03), 0.0, col(0.5, 0.52, 0.55), L_METAL);
            }
        }
    }
}

impl ModelLib {
    pub fn new(all: &mut Vec<GpuMesh>) -> ModelLib {
        let mut lib = ModelLib { ids: HashMap::new() };
        let mut reg = |name: &str, mb: &MeshBuilder, all: &mut Vec<GpuMesh>| {
            let id = mb.upload(all);
            let _ = id;
        };
        let _ = &mut reg;
        let mut defs: Vec<(&str, Box<dyn Fn(&mut MeshBuilder)>)> = Vec::new();
        defs.push(("tree_pine", Box::new(|m: &mut MeshBuilder| add_tree_pine(m, 1.0))));
        defs.push(("tree_pine_s", Box::new(|m: &mut MeshBuilder| add_tree_pine(m, 0.72))));
        defs.push(("tree_pine_l", Box::new(|m: &mut MeshBuilder| add_tree_pine(m, 1.35))));
        defs.push(("tree_oak", Box::new(|m: &mut MeshBuilder| add_tree_oak(m, 1.0))));
        defs.push(("tree_oak_s", Box::new(|m: &mut MeshBuilder| add_tree_oak(m, 0.75))));
        defs.push(("tree_oak_l", Box::new(|m: &mut MeshBuilder| add_tree_oak(m, 1.3))));
        defs.push(("tree_dead", Box::new(|m: &mut MeshBuilder| add_dead_tree(m, 1.0))));
        defs.push(("tree_dead_s", Box::new(|m: &mut MeshBuilder| add_dead_tree(m, 0.7))));
        defs.push(("fern", Box::new(add_fern)));
        defs.push(("tuft", Box::new(add_tuft)));
        defs.push(("log", Box::new(add_log)));
        defs.push(("mushroom", Box::new(add_mushroom)));
        defs.push(("blobshadow", Box::new(add_blobshadow)));
        defs.push(("rock", Box::new(add_rock)));
        defs.push(("hemp", Box::new(add_hemp)));
        defs.push(("berry_bush", Box::new(add_berry_bush)));
        defs.push(("barrel", Box::new(add_barrel)));
        defs.push(("crate", Box::new(add_crate)));
        defs.push(("sleepingbag", Box::new(add_hemp_bag)));
        defs.push(("humanoid", Box::new(add_humanoid)));
        defs.push(("boar", Box::new(add_boar)));
        defs.push(("wolf", Box::new(add_wolf)));
        defs.push(("bear", Box::new(add_bear)));
        defs.push(("stag", Box::new(add_stag)));
        defs.push(("chicken", Box::new(add_chicken)));
        for k in ["ak", "rifle", "shotgun", "pistol", "tube", "bow", "crossbow", "rock", "ball", "tool", "spear", "blade"] {
            defs.push((Box::leak(format!("gun_{k}").into_boxed_str()), Box::new(move |m: &mut MeshBuilder| add_gun(m, k))));
        }
        for (name, f) in defs {
            let mut mb = MeshBuilder::new();
            f(&mut mb);
            let id = mb.upload(all);
            lib.ids.insert(name.to_string(), id);
        }
        lib
    }
    pub fn get(&self, name: &str) -> Option<usize> {
        self.ids.get(name).copied()
    }
}

// ---------------------------------------------------------- bitmaps for textures
pub fn make_textures() -> Vec<(String, Vec<u8>, u32)> {
    // returns (name, RGBA bytes, size). Layers: 0 bark, 1 leaf, 2 rock, 3 metal, 4 wood, 5 stone, 6 skin, 7 cloth, 8 animal, 9 ground
    let sz = 128usize;
    let mut out = Vec::new();
    let mut hash = |x: u32, y: u32, s: u32| -> f32 {
        let mut n = x.wrapping_mul(374761393).wrapping_add(y.wrapping_mul(668265263)).wrapping_add(s.wrapping_mul(982451653));
        n = (n ^ (n >> 13)).wrapping_mul(1274126177);
        ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65535.0
    };
    let mut vnoise = |x: f32, y: f32, s: u32| -> f32 {
        let ix = x.floor();
        let iy = y.floor();
        let fx = x - ix;
        let fy = y - iy;
        let ix = ix as i32;
        let iy = iy as i32;
        let h = |a: i32, b: i32| hash((a & 255) as u32, (b & 255) as u32, s);
        let a = h(ix, iy);
        let b = h(ix + 1, iy);
        let c = h(ix, iy + 1);
        let d = h(ix + 1, iy + 1);
        let u = fx * fx * (3.0 - 2.0 * fx);
        let v = fy * fy * (3.0 - 2.0 * fy);
        a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
    };
    // textures are neutral (multiplied by vertex colour)
    for (name, seed, kind) in [("bark", 1u32, 0), ("leaf", 2, 1), ("rock", 3, 2), ("metal", 4, 3), ("wood", 5, 4), ("stone", 6, 5), ("skin", 7, 6), ("cloth", 8, 7), ("animal", 9, 8), ("ground", 10, 9), ("tuft", 11, 10), ("fern", 12, 11), ("blobshadow", 13, 12)] {
        let mut d = vec![0u8; sz * sz * 4];
        for y in 0..sz {
            for x in 0..sz {
                let fx = x as f32 / sz as f32;
                let fy = y as f32 / sz as f32;
                let mut v = 1.0f32;
                let mut a = if kind == 10 || kind == 11 { 0.0f32 } else { 1.0f32 };
                let mut l = 1.0f32;
                match kind {
                    0 => {
                        // bark: vertical streaks
                        let n = vnoise(fx * 16.0, fy * 3.0, seed) * 0.5 + vnoise(fx * 34.0, fy * 9.0, seed + 3) * 0.5;
                        v = 0.75 + n * 0.45;
                    }
                    1 => {
                        // leaf: dappled
                        let n = vnoise(fx * 9.0, fy * 9.0, seed) * 0.6 + vnoise(fx * 22.0, fy * 22.0, seed + 1) * 0.4;
                        v = 0.72 + n * 0.55;
                        if n > 0.62 { v *= 0.86; }
                    }
                    2 => {
                        // rock: cracks
                        let n = vnoise(fx * 6.0, fy * 6.0, seed) * 0.7 + vnoise(fx * 18.0, fy * 18.0, seed + 2) * 0.3;
                        v = 0.78 + n * 0.4;
                        if n < 0.36 { v *= 0.8; }
                    }
                    3 => {
                        // metal: brushed + rivets
                        let n = vnoise(fx * 30.0, fy * 4.0, seed);
                        v = 0.86 + n * 0.22;
                        let rx = (fx * 2.0).fract();
                        let ry = (fy * 2.0).fract();
                        let dd = ((rx - 0.5).powi(2) + (ry - 0.5).powi(2)).sqrt();
                        if dd < 0.07 { v *= 0.72; } else if dd < 0.1 { v *= 1.12; }
                    }
                    4 => {
                        // planks
                        let plank = (fy * 4.0).floor();
                        let edge = (fy * 4.0).fract();
                        let grain = vnoise(fx * 4.0 + plank * 3.1, fy * 26.0, seed);
                        v = 0.80 + grain * 0.30;
                        if edge < 0.06 { v *= 0.62; }
                        let joint = ((fx + plank * 0.37) * 1.0).fract();
                        if joint < 0.02 { v *= 0.75; }
                    }
                    5 => {
                        // stone bricks
                        let row = (fy * 4.0).floor();
                        let by = (fy * 4.0).fract();
                        let bx = ((fx + row * 0.5) * 3.0).fract();
                        let n = vnoise(fx * 20.0, fy * 20.0, seed) * 0.8 + 0.2 * hash(x as u32, y as u32, seed);
                        v = 0.82 + n * 0.28;
                        if by < 0.07 || bx < 0.035 { v *= 0.66; }
                    }
                    6 => {
                        let n = vnoise(fx * 10.0, fy * 10.0, seed);
                        v = 0.9 + n * 0.16;
                    }
                    7 => {
                        // cloth weave
                        let wx = ((x / 2) % 2) as f32;
                        let wy = ((y / 2) % 2) as f32;
                        let n = 0.5 + (vnoise(fx * 18.0, fy * 18.0, seed) - 0.5) * 0.5;
                        v = 0.82 + (wx * 0.5 + wy * 0.5) * 0.12 + n * 0.2;
                    }
                    8 => {
                        // animal fur: short streaks
                        let n = vnoise(fx * 26.0, fy * 7.0, seed) * 0.5 + vnoise(fx * 12.0, fy * 12.0, seed + 4) * 0.5;
                        v = 0.78 + n * 0.4;
                    }
                    9 => {
                        // ground: soft patchy grass / dirt breakup (near neutral so vertex colour dominates)
                        let n = vnoise(fx * 16.0, fy * 16.0, seed) * 0.45 + vnoise(fx * 44.0, fy * 44.0, seed + 5) * 0.35 + vnoise(fx * 5.0, fy * 5.0, seed + 9) * 0.2;
                        v = 0.78 + n * 0.44;
                    }
                    10 => {
                        // grass tuft alpha card
                        let blades = 9;
                        for b in 0..blades {
                            let bx = (b as f32 + 0.5) / blades as f32;
                            let tilt = ((b as f32 * 3.1).sin() * 0.5 + 0.5) * 0.09;
                            let w = 0.022;
                            let top = 0.55 + (b as f32 * 1.9).sin() * 0.28;
                            if fx > bx + tilt * (1.0 - fy) - w && fx < bx + tilt * (1.0 - fy) + w && fy > 0.02 && fy < top {
                                a = 1.0;
                            }
                        }
                        let n = vnoise(fx * 20.0, fy * 6.0, seed);
                        v = 0.62 + n * 0.5;
                        if a < 0.5 {
                            // outside blades
                            let o = (y * sz + x) * 4;
                            // handled by alpha later
                        }
                        let o = (y * sz + x) * 4;
                        let _ = o;
                        let _ = a;
                    }
                    11 => {
                        // fern frond card
                        let stem = (fx - 0.5).abs() < 0.008 && fy > 0.05 && fy < 0.95;
                        if stem { a = 1.0; }
                        for b in 0..7 {
                            let leaf_y = 0.18 + b as f32 * 0.11;
                            let width = (1.0 - b as f32 / 7.0) * 0.34;
                            if fy > leaf_y - 0.045 && fy < leaf_y + 0.045 {
                                let d = (fx - 0.5).abs();
                                if d < width && d > 0.006 { a = 1.0; }
                            }
                        }
                        let n = vnoise(fx * 26.0, fy * 10.0, seed);
                        v = 0.55 + n * 0.45;
                        let _ = a;
                    }
                    _ => {
                        // soft radial blob shadow
                        let dx = fx - 0.5;
                        let dy = fy - 0.5;
                        let d = (dx * dx + dy * dy).sqrt() * 2.0;
                        let a = (1.0 - d).clamp(0.0, 1.0);
                        v = 0.0;
                        l = a;
                    }
                }
                let vv = v.clamp(0.0, 1.5);
                let c = (vv * 200.0).clamp(0.0, 255.0) as u8;
                let o = (y * sz + x) * 4;
                // tint blades green
                if kind == 10 || kind == 11 {
                    d[o] = (c as f32 * 0.66) as u8;
                    d[o + 1] = c;
                    d[o + 2] = (c as f32 * 0.5) as u8;
                    d[o + 3] = if kind == 10 { if a > 0.5 { 255 } else { 0 } } else { if a > 0.5 { 255 } else { 0 } };
                } else if kind == 12 {
                    d[o] = 0;
                    d[o + 1] = 0;
                    d[o + 2] = 0;
                    d[o + 3] = if l > 0.02 { (l * 235.0) as u8 } else { 0 };
                } else {
                    d[o] = c;
                    d[o + 1] = c;
                    d[o + 2] = c;
                    d[o + 3] = 255;
                }
            }
        }
        if kind == 10 || kind == 12 {
            if let Ok(dir) = std::env::var("OLDGAME_TEXDBG") {
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::fs::write(std::path::Path::new(&dir).join(format!("{}.rgba", name)), &d);
            }
        }
        out.push((name.to_string(), d, sz as u32));
    }
    out
}
