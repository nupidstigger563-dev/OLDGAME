//! OLDGAME platform layer: Win32 window + OpenGL context + input + software-mixed audio.
//! No external crates; everything talks to the OS directly.

#![allow(dead_code, non_snake_case, non_upper_case_globals, unused_unsafe)]

use std::ffi::c_void;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::sync::{Arc, Mutex};

pub type HWND = *mut c_void;
pub type HDC = *mut c_void;
pub type HGLRC = *mut c_void;
pub type HMODULE = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type LPARAM = isize;
pub type WPARAM = usize;
pub type LRESULT = isize;
pub type BOOL = i32;
pub type HANDLE = *mut c_void;

pub const VK_LBUTTON: usize = 1;
pub const VK_RBUTTON: usize = 2;
pub const VK_MBUTTON: usize = 4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: u32,
    pub pt: POINT,
}
#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: u32,
    pub style: u32,
    pub lpfnWndProc: Option<extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HANDLE,
    pub hCursor: HANDLE,
    pub hbrBackground: HANDLE,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HANDLE,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PIXELFORMATDESCRIPTOR {
    pub nSize: u16,
    pub nVersion: u16,
    pub dwFlags: u32,
    pub iPixelType: u8,
    pub cColorBits: u8,
    pub cRedBits: u8,
    pub cRedShift: u8,
    pub cGreenBits: u8,
    pub cGreenShift: u8,
    pub cBlueBits: u8,
    pub cBlueShift: u8,
    pub cAlphaBits: u8,
    pub cAlphaShift: u8,
    pub cAccumBits: u8,
    pub cAccumRedBits: u8,
    pub cAccumGreenBits: u8,
    pub cAccumBlueBits: u8,
    pub cAccumAlphaBits: u8,
    pub cDepthBits: u8,
    pub cStencilBits: u8,
    pub cAuxBuffers: u8,
    pub iLayerType: u8,
    pub bReserved: u8,
    pub dwLayerMask: u32,
    pub dwVisibleMask: u32,
    pub dwDamageMask: u32,
}
#[repr(C)]
pub struct LARGE_INTEGER {
    pub QuadPart: i64,
}

#[link(name = "user32")]
extern "system" {
    pub fn MessageBoxW(hwnd: HWND, text: *const u16, caption: *const u16, utype: u32) -> i32;
    fn GetDC(hwnd: HWND) -> HDC;
    fn ReleaseDC(hwnd: HWND, hdc: HDC);
    fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
        ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32,
        parent: HWND, menu: HANDLE, inst: HINSTANCE, param: *mut c_void,
    ) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT;
    fn PeekMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32, remove: u32) -> BOOL;
    fn TranslateMessage(msg: *const MSG) -> BOOL;
    fn DispatchMessageW(msg: *const MSG) -> LRESULT;
    fn PostQuitMessage(code: i32);
    fn ShowWindow(hwnd: HWND, cmd: i32) -> BOOL;
    fn UpdateWindow(hwnd: HWND) -> BOOL;
    fn SetFocus(hwnd: HWND) -> HWND;
    fn GetClientRect(hwnd: HWND, r: *mut RECT) -> BOOL;
    fn GetCursorPos(p: *mut POINT) -> BOOL;
    fn SetCursorPos(x: i32, y: i32) -> BOOL;
    fn ClientToScreen(hwnd: HWND, p: *mut POINT) -> BOOL;
    fn ScreenToClient(hwnd: HWND, p: *mut POINT) -> BOOL;
    fn SetCapture(hwnd: HWND) -> HWND;
    fn ReleaseCapture() -> BOOL;
    fn LoadCursorW(inst: HINSTANCE, name: *const u16) -> HANDLE;
    fn GetSystemMetrics(idx: i32) -> i32;
    fn AdjustWindowRect(r: *mut RECT, style: u32, menu: BOOL) -> BOOL;
    fn SendMessageW(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT;
    fn SetWindowTextW(hwnd: HWND, s: *const u16) -> BOOL;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HMODULE;
    fn QueryPerformanceCounter(p: *mut LARGE_INTEGER) -> BOOL;
    fn QueryPerformanceFrequency(p: *mut LARGE_INTEGER) -> BOOL;
    fn GetTickCount64() -> u64;
    fn LoadLibraryW(name: *const u16) -> HMODULE;
    fn GetProcAddress(m: HMODULE, name: *const u8) -> *const c_void;
    fn Sleep(ms: u32);
}
#[link(name = "gdi32")]
extern "system" {
    fn ChoosePixelFormat(hdc: HDC, p: *const PIXELFORMATDESCRIPTOR) -> i32;
    fn SetPixelFormat(hdc: HDC, fmt: i32, p: *const PIXELFORMATDESCRIPTOR) -> BOOL;
    fn SwapBuffers(hdc: HDC) -> BOOL;
}
#[link(name = "opengl32")]
extern "system" {
    fn wglCreateContext(hdc: HDC) -> HGLRC;
    fn wglMakeCurrent(hdc: HDC, ctx: HGLRC) -> BOOL;
    fn wglGetProcAddress(name: *const u8) -> *const c_void;
    fn wglDeleteContext(ctx: HGLRC) -> BOOL;
    pub fn glViewport(x: i32, y: i32, w: i32, h: i32);
    pub fn glClearColor(r: f32, g: f32, b: f32, a: f32);
    pub fn glClear(mask: u32);
    pub fn glEnable(cap: u32);
    pub fn glDisable(cap: u32);
    pub fn glDepthFunc(f: u32);
    pub fn glDepthMask(b: u8);
    pub fn glBlendFunc(s: u32, d: u32);
    pub fn glCullFace(m: u32);
    pub fn glFrontFace(m: u32);
    pub fn glDrawArrays(mode: u32, first: i32, count: i32);
    pub fn glDrawElements(mode: u32, count: i32, ty: u32, idx: *const c_void);
    pub fn glScissor(x: i32, y: i32, w: i32, h: i32);
    pub fn glGetString(name: u32) -> *const u8;
    pub fn glGetError() -> u32;
    pub fn glFinish();
}

// ---------------------------------------------------------------- GL function pointers
macro_rules! glfn {
    ($name:ident, $ty:ty) => {
        pub static mut $name: Option<$ty> = None;
    };
}
type Pfn = *const c_void;
glfn!(GL_CREATE_SHADER, extern "system" fn(u32) -> u32);
glfn!(GL_SHADER_SOURCE, extern "system" fn(u32, i32, *const *const i8, *const i32));
glfn!(GL_COMPILE_SHADER, extern "system" fn(u32));
glfn!(GL_GET_SHADERIV, extern "system" fn(u32, u32, *mut i32));
glfn!(GL_GET_SHADER_INFO_LOG, extern "system" fn(u32, i32, *mut i32, *mut i8));
glfn!(GL_CREATE_PROGRAM, extern "system" fn() -> u32);
glfn!(GL_ATTACH_SHADER, extern "system" fn(u32, u32));
glfn!(GL_BIND_ATTRIB_LOCATION, extern "system" fn(u32, u32, *const i8));
glfn!(GL_LINK_PROGRAM, extern "system" fn(u32));
glfn!(GL_GET_PROGRAMIV, extern "system" fn(u32, u32, *mut i32));
glfn!(GL_GET_PROGRAM_INFO_LOG, extern "system" fn(u32, i32, *mut i32, *mut i8));
glfn!(GL_USE_PROGRAM, extern "system" fn(u32));
glfn!(GL_GET_UNIFORM_LOCATION, extern "system" fn(u32, *const i8) -> i32);
glfn!(GL_UNIFORM1I, extern "system" fn(i32, i32));
glfn!(GL_GET_UNIFORMIV, extern "system" fn(u32, i32, *mut i32));
glfn!(GL_GET_UNIFORMFV, extern "system" fn(u32, i32, *mut f32));
glfn!(GL_UNIFORM1F, extern "system" fn(i32, f32));
glfn!(GL_UNIFORM2F, extern "system" fn(i32, f32, f32));
glfn!(GL_UNIFORM3F, extern "system" fn(i32, f32, f32, f32));
glfn!(GL_UNIFORM4F, extern "system" fn(i32, f32, f32, f32, f32));
glfn!(GL_UNIFORM_MATRIX4FV, extern "system" fn(i32, i32, u8, *const f32));
glfn!(GL_GEN_BUFFERS, extern "system" fn(i32, *mut u32));
glfn!(GL_BIND_BUFFER, extern "system" fn(u32, u32));
glfn!(GL_BUFFER_DATA, extern "system" fn(u32, isize, *const c_void, u32));
glfn!(GL_BUFFER_SUB_DATA, extern "system" fn(u32, isize, isize, *const c_void));
glfn!(GL_DELETE_BUFFERS, extern "system" fn(i32, *const u32));
glfn!(GL_ENABLE_VERTEX_ATTRIB_ARRAY, extern "system" fn(u32));
glfn!(GL_VERTEX_ATTRIB_POINTER, extern "system" fn(u32, i32, u32, u8, i32, *const c_void));
glfn!(GL_GEN_TEXTURES, extern "system" fn(i32, *mut u32));
glfn!(GL_ACTIVE_TEXTURE, extern "system" fn(u32));
glfn!(GL_GENERATE_MIPMAP, extern "system" fn(u32));
glfn!(GL_GEN_VERTEX_ARRAYS, extern "system" fn(i32, *mut u32));
glfn!(GL_BIND_VERTEX_ARRAY, extern "system" fn(u32));
glfn!(GL_TEX_IMAGE_2D, extern "system" fn(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void));
glfn!(GL_TEX_IMAGE_3D, extern "system" fn(u32, i32, i32, i32, i32, i32, i32, u32, u32, *const c_void));
glfn!(GL_TEX_PARAMETERI, extern "system" fn(u32, u32, i32));
glfn!(GL_BIND_TEXTURE, extern "system" fn(u32, u32));
glfn!(GL_PIXEL_STOREI, extern "system" fn(u32, i32));
glfn!(GL_BLEND_FUNC_SEPARATE, extern "system" fn(u32, u32, u32, u32));

static mut GLDMOD: HMODULE = std::ptr::null_mut();

unsafe fn load_proc(name: &str) -> Pfn {
    let c = std::ffi::CString::new(name).unwrap();
    let mut p = wglGetProcAddress(c.as_ptr() as *const u8);
    if p.is_null() || p == (1 as Pfn) || p == (2 as Pfn) || p == (3 as Pfn) || p == (-1isize as Pfn) {
        if GLDMOD.is_null() {
            GLDMOD = LoadLibraryW(wide("opengl32.dll").as_ptr());
        }
        p = GetProcAddress(GLDMOD, c.as_ptr() as *const u8);
    }
    p
}

unsafe fn init_gl_procs() -> Result<bool, String> {
    macro_rules! r {
        ($field:ident, $ty:ty, $glname:expr) => {{
            let p = load_proc($glname);
            if p.is_null() {
                return Err(format!("missing GL entry point {}", $glname));
            }
            $field = Some(std::mem::transmute::<Pfn, $ty>(p));
        }};
    }
    r!(GL_CREATE_SHADER, extern "system" fn(u32) -> u32, "glCreateShader");
    r!(GL_SHADER_SOURCE, extern "system" fn(u32, i32, *const *const i8, *const i32), "glShaderSource");
    r!(GL_COMPILE_SHADER, extern "system" fn(u32), "glCompileShader");
    r!(GL_GET_SHADERIV, extern "system" fn(u32, u32, *mut i32), "glGetShaderiv");
    r!(GL_GET_SHADER_INFO_LOG, extern "system" fn(u32, i32, *mut i32, *mut i8), "glGetShaderInfoLog");
    r!(GL_CREATE_PROGRAM, extern "system" fn() -> u32, "glCreateProgram");
    r!(GL_ATTACH_SHADER, extern "system" fn(u32, u32), "glAttachShader");
    r!(GL_BIND_ATTRIB_LOCATION, extern "system" fn(u32, u32, *const i8), "glBindAttribLocation");
    r!(GL_LINK_PROGRAM, extern "system" fn(u32), "glLinkProgram");
    r!(GL_GET_PROGRAMIV, extern "system" fn(u32, u32, *mut i32), "glGetProgramiv");
    r!(GL_GET_PROGRAM_INFO_LOG, extern "system" fn(u32, i32, *mut i32, *mut i8), "glGetProgramInfoLog");
    r!(GL_USE_PROGRAM, extern "system" fn(u32), "glUseProgram");
    r!(GL_GET_UNIFORM_LOCATION, extern "system" fn(u32, *const i8) -> i32, "glGetUniformLocation");
    r!(GL_UNIFORM1I, extern "system" fn(i32, i32), "glUniform1i");
    r!(GL_GET_UNIFORMIV, extern "system" fn(u32, i32, *mut i32), "glGetUniformiv");
    r!(GL_GET_UNIFORMFV, extern "system" fn(u32, i32, *mut f32), "glGetUniformfv");
    r!(GL_UNIFORM1F, extern "system" fn(i32, f32), "glUniform1f");
    r!(GL_UNIFORM2F, extern "system" fn(i32, f32, f32), "glUniform2f");
    r!(GL_UNIFORM3F, extern "system" fn(i32, f32, f32, f32), "glUniform3f");
    r!(GL_UNIFORM4F, extern "system" fn(i32, f32, f32, f32, f32), "glUniform4f");
    r!(GL_UNIFORM_MATRIX4FV, extern "system" fn(i32, i32, u8, *const f32), "glUniformMatrix4fv");
    r!(GL_GEN_BUFFERS, extern "system" fn(i32, *mut u32), "glGenBuffers");
    r!(GL_BIND_BUFFER, extern "system" fn(u32, u32), "glBindBuffer");
    r!(GL_BUFFER_DATA, extern "system" fn(u32, isize, *const c_void, u32), "glBufferData");
    r!(GL_BUFFER_SUB_DATA, extern "system" fn(u32, isize, isize, *const c_void), "glBufferSubData");
    r!(GL_DELETE_BUFFERS, extern "system" fn(i32, *const u32), "glDeleteBuffers");
    r!(GL_ENABLE_VERTEX_ATTRIB_ARRAY, extern "system" fn(u32), "glEnableVertexAttribArray");
    r!(GL_VERTEX_ATTRIB_POINTER, extern "system" fn(u32, i32, u32, u8, i32, *const c_void), "glVertexAttribPointer");
    r!(GL_GEN_TEXTURES, extern "system" fn(i32, *mut u32), "glGenTextures");
    r!(GL_ACTIVE_TEXTURE, extern "system" fn(u32), "glActiveTexture");
    r!(GL_GENERATE_MIPMAP, extern "system" fn(u32), "glGenerateMipmap");
    r!(GL_GEN_VERTEX_ARRAYS, extern "system" fn(i32, *mut u32), "glGenVertexArrays");
    r!(GL_BIND_VERTEX_ARRAY, extern "system" fn(u32), "glBindVertexArray");
    r!(GL_TEX_IMAGE_2D, extern "system" fn(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void), "glTexImage2D");
    r!(GL_TEX_IMAGE_3D, extern "system" fn(u32, i32, i32, i32, i32, i32, i32, u32, u32, *const c_void), "glTexImage3D");
    r!(GL_TEX_PARAMETERI, extern "system" fn(u32, u32, i32), "glTexParameteri");
    r!(GL_BIND_TEXTURE, extern "system" fn(u32, u32), "glBindTexture");
    r!(GL_PIXEL_STOREI, extern "system" fn(u32, i32), "glPixelStorei");
    r!(GL_BLEND_FUNC_SEPARATE, extern "system" fn(u32, u32, u32, u32), "glBlendFuncSeparate");
    Ok(true)
}

pub fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

// GL constants
pub const GL_COLOR_BUFFER_BIT: u32 = 0x4000;
pub const GL_DEPTH_BUFFER_BIT: u32 = 0x100;
pub const GL_TRIANGLES: u32 = 0x0004;
pub const GL_DEPTH_TEST: u32 = 0x0B71;
pub const GL_CULL_FACE: u32 = 0x0B44;
pub const GL_BLEND: u32 = 0x0BE2;
pub const GL_SCISSOR_TEST: u32 = 0x0C11;
pub const GL_LEQUAL: u32 = 0x0203;
pub const GL_LESS: u32 = 0x0201;
pub const GL_SRC_ALPHA: u32 = 0x0302;
pub const GL_ONE_MINUS_SRC_ALPHA: u32 = 0x0303;
pub const GL_ONE: u32 = 1;
pub const GL_BACK: u32 = 0x0405;
pub const GL_CCW: u32 = 0x0901;
pub const GL_CW: u32 = 0x0900;
pub const GL_ARRAY_BUFFER: u32 = 0x8892;
pub const GL_ELEMENT_ARRAY_BUFFER: u32 = 0x8893;
pub const GL_STATIC_DRAW: u32 = 0x88E4;
pub const GL_DYNAMIC_DRAW: u32 = 0x88E8;
pub const GL_STREAM_DRAW: u32 = 0x88E0;
pub const GL_FLOAT: u32 = 0x1406;
pub const GL_UNSIGNED_BYTE: u32 = 0x1401;
pub const GL_UNSIGNED_SHORT: u32 = 0x1403;
pub const GL_UNSIGNED_INT: u32 = 0x1405;
pub const GL_TEXTURE_2D: u32 = 0x0DE1;
pub const GL_TEXTURE0: u32 = 0x84C0;
pub const GL_TEXTURE1: u32 = 0x84C1;
pub const GL_RGBA: u32 = 0x1908;
pub const GL_RED: u32 = 0x1903;
pub const GL_R8: u32 = 0x8229;
pub const GL_TEXTURE_2D_ARRAY: u32 = 0x8C1A;
pub const GL_RGBA8: u32 = 0x8058;
pub const GL_RGB: u32 = 0x1907;
pub const GL_BGRA: u32 = 0x80E1;
pub const GL_TEXTURE_MIN_FILTER: u32 = 0x2801;
pub const GL_TEXTURE_MAG_FILTER: u32 = 0x2800;
pub const GL_TEXTURE_WRAP_S: u32 = 0x2802;
pub const GL_TEXTURE_WRAP_T: u32 = 0x2803;
pub const GL_LINEAR: u32 = 0x2601;
pub const GL_LINEAR_MIPMAP_LINEAR: u32 = 0x2703;
pub const GL_NEAREST: u32 = 0x2600;
pub const GL_CLAMP_TO_EDGE: u32 = 0x812F;
pub const GL_REPEAT: u32 = 0x2901;
pub const GL_UNPACK_ALIGNMENT: u32 = 0x0CF5;
pub const GL_PACK_ALIGNMENT: u32 = 0x0D05;
pub const GL_FRAMEBUFFER_SRGB: u32 = 0x8DB9;
pub const GL_SCISSOR_BOX: u32 = 0x0C10;
// Shader enums
pub const GL_FRAGMENT_SHADER: u32 = 0x8B30;
pub const GL_VERTEX_SHADER: u32 = 0x8B31;
pub const GL_COMPILE_STATUS: u32 = 0x8B81;
pub const GL_LINK_STATUS: u32 = 0x8B82;
pub const GL_INFO_LOG_LENGTH: u32 = 0x8B84;

// ---------------------------------------------------------------- input
#[derive(Clone)]
pub struct Input {
    pub keys: [bool; 256],
    pub pressed: [bool; 256],
    pub released: [bool; 256],
    pub buttons: [bool; 3],
    pub b_pressed: [bool; 3],
    pub b_released: [bool; 3],
    pub mx: f32,
    pub my: f32,
    pub dx: f32,
    pub dy: f32,
    pub wheel: f32,
    pub chars: Vec<char>,
    pub captured: bool,
    pub quit: bool,
    pub focused: bool,
}

impl Input {
    pub fn new() -> Input {
        Input {
            keys: [false; 256],
            pressed: [false; 256],
            released: [false; 256],
            buttons: [false; 3],
            b_pressed: [false; 3],
            b_released: [false; 3],
            mx: 0.0,
            my: 0.0,
            dx: 0.0,
            dy: 0.0,
            wheel: 0.0,
            chars: Vec::new(),
            captured: false,
            quit: false,
            focused: true,
        }
    }
    pub fn down(&self, vk: usize) -> bool {
        vk < 256 && self.keys[vk]
    }
    pub fn hit(&self, vk: usize) -> bool {
        vk < 256 && self.pressed[vk]
    }
    pub fn end_frame(&mut self) {
        self.pressed = [false; 256];
        self.released = [false; 256];
        self.b_pressed = [false; 3];
        self.b_released = [false; 3];
        self.dx = 0.0;
        self.dy = 0.0;
        self.wheel = 0.0;
        self.chars.clear();
    }
}

pub static mut G_INPUT: Option<Input> = None;
static mut G_SIZE: (i32, i32) = (1280, 720);
static mut G_HWND: HWND = std::ptr::null_mut();

unsafe fn input_ref() -> &'static mut Input {
    let p = std::ptr::addr_of_mut!(G_INPUT);
    if (*p).is_none() {
        *p = Some(Input::new());
    }
    (*p).as_mut().unwrap()
}

static mut G_CAPMODE: u32 = 0;

extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if msg == 0x0200 && G_CAPMODE == 2 {
            // synthetic WM_MOUSEMOVE used by test automation / external tools: treat as relative delta
            let nx = (lp & 0xFFFF) as i16 as f32;
            let ny = ((lp >> 16) & 0xFFFF) as i16 as f32;
            let inp = input_ref();
            inp.dx += nx - inp.mx;
            inp.dy += ny - inp.my;
            inp.mx = nx;
            inp.my = ny;
            return 0;
        }
        let inp = input_ref();
        let inp: &mut Input = inp;
        match msg {
            0x0010 => {
                // WM_CLOSE
                inp.quit = true;
                PostQuitMessage(0);
                0
            }
            0x0100 | 0x0104 => {
                // WM_KEYDOWN / WM_SYSKEYDOWN
                let vk = wp & 0xFF;
                if vk < 256 {
                    if !inp.keys[vk] {
                        inp.pressed[vk] = true;
                    }
                    inp.keys[vk] = true;
                    
                }
                0
            }
            0x0101 | 0x0105 => {
                // WM_KEYUP / WM_SYSKEYUP
                let vk = wp & 0xFF;
                if vk < 256 {
                    inp.keys[vk] = false;
                    inp.released[vk] = true;
                }
                0
            }
            0x0102 => {
                // WM_CHAR
                if let Some(c) = char::from_u32(wp as u32) {
                    if c >= ' ' && c != '\u{7f}' {
                        inp.chars.push(c);
                    }
                }
                0
            }
            0x0200 => {
                // WM_MOUSEMOVE
                inp.mx = (lp & 0xFFFF) as i16 as f32;
                inp.my = ((lp >> 16) & 0xFFFF) as i16 as f32;
                0
            }
            0x0201 | 0x0202 | 0x0204 | 0x0205 => {
                // button down/up (left/right)
                let idx = if msg == 0x0201 || msg == 0x0202 { 0 } else { 1 };
                let down = msg == 0x0201 || msg == 0x0204;
                if down && !inp.buttons[idx] {
                    inp.b_pressed[idx] = true;
                }
                if !down && inp.buttons[idx] {
                    inp.b_released[idx] = true;
                }
                inp.buttons[idx] = down;
                if msg == 0x0201 || msg == 0x0204 {
                    inp.mx = (lp & 0xFFFF) as i16 as f32;
                    inp.my = ((lp >> 16) & 0xFFFF) as i16 as f32;
                }
                0
            }
            0x020A => {
                // WM_MOUSEWHEEL
                let d = ((wp >> 16) & 0xFFFF) as i16 as f32 / 120.0;
                inp.wheel += d;
                0
            }
            0x0020 | 0x0021 => {
                // WM_SETCURSOR
                0
            }
            0x0007 => {
                // WM_SETFOCUS
                inp.focused = true;
                0
            }
            0x0008 => {
                // WM_KILLFOCUS
                inp.focused = false;
                for k in inp.keys.iter_mut() {
                    *k = false;
                }
                inp.buttons = [false; 3];
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

pub struct Platform {
    pub hwnd: HWND,
    pub hdc: HDC,
    pub hglrc: HGLRC,
    pub width: i32,
    pub height: i32,
    pub core: bool,
    pub gl_version: String,
    pub gl_renderer: String,
    pub last_time: f64,
    pub freq: i64,
    pub start_time: f64,
    pub cursor_locked: bool,
    pub cursor_center: (i32, i32),
    pub mouse_x: f32,
    pub mouse_y: f32,
}

unsafe impl Send for Platform {}

impl Platform {
    pub fn now(&self) -> f64 {
        unsafe {
            let mut li = LARGE_INTEGER { QuadPart: 0 };
            QueryPerformanceCounter(&mut li);
            li.QuadPart as f64 / self.freq as f64
        }
    }
    pub fn open(&mut self, title: &str, w: i32, h: i32) -> Result<(), String> {
        unsafe {
            let hinst = GetModuleHandleW(std::ptr::null());
            G_INPUT = Some(Input::new());
            let cls = wide("OldGameWindow");
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: 0x0020 | 0x0001 | 0x0002, // CS_OWNDC | CS_VREDRAW | CS_HREDRAW
                lpfnWndProc: Some(wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinst,
                hIcon: std::ptr::null_mut(),
                hCursor: LoadCursorW(std::ptr::null_mut(), 32512 as *const u16),
                hbrBackground: std::ptr::null_mut(),
                lpszMenuName: std::ptr::null(),
                lpszClassName: cls.as_ptr(),
                hIconSm: std::ptr::null_mut(),
            };
            RegisterClassExW(&wc);
            let style = 0x00CF0000u32; // WS_OVERLAPPEDWINDOW
            let mut r = RECT { left: 0, top: 0, right: w, bottom: h };
            AdjustWindowRect(&mut r, style, 0);
            let sw = GetSystemMetrics(0);
            let sh = GetSystemMetrics(1);
            let ww = (r.right - r.left).min(sw - 40);
            let wh = (r.bottom - r.top).min(sh - 80);
            let title_w = wide(title);
            let hwnd = CreateWindowExW(
                0, cls.as_ptr(), title_w.as_ptr(), style, (sw - ww) / 2, (sh - wh) / 2, ww, wh,
                std::ptr::null_mut(), std::ptr::null_mut(), hinst, std::ptr::null_mut(),
            );
            if hwnd.is_null() {
                return Err("CreateWindowExW failed".into());
            }
            let hdc = GetDC(hwnd);
            let mut pfd: PIXELFORMATDESCRIPTOR = std::mem::zeroed();
            pfd.nSize = std::mem::size_of::<PIXELFORMATDESCRIPTOR>() as u16;
            pfd.nVersion = 1;
            pfd.dwFlags = 0x00000004 | 0x00000020 | 0x00000001; // DRAW_TO_WINDOW | SUPPORT_OPENGL | DOUBLEBUFFER
            pfd.iPixelType = 0;
            pfd.cColorBits = 32;
            pfd.cDepthBits = 24;
            pfd.cStencilBits = 0;
            pfd.iLayerType = 0;
            let fmt = ChoosePixelFormat(hdc, &pfd);
            if fmt == 0 {
                return Err("ChoosePixelFormat failed".into());
            }
            if SetPixelFormat(hdc, fmt, &pfd) == 0 {
                return Err("SetPixelFormat failed".into());
            }
            let mut hglrc = wglCreateContext(hdc);
            if hglrc.is_null() {
                return Err("wglCreateContext failed".into());
            }
            wglMakeCurrent(hdc, hglrc);
            let mut core = false;
            // Try to upgrade to an OpenGL 3.3 core context for modern shaders
            let p_create = load_proc("wglCreateContextAttribsARB");
            if !p_create.is_null() {
                let f: extern "system" fn(HDC, HGLRC, *const i32) -> HGLRC = std::mem::transmute(p_create);
                let attribs: [i32; 7] = [0x2091, 3, 0x2092, 3, 0x9126, 0x00000001, 0];
                let newctx = f(hdc, std::ptr::null_mut(), attribs.as_ptr());
                if !newctx.is_null() {
                    wglMakeCurrent(hdc, newctx);
                    wglDeleteContext(hglrc);
                    hglrc = newctx;
                    core = true;
                }
            }
            if let Err(e) = init_gl_procs() {
                let ver = if glGetString(0x1F02).is_null() { "?".to_string() } else { std::ffi::CStr::from_ptr(glGetString(0x1F02) as *const i8).to_string_lossy().to_string() };
                let rend = if glGetString(0x1F01).is_null() { "?".to_string() } else { std::ffi::CStr::from_ptr(glGetString(0x1F01) as *const i8).to_string_lossy().to_string() };
                return Err(format!("{e} (GL {ver} / {rend}, core={core})"));
            }
            ShowWindow(hwnd, 5);
            UpdateWindow(hwnd);
            SetFocus(hwnd);
            let mut li = LARGE_INTEGER { QuadPart: 0 };
            QueryPerformanceFrequency(&mut li);
            let freq = li.QuadPart;
            let ver = std::ffi::CStr::from_ptr(glGetString(0x1F02) as *const i8).to_string_lossy().to_string();
            let rend = std::ffi::CStr::from_ptr(glGetString(0x1F01) as *const i8).to_string_lossy().to_string();
            G_INPUT = Some(Input::new());
            G_HWND = hwnd;
            G_SIZE = (w, h);
            *self = Platform {
                hwnd,
                hdc,
                hglrc,
                width: w,
                height: h,
                core,
                gl_version: ver,
                gl_renderer: rend,
                last_time: 0.0,
                freq,
                start_time: 0.0,
                cursor_locked: false,
                cursor_center: (w / 2, h / 2),
                mouse_x: (w / 2) as f32,
                mouse_y: (h / 2) as f32,
            };
            self.start_time = self.now();
            self.last_time = self.start_time;
            Ok(())
        }
    }
    pub fn input(&mut self) -> &'static mut Input {
        unsafe { input_ref() }
    }
    pub fn pump(&mut self) {
        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, 1) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            GetClientRect(self.hwnd, &mut rc);
            let w = rc.right - rc.left;
            let h = rc.bottom - rc.top;
            if w > 0 && h > 0 && (w != self.width || h != self.height) {
                self.width = w;
                self.height = h;
            }
            self.cursor_center = (self.width / 2, self.height / 2);
            // Mouse delta while captured
            let inp = input_ref();
            if self.cursor_locked && G_CAPMODE == 1 {
                let mut pt = POINT { x: 0, y: 0 };
                let mut ctr = POINT { x: self.width / 2, y: self.height / 2 };
                ClientToScreen(self.hwnd, &mut ctr);
                GetCursorPos(&mut pt);
                let dx = (pt.x - ctr.x) as f32;
                let dy = (pt.y - ctr.y) as f32;
                if dx != 0.0 || dy != 0.0 {
                    inp.dx += dx;
                    inp.dy += dy;
                    SetCursorPos(ctr.x, ctr.y);
                }
            }
        }
    }
    pub fn begin_frame(&mut self) -> f32 {
        let t = self.now();
        let mut dt = (t - self.last_time) as f32;
        self.last_time = t;
        if dt > 0.1 {
            dt = 0.1;
        }
        if dt < 0.0 {
            dt = 0.0;
        }
        dt
    }
    pub fn swap(&self) {
        unsafe {
            SwapBuffers(self.hdc);
        }
    }
    pub fn set_capture(&mut self, locked: bool) {
        unsafe {
            self.cursor_locked = locked;
            let inp = input_ref();
            inp.captured = locked;
            if locked {
                if G_CAPMODE != 2 {
                    G_CAPMODE = 1;
                    let mut ctr = POINT { x: self.width / 2, y: self.height / 2 };
                    ClientToScreen(self.hwnd, &mut ctr);
                    SetCursorPos(ctr.x, ctr.y);
                }
                SetCapture(self.hwnd);
            } else {
                if G_CAPMODE != 2 {
                    G_CAPMODE = 0;
                }
                ReleaseCapture();
            }
        }
    }
    /// 1 = cursor lock with OS cursor recentering (normal play), 2 = message-driven look (automation)
    pub fn set_capmode(&mut self, m: u32) {
        unsafe {
            G_CAPMODE = m;
        }
    }
    pub fn raw_mouse(&self) -> (f32, f32) {
        unsafe {
            let inp = input_ref();
            (inp.mx, inp.my)
        }
    }
    pub fn is_focused(&self) -> bool {
        unsafe { input_ref().focused }
    }
    pub fn set_title(&self, title: &str) {
        unsafe {
            let t = wide(title);
            SetWindowTextW(self.hwnd, t.as_ptr());
        }
    }
}

pub fn capmode() -> u32 {
    unsafe { G_CAPMODE }
}

pub fn send_wheel(d: f32) {
    unsafe {
        let inp = input_ref();
        inp.wheel += d;
    }
}

pub fn message_box(title: &str, text: &str) {
    unsafe {
        let t = wide(title);
        let x = wide(text);
        MessageBoxW(std::ptr::null_mut(), x.as_ptr(), t.as_ptr(), 0x10);
    }
}

// ---------------------------------------------------------------- audio (software mixer -> waveOut)
#[repr(C)]
struct WAVEFORMATEX {
    wFormatTag: u16,
    nChannels: u16,
    nSamplesPerSec: u32,
    nAvgBytesPerSec: u32,
    nBlockAlign: u16,
    wBitsPerSample: u16,
    cbSize: u16,
}
#[repr(C)]
struct WAVEHDR {
    lpData: *mut u8,
    dwBufferLength: u32,
    dwBytesRecorded: u32,
    dwUser: usize,
    dwFlags: u32,
    dwLoops: u32,
    lpNext: *mut WAVEHDR,
    reserved: usize,
}
#[link(name = "winmm")]
extern "system" {
    fn waveOutOpen(h: *mut HANDLE, device: u32, fmt: *const WAVEFORMATEX, cb: usize, inst: usize, flags: u32) -> u32;
    fn waveOutPrepareHeader(h: HANDLE, hdr: *mut WAVEHDR, sz: u32) -> u32;
    fn waveOutWrite(h: HANDLE, hdr: *mut WAVEHDR, sz: u32) -> u32;
    fn waveOutReset(h: HANDLE) -> u32;
    fn waveOutClose(h: HANDLE) -> u32;
    fn waveOutUnprepareHeader(h: HANDLE, hdr: *mut WAVEHDR, sz: u32) -> u32;
}

pub const AUDIO_RATE: u32 = 44100;

#[derive(Clone)]
pub struct Sound {
    pub samples: Arc<Vec<f32>>,
    pub rate: u32,
}

pub struct Voice {
    pub snd: Sound,
    pub pos: f64,
    pub vol: f32,
    pub looped: bool,
    pub tag: u32,
    pub fade: f32,
}

pub struct Mixer {
    pub voices: Vec<Voice>,
    pub master: f32,
}

static MIXER: Mutex<Option<Mixer>> = Mutex::new(None);

pub struct Audio {
    pub sounds: std::collections::HashMap<String, Sound>,
}

impl Audio {
    pub fn new() -> Audio {
        {
            let mut g = MIXER.lock().unwrap();
            if g.is_none() {
                *g = Some(Mixer { voices: Vec::new(), master: 0.9 });
            }
        }
        std::thread::spawn(|| audio_thread());
        Audio { sounds: std::collections::HashMap::new() }
    }
    pub fn load_dir(&mut self, dir: &std::path::Path) {
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.flatten() {
                let p = e.path();
                if let Some(ext) = p.extension() {
                    if ext.to_string_lossy().eq_ignore_ascii_case("wav") {
                        let name = p.file_stem().unwrap().to_string_lossy().to_string();
                        if let Some(s) = load_wav(&p) {
                            self.sounds.insert(name, s);
                        }
                    }
                }
            }
        }
    }
    pub fn play(&self, name: &str, vol: f32) {
        if let Some(s) = self.sounds.get(name) {
            let mut g = MIXER.lock().unwrap();
            if let Some(m) = g.as_mut() {
                if m.voices.len() > 24 {
                    m.voices.remove(0);
                }
                m.voices.push(Voice { snd: s.clone(), pos: 0.0, vol, looped: false, tag: 0, fade: 0.0 });
            }
        }
    }
    pub fn play_loop(&self, name: &str, vol: f32, tag: u32) {
        if let Some(s) = self.sounds.get(name) {
            let mut g = MIXER.lock().unwrap();
            if let Some(m) = g.as_mut() {
                m.voices.retain(|v| v.tag != tag);
                m.voices.push(Voice { snd: s.clone(), pos: 0.0, vol, looped: true, tag, fade: 0.0 });
            }
        }
    }
    pub fn stop_tag(&self, tag: u32) {
        let mut g = MIXER.lock().unwrap();
        if let Some(m) = g.as_mut() {
            m.voices.retain(|v| v.tag != tag);
        }
    }
    pub fn has(&self, name: &str) -> bool {
        self.sounds.contains_key(name)
    }
}

fn load_wav(path: &std::path::Path) -> Option<Sound> {
    let b = std::fs::read(path).ok()?;
    if b.len() < 44 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return None;
    }
    let mut pos = 12usize;
    let mut rate = 44100u32;
    let mut channels = 1u16;
    let mut bits = 16u16;
    let mut data: Option<&[u8]> = None;
    while pos + 8 <= b.len() {
        let id = &b[pos..pos + 4];
        let sz = u32::from_le_bytes([b[pos + 4], b[pos + 5], b[pos + 6], b[pos + 7]]) as usize;
        let body = pos + 8;
        if id == b"fmt " && body + 16 <= b.len() {
            channels = u16::from_le_bytes([b[body + 2], b[body + 3]]);
            rate = u32::from_le_bytes([b[body + 4], b[body + 5], b[body + 6], b[body + 7]]);
            bits = u16::from_le_bytes([b[body + 14], b[body + 15]]);
        } else if id == b"data" {
            let end = (body + sz).min(b.len());
            data = Some(&b[body..end]);
            break;
        }
        pos = body + sz + (sz & 1);
    }
    let d = data?;
    let ch = channels.max(1) as usize;
    let mut out = Vec::new();
    if bits == 16 {
        let n = d.len() / 2 / ch;
        out.reserve(n);
        for i in 0..n {
            let mut s = 0.0f32;
            for c in 0..ch {
                let o = (i * ch + c) * 2;
                s += i16::from_le_bytes([d[o], d[o + 1]]) as f32 / 32768.0;
            }
            out.push(s / ch as f32);
        }
    } else if bits == 8 {
        let n = d.len() / ch;
        for i in 0..n {
            let mut s = 0.0f32;
            for c in 0..ch {
                s += (d[i * ch + c] as f32 - 128.0) / 128.0;
            }
            out.push(s / ch as f32);
        }
    } else {
        return None;
    }
    Some(Sound { samples: Arc::new(out), rate })
}

fn audio_thread() {
    unsafe {
        let fmt = WAVEFORMATEX {
            wFormatTag: 1,
            nChannels: 1,
            nSamplesPerSec: AUDIO_RATE,
            nAvgBytesPerSec: AUDIO_RATE * 2,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let mut h: HANDLE = std::ptr::null_mut();
        if waveOutOpen(&mut h, 0xFFFFFFFF, &fmt, 0, 0, 0) != 0 {
            return;
        }
        const N: usize = 1024;
        let mut bufs: Vec<Vec<i16>> = (0..4).map(|_| vec![0i16; N]).collect();
        let mut hdrs: Vec<Box<WAVEHDR>> = (0..4)
            .map(|i| {
                Box::new(WAVEHDR {
                    lpData: bufs[i].as_mut_ptr() as *mut u8,
                    dwBufferLength: (N * 2) as u32,
                    dwBytesRecorded: 0,
                    dwUser: 0,
                    dwFlags: 0,
                    dwLoops: 0,
                    lpNext: std::ptr::null_mut(),
                    reserved: 0,
                })
            })
            .collect();
        for hdr in hdrs.iter_mut() {
            waveOutPrepareHeader(h, &mut **hdr, std::mem::size_of::<WAVEHDR>() as u32);
        }
        let mut next = 0usize;
        let mut mixbuf = vec![0.0f32; N];
        loop {
            let hdr = &mut hdrs[next];
            if (hdr.dwFlags & 0x00000001) == 0 {
                // not yet played: wait
                Sleep(4);
                continue;
            }
            // mix
            for s in mixbuf.iter_mut() {
                *s = 0.0;
            }
            {
                let mut g = MIXER.lock().unwrap();
                if let Some(m) = g.as_mut() {
                    let master = m.master;
                    let mut i = 0;
                    while i < m.voices.len() {
                        let v = &mut m.voices[i];
                        let len = v.snd.samples.len();
                        if len == 0 {
                            m.voices.remove(i);
                            continue;
                        }
                        let step = v.snd.rate as f64 / AUDIO_RATE as f64;
                        let mut ended = false;
                        for o in 0..N {
                            let ip = v.pos as usize;
                            if ip >= len {
                                if v.looped {
                                    v.pos = v.pos % len as f64;
                                } else {
                                    ended = true;
                                    break;
                                }
                            }
                            let ip = v.pos as usize;
                            let frac = (v.pos - ip as f64) as f32;
                            let a = v.snd.samples[ip];
                            let b = v.snd.samples[(ip + 1) % len];
                            mixbuf[o] += (a + (b - a) * frac) * v.vol;
                            v.pos += step;
                        }
                        if ended {
                            m.voices.remove(i);
                        } else {
                            i += 1;
                        }
                    }
                    for o in 0..N {
                        bufs[next][o] = (mixbuf[o] * master).clamp(-1.0, 1.0).mul_add(32767.0, 0.0) as i16;
                    }
                }
            }
            hdr.dwFlags &= !0x00000001;
            hdr.dwBufferLength = (N * 2) as u32;
            waveOutWrite(h, &mut **hdr, std::mem::size_of::<WAVEHDR>() as u32);
            next = (next + 1) % 4;
            Sleep(4);
        }
    }
}
