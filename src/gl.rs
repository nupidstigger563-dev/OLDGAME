//! OpenGL 3.3 renderer: world shader, 2D UI shader, texture array for icons + procedural ground textures,
//! bitmap font, mesh builder and a small model library.

#![allow(non_snake_case, non_upper_case_globals, unused_unsafe)]

use crate::math::*;
use crate::platform::*;
use std::collections::HashMap;
use std::ffi::c_void;

pub const VSTRIDE: usize = 13; // floats per vertex: pos3 normal3 color4 uv2 layer1
pub const VBYTES: i32 = (VSTRIDE * 4) as i32;

// ------------------------------------------------------------ GL wrappers
pub fn gen_buffers() -> u32 {
    let mut b = 0u32;
    unsafe { GL_GEN_BUFFERS.unwrap()(1, &mut b) };
    b
}
pub fn bind_buffer(target: u32, b: u32) {
    unsafe { GL_BIND_BUFFER.unwrap()(target, b) }
}
pub fn buffer_f32(target: u32, data: &[f32], usage: u32) {
    unsafe { GL_BUFFER_DATA.unwrap()(target, (data.len() * 4) as isize, data.as_ptr() as *const c_void, usage) }
}
pub fn buffer_reserve_u32(target: u32, bytes: usize, usage: u32) {
    unsafe { GL_BUFFER_DATA.unwrap()(target, bytes as isize, std::ptr::null(), usage) }
}
pub fn buffer_sub_f32(target: u32, offset_bytes: usize, data: &[f32]) {
    unsafe { GL_BUFFER_SUB_DATA.unwrap()(target, offset_bytes as isize, (data.len() * 4) as isize, data.as_ptr() as *const c_void) }
}
pub fn delete_buffer(b: u32) {
    unsafe { GL_DELETE_BUFFERS.unwrap()(1, &b) }
}
pub fn gen_vertex_array() -> u32 {
    let mut a = 0u32;
    unsafe { GL_GEN_VERTEX_ARRAYS.unwrap()(1, &mut a) };
    a
}
pub fn bind_vertex_array(a: u32) {
    unsafe { GL_BIND_VERTEX_ARRAY.unwrap()(a) }
}
pub fn attrib(ptr: *const c_void, size: i32, offset: usize) {
    unsafe {
        GL_ENABLE_VERTEX_ATTRIB_ARRAY.unwrap()(ptr as u32);
        GL_VERTEX_ATTRIB_POINTER.unwrap()(ptr as u32, size, GL_FLOAT, 0, VBYTES, offset as *const c_void);
    }
}

pub fn void_addr(p: *const c_void) -> usize {
    p as usize
}
fn make_program(vs: &str, fs: &str, attribs: &[(u32, &str)]) -> Result<u32, String> {
    unsafe {
        let compile = |ty: u32, src: &str| -> Result<u32, String> {
            let s = GL_CREATE_SHADER.unwrap()(ty);
            let c = std::ffi::CString::new(src).unwrap();
            let p = c.as_ptr();
            GL_SHADER_SOURCE.unwrap()(s, 1, &p, std::ptr::null());
            GL_COMPILE_SHADER.unwrap()(s);
            let mut ok = 0i32;
            GL_GET_SHADERIV.unwrap()(s, GL_COMPILE_STATUS, &mut ok);
            if ok == 0 {
                let mut buf = [0i8; 2048];
                let mut n = 0i32;
                GL_GET_SHADER_INFO_LOG.unwrap()(s, 2048, &mut n, buf.as_mut_ptr());
                let msg = std::ffi::CStr::from_ptr(buf.as_ptr()).to_string_lossy().to_string();
                return Err(format!("shader compile error: {msg}"));
            }
            Ok(s)
        };
        let v = compile(GL_VERTEX_SHADER, vs)?;
        let f = compile(GL_FRAGMENT_SHADER, fs)?;
        let p = GL_CREATE_PROGRAM.unwrap()();
        GL_ATTACH_SHADER.unwrap()(p, v);
        GL_ATTACH_SHADER.unwrap()(p, f);
        for (loc, name) in attribs {
            let c = std::ffi::CString::new(*name).unwrap();
            GL_BIND_ATTRIB_LOCATION.unwrap()(p, *loc, c.as_ptr());
        }
        GL_LINK_PROGRAM.unwrap()(p);
        let mut ok = 0i32;
        GL_GET_PROGRAMIV.unwrap()(p, GL_LINK_STATUS, &mut ok);
        if ok == 0 {
            let mut buf = [0i8; 2048];
            let mut n = 0i32;
            GL_GET_PROGRAM_INFO_LOG.unwrap()(p, 2048, &mut n, buf.as_mut_ptr());
            let msg = std::ffi::CStr::from_ptr(buf.as_ptr()).to_string_lossy().to_string();
            return Err(format!("program link error: {msg}"));
        }
        Ok(p)
    }
}
fn uloc(prog: u32, name: &str) -> i32 {
    let c = std::ffi::CString::new(name).unwrap();
    unsafe { GL_GET_UNIFORM_LOCATION.unwrap()(prog, c.as_ptr()) }
}

// ------------------------------------------------------------ shaders
const WORLD_VS: &str = r#"#version 330 core
layout(location=0) in vec3 aPos;
layout(location=1) in vec3 aNormal;
layout(location=2) in vec4 aColor;
layout(location=3) in vec2 aUV;
layout(location=4) in float aLayer;
uniform mat4 uMVP;
uniform mat4 uModel;
out vec3 vWorld;
out vec3 vNormal;
out vec4 vColor;
out vec2 vUV;
out float vLayer;
void main(){
    vec4 wp = uModel * vec4(aPos,1.0);
    vWorld = wp.xyz;
    vNormal = mat3(uModel) * aNormal;
    vColor = aColor;
    vUV = aUV;
    vLayer = aLayer;
    gl_Position = uMVP * uModel * vec4(aPos,1.0);
}
"#;

const WORLD_FS: &str = r#"#version 330 core
in vec3 vWorld;
in vec3 vNormal;
in vec4 vColor;
in vec2 vUV;
in float vLayer;
uniform sampler2DArray uTex;
uniform vec3 uSunDir;
uniform vec3 uSunCol;
uniform vec3 uAmbient;
uniform vec3 uFogCol;
uniform float uFogDensity;
uniform vec3 uCamPos;
uniform vec4 uTint;
uniform vec3 uLightPos;
uniform vec3 uLightCol;
uniform float uTime;
uniform float uWater;
uniform float uFogOn;
uniform int uLayerOffset;
uniform float uUnlit;
uniform float uDebugLayer;
out vec4 frag;
void main(){
    if (uUnlit > 5.5) { frag = texture(uTex, vec3(vUV, 695.0)); return; }
    if (uUnlit > 3.5) { int l = int(vLayer + 0.5) + uLayerOffset; frag = vec4(float(l - 685) / 20.0, 0.0, 0.0, 1.0); return; }
    if (uUnlit > 2.5) { vec4 t = texture(uTex, vec3(vUV, uDebugLayer)); frag = vec4(t.rgb, 1.0); return; }
    if (uUnlit > 1.5) { frag = vec4(0.0, 1.0, 0.0, 1.0); return; }
    if (uUnlit > 0.5) { frag = vec4(1.0, 0.0, 1.0, 1.0); return; }
    vec4 base = vColor * uTint;
    vec3 n = normalize(vNormal);
    vec2 uv = vUV;
    if (uWater > 0.5) {
        float w1 = sin(vWorld.x*0.55 + uTime*1.4) * 0.5 + sin(vWorld.z*0.43 - uTime*1.1) * 0.5;
        float w2 = cos(vWorld.x*0.71 - uTime*0.9) * 0.5 + cos(vWorld.z*0.61 + uTime*1.7) * 0.5;
        n = normalize(vec3(w1*0.12, 1.0, w2*0.12));
        uv = vWorld.xz * 0.5 + vec2(uTime*0.02, uTime*0.013);
    }
    int layer = int(vLayer + 0.5) + uLayerOffset;
    vec4 tex = texture(uTex, vec3(uv, float(layer)));
    base *= tex;
    if (base.a < 0.05) discard;
    float ndl = max(dot(n, uSunDir), 0.0);
    // soft wrap around for a more forgiving outdoor look
    float wrap = max((dot(n, uSunDir) + 0.25) / 1.25, 0.0);
    vec3 light = uAmbient + uSunCol * mix(ndl, wrap, 0.45);
    vec3 toL = uLightPos - vWorld;
    float d = length(toL);
    float att = clamp(1.0 - d / 16.0, 0.0, 1.0);
    att = att*att;
    light += uLightCol * att * max(dot(n, normalize(toL)), 0.15);
    vec3 col = base.rgb * light;
    if (uWater > 0.5) {
        vec3 v = normalize(uCamPos - vWorld);
        vec3 h = normalize(uSunDir + v);
        float spec = pow(max(dot(n, h), 0.0), 80.0);
        float fres = pow(1.0 - max(dot(n, v), 0.0), 3.0);
        col = mix(col, uFogCol * 1.1 + vec3(0.02,0.06,0.08), 0.15 + fres*0.45);
        col += uSunCol * spec * 0.6;
    }
    if (uFogOn > 0.5) {
        float dist = length(uCamPos - vWorld);
        float f = 1.0 - exp(-pow(dist * uFogDensity, 2.0));
        col = mix(col, uFogCol, clamp(f, 0.0, 0.94));
    }
    // gentle filmic response so highlights roll off instead of clipping
    col = col * 1.12;
    col = col / (col + 0.72) * 1.42;
    frag = vec4(col, base.a);
}
"#;

const SKY_VS: &str = r#"#version 330 core
out vec2 vUV;
void main(){
    vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    vUV = p;
    gl_Position = vec4(p * 2.0 - 1.0, 0.9999, 1.0);
}
"#;
const SKY_FS: &str = r#"#version 330 core
in vec2 vUV;
uniform vec3 uZenith;
uniform vec3 uHorizon;
uniform vec3 uSunDir;
uniform vec3 uSunCol;
uniform float uNight;
uniform float uTime;
uniform mat4 uInvVP;
uniform vec3 uCamPos;
out vec4 frag;
float hash(vec2 p){ return fract(sin(dot(p, vec2(127.1,311.7))) * 43758.5453); }
float vnoise(vec2 p){
    vec2 i = floor(p); vec2 f = fract(p);
    f = f*f*(3.0-2.0*f);
    float a = hash(i), b = hash(i+vec2(1,0)), c = hash(i+vec2(0,1)), d = hash(i+vec2(1,1));
    return mix(mix(a,b,f.x), mix(c,d,f.x), f.y);
}
void main(){
    vec4 wp = uInvVP * vec4(vUV * 2.0 - 1.0, 1.0, 1.0);
    vec3 dir = normalize(wp.xyz / wp.w - uCamPos);
    float t = clamp(dir.y, 0.0, 1.0);
    vec3 col = mix(uHorizon, uZenith, pow(t, 0.55));
    float sd = max(dot(dir, uSunDir), 0.0);
    col += uSunCol * pow(sd, 350.0) * 4.0;
    col += uSunCol * pow(sd, 8.0) * 0.35;
    if (uNight < 0.7 && dir.y > 0.02) {
        vec2 cp = dir.xz / (dir.y + 0.18) * 1.6 + vec2(uTime * 0.008, uTime * 0.003);
        float cl = vnoise(cp * 1.2) * 0.6 + vnoise(cp * 2.9 + 7.0) * 0.4;
        float cov = smoothstep(0.52, 0.82, cl) * smoothstep(0.02, 0.2, dir.y) * (1.0 - uNight * 1.4);
        vec3 cloudCol = mix(vec3(0.55,0.58,0.62), vec3(1.0,0.97,0.92), pow(max(dot(dir, uSunDir),0.0), 3.0)) * (0.8 + 0.4 * uNight * 0.0);
        col = mix(col, cloudCol, clamp(cov, 0.0, 0.85));
    }
    if (uNight > 0.05) {
        vec2 g = floor(dir.xz / (abs(dir.y) + 0.35) * 55.0);
        float st = step(0.9965, hash(g));
        float tw = 0.6 + 0.4 * sin(uTime * 2.0 + hash(g + 7.0) * 30.0);
        col += vec3(st * tw) * uNight * smoothstep(0.02, 0.25, dir.y);
        // moon
        vec3 moonDir = normalize(vec3(-0.35, 0.62, -0.7));
        float md = max(dot(dir, moonDir), 0.0);
        col += vec3(0.75, 0.82, 0.95) * smoothstep(0.9992, 0.9996, md) * uNight;
        col += vec3(0.25, 0.32, 0.45) * pow(md, 60.0) * 0.4 * uNight;
    }
    frag = vec4(col, 1.0);
}
"#;

const UI_VS: &str = r#"#version 330 core
layout(location=0) in vec3 aPos;
layout(location=1) in vec3 aNormal;
layout(location=2) in vec4 aColor;
layout(location=3) in vec2 aUV;
layout(location=4) in float aLayer;
uniform mat4 uOrtho;
out vec4 vColor;
out vec2 vUV;
out float vLayer;
void main(){
    vColor = aColor;
    vUV = aUV;
    vLayer = aLayer;
    gl_Position = uOrtho * vec4(aPos.xy, 0.0, 1.0);
}
"#;
const UI_FS: &str = r#"#version 330 core
in vec4 vColor;
in vec2 vUV;
in float vLayer;
uniform sampler2DArray uTex;
uniform sampler2D uFont;
out vec4 frag;
void main(){
    vec4 c = vColor;
    if (vLayer > -0.5) {
        c *= texture(uTex, vec3(vUV, vLayer));
    } else if (vLayer > -1.5) {
        c.a *= texture(uFont, vUV).r;
    }
    if (c.a < 0.004) discard;
    frag = c;
}
"#;

// ------------------------------------------------------------ renderer
pub struct Uniforms {
    pub mvp: i32,
    pub model: i32,
    pub tex: i32,
    pub sun_dir: i32,
    pub sun_col: i32,
    pub ambient: i32,
    pub fog_col: i32,
    pub fog_density: i32,
    pub cam_pos: i32,
    pub tint: i32,
    pub light_pos: i32,
    pub light_col: i32,
    pub time: i32,
    pub water: i32,
    pub fog_on: i32,
    pub layer_offset: i32,
    pub unlit: i32,
    pub debug_layer: i32,
}

pub struct Renderer {
    pub world_prog: u32,
    pub sky_prog: u32,
    pub ui_prog: u32,
    pub wu: Uniforms,
    pub array_tex: u32,
    pub font_tex: u32,
    pub layers: u32,
    pub empty_vao: u32,
    pub cube: u32,
    pub cube_vao: u32,
    pub ui_vao: u32,
    pub ui_vbo: u32,
    pub ui_verts: Vec<f32>,
    pub ui_ortho: M4,
    pub width: f32,
    pub height: f32,
    pub icons_raw: Vec<u8>,
    pub models: HashMap<String, usize>,
    pub tex_layers: HashMap<String, u32>,
    pub icon_base: u32,
    pub icon_layers: u32,
    pub clip_stack: Vec<(f32, f32, f32, f32)>,
    pub line_vao: u32,
}

pub struct GpuMesh {
    pub vao: u32,
    pub vbo: u32,
    pub ibo: u32,
    pub indices: i32,
    pub vertices: i32,
}

impl Renderer {
    pub fn new(icon_px: &[u8], icon_size: u32, icon_layers: u32) -> Result<(Renderer, Vec<GpuMesh>), String> {
        unsafe {
            let world_prog = make_program(WORLD_VS, WORLD_FS, &[(0, "aPos"), (1, "aNormal"), (2, "aColor"), (3, "aUV"), (4, "aLayer")])?;
            let sky_prog = make_program(SKY_VS, SKY_FS, &[])?;
            let ui_prog = make_program(UI_VS, UI_FS, &[(0, "aPos"), (1, "aNormal"), (2, "aColor"), (3, "aUV"), (4, "aLayer")])?;
            let wu = Uniforms {
                mvp: uloc(world_prog, "uMVP"),
                model: uloc(world_prog, "uModel"),
                tex: uloc(world_prog, "uTex"),
                sun_dir: uloc(world_prog, "uSunDir"),
                sun_col: uloc(world_prog, "uSunCol"),
                ambient: uloc(world_prog, "uAmbient"),
                fog_col: uloc(world_prog, "uFogCol"),
                fog_density: uloc(world_prog, "uFogDensity"),
                cam_pos: uloc(world_prog, "uCamPos"),
                tint: uloc(world_prog, "uTint"),
                light_pos: uloc(world_prog, "uLightPos"),
                light_col: uloc(world_prog, "uLightCol"),
                time: uloc(world_prog, "uTime"),
                water: uloc(world_prog, "uWater"),
                fog_on: uloc(world_prog, "uFogOn"),
                layer_offset: uloc(world_prog, "uLayerOffset"),
                unlit: uloc(world_prog, "uUnlit"),
                debug_layer: uloc(world_prog, "uDebugLayer"),
            };
            // icon array texture
            let mut atex = 0u32;
            GL_GEN_TEXTURES.unwrap()(1, &mut atex);
            GL_ACTIVE_TEXTURE.unwrap()(GL_TEXTURE0);
            GL_BIND_TEXTURE.unwrap()(GL_TEXTURE_2D_ARRAY, atex);
            GL_PIXEL_STOREI.unwrap()(GL_UNPACK_ALIGNMENT, 1);
            let isz = icon_size.max(1) as i32;
            // pad the icon blob up to a full number of layers so the upload never reads past the end
            let layer_bytes = (icon_size * icon_size * 4) as usize;
            let mut padded: Vec<u8> = icon_px.to_vec();
            let need = layer_bytes * icon_layers as usize;
            if padded.len() < need {
                padded.resize(need, 0);
            }
            GL_TEX_IMAGE_3D.unwrap()(GL_TEXTURE_2D_ARRAY, 0, GL_RGBA8 as i32, isz, isz, icon_layers as i32, 0, GL_RGBA, GL_UNSIGNED_BYTE, padded.as_ptr() as *const c_void);
            GL_TEX_PARAMETERI.unwrap()(GL_TEXTURE_2D_ARRAY, GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_LINEAR as i32);
            GL_TEX_PARAMETERI.unwrap()(GL_TEXTURE_2D_ARRAY, GL_TEXTURE_MAG_FILTER, GL_LINEAR as i32);
            GL_TEX_PARAMETERI.unwrap()(GL_TEXTURE_2D_ARRAY, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE as i32);
            GL_TEX_PARAMETERI.unwrap()(GL_TEXTURE_2D_ARRAY, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE as i32);
            GL_GENERATE_MIPMAP.unwrap()(GL_TEXTURE_2D_ARRAY);
            let mut padded_icons: Vec<u8> = icon_px.to_vec();
            let need = (icon_size * icon_size * 4) as usize * icon_layers as usize;
            padded_icons.resize(need, 0);
            // build font texture
            let font_tex = make_font_texture()?;
            let empty_vao = gen_vertex_array();
            // unit cube
            let mut mb = MeshBuilder::new();
            mb.colored_cube(V3::ZERO, V3::new(1.0, 1.0, 1.0), [1.0, 1.0, 1.0, 1.0], 0.0);
            let mut all = Vec::new();
            let cube_idx = mb.upload(&mut all);
            let cube_vao = all[cube_idx].vao;
            let ui_vao = gen_vertex_array();
            let ui_vbo = gen_buffers();
            bind_vertex_array(ui_vao);
            bind_buffer(GL_ARRAY_BUFFER, ui_vbo);
            buffer_reserve_u32(GL_ARRAY_BUFFER, 4096 * VBYTES as usize, GL_STREAM_DRAW);
            setup_attribs();
            bind_vertex_array(0);
            let r = Renderer {
                world_prog,
                sky_prog,
                ui_prog,
                wu,
                array_tex: atex,
                font_tex,
                layers: icon_layers,
                empty_vao,
                cube: all[cube_idx].ibo,
                cube_vao,
                ui_vao,
                ui_vbo,
                ui_verts: Vec::with_capacity(4096),
                ui_ortho: M4::identity(),
                width: 1280.0,
                height: 720.0,
                models: HashMap::new(),
                tex_layers: HashMap::new(),
                icon_base: 0,
                icon_layers,
                clip_stack: Vec::new(),
                line_vao: 0,
                icons_raw: padded_icons,
            };
            let _ = r.cube;
            Ok((r, all))
        }
    }

    pub fn set_ui_size(&mut self, w: f32, h: f32) {
        self.width = w;
        self.height = h;
        self.ui_ortho = M4::ortho(0.0, w, h, 0.0, -1.0, 1.0);
    }

    /// Rebuilds the array texture as [icon layers..., procedural tex layers...]. Both sets
    /// must share the same square size (128). Returns the index of the first procedural layer.
    pub fn add_texture_layers(&mut self, layers: &[(Vec<u8>, u32, bool)]) -> Result<u32, String> {
        unsafe {
            let base = self.icon_layers;
            let sz = layers.first().map(|l| l.1).unwrap_or(128);
            let mut all: Vec<u8> = Vec::with_capacity(self.icons_raw.len() + layers.len() * (sz * sz * 4) as usize);
            all.extend_from_slice(&self.icons_raw);
            for (data, s, _) in layers {
                if *s != sz {
                    return Err("texture layer size mismatch".into());
                }
                all.extend_from_slice(data);
            }
            let total = self.icon_layers + layers.len() as u32;
            let mut atex = 0u32;
            GL_GEN_TEXTURES.unwrap()(1, &mut atex);
            GL_ACTIVE_TEXTURE.unwrap()(GL_TEXTURE0);
            GL_BIND_TEXTURE.unwrap()(GL_TEXTURE_2D_ARRAY, atex);
            GL_PIXEL_STOREI.unwrap()(GL_UNPACK_ALIGNMENT, 1);
            GL_TEX_IMAGE_3D.unwrap()(GL_TEXTURE_2D_ARRAY, 0, GL_RGBA8 as i32, sz as i32, sz as i32, total as i32, 0, GL_RGBA, GL_UNSIGNED_BYTE, all.as_ptr() as *const c_void);
            GL_TEX_PARAMETERI.unwrap()(GL_TEXTURE_2D_ARRAY, GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_LINEAR as i32);
            GL_TEX_PARAMETERI.unwrap()(GL_TEXTURE_2D_ARRAY, GL_TEXTURE_MAG_FILTER, GL_LINEAR as i32);
            GL_TEX_PARAMETERI.unwrap()(GL_TEXTURE_2D_ARRAY, GL_TEXTURE_WRAP_S, GL_REPEAT as i32);
            GL_TEX_PARAMETERI.unwrap()(GL_TEXTURE_2D_ARRAY, GL_TEXTURE_WRAP_T, GL_REPEAT as i32);
            GL_GENERATE_MIPMAP.unwrap()(GL_TEXTURE_2D_ARRAY);
            self.array_tex = atex;
            self.layers = total;
            self.tex_layers.insert("__base".to_string(), base);
            Ok(base)
        }
    }

    pub fn register_model(&mut self, name: &str, mb: &mut MeshBuilder, all: &mut Vec<GpuMesh>) {
        let id = mb.upload(all);
        self.models.insert(name.to_string(), id);
    }

    pub fn draw_mesh(&self, m: &GpuMesh) {
        unsafe {
            bind_vertex_array(m.vao);
            glDrawElements(GL_TRIANGLES, m.indices, GL_UNSIGNED_INT, std::ptr::null());
        }
    }

    // ---------------------------------------------------------- 2D UI
    pub fn ui_quad(&mut self, x: f32, y: f32, w: f32, h: f32, col: [f32; 4], uv: [f32; 4], layer: f32) {
        let (u0, v0, u1, v1) = (uv[0], uv[1], uv[2], uv[3]);
        let p = [
            (x, y, u0, v0),
            (x + w, y, u1, v0),
            (x + w, y + h, u1, v1),
            (x, y, u0, v0),
            (x + w, y + h, u1, v1),
            (x, y + h, u0, v1),
        ];
        for (px, py, u, v) in p {
            self.ui_verts.extend_from_slice(&[px, py, 0.0, 0.0, 0.0, 1.0, col[0], col[1], col[2], col[3], u, v, layer]);
        }
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: [f32; 4]) {
        self.ui_quad(x, y, w, h, col, [0.0, 0.0, 1.0, 1.0], -2.0);
    }
    pub fn rect_outline(&mut self, x: f32, y: f32, w: f32, h: f32, col: [f32; 4], t: f32) {
        self.rect(x, y, w, t, col);
        self.rect(x, y + h - t, w, t, col);
        self.rect(x, y + t, t, h - 2.0 * t, col);
        self.rect(x + w - t, y + t, t, h - 2.0 * t, col);
    }
    pub fn icon(&mut self, x: f32, y: f32, size: f32, icon_index: u32, col: [f32; 4]) {
        if icon_index == 0 {
            return;
        }
        let layer = (icon_index as f32 - 1.0) + self.icon_base as f32;
        self.ui_quad(x, y, size, size, col, [0.0, 0.0, 1.0, 1.0], layer);
    }
    pub fn text(&mut self, x: f32, y: f32, scale: f32, s: &str, col: [f32; 4]) {
        let mut cx = x;
        let cw = 6.0 * scale;
        let ch = 7.0 * scale;
        for ch_ in s.chars() {
            let c = ch_.to_ascii_uppercase();
            let idx = (c as u32).wrapping_sub(32);
            if idx < 96 {
                let gx = (idx % 16) as f32;
                let gy = (idx / 16) as f32;
                let cell = 64.0f32;
                let u0 = (gx * 8.0 + 1.0) / (16.0 * 8.0);
                let v0 = (gy * 8.0 + 0.5) / (6.0 * 8.0);
                let u1 = u0 + 6.0 / 128.0;
                let v1 = v0 + 7.0 / 48.0;
                self.ui_quad(cx - scale, y - scale * 0.5, 8.0 * scale, 8.0 * scale, col, [u0, v0, u1, v1], -1.0);
                let _ = cell;
            }
            cx += cw;
        }
    }
    pub fn text_width(scale: f32, s: &str) -> f32 {
        s.chars().count() as f32 * 6.0 * scale
    }
    pub fn text_center(&mut self, cx: f32, y: f32, scale: f32, s: &str, col: [f32; 4]) {
        let w = Self::text_width(scale, s);
        self.text(cx - w * 0.5, y, scale, s, col);
    }
    pub fn push_clip(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.clip_stack.push((x, y, w, h));
    }
    pub fn pop_clip(&mut self) {
        self.clip_stack.pop();
    }
    pub fn flush_ui(&mut self, w: i32, h: i32) {
        if self.ui_verts.is_empty() {
            return;
        }
        unsafe {
            glDisable(GL_DEPTH_TEST);
            glDisable(GL_CULL_FACE);
            glEnable(GL_BLEND);
            GL_BLEND_FUNC_SEPARATE.unwrap()(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA);
            // clip
            if let Some(&(cx, cy, cw, ch)) = self.clip_stack.last() {
                glEnable(GL_SCISSOR_TEST);
                let sx = cx.max(0.0) as i32;
                let sy = (self.height - (cy + ch)).max(0.0) as i32;
                let sw = (cw.min(self.width - cx)).max(0.0) as i32;
                let sh = (ch.min(self.height - cy)).max(0.0) as i32;
                glScissor(sx, sy, sw, sh);
            } else {
                glDisable(GL_SCISSOR_TEST);
            }
            GL_USE_PROGRAM.unwrap()(self.ui_prog);
            GL_UNIFORM_MATRIX4FV.unwrap()(uloc(self.ui_prog, "uOrtho"), 1, 0, self.ui_ortho.m.as_ptr());
            GL_ACTIVE_TEXTURE.unwrap()(GL_TEXTURE0);
            GL_BIND_TEXTURE.unwrap()(GL_TEXTURE_2D_ARRAY, self.array_tex);
            GL_UNIFORM1I.unwrap()(uloc(self.ui_prog, "uTex"), 0);
            GL_ACTIVE_TEXTURE.unwrap()(GL_TEXTURE1);
            GL_BIND_TEXTURE.unwrap()(GL_TEXTURE_2D, self.font_tex);
            GL_UNIFORM1I.unwrap()(uloc(self.ui_prog, "uFont"), 1);
            bind_vertex_array(self.ui_vao);
            bind_buffer(GL_ARRAY_BUFFER, self.ui_vbo);
            buffer_f32(GL_ARRAY_BUFFER, &self.ui_verts, GL_STREAM_DRAW);
            glDrawArrays(GL_TRIANGLES, 0, (self.ui_verts.len() / VSTRIDE) as i32);
            bind_vertex_array(0);
            glDisable(GL_SCISSOR_TEST);
            self.ui_verts.clear();
        }
    }
}

pub fn setup_attribs() {
    attrib(0 as *const c_void, 3, 0);
    attrib(1 as *const c_void, 3, 12);
    attrib(2 as *const c_void, 4, 24);
    attrib(3 as *const c_void, 2, 40);
    attrib(4 as *const c_void, 1, 48);
}

pub fn register_static_models(all: &mut Vec<GpuMesh>, map: &mut HashMap<String, usize>) {
    use crate::gentbl;
    for &(name, vo, vc, io, ic) in gentbl::MODELS {
        let v: &[f32] = unsafe { std::slice::from_raw_parts(gentbl::V.as_ptr().add(vo as usize * 4) as *const f32, vc as usize * VSTRIDE) };
        let i: &[u32] = unsafe { std::slice::from_raw_parts(gentbl::I.as_ptr().add(io as usize * 4) as *const u32, ic as usize) };
        let mut mb = MeshBuilder::new();
        mb.v = v.to_vec();
        mb.idx = i.to_vec();
        let id = mb.upload(all);
        map.insert(name.to_string(), id);
    }
}

// ------------------------------------------------------------ MeshBuilder
pub struct MeshBuilder {
    pub v: Vec<f32>,
    pub idx: Vec<u32>,
}

impl MeshBuilder {
    pub fn new() -> MeshBuilder {
        MeshBuilder { v: Vec::new(), idx: Vec::new() }
    }
    pub fn is_empty(&self) -> bool {
        self.idx.is_empty()
    }
    pub fn vert(&mut self, p: V3, n: V3, c: [f32; 4], uv: [f32; 2], layer: f32) -> u32 {
        let i = (self.v.len() / VSTRIDE) as u32;
        self.v.extend_from_slice(&[p.x, p.y, p.z, n.x, n.y, n.z, c[0], c[1], c[2], c[3], uv[0], uv[1], layer]);
        i
    }
    pub fn tri(&mut self, a: V3, b: V3, c: V3, col: [f32; 4], layer: f32) {
        let n = b.sub(a).cross(c.sub(a)).norm();
        let i0 = self.vert(a, n, col, [0.0, 0.0], layer);
        let i1 = self.vert(b, n, col, [1.0, 0.0], layer);
        let i2 = self.vert(c, n, col, [0.0, 1.0], layer);
        self.idx.extend_from_slice(&[i0, i1, i2]);
    }
    pub fn quad(&mut self, a: V3, b: V3, c: V3, d: V3, col: [f32; 4], uv: [f32; 4], layer: f32) {
        let n = b.sub(a).cross(c.sub(a)).norm();
        let i0 = self.vert(a, n, col, [uv[0], uv[1]], layer);
        let i1 = self.vert(b, n, col, [uv[2], uv[1]], layer);
        let i2 = self.vert(c, n, col, [uv[2], uv[3]], layer);
        let i3 = self.vert(d, n, col, [uv[0], uv[3]], layer);
        self.idx.extend_from_slice(&[i0, i1, i2, i0, i2, i3]);
    }
    /// Axis-aligned box centred at `c` with half-extents `h`. Tint multiplies vertex colour.
    pub fn box_(&mut self, c: V3, h: V3, col: [f32; 4], layer: f32) {
        let p = |x: f32, y: f32, z: f32| V3::new(c.x + x * h.x, c.y + y * h.y, c.z + z * h.z);
        let uv = [0.0, 0.0, 1.0, 1.0];
        let shade = |f: f32| [col[0] * f, col[1] * f, col[2] * f, col[3]];
        // +Z
        self.quad(p(-1.0, -1.0, 1.0), p(1.0, -1.0, 1.0), p(1.0, 1.0, 1.0), p(-1.0, 1.0, 1.0), shade(1.0), uv, layer);
        // -Z
        self.quad(p(1.0, -1.0, -1.0), p(-1.0, -1.0, -1.0), p(-1.0, 1.0, -1.0), p(1.0, 1.0, -1.0), shade(0.86), uv, layer);
        // +X
        self.quad(p(1.0, -1.0, 1.0), p(1.0, -1.0, -1.0), p(1.0, 1.0, -1.0), p(1.0, 1.0, 1.0), shade(0.92), uv, layer);
        // -X
        self.quad(p(-1.0, -1.0, -1.0), p(-1.0, -1.0, 1.0), p(-1.0, 1.0, 1.0), p(-1.0, 1.0, -1.0), shade(0.92), uv, layer);
        // +Y
        self.quad(p(-1.0, 1.0, 1.0), p(1.0, 1.0, 1.0), p(1.0, 1.0, -1.0), p(-1.0, 1.0, -1.0), shade(1.05), uv, layer);
        // -Y
        self.quad(p(-1.0, -1.0, -1.0), p(1.0, -1.0, -1.0), p(1.0, -1.0, 1.0), p(-1.0, -1.0, 1.0), shade(0.7), uv, layer);
    }
    pub fn colored_cube(&mut self, c: V3, size: V3, col: [f32; 4], layer: f32) {
        self.box_(c, V3::new(size.x * 0.5, size.y * 0.5, size.z * 0.5), col, layer);
    }
    /// Rotated box around Y axis (yaw) at position `c`, pivot at centre.
    pub fn box_rot_y(&mut self, c: V3, h: V3, yaw: f32, col: [f32; 4], layer: f32) {
        let mut t = MeshBuilder::new();
        t.box_(V3::ZERO, h, col, layer);
        let xf = M4::translate(c.x, c.y, c.z).mul(&M4::rot_y(yaw));
        self.append_transformed(&t, &xf);
    }
    pub fn append_transformed(&mut self, o: &MeshBuilder, xf: &M4) {
        let base = (self.v.len() / VSTRIDE) as u32;
        for i in 0..(o.v.len() / VSTRIDE) {
            let p = V3::new(o.v[i * VSTRIDE], o.v[i * VSTRIDE + 1], o.v[i * VSTRIDE + 2]);
            let n = V3::new(o.v[i * VSTRIDE + 3], o.v[i * VSTRIDE + 4], o.v[i * VSTRIDE + 5]);
            let wp = xf.transform_point(p);
            let wn = xf.transform_dir(n);
            self.v.extend_from_slice(&[wp.x, wp.y, wp.z, wn.x, wn.y, wn.z]);
            self.v.extend_from_slice(&o.v[i * VSTRIDE + 6..i * VSTRIDE + VSTRIDE]);
        }
        for &i in &o.idx {
            self.idx.push(base + i);
        }
    }
    pub fn append(&mut self, o: &MeshBuilder) {
        let base = (self.v.len() / VSTRIDE) as u32;
        self.v.extend_from_slice(&o.v);
        for &i in &o.idx {
            self.idx.push(base + i);
        }
    }
    /// Cylinder along Y from y0 to y1 with radius r0 (bottom) and r1 (top).
    pub fn cylinder(&mut self, center: V3, y0: f32, y1: f32, r0: f32, r1: f32, seg: usize, col: [f32; 4], layer: f32, cap: bool) {
        let n0 = (self.v.len() / VSTRIDE) as u32;
        for i in 0..=seg {
            let a = i as f32 / seg as f32 * std::f32::consts::TAU;
            let (s, c) = a.sin_cos();
            let nx = c;
            let nz = s;
            let slope = (r0 - r1) / (y1 - y0).abs().max(1e-4);
            let n = V3::new(nx, slope, nz).norm();
            let u = i as f32 / seg as f32;
            self.vert(V3::new(center.x + c * r1, center.y + y1, center.z + s * r1), n, col, [u, 1.0], layer);
            self.vert(V3::new(center.x + c * r0, center.y + y0, center.z + s * r0), n, col, [u, 0.0], layer);
        }
        for i in 0..seg as u32 {
            let a = n0 + i * 2;
            self.idx.extend_from_slice(&[a, a + 1, a + 2, a + 2, a + 1, a + 3]);
        }
        if cap {
            let top = V3::new(center.x, center.y + y1, center.z);
            for i in 0..seg {
                let a = i as f32 / seg as f32 * std::f32::consts::TAU;
                let b = (i + 1) as f32 / seg as f32 * std::f32::consts::TAU;
                self.tri(top, V3::new(top.x + a.cos() * r1, top.y, top.z + a.sin() * r1), V3::new(top.x + b.cos() * r1, top.y, top.z + b.sin() * r1), col, layer);
            }
            if r0 > 0.01 {
                let bot = V3::new(center.x, center.y + y0, center.z);
                for i in 0..seg {
                    let a = i as f32 / seg as f32 * std::f32::consts::TAU;
                    let b = (i + 1) as f32 / seg as f32 * std::f32::consts::TAU;
                    self.tri(bot, V3::new(bot.x + b.cos() * r0, bot.y, bot.z + b.sin() * r0), V3::new(bot.x + a.cos() * r0, bot.y, bot.z + a.sin() * r0), col, layer);
                }
            }
        }
    }
    /// Low-poly sphere / ellipsoid centered at c.
    pub fn sphere(&mut self, c: V3, r: V3, rings: usize, seg: usize, col: [f32; 4], layer: f32) {
        let base = (self.v.len() / VSTRIDE) as u32;
        for ry in 0..=rings {
            let v = ry as f32 / rings as f32;
            let phi = v * std::f32::consts::PI;
            for sx in 0..=seg {
                let u = sx as f32 / seg as f32;
                let th = u * std::f32::consts::TAU;
                let nx = phi.sin() * th.cos();
                let ny = phi.cos();
                let nz = phi.sin() * th.sin();
                let n = V3::new(nx / r.x, ny / r.y, nz / r.z).norm();
                self.vert(V3::new(c.x + nx * r.x, c.y + ny * r.y, c.z + nz * r.z), n, col, [u * 2.0, v * 2.0], layer);
            }
        }
        let row = seg as u32 + 1;
        for ry in 0..rings as u32 {
            for sx in 0..seg as u32 {
                let a = base + ry * row + sx;
                let b = a + row;
                self.idx.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
            }
        }
    }
    /// Tapered branch between two arbitrary points.
    pub fn limb(&mut self, a: V3, b: V3, ra: f32, rb: f32, seg: usize, col: [f32; 4], layer: f32) {
        let dir = b.sub(a);
        let len = dir.len();
        if len < 1e-4 {
            return;
        }
        let d = dir.mul(1.0 / len);
        let up = if d.y.abs() > 0.95 { V3::new(1.0, 0.0, 0.0) } else { V3::UP };
        let x = d.cross(up).norm();
        let z = x.cross(d).norm();
        let base = (self.v.len() / VSTRIDE) as u32;
        for i in 0..=seg {
            let ang = i as f32 / seg as f32 * std::f32::consts::TAU;
            let (s, c) = ang.sin_cos();
            let n = x.mul(c).add(z.mul(s));
            let u = i as f32 / seg as f32 * 2.0;
            self.vert(a.add(n.mul(ra)), n, col, [u, 0.0], layer);
            self.vert(b.add(n.mul(rb)), n, col, [u, 2.0], layer);
        }
        for i in 0..seg as u32 {
            let q = base + i * 2;
            self.idx.extend_from_slice(&[q, q + 1, q + 2, q + 2, q + 1, q + 3]);
        }
    }
    pub fn upload(&self, all: &mut Vec<GpuMesh>) -> usize {
        unsafe {
            let vao = gen_vertex_array();
            let vbo = gen_buffers();
            let ibo = gen_buffers();
            bind_vertex_array(vao);
            bind_buffer(GL_ARRAY_BUFFER, vbo);
            buffer_f32(GL_ARRAY_BUFFER, &self.v, GL_STATIC_DRAW);
            bind_buffer(GL_ELEMENT_ARRAY_BUFFER, ibo);
            buffer_raw_u32(GL_ELEMENT_ARRAY_BUFFER, &self.idx, GL_STATIC_DRAW);
            setup_attribs();
            bind_vertex_array(0);
            all.push(GpuMesh { vao, vbo, ibo, indices: self.idx.len() as i32, vertices: (self.v.len() / VSTRIDE) as i32 });
            all.len() - 1
        }
    }
    pub fn upload_owned(&self, all: &mut Vec<GpuMesh>) -> usize {
        self.upload(all)
    }
}

fn buffer_raw_u32(target: u32, data: &[u32], usage: u32) {
    unsafe { GL_BUFFER_DATA.unwrap()(target, (data.len() * 4) as isize, data.as_ptr() as *const c_void, usage) }
}
pub fn buffer_sub_u32(target: u32, offset_bytes: usize, data: &[u32]) {
    unsafe { GL_BUFFER_SUB_DATA.unwrap()(target, offset_bytes as isize, (data.len() * 4) as isize, data.as_ptr() as *const c_void) }
}

// ------------------------------------------------------------ font
const FONT: [[u8; 7]; 96] = build_font();

const fn build_font() -> [[u8; 7]; 96] {
    let mut f = [[0u8; 7]; 96];
    // Each glyph is 5 wide x 7 tall, rows top->bottom, bit 4 = leftmost pixel
    let g: [&str; 96] = [
        "00000|00000|00000|00000|00000|00000|00000", // space
        "00100|00100|00100|00100|00100|00000|00100", // !
        "01010|01010|01010|00000|00000|00000|00000", // "
        "01010|01010|11111|01010|11111|01010|01010", // #
        "00100|01111|10100|01110|00101|11110|00100", // $
        "11000|11001|00010|00100|01000|10011|00011", // %
        "01100|10010|10100|01000|10101|10010|01101", // &
        "00100|00100|01000|00000|00000|00000|00000", // '
        "00010|00100|01000|01000|01000|00100|00010", // (
        "01000|00100|00010|00010|00010|00100|01000", // )
        "00000|00100|10101|01110|10101|00100|00000", // *
        "00000|00100|00100|11111|00100|00100|00000", // +
        "00000|00000|00000|00000|00100|00100|01000", // ,
        "00000|00000|00000|11111|00000|00000|00000", // -
        "00000|00000|00000|00000|00000|00110|00110", // .
        "00000|00001|00010|00100|01000|10000|00000", // /
        "01110|10001|10011|10101|11001|10001|01110", // 0
        "00100|01100|00100|00100|00100|00100|01110", // 1
        "01110|10001|00001|00010|00100|01000|11111", // 2
        "11111|00010|00100|00010|00001|10001|01110", // 3
        "00010|00110|01010|10010|11111|00010|00010", // 4
        "11111|10000|11110|00001|00001|10001|01110", // 5
        "00110|01000|10000|11110|10001|10001|01110", // 6
        "11111|00001|00010|00100|01000|01000|01000", // 7
        "01110|10001|10001|01110|10001|10001|01110", // 8
        "01110|10001|10001|01111|00001|00010|01100", // 9
        "00000|00100|00000|00000|00100|00000|00000", // :
        "00000|00100|00000|00000|00100|00100|01000", // ;
        "00010|00100|01000|10000|01000|00100|00010", // <
        "00000|00000|11111|00000|11111|00000|00000", // =
        "01000|00100|00010|00001|00010|00100|01000", // >
        "01110|10001|00001|00010|00100|00000|00100", // ?
        "01110|10001|10111|10101|10111|10000|01110", // @
        "01110|10001|10001|11111|10001|10001|10001", // A
        "11110|10001|10001|11110|10001|10001|11110", // B
        "01110|10001|10000|10000|10000|10001|01110", // C
        "11100|10010|10001|10001|10001|10010|11100", // D
        "11111|10000|10000|11110|10000|10000|11111", // E
        "11111|10000|10000|11110|10000|10000|10000", // F
        "01110|10001|10000|10111|10001|10001|01111", // G
        "10001|10001|10001|11111|10001|10001|10001", // H
        "01110|00100|00100|00100|00100|00100|01110", // I
        "00111|00010|00010|00010|00010|10010|01100", // J
        "10001|10010|10100|11000|10100|10010|10001", // K
        "10000|10000|10000|10000|10000|10000|11111", // L
        "10001|11011|10101|10101|10001|10001|10001", // M
        "10001|11001|10101|10011|10001|10001|10001", // N
        "01110|10001|10001|10001|10001|10001|01110", // O
        "11110|10001|10001|11110|10000|10000|10000", // P
        "01110|10001|10001|10001|10101|10010|01101", // Q
        "11110|10001|10001|11110|10100|10010|10001", // R
        "01111|10000|10000|01110|00001|00001|11110", // S
        "11111|00100|00100|00100|00100|00100|00100", // T
        "10001|10001|10001|10001|10001|10001|01110", // U
        "10001|10001|10001|10001|10001|01010|00100", // V
        "10001|10001|10001|10101|10101|10101|01010", // W
        "10001|10001|01010|00100|01010|10001|10001", // X
        "10001|10001|01010|00100|00100|00100|00100", // Y
        "11111|00001|00010|00100|01000|10000|11111", // Z
        "01110|01000|01000|01000|01000|01000|01110", // [
        "00000|10000|01000|00100|00010|00001|00000", // backslash
        "01110|00010|00010|00010|00010|00010|01110", // ]
        "00100|01010|10001|00000|00000|00000|00000", // ^
        "00000|00000|00000|00000|00000|00000|11111", // _
        "01000|00100|00010|00000|00000|00000|00000", // `
        "00000|00000|01110|00001|01111|10001|01111", // a
        "10000|10000|10110|11001|10001|10001|11110", // b
        "00000|00000|01110|10000|10000|10001|01110", // c
        "00001|00001|01101|10011|10001|10001|01111", // d
        "00000|00000|01110|10001|11111|10000|01110", // e
        "00110|01000|01000|11100|01000|01000|01000", // f
        "00000|00000|01111|10001|01111|00001|01110", // g
        "10000|10000|10110|11001|10001|10001|10001", // h
        "00100|00000|01100|00100|00100|00100|01110", // i
        "00010|00000|00110|00010|00010|10010|01100", // j
        "10000|10000|10010|10100|11000|10100|10010", // k
        "01100|00100|00100|00100|00100|00100|01110", // l
        "00000|00000|11010|10101|10101|10101|10101", // m
        "00000|00000|10110|11001|10001|10001|10001", // n
        "00000|00000|01110|10001|10001|10001|01110", // o
        "00000|00000|11110|10001|11110|10000|10000", // p
        "00000|00000|01101|10011|01111|00001|00001", // q
        "00000|00000|10110|11001|10000|10000|10000", // r
        "00000|00000|01110|10000|01110|00001|11110", // s
        "01000|01000|11100|01000|01000|01001|00110", // t
        "00000|00000|10001|10001|10001|10011|01101", // u
        "00000|00000|10001|10001|10001|01010|00100", // v
        "00000|00000|10001|10001|10101|10101|01010", // w
        "00000|00000|10001|01010|00100|01010|10001", // x
        "00000|00000|10001|10001|01111|00001|01110", // y
        "00000|00000|11111|00010|00100|01000|11111", // z
        "00010|00100|00100|01000|00100|00100|00010", // {
        "00100|00100|00100|00100|00100|00100|00100", // |
        "01000|00100|00100|00010|00100|00100|01000", // }
        "00000|00000|01000|10101|00010|00000|00000", // ~
        "00000|00000|00000|00000|00000|00000|00000", // del
    ];
    let mut c = 0;
    while c < 96 {
        let mut r = 0;
        let bytes = g[c].as_bytes();
        let mut i = 0;
        let mut row = 0;
        let mut val = 0u8;
        while i < bytes.len() {
            if bytes[i] == b'|' {
                f[c][row] = val;
                val = 0;
                row += 1;
                r += 1;
            } else {
                val = val << 1;
                if bytes[i] == b'1' {
                    val |= 1;
                }
            }
            i += 1;
        }
        if row < 7 {
            f[c][row] = val;
        }
        let _ = r;
        c += 1;
    }
    f
}

unsafe fn make_font_texture() -> Result<u32, String> {
    // Atlas: 16 cols x 6 rows of 8x8 cells (only first 96 used), single channel alpha.
    let w = 128usize;
    let h = 48usize;
    let mut data = vec![0u8; w * h];
    for c in 0..96usize {
        let cx = (c % 16) * 8;
        let cy = (c / 16) * 8;
        for r in 0..7 {
            let bits = FONT[c][r];
            for b in 0..5 {
                if (bits >> (4 - b)) & 1 == 1 {
                    let x = cx + b;
                    let y = cy + r + 1;
                    if x < w && y < h {
                        data[y * w + x] = 255;
                    }
                }
            }
        }
    }
    let mut t = 0u32;
    GL_GEN_TEXTURES.unwrap()(1, &mut t);
    GL_ACTIVE_TEXTURE.unwrap()(GL_TEXTURE1);
    GL_BIND_TEXTURE.unwrap()(GL_TEXTURE_2D, t);
    GL_PIXEL_STOREI.unwrap()(GL_UNPACK_ALIGNMENT, 1);
    GL_TEX_IMAGE_2D.unwrap()(GL_TEXTURE_2D, 0, GL_R8 as i32, w as i32, h as i32, 0, GL_RED, GL_UNSIGNED_BYTE, data.as_ptr() as *const c_void);
    GL_TEX_PARAMETERI.unwrap()(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR as i32);
    GL_TEX_PARAMETERI.unwrap()(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR as i32);
    GL_TEX_PARAMETERI.unwrap()(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE as i32);
    GL_TEX_PARAMETERI.unwrap()(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE as i32);
    GL_ACTIVE_TEXTURE.unwrap()(GL_TEXTURE0);
    Ok(t)
}
