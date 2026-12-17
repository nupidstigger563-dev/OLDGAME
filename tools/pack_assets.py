"""Build the OLDGAME data bundle from the installed OldRust client files + rustclone data.

Outputs (into ../assets):
  data.tsv   - one tab-separated row per item (legacy OldRust Bundles/items/*.json is authoritative)
  icons.bin  - packed 128x128 RGBA icons (items are already 512x512 PNGs in the OldRust install)
  map.bin    - simple heightmap + biome grid
Run with the Python 3.12 that has Pillow installed.
"""
import io, json, os, random, struct, sys
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
OUT = os.path.join(ROOT, "assets")
os.makedirs(os.path.join(OUT, "sfx"), exist_ok=True)

DESKTOP = os.path.join(os.path.expanduser("~"), "Desktop", "OldRust")
LEGACY_DIR = os.path.join(DESKTOP, "Bundles", "items")
SIB = os.path.join(os.path.dirname(ROOT), "rustclone", "assets")
PROPS_SRC = os.path.join(SIB, "data", "item-properties.json")
COMBAT_SRC = os.path.join(SIB, "data", "combat.json")
MODERN_SRC = os.path.join(SIB, "data", "items.json")
SFX_SRC = os.path.join(SIB, "sfx")
ICON = 128


def jload(p, default=None):
    try:
        with open(p, encoding="utf-8") as f:
            return json.load(f)
    except Exception:
        return default


props = jload(PROPS_SRC, {})
combat = jload(COMBAT_SRC, {"attacks": {}, "targets": {}})
modern = {x["shortname"]: x for x in (jload(MODERN_SRC, []) or [])}

# ------------------------------------------------------------------ items
legacy = {}
for fn in sorted(os.listdir(LEGACY_DIR)):
    if fn.endswith(".json"):
        j = jload(os.path.join(LEGACY_DIR, fn))
        if j and j.get("shortname"):
            legacy[j["shortname"]] = j

# items genuinely missing from the legacy folder but present in the modern data
EXTRA = ["metalpipe", "rope", "semibody", "scrap", "paper", "tarp", "sewingkit", "gears",
         "metalspring", "riflebody", "smgbody", "techparts", "ducttape", "glue", "sticks",
         "plantfiber", "coal", "sulfur", "candycane", "bucket.water", "stash.small",
         "can.beans", "can.tuna", "chocolate", "chocholate", "waterjug", "smallwaterbottle"]
aliases = {"chocolate": "chocholate"}

def fnum(v, d=0.0):
    try:
        return float(v)
    except Exception:
        return d

def classify(sn, cat):
    if sn in WEAPON_SN:
        return "weapon"
    if sn in MED_SN:
        return "med"
    if sn in TOOL_SN:
        return "tool"
    if cat == "Ammunition" or sn.startswith("ammo.") or sn.startswith("arrow."):
        return "ammo"
    if cat == "Food":
        return "food"
    if cat == "Attire":
        return "attire"
    if sn in DEPLOY_SN and sn not in ("hammer", "building.planner", "lock.code", "lock.key", "door.key", "torch", "sleepingbag", "lantern", "bucket.water"):
        return "deploy"
    if sn == "sleepingbag":
        return "deploy"
    return "res"

WEAPON_SN = {
    "rifle.ak", "rifle.lr300", "rifle.semiauto", "rifle.bolt", "rifle.l96", "rifle.m39", "lmg.m249",
    "smg.mp5", "smg.2", "smg.thompson", "pistol.semiauto", "pistol.python", "pistol.revolver",
    "pistol.m92", "pistol.eoka", "pistol.nailgun", "shotgun.double", "shotgun.pump",
    "shotgun.spas12", "shotgun.waterpipe", "bow.hunting", "bow.compound", "crossbow",
    "rocket.launcher", "grenade.f1", "grenade.beancan", "spear.stone", "spear.wooden",
    "bone.club", "longsword", "mace", "machete", "pitchfork", "salvaged.sword",
    "salvaged.cleaver", "knife.bone", "knife.butcher", "knife.combat", "candycaneclub",
    "multiplegrenadelauncher", "flamethrower", "paddle", "snowball", "snowballgun",
    "explosive.satchel", "explosive.timed", "rock", "snowballgun",
}
MED_SN = {"bandage", "largemedkit", "syringe.medical", "antiradpills", "blood"}
TOOL_SN = {"stonehatchet", "hatchet", "pickaxe", "stone.pickaxe", "hammer", "hammer.salvaged",
           "torch", "building.planner", "jackhammer", "chainsaw", "salvaged.axe", "sickle",
           "icepick.salvaged", "wiretool", "tool.binoculars", "flashlight.held", "map",
           "keycard_blue", "keycard_green", "keycard_red", "fishingrod.handmade", "lock.code",
           "lock.key", "door.key", "geiger.counter", "bucket.water", "paddle", "lantern", "machete"}
DEPLOY_SN = {
    "campfire", "furnace", "furnace.large", "box.wooden", "box.wooden.large", "sleepingbag",
    "bed", "workbench1", "workbench2", "workbench3", "cupboard.tool", "door.hinged.wood",
    "door.hinged.metal", "door.hinged.toptier", "door.double.hinged.wood",
    "door.double.hinged.metal", "door.double.hinged.toptier", "barricade.wood",
    "barricade.stone", "barricade.metal", "barricade.sandbags", "barricade.woodwire",
    "barricade.wood.cover", "barricade.concrete", "trap.bear", "trap.landmine", "guntrap",
    "bbq", "research.table", "repairbench", "box.repair.bench", "locker", "fridge",
    "vending.machine", "water.purifier", "water.barrel", "water.catcher.small",
    "water.catcher.large", "spikes.floor", "ladder.wooden.wall", "storage.monitor",
    "small.oil.refinery", "autoturret", "samsite", "searchlight", "flameturret",
    "mailbox", "sign.post.single", "sign.wooden.small", "rug", "rug.bear", "chair", "table",
    "lock.code", "lock.key", "stash.small", "watchtower.wood", "wall.external.high",
    "wall.external.high.stone", "gates.external.high.wood", "gates.external.high.stone",
    "fridge", "dropbox", "smallcandles", "lantern", "ceilinglight", "xmas.tree",
    "shelves", "water.catcher.small", "composter", "mixingtable", "planter.small",
    "planter.large", "elevator", "floor.grill", "hatch", "door.hinged.wood",
    "floor.ladder.hatch", "wall.frame.garagedoor", "wall.frame.shopfront",
    "wall.frame.shopfront.metal", "shutter.wood.a", "spinner.wheel", "jackolantern.happy",
    "hobobarrel", "skullspikes", "tunalight", "target.reactive", "door.closer",
}

names = list(legacy.keys())
for sn in EXTRA:
    if sn not in names and sn in modern:
        names.append(sn)
names = sorted(set(names))

MD = {x["shortname"]: x for x in (jload(MODERN_SRC, []) or [])}
DE = jload(os.path.join(os.path.dirname(ROOT), "rustclone", "assets", "data", "items.json"), []) or []

rows = []
for sn in names:
    lg = legacy.get(sn)
    md = MD.get(sn)
    base = md if md else (lg or {})
    p = props.get(sn, {}) or {}
    cat = (md or {}).get("category") or (lg or {}).get("Category") or "Misc"
    name = (md or {}).get("name") or (lg or {}).get("Name") or sn
    desc = ((md or {}).get("description") or (lg or {}).get("Description") or "").replace("\t", " ").replace("\n", " ").replace("\r", " ")
    kind = classify(sn, cat)
    if sn == "sleepingbag":
        kind = "deploy"
    stack = int(base.get("stackable") or 1)
    if stack <= 0:
        stack = 1
    # condition
    cond = base.get("condition") or {}
    cond_max = fnum(cond.get("max")) if cond.get("enabled") else 0.0
    # crafting (from modern data)
    cr = ((md or {}).get("crafting") or {})
    craftable = 1 if cr.get("craftable") else 0
    wb = int(cr.get("workbench") or 0)
    ctime = fnum(cr.get("time"), 1.0)
    cout = int(cr.get("amount") or 1)
    cing = ";".join("%s:%d" % (i["item"], int(i["amount"])) for i in cr.get("ingredients", []))
    # weapon stats
    w = p.get("weapon", {}) or {}
    atks = []
    for k, v in combat.get("attacks", {}).items():
        if k.split(":")[0] == sn:
            atks.append((k.split(":")[1], v))
    wclass = w.get("class") or ""
    mag = int(w.get("magazine") or 0)
    rdelay = fnum(w.get("repeatDelay"), 0.5)
    rtime = fnum(w.get("reloadTime"), 2.0)
    dmg = 0.0
    proj_speed = 0.0
    dmg_kind = ""
    ammo_pref = ""
    if atks:
        # prefer the plain bullet / melee / blast attack
        pref = None
        for it, a in atks:
            if a.get("kind") in ("melee",) and pref is None:
                pref = (it, a)
        cands = [x for x in atks if x[1].get("kind") in ("projectile",)]
        if cands:
            plain = [x for x in cands if "." not in x[0]]
            pref = (plain or cands)[0]
        elif pref is None:
            pref = atks[0]
        ammo_pref, a = pref
        if a.get("kind") == "melee":
            dmg = sum(fnum(v) for k, v in a.get("damage", {}).items() if k not in ("bullet", "explosion"))
            dmg_kind = "melee"
        elif a.get("kind") == "projectile":
            dmg = fnum(a.get("damage", {}).get("bullet") or a.get("damage", {}).get("arrow") or sum(a.get("damage", {}).values()))
            dmg_kind = "gun"
            cls = wclass
            if "Bow" in cls or sn == "crossbow":
                proj_speed = 85.0 if sn == "crossbow" else 70.0
            elif "Launcher" in cls:
                proj_speed = 60.0
            elif sn.startswith("shotgun"):
                proj_speed = 110.0
            elif sn.startswith("pistol") or sn.startswith("smg"):
                proj_speed = 160.0
            elif sn == "rifle.ak":
                proj_speed = 200.0
            else:
                proj_speed = 240.0
        elif a.get("kind") in ("explosive", "thrown"):
            dmg = fnum(a.get("damage", {}).get("blunt") or a.get("damage", {}).get("explosion") or 10.0)
            dmg_kind = "explosive" if a.get("kind") == "explosive" else "melee"
        if sn == "rock":
            dmg_kind = "melee"
            dmg = 10.0
    # positions of model class for rendering
    if sn in ("rock",): model = "rock"
    elif sn == "torch": model = "club"
    elif "Launcher" in wclass: model = "tube"
    elif sn == "crossbow": model = "crossbow"
    elif "Bow" in wclass: model = "bow"
    elif sn.startswith("smg") or sn in ("rifle.ak", "rifle.lr300", "lmg.m249"): model = "ak"
    elif sn.startswith("rifle"): model = "rifle"
    elif sn.startswith("shotgun"): model = "shotgun"
    elif sn.startswith("pistol"): model = "pistol"
    elif sn in ("longsword", "mace", "salvaged.sword", "salvaged.cleaver", "spear.stone", "spear.wooden", "pitchfork", "knife.bone", "knife.combat", "knife.butcher", "machete", "bone.club", "candycaneclub", "hammer", "hammer.salvaged", "stonehatchet", "hatchet", "pickaxe", "stone.pickaxe", "salvaged.axe", "sickle", "jackhammer"): model = "tool"
    elif "grenade" in sn: model = "ball"
    else: model = ""
    # consumable effects
    heals = 0.0
    food_restore = 0.0
    water_restore = 0.0
    cons = p.get("consumable", {}) or {}
    for e in cons.get("effects", []):
        t = e.get("type"); amt = fnum(e.get("amount"))
        if t == "health":
            heals += max(0.0, amt)
        elif t == "calories":
            food_restore += max(0.0, amt)
        elif t == "hydration":
            water_restore += max(0.0, amt)
        elif t == "healthOverTime":
            heals += max(0.0, amt)
    med = p.get("medical", {}) or {}
    if med.get("selfSeconds"):
        heal_time = fnum(med.get("selfSeconds"), 1.0)
    else:
        heal_time = 1.0
    # build a fallback heal amount for meds that are not in consumable effects
    if sn == "bandage" and heals <= 0:
        heals = 15.0
    if sn == "largemedkit":
        heals = 100.0; heal_time = 5.0
    if sn == "syringe.medical":
        heals = 15.0; heal_time = 1.0
    if sn == "antiradpills":
        heals = 0.0
    # fuel / smelting for furnace
    fuel = 1 if sn in ("wood", "lowgradefuel", "charcoal", "coal", "fat.animal") else 0
    smelt = ""
    if sn == "metal.ore": smelt = "metal.fragments:1"
    if sn == "sulfur.ore": smelt = "sulfur:1"
    if sn == "hq.metal.ore": smelt = "metal.refined:1"
    # icons (filled in below once the blob is built)
    icon = 0
    rows.append([
        sn, name, kind, stack, cond_max, craftable, wb, ctime, cout, cing,
        wclass, mag, rdelay, rtime, dmg, proj_speed, dmg_kind, ammo_pref, model,  # placeholder order fixed below
        heals, heal_time, food_restore, water_restore, fuel, smelt, icon, desc,
    ])

# ------------------------------------------------------------------ icons
# tuple order documented in src/data.rs
ICON_INDEX = {}
# collect icons: legacy dir first, then rustclone icons
icon_sources = []
for sn in names:
    for ext in (".png",):
        pth = os.path.join(LEGACY_DIR, sn + ext)
        if os.path.exists(pth):
            icon_sources.append((sn, pth))
            break
icon_dirs = [os.path.join(SIB, "icons")]
def find_icon(sn):
    cands = [sn, aliases.get(sn, sn)]
    for c in cands:
        for d in icon_dirs:
            for ext in (".webp", ".png"):
                pth = os.path.join(d, c + ext)
                if os.path.exists(pth):
                    return pth
    return None

icon_blob = bytearray()
missing_icons = []
for sn in names:
    pth = None
    lp = os.path.join(LEGACY_DIR, sn + ".png")
    if os.path.exists(lp):
        pth = lp
    else:
        pth = find_icon(sn)
    if not pth:
        missing_icons.append(sn)
        continue
    try:
        im = Image.open(pth).convert("RGBA").resize((ICON, ICON), Image.LANCZOS)
        ICON_INDEX[sn] = len(icon_blob) // (ICON * ICON * 4)
        icon_blob += im.tobytes()
    except Exception as e:
        missing_icons.append(sn + ":" + str(e))
with open(os.path.join(OUT, "icons.bin"), "wb") as f:
    f.write(struct.pack("<I", ICON))
    f.write(icon_blob)

# write final rows with icon indices now known
for r in rows:
    if r[0] in ICON_INDEX:
        r[25] = ICON_INDEX[r[0]] + 1
with open(os.path.join(OUT, "data.tsv"), "w", encoding="utf-8", newline="\n") as f:
    f.write("shortname\tname\tkind\tstack\tcond\tcraftable\twb\tctime\tcout\tingredients\twclass\tmag\trdelay\trtime\tdmg\tspeed\tdmgkind\tammo\tmodel\theal\thealtime\tfood\twater\tfuel\tsmelt\ticon\tdesc\n")
    for r in rows:
        f.write("\t".join(str(x) for x in r) + "\n")

# ------------------------------------------------------------------ map
# A 48x48 cell island: 0 = ocean, 1 = sand, 2 = grass, 3 = forest, 4 = rock, 5 = snow
SIZE = 224  # heightmap samples per side (world 720m => ~3.2m per sample)
random.seed(1337)
def hash2(ix, iy, seed=0):
    n = (ix * 374761393 + iy * 668265263 + seed * 982451653) & 0xFFFFFFFF
    n = (n ^ (n >> 13)) * 1274126177 & 0xFFFFFFFF
    return ((n ^ (n >> 16)) & 0xFFFFFF) / float(0xFFFFFF)

def vnoise(x, y, seed=0):
    ix, iy = int(x // 1), int(y // 1)
    fx, fy = x - ix, y - iy
    fx = fx * fx * (3 - 2 * fx); fy = fy * fy * (3 - 2 * fy)
    a = hash2(ix, iy, seed); b = hash2(ix + 1, iy, seed)
    c = hash2(ix, iy + 1, seed); d = hash2(ix + 1, iy + 1, seed)
    return a + (b - a) * fx + (c - a) * fy + (a - b - c + d) * fx * fy

def fbm(x, y, oct=4, seed=0):
    s = 0.0; amp = 0.5; f = 1.0
    for o in range(oct):
        s += vnoise(x * f, y * f, seed + o * 17) * amp
        amp *= 0.5; f *= 2.0
    return s

def island_height(wx, wz):
    # wx, wz in world metres; round island of roughly 285 m radius inside the 720 m map
    r = (wx * wx + wz * wz) ** 0.5 / 290.0
    # smooth shoreline falloff: 1 in the interior, 0 beyond r=1
    fall = smoothstep(1.0, 0.72, r)
    n = fbm(wx * 0.0045 + 10, wz * 0.0045 + 20, 4, 3)       # broad rolling hills
    n2 = fbm(wx * 0.013 + 3, wz * 0.013 + 7, 3, 11)         # medium bumps
    n3 = fbm(wx * 0.05 + 5, wz * 0.05 + 1, 2, 29)           # small detail
    base = 3.2 + n * 9.0 + n2 * 2.6 + n3 * 0.5
    h = base * fall
    # gentle beach shelf: slightly below sea level near the shore
    h -= (1.0 - fall) * 16.0
    # mountain ridge to the north-east (peaks around 40 m)
    md = ((wx - 95) ** 2 + (wz + 80) ** 2) ** 0.5
    h += max(0.0, 1.0 - md / 95.0) ** 2 * 30.0 * (0.65 + 0.35 * n2)
    # smaller hill to the south-west
    md2 = ((wx + 110) ** 2 + (wz - 90) ** 2) ** 0.5
    h += max(0.0, 1.0 - md2 / 70.0) ** 2 * 13.0 * (0.7 + 0.3 * n)
    # a shallow lake in the north-west
    ld = ((wx + 60) ** 2 + (wz + 120) ** 2) ** 0.5
    if ld < 46.0:
        h -= (1.0 - (ld / 46.0) ** 2) * 13.0
    return h

def smoothstep(e0, e1, x):
    t = max(0.0, min(1.0, (x - e0) / (e1 - e0)))
    return t * t * (3.0 - 2.0 * t)

WORLD = 720.0
hs = []
for iz in range(SIZE):
    for ix in range(SIZE):
        wx = (ix / (SIZE - 1) - 0.5) * WORLD
        wz = (iz / (SIZE - 1) - 0.5) * WORLD
        hs.append(island_height(wx, wz))
with open(os.path.join(OUT, "map.bin"), "wb") as f:
    f.write(struct.pack("<IIf", SIZE, SIZE, WORLD))
    f.write(struct.pack("<%df" % len(hs), *hs))

with open(os.path.join(OUT, "build_info.txt"), "w") as f:
    f.write("items=%d icons=%d missing=%s\n" % (len(rows), len(icon_blob) // (ICON * ICON * 4), missing_icons[:10]))
print("items", len(rows), "icons", len(icon_blob) // (ICON * ICON * 4), "missing icons", missing_icons[:10])
print("kinds", {k: sum(1 for r in rows if r[2] == k) for k in sorted(set(r[2] for r in rows))})
print("weapons with dmg", [(r[0], r[15], r[17]) for r in rows if r[2] == "weapon" and r[15] > 0][:40])
