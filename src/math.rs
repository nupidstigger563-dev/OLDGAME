//! Small vector / matrix library (column-major 4x4 matrices, right-handed, Y up).

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl V3 {
    pub const ZERO: V3 = V3 { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: V3 = V3 { x: 1.0, y: 1.0, z: 1.0 };
    pub const UP: V3 = V3 { x: 0.0, y: 1.0, z: 0.0 };
    pub fn new(x: f32, y: f32, z: f32) -> V3 {
        V3 { x, y, z }
    }
    pub fn splat(v: f32) -> V3 {
        V3 { x: v, y: v, z: v }
    }
    pub fn add(self, o: V3) -> V3 {
        V3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn sub(self, o: V3) -> V3 {
        V3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn mul(self, s: f32) -> V3 {
        V3::new(self.x * s, self.y * s, self.z * s)
    }
    pub fn mulv(self, o: V3) -> V3 {
        V3::new(self.x * o.x, self.y * o.y, self.z * o.z)
    }
    pub fn neg(self) -> V3 {
        V3::new(-self.x, -self.y, -self.z)
    }
    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V3) -> V3 {
        V3::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn norm(self) -> V3 {
        let l = self.len();
        if l > 1e-8 {
            self.mul(1.0 / l)
        } else {
            V3::ZERO
        }
    }
    pub fn dist(self, o: V3) -> f32 {
        self.sub(o).len()
    }
    pub fn dist2(self, o: V3) -> f32 {
        let d = self.sub(o);
        d.dot(d)
    }
    pub fn lerp(self, o: V3, t: f32) -> V3 {
        self.add(o.sub(self).mul(t))
    }
    pub fn to_arr(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
    pub fn from_arr(a: [f32; 3]) -> V3 {
        V3::new(a[0], a[1], a[2])
    }
}

/// Column-major 4x4 matrix. m[col*4 + row].
#[derive(Clone, Copy, Debug)]
pub struct M4 {
    pub m: [f32; 16],
}

impl M4 {
    pub fn identity() -> M4 {
        let mut m = [0.0f32; 16];
        m[0] = 1.0;
        m[5] = 1.0;
        m[10] = 1.0;
        m[15] = 1.0;
        M4 { m }
    }
    pub fn mul(&self, o: &M4) -> M4 {
        let mut r = [0.0f32; 16];
        for c in 0..4 {
            for row in 0..4 {
                let mut s = 0.0;
                for k in 0..4 {
                    s += self.m[k * 4 + row] * o.m[c * 4 + k];
                }
                r[c * 4 + row] = s;
            }
        }
        M4 { m: r }
    }
    pub fn transform_point(&self, p: V3) -> V3 {
        let m = &self.m;
        let x = m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12];
        let y = m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13];
        let z = m[2] * p.x + m[6] * p.y + m[10] * p.z + m[14];
        let w = m[3] * p.x + m[7] * p.y + m[11] * p.z + m[15];
        if w.abs() > 1e-7 {
            V3::new(x / w, y / w, z / w)
        } else {
            V3::new(x, y, z)
        }
    }
    pub fn transform_dir(&self, p: V3) -> V3 {
        let m = &self.m;
        V3::new(
            m[0] * p.x + m[4] * p.y + m[8] * p.z,
            m[1] * p.x + m[5] * p.y + m[9] * p.z,
            m[2] * p.x + m[6] * p.y + m[10] * p.z,
        )
    }
    pub fn perspective(fov_y_rad: f32, aspect: f32, near: f32, far: f32) -> M4 {
        let f = 1.0 / (fov_y_rad * 0.5).tan();
        let mut m = [0.0f32; 16];
        m[0] = f / aspect;
        m[5] = f;
        m[10] = (far + near) / (near - far);
        m[11] = -1.0;
        m[14] = 2.0 * far * near / (near - far);
        M4 { m }
    }
    pub fn ortho(l: f32, r: f32, b: f32, t: f32, n: f32, f: f32) -> M4 {
        let mut m = [0.0f32; 16];
        m[0] = 2.0 / (r - l);
        m[5] = 2.0 / (t - b);
        m[10] = -2.0 / (f - n);
        m[12] = -(r + l) / (r - l);
        m[13] = -(t + b) / (t - b);
        m[14] = -(f + n) / (f - n);
        m[15] = 1.0;
        M4 { m }
    }
    pub fn look_at(eye: V3, target: V3, up: V3) -> M4 {
        let f = target.sub(eye).norm();
        let s = f.cross(up).norm();
        let u = s.cross(f);
        let mut m = [0.0f32; 16];
        m[0] = s.x;
        m[4] = s.y;
        m[8] = s.z;
        m[1] = u.x;
        m[5] = u.y;
        m[9] = u.z;
        m[2] = -f.x;
        m[6] = -f.y;
        m[10] = -f.z;
        m[12] = -s.dot(eye);
        m[13] = -u.dot(eye);
        m[14] = f.dot(eye);
        m[15] = 1.0;
        M4 { m }
    }
    pub fn translate(x: f32, y: f32, z: f32) -> M4 {
        let mut r = M4::identity();
        r.m[12] = x;
        r.m[13] = y;
        r.m[14] = z;
        r
    }
    pub fn scale(x: f32, y: f32, z: f32) -> M4 {
        let mut r = M4::identity();
        r.m[0] = x;
        r.m[5] = y;
        r.m[10] = z;
        r
    }
    pub fn rot_x(a: f32) -> M4 {
        let (s, c) = a.sin_cos();
        let mut r = M4::identity();
        r.m[5] = c;
        r.m[6] = s;
        r.m[9] = -s;
        r.m[10] = c;
        r
    }
    pub fn rot_y(a: f32) -> M4 {
        let (s, c) = a.sin_cos();
        let mut r = M4::identity();
        r.m[0] = c;
        r.m[2] = -s;
        r.m[8] = s;
        r.m[10] = c;
        r
    }
    pub fn rot_z(a: f32) -> M4 {
        let (s, c) = a.sin_cos();
        let mut r = M4::identity();
        r.m[0] = c;
        r.m[1] = s;
        r.m[4] = -s;
        r.m[5] = c;
        r
    }
    pub fn trs(pos: V3, yaw: f32, pitch: f32, roll: f32, scl: V3) -> M4 {
        M4::translate(pos.x, pos.y, pos.z)
            .mul(&M4::rot_y(yaw))
            .mul(&M4::rot_x(pitch))
            .mul(&M4::rot_z(roll))
            .mul(&M4::scale(scl.x, scl.y, scl.z))
    }
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn clamp(v: f32, lo: f32, hi: f32) -> f32 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}
pub fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = clamp((x - e0) / (e1 - e0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn wrap_angle(a: f32) -> f32 {
    let mut a = a;
    while a > std::f32::consts::PI {
        a -= std::f32::consts::TAU;
    }
    while a < -std::f32::consts::PI {
        a += std::f32::consts::TAU;
    }
    a
}
