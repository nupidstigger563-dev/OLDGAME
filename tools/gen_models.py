"""Generate src/gentbl.rs — static procedural models (build pieces, deployables, small crates)
as binary vertex/index tables embedded in the executable.

Vertex layout matches gl.rs VSTRIDE=13: pos3, normal3, color4, uv2, layer.
Run after editing the shapes below.
"""
import math, os, struct

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(os.path.dirname(HERE), "src")

L_BARK, L_LEAF, L_ROCK, L_METAL, L_WOOD, L_STONE, L_SKIN, L_CLOTH, L_ARN = range(9)

class MB:
    def __init__(self):
        self.v = []
        self.i = []
    def vert(self, p, n, c, uv, layer):
        idx = len(self.v) // 13
        self.v += [p[0], p[1], p[2], n[0], n[1], n[2], c[0], c[1], c[2], c[3], uv[0], uv[1], float(layer)]
        return idx
    def tri(self, a, b, c, col, layer, uva=(0,0), uvb=(1,0), uvc=(0,1)):
        ax, ay, az = a; bx, by, bz = b; cx, cy, cz = c
        ux, uy, uz = bx-ax, by-ay, bz-az
        vx, vy, vz = cx-ax, cy-ay, cz-az
        nx, ny, nz = uy*vz-uz*vy, uz*vx-ux*vz, ux*vy-uy*vx
        l = math.sqrt(nx*nx+ny*ny+nz*nz) or 1.0
        n = (nx/l, ny/l, nz/l)
        i0 = self.vert(a, n, col, uva, layer)
        i1 = self.vert(b, n, col, uvb, layer)
        i2 = self.vert(c, n, col, uvc, layer)
        self.i += [i0, i1, i2]
    def quad(self, a, b, c, d, col, layer, uv=(0,0,1,1)):
        # a,b,c,d CCW seen from the front
        u0, v0, u1, v1 = uv
        self.tri(a, b, c, col, layer, (u0,v0), (u1,v0), (u1,v1))
        self.tri(a, c, d, col, layer, (u0,v0), (u1,v1), (u0,v1))
    def box(self, c, h, col, layer, uvscale=1.0):
        x, y, z = c; hx, hy, hz = h
        def p(sx, sy, sz): return (x+sx*hx, y+sy*hy, z+sz*hz)
        def sh(f): return (col[0]*f, col[1]*f, col[2]*f, col[3])
        uvs = uvscale
        # +Z
        self.quad(p(-1,-1,1), p(1,-1,1), p(1,1,1), p(-1,1,1), sh(1.0), layer, (0,0,uvs,uvs))
        # -Z
        self.quad(p(1,-1,-1), p(-1,-1,-1), p(-1,1,-1), p(1,1,-1), sh(0.86), layer, (0,0,uvs,uvs))
        # +X
        self.quad(p(1,-1,1), p(1,-1,-1), p(1,1,-1), p(1,1,1), sh(0.93), layer, (0,0,uvs,uvs))
        # -X
        self.quad(p(-1,-1,-1), p(-1,-1,1), p(-1,1,1), p(-1,1,-1), sh(0.93), layer, (0,0,uvs,uvs))
        # +Y
        self.quad(p(-1,1,1), p(1,1,1), p(1,1,-1), p(-1,1,-1), sh(1.06), layer, (0,0,uvs,uvs))
        # -Y
        self.quad(p(-1,-1,-1), p(1,-1,-1), p(1,-1,1), p(-1,-1,1), sh(0.7), layer, (0,0,uvs,uvs))

W = 3.0  # piece width
H = 3.0  # wall height
T = 0.12 # wall thickness

def foundation():
    mb = MB()
    # 3x3 slab top at y=0 (slightly above to avoid z-fight with terrain), bottom at y=-0.35
    mb.box((0, -0.17, 0), (W/2, 0.17, W/2), (1,1,1,1), L_WOOD, 1.5)
    return mb

def foundation_tri():
    mb = MB()
    # right iso triangle: vertices at (-1.5,0,1.5) (1.5,0,1.5) (1.5,0,-1.5)
    a=(-1.5,0.0,-1.5); b=(1.5,0.0,-1.5); c=(-1.5,0.0,1.5)
    # top (normal +Y): order so normal points up: a->c->b
    col=(1,1,1.06,1)
    mb.tri((a[0],0,a[2]), (c[0],0,c[2]), (b[0],0,b[2]), col, L_WOOD, (0,0),(0,1),(1,0))
    bot=(1,1,0.7,1)
    mb.tri((b[0],-0.34,b[2]), (c[0],-0.34,c[2]), (a[0],-0.34,a[2]), bot, L_WOOD, (0,0),(0,1),(1,0))
    # sides
    mb.quad((a[0],-0.34,a[2]), (b[0],-0.34,b[2]), (b[0],0,b[2]), (a[0],0,a[2]), (0.86,0.86,0.86,1), L_WOOD)
    mb.quad((c[0],-0.34,c[2]), (a[0],-0.34,a[2]), (a[0],0,a[2]), (c[0],0,c[2]), (0.93,0.93,0.93,1), L_WOOD)
    mb.quad((b[0],-0.34,b[2]), (c[0],-0.34,c[2]), (c[0],0,c[2]), (b[0],0,b[2]), (0.93,0.93,0.93,1), L_WOOD)
    return mb

def floor():
    mb = MB()
    # ceiling/floor piece: slab from y=-0.12..0.12 with a frame so it reads as a floor
    mb.box((0, 0.0, 0), (W/2, 0.1, W/2), (1,1,1,1), L_WOOD, 1.5)
    return mb

def floor_tri():
    mb = MB()
    a=(-1.5,-1.5); b=(1.5,-1.5); c=(-1.5,1.5)
    mb.tri((a[0],0.16,a[1]),(c[0],0.16,c[1]),(b[0],0.16,b[1]),(1,1,1.06,1),L_WOOD,(0,0),(0,1),(1,0))
    mb.tri((b[0],-0.1,b[1]),(c[0],-0.1,c[1]),(a[0],-0.1,a[1]),(1,1,0.6,1),L_WOOD)
    mb.quad((a[0],-0.1,a[1]),(b[0],-0.1,b[1]),(b[0],0.16,b[1]),(a[0],0.16,a[1]),(0.86,0.86,0.86,1),L_WOOD)
    mb.quad((c[0],-0.1,c[1]),(a[0],-0.1,a[1]),(a[0],0.16,a[1]),(c[0],0.16,c[1]),(0.93,0.93,0.93,1),L_WOOD)
    mb.quad((b[0],-0.1,b[1]),(c[0],-0.1,c[1]),(c[0],0.16,c[1]),(b[0],0.16,b[1]),(0.93,0.93,0.93,1),L_WOOD)
    return mb

def wall():
    mb = MB()
    # wall from y=0 to 3, thickness 0.24, along X at z=0
    mb.box((0, H/2, 0), (W/2, H/2, T), (1,1,1,1), L_WOOD, 1.5)
    # trim posts
    for sx in (-1, 1):
        mb.box((sx*(W/2-0.08), H/2, 0), (0.08, H/2, T+0.05), (1,1,1,1), L_WOOD, 1.5)
    mb.box((0, H-0.1, 0), (W/2, 0.1, T+0.05), (1,1,1,1), L_WOOD, 1.5)
    mb.box((0, 0.1, 0), (W/2, 0.1, T+0.05), (1,1,1,1), L_WOOD, 1.5)
    return mb

def doorway():
    mb = MB()
    # left & right posts + top lintel
    mb.box((-W/2+0.3, H/2, 0), (0.3, H/2, T), (1,1,1,1), L_WOOD, 1.5)
    mb.box((W/2-0.3, H/2, 0), (0.3, H/2, T), (1,1,1,1), L_WOOD, 1.5)
    mb.box((0, H-0.32, 0), (W/2-0.6, 0.32, T), (1,1,1,1), L_WOOD, 1.5)
    return mb

def window():
    mb = MB()
    mb.box((-W/2+0.3, H/2, 0), (0.3, H/2, T), (1,1,1,1), L_WOOD, 1.5)
    mb.box((W/2-0.3, H/2, 0), (0.3, H/2, T), (1,1,1,1), L_WOOD, 1.5)
    mb.box((0, H-0.3, 0), (W/2-0.6, 0.3, T), (1,1,1,1), L_WOOD, 1.5)
    mb.box((0, 0.45, 0), (W/2-0.6, 0.45, T), (1.0,1.0,1.0,1), L_WOOD, 1.5)
    # window bars (metal)
    for i in range(3):
        mb.box((-0.6+i*0.6, 1.95, 0), (0.035, 1.05, 0.035), (0.72,0.74,0.8,1), L_METAL, 1.0)
    mb.box((0, 1.95, 0), (W/2-0.6, 0.035, 0.035), (0.72,0.74,0.8,1), L_METAL, 1.0)
    return mb

def ramp():
    mb = MB()
    # triangle prism rising from z=-1.5 (y=0) to z=+1.5 (y=3)
    col=(1,1,1.0,1)
    a=(-W/2,0.0,-W/2); b=(W/2,0.0,-W/2); c=(W/2,H,W/2); d=(-W/2,H,W/2)
    mb.quad(a,b,c,d,col,L_WOOD,(0,0,1,1.5))
    # side walls
    mb.tri((-W/2,0,-W/2),(-W/2,H,W/2),(-W/2,0,W/2),(0.86,0.86,0.86,1),L_WOOD)
    mb.tri((W/2,0,-W/2),(W/2,0,W/2),(W/2,H,W/2),(0.86,0.86,0.86,1),L_WOOD)
    # underside
    mb.quad((-W/2,0.26,-W/2),(-W/2,0.26,W/2),(W/2,0.26,W/2),(W/2,0.26,-W/2),(0.7,0.7,0.7,1),L_WOOD)
    return mb

def roof():
    mb = MB()
    # sloped roof from y=3 at z=-1.5 down to y=0.6 at z=+1.5? Simple angled slab.
    # Build as a tilted box-like slab using quads.
    l=-W/2; r=W/2
    z0=-W/2; z1=W/2
    y0=0.0; y1=1.47   # ~26 degree slope
    a=(l,y0+0.1,z0); b=(r,y0+0.1,z0); c=(r,y1+0.1,z1); d=(l,y1+0.1,z1)
    mb.quad(a,b,c,d,(1,1,1.06,1),L_WOOD,(0,0,1.5,1.5))
    a2=(l,y0,z0); b2=(r,y0,z0); c2=(r,y1,z1); d2=(l,y1,z1)
    mb.quad(b2,a2,d2,c2,(0.72,0.72,0.72,1),L_WOOD)
    # gable ends
    mb.tri((l,y0,z0),(l,y0,z1),(l,y1,z1),(0.86,0.86,0.86,1),L_WOOD)
    mb.tri((r,y0,z0),(r,y1,z1),(r,y0,z1),(0.86,0.86,0.86,1),L_WOOD)
    mb.quad((l,y0,z0),(r,y0,z0),(r,y0,z1),(l,y0,z1),(0.7,0.7,0.7,1),L_WOOD)
    return mb

def steps():
    mb = MB()
    # 6 steps rising to 3m over 3m depth; each step is a box
    n=6
    for i in range(n):
        top=(i+1)*H/n
        # each box runs from z start to end; front at z=-1.5 + i*stepdepth
        z0=-W/2 + i*(W/n)
        zc=(z0 + W/2)/2
        hz=(W/2 - z0)/2
        mb.box((0, top/2, zc), (W/2, top/2, hz), (1,1,1,1), L_WOOD, 1.5)
    return mb

# ---------------------------------------------------------------- deployables
def dep_campfire():
    mb = MB()
    # ring of stones
    for i in range(8):
        a=i/8*math.tau
        mb.box((math.cos(a)*0.55, 0.1, math.sin(a)*0.55), (0.16, 0.12, 0.16), (0.8,0.8,0.82,1), L_ROCK)
    # logs
    for i in range(4):
        a=i/4*math.pi
        # slanted logs meeting at centre
        p0=(math.cos(a)*0.4, 0.08, math.sin(a)*0.4)
        p1=(-math.cos(a)*0.4+0.1, 0.52, -math.sin(a)*0.4)
        add_limb(mb, p0, p1, 0.06, 0.05, 5, (0.55,0.4,0.26,1), L_BARK)
    # embers
    mb.box((0,0.08,0),(0.21,0.05,0.21),(1.0,0.45,0.16,1),L_ROCK)
    return mb

def dep_furnace():
    mb = MB()
    # stone box 1.2w x 1.5h x 1.2d with a chimney
    mb.box((0, 0.75, 0), (0.6, 0.75, 0.6), (0.9,0.9,0.9,1), L_STONE, 1.5)
    mb.box((0, 1.5, 0), (0.62, 0.06, 0.62), (0.8,0.8,0.8,1), L_STONE, 1.5)
    mb.box((0, 1.85, -0.2), (0.22, 0.4, 0.22), (0.82,0.82,0.82,1), L_STONE, 1.5)
    # mouth
    mb.box((0, 0.45, 0.61), (0.3, 0.3, 0.03), (0.08,0.07,0.06,1), L_STONE, 1.0)
    return mb

def dep_box():
    mb = MB()
    mb.box((0, 0.42, 0), (0.55, 0.42, 0.42), (0.95,0.82,0.62,1), L_WOOD, 1.5)
    for sx in (-1,1):
        mb.box((sx*0.55, 0.42, 0), (0.05, 0.44, 0.45), (0.8,0.68,0.5,1), L_WOOD, 1.2)
    mb.box((0, 0.85, 0), (0.6, 0.05, 0.46), (0.8,0.68,0.5,1), L_WOOD, 1.2)
    mb.box((0, 0.45, 0.43), (0.12, 0.1, 0.03), (0.72,0.6,0.42,1), L_WOOD, 1.0)
    return mb

def dep_bag():
    mb = MB()
    mb.box((0, 0.12, 0), (0.42, 0.12, 0.95), (0.96,0.88,0.68,1), L_CLOTH, 1.5)
    mb.box((0, 0.26, 0), (0.36, 0.05, 0.9), (1.05,0.96,0.75,1), L_CLOTH, 1.5)
    add_cyl(mb, (0,0.14,-0.98), 0.0, 0.2, 0.2, 0.2, 8, (0.86,0.78,0.6,1), L_CLOTH, True)
    return mb

def dep_workbench():
    mb = MB()
    # table
    mb.box((0, 0.9, 0), (0.95, 0.07, 0.5), (0.95,0.78,0.56,1), L_WOOD, 1.5)
    for sx in (-1,1):
        for sz in (-1,1):
            mb.box((sx*0.85, 0.45, sz*0.42), (0.06, 0.45, 0.06), (0.74,0.58,0.38,1), L_WOOD, 1.2)
    mb.box((0, 0.45, -0.44), (0.85, 0.04, 0.04), (0.74,0.58,0.38,1), L_WOOD, 1.2)
    # vise / tool details
    mb.box((0.55, 1.05, 0.1), (0.14, 0.1, 0.12), (0.45,0.48,0.52,1), L_METAL, 1.0)
    mb.box((-0.45, 0.99, -0.1), (0.16, 0.03, 0.14), (0.5,0.5,0.54,1), L_METAL, 1.0)
    return mb

def dep_cupboard():
    mb = MB()
    mb.box((0, 1.0, 0), (0.45, 1.0, 0.32), (1.0,0.9,0.68,1), L_WOOD, 1.5)
    mb.box((0, 2.02, 0), (0.5, 0.04, 0.36), (0.8,0.68,0.5,1), L_WOOD, 1.2)
    mb.box((0, 0.04, 0), (0.5, 0.05, 0.36), (0.8,0.68,0.5,1), L_WOOD, 1.2)
    mb.box((0.47, 1.1, 0), (0.03, 0.18, 0.2), (0.55,0.55,0.6,1), L_METAL, 1.0)
    return mb

def dep_door():
    mb = MB()
    # hinged at x=-0.55 (left edge), panel from x=0..0.55
    mb.box((0.55, 1.45, 0), (0.5, 1.45, 0.06), (1.0,0.86,0.64,1), L_WOOD, 1.5)
    for y in (0.4, 1.45, 2.5):
        mb.box((0.55, y, 0.0), (0.52, 0.08, 0.09), (0.8,0.66,0.46,1), L_WOOD, 1.2)
    mb.box((1.0, 1.45, 0.08), (0.05, 0.1, 0.04), (0.6,0.62,0.66,1), L_METAL, 1.0)
    return mb

def dep_deploy():
    mb = MB()
    mb.box((0, 0.4, 0), (0.5, 0.4, 0.5), (0.9,0.82,0.66,1), L_WOOD, 1.5)
    return mb

def dep_crate():
    mb = MB()
    mb.box((0, 0.22, 0), (0.24, 0.22, 0.24), (0.95,0.8,0.56,1), L_WOOD, 1.2)
    mb.box((0, 0.44, 0), (0.26, 0.03, 0.26), (0.78,0.64,0.44,1), L_WOOD, 1.2)
    return mb

def dep_crate_small():
    mb = MB()
    mb.box((0, 0.14, 0), (0.16, 0.14, 0.16), (0.95,0.82,0.58,1), L_WOOD, 1.2)
    return mb

def cube_unit():
    mb = MB()
    mb.box((0, 0, 0), (0.5, 0.5, 0.5), (1,1,1,1), L_WOOD, 1.0)
    return mb

# helpers (also useful for more complex props)
def add_cyl(mb, c, y0, y1, r0, r1, seg, col, layer, cap):
    base = len(mb.v)//13
    for i in range(seg+1):
        a=i/seg*math.tau
        s, cc = math.sin(a), math.cos(a)
        slope=(r0-r1)/max(abs(y1-y0),1e-4)
        nx, ny, nz = cc, slope, s
        l=math.sqrt(nx*nx+ny*ny+nz*nz)
        n=(nx/l, ny/l, nz/l)
        u=i/seg
        mb.vert((c[0]+cc*r1, c[1]+y1, c[2]+s*r1), n, col, (u*2.0, 1.0), layer)
        mb.vert((c[0]+cc*r0, c[1]+y0, c[2]+s*r0), n, col, (u*2.0, 0.0), layer)
    for i in range(seg):
        a=base+i*2
        mb.i += [a, a+1, a+2, a+2, a+1, a+3]
    if cap:
        top=(c[0], c[1]+y1, c[2])
        for i in range(seg):
            a=i/seg*math.tau; b=(i+1)/seg*math.tau
            mb.tri(top, (top[0]+math.cos(a)*r1, top[1], top[2]+math.sin(a)*r1), (top[0]+math.cos(b)*r1, top[1], top[2]+math.sin(b)*r1), col, layer)
        bot=(c[0], c[1]+y0, c[2])
        for i in range(seg):
            a=i/seg*math.tau; b=(i+1)/seg*math.tau
            mb.tri(bot, (bot[0]+math.cos(b)*r0, bot[1], bot[2]+math.sin(b)*r0), (bot[0]+math.cos(a)*r0, bot[1], bot[2]+math.sin(a)*r0), col, layer)

def add_limb(mb, a, b, ra, rb, seg, col, layer):
    dx, dy, dz = b[0]-a[0], b[1]-a[1], b[2]-a[2]
    ln = math.sqrt(dx*dx+dy*dy+dz*dz)
    if ln < 1e-5: return
    d = (dx/ln, dy/ln, dz/ln)
    up = (1.0,0.0,0.0) if abs(d[1]) > 0.95 else (0.0,1.0,0.0)
    # x = d cross up
    xx = (d[1]*up[2]-d[2]*up[1], d[2]*up[0]-d[0]*up[2], d[0]*up[1]-d[1]*up[0])
    lx = math.sqrt(sum(v*v for v in xx)); xx = tuple(v/lx for v in xx)
    # z = x cross d
    zz = (xx[1]*d[2]-xx[2]*d[1], xx[2]*d[0]-xx[0]*d[2], xx[0]*d[1]-xx[1]*d[0])
    base = len(mb.v)//13
    for i in range(seg+1):
        ang=i/seg*math.tau
        s, c = math.sin(ang), math.cos(ang)
        n = (xx[0]*c+zz[0]*s, xx[1]*c+zz[1]*s, xx[2]*c+zz[2]*s)
        u=i/seg*2.0
        mb.vert((a[0]+n[0]*ra, a[1]+n[1]*ra, a[2]+n[2]*ra), n, col, (u, 0.0), layer)
        mb.vert((b[0]+n[0]*rb, b[1]+n[1]*rb, b[2]+n[2]*rb), n, col, (u, 2.0), layer)
    for i in range(seg):
        q=base+i*2
        mb.i += [q, q+1, q+2, q+2, q+1, q+3]

MODELS = [
    ("cube_unit", cube_unit),
    ("pc_foundation", foundation),
    ("pc_tri", foundation_tri),
    ("pc_floor", floor),
    ("pc_tri_floor", floor_tri),
    ("pc_wall", wall),
    ("pc_doorway", doorway),
    ("pc_window", window),
    ("pc_ramp", ramp),
    ("pc_roof", roof),
    ("pc_steps", steps),
    ("dep_campfire", dep_campfire),
    ("dep_furnace", dep_furnace),
    ("dep_box", dep_box),
    ("dep_bag", dep_bag),
    ("dep_workbench", dep_workbench),
    ("dep_cupboard", dep_cupboard),
    ("dep_door", dep_door),
    ("dep_deploy", dep_deploy),
    ("dep_crate", dep_crate),
    ("dep_crate_small", dep_crate_small),
]

def main():
    vblob = bytearray()
    iblob = bytearray()
    table = []
    for name, fn in MODELS:
        mb = fn()
        v_off = len(vblob)//4
        i_off = len(iblob)//4
        for x in mb.v:
            vblob += struct.pack("<f", x)
        for x in mb.i:
            iblob += struct.pack("<I", x)
        table.append((name, v_off, len(mb.v)//13, i_off, len(mb.i)))
    out = ['// @generated by tools/gen_models.py - embedded static model tables.', '',
           'pub static V: &[u8] = include_bytes!("gentbl_v.bin");',
           'pub static I: &[u8] = include_bytes!("gentbl_i.bin");',
           'pub static MODELS: &[(&str, u32, u32, u32, u32)] = &[']
    for name, vo, vc, io, ic in table:
        out.append('    ("%s", %d, %d, %d, %d),' % (name, vo, vc, io, ic))
    out.append('];')
    out.append('')
    with open(os.path.join(SRC, "gentbl.rs"), "w", newline="\n", encoding="utf-8") as f:
        f.write("\n".join(out))
    with open(os.path.join(SRC, "gentbl_v.bin"), "wb") as f:
        f.write(vblob)
    with open(os.path.join(SRC, "gentbl_i.bin"), "wb") as f:
        f.write(iblob)
    print("models", len(table), "verts", len(vblob)//52, "idx", len(iblob)//4)

if __name__ == "__main__":
    main()
