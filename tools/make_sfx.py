"""Synthesize small UI / impact / ambience sounds and copy the gunshot samples into assets/sfx."""
import math, os, random, shutil, struct, wave

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
OUT = os.path.join(ROOT, "assets", "sfx")
SIB = os.path.join(os.path.dirname(ROOT), "rustclone", "assets", "sfx")
os.makedirs(OUT, exist_ok=True)
RATE = 44100
random.seed(7)

def write(name, samples, gain=0.8):
    path = os.path.join(OUT, name)
    with wave.open(path, "wb") as w:
        w.setnchannels(1); w.setsampwidth(2); w.setframerate(RATE)
        frames = bytearray()
        for s in samples:
            v = max(-1.0, min(1.0, s * gain))
            frames += struct.pack("<h", int(v * 32767))
        w.writeframes(bytes(frames))

def env(i, n, a=0.01, r=0.2):
    t = i / RATE
    att = min(1.0, t / max(a, 1e-4))
    rel = max(0.0, 1.0 - i / n) ** (r * 4)
    return att * rel

def tone(freq, dur, kind="sine", decay=4.0, slide=0.0, noise=0.0):
    n = int(dur * RATE)
    out = []
    ph = 0.0
    lp = 0.0
    for i in range(n):
        t = i / RATE
        f = freq * (1.0 + slide * t / dur)
        ph += 2 * math.pi * f / RATE
        if kind == "sine":
            s = math.sin(ph)
        elif kind == "square":
            s = 1.0 if math.sin(ph) > 0 else -1.0
        elif kind == "saw":
            s = 2.0 * ((ph / (2 * math.pi)) % 1.0) - 1.0
        else:
            s = math.sin(ph)
        if noise > 0:
            nz = random.uniform(-1, 1)
            lp = lp * 0.8 + nz * 0.2
            s = s * (1 - noise) + lp * noise * 2.0
        out.append(s * env(i, n, 0.004, decay))
    return out

def mix(*parts):
    n = max(len(p) for p in parts)
    out = [0.0] * n
    for p in parts:
        for i, v in enumerate(p):
            out[i] += v
    return out

def noise_burst(dur, decay=6.0, lowpass=0.0):
    n = int(dur * RATE)
    out = []
    lp = 0.0
    for i in range(n):
        nz = random.uniform(-1, 1)
        if lowpass > 0:
            lp = lp * (1 - lowpass) + nz * lowpass
            nz = lp
        out.append(nz * ((1.0 - i / n) ** decay))
    return out

# --- UI / interaction sounds
write("click.wav", tone(920, 0.05, "square", 10.0, -0.3, 0.1), 0.35)
write("pickup.wav", mix(tone(520, 0.06, "sine", 6.0, 0.4), [0.0] * 1800 + tone(780, 0.07, "sine", 6.0, 0.3)), 0.4)
write("drop.wav", tone(300, 0.08, "sine", 6.0, -0.4), 0.35)
write("craft.wav", mix([0.0] * 0 + tone(440, 0.09, "triangle" if False else "sine", 4.0, 0.2), [0.0] * 4000 + tone(660, 0.10, "sine", 4.0, 0.2), [0.0] * 9000 + tone(880, 0.16, "sine", 3.0)), 0.4)
write("build.wav", mix(noise_burst(0.12, 8.0, 0.25), tone(120, 0.14, "sine", 5.0, -0.5)), 0.6)
write("place.wav", mix(noise_burst(0.16, 7.0, 0.18), tone(90, 0.2, "sine", 4.0, -0.4)), 0.65)
write("upgrade.wav", mix(noise_burst(0.1, 6.0, 0.3), [0.0] * 2200 + tone(520, 0.12, "sine", 4.0, 0.5)), 0.55)
write("swing.wav", noise_burst(0.16, 2.2, 0.12), 0.45)
write("hit.wav", mix(noise_burst(0.12, 9.0, 0.4), tone(150, 0.12, "sine", 6.0, -0.5)), 0.7)
write("hitrock.wav", mix(noise_burst(0.09, 10.0, 0.6), tone(640, 0.08, "square", 9.0, -0.2, 0.3), tone(310, 0.1, "sine", 7.0, -0.4)), 0.5)
write("chop.wav", mix(noise_burst(0.11, 9.0, 0.35), tone(210, 0.12, "saw", 7.0, -0.55)), 0.6)
write("hitmetal.wav", mix(tone(1500, 0.07, "square", 9.0, -0.1, 0.2), tone(2300, 0.05, "sine", 9.0, -0.1)), 0.3)
write("eat.wav", mix(noise_burst(0.08, 5.0, 0.35), [0.0] * 2500 + noise_burst(0.09, 5.0, 0.3)), 0.5)
write("drink.wav", mix(tone(300, 0.12, "sine", 3.0, 0.8, 0.2), tone(340, 0.14, "sine", 3.0, 0.6, 0.2)), 0.45)
write("heal.wav", mix(tone(660, 0.1, "sine", 4.0, 0.2), [0.0] * 3500 + tone(880, 0.16, "sine", 3.0, 0.1)), 0.4)
write("hurt.wav", mix(noise_burst(0.14, 5.0, 0.2), tone(160, 0.16, "saw", 5.0, -0.4)), 0.6)
write("death.wav", mix(tone(300, 0.5, "sine", 2.5, -0.7), noise_burst(0.3, 3.5, 0.15)), 0.55)
write("open.wav", mix(tone(240, 0.1, "saw", 4.0, 0.5), noise_burst(0.06, 6.0, 0.3)), 0.35)
write("close.wav", mix(tone(200, 0.1, "saw", 4.0, -0.4), noise_burst(0.06, 6.0, 0.3)), 0.35)
write("door.wav", mix(tone(120, 0.4, "saw", 2.2, 0.4, 0.25), noise_burst(0.3, 3.0, 0.08)), 0.45)
write("beep.wav", tone(1320, 0.07, "square", 8.0, 0.0, 0.05), 0.25)
write("boom.wav", mix(noise_burst(0.9, 3.2, 0.08), tone(58, 0.9, "sine", 2.6, -0.4), noise_burst(0.3, 8.0, 0.5)), 0.95)
write("reload.wav", mix(tone(700, 0.04, "square", 10.0, -0.2, 0.1), [0.0] * 4000 + tone(520, 0.05, "square", 10.0, 0.1, 0.1), [0.0] * 8000 + noise_burst(0.06, 8.0, 0.5)), 0.45)
write("animal_hurt.wav", tone(420, 0.18, "saw", 3.0, -0.5, 0.25), 0.45)
write("wolf_growl.wav", tone(95, 0.5, "saw", 1.8, 0.15, 0.35), 0.5)
write("chicken.wav", mix(tone(900, 0.07, "sine", 5.0, 0.3), [0.0] * 2000 + tone(1150, 0.08, "sine", 5.0, -0.2)), 0.35)
write("splash.wav", noise_burst(0.35, 2.5, 0.25), 0.4)
write("snap.wav", mix(noise_burst(0.1, 9.0, 0.4), tone(380, 0.12, "square", 7.0, -0.5, 0.2)), 0.6)
write("smelt.wav", noise_burst(0.25, 3.0, 0.05), 0.3)

# --- loops (exactly 2 seconds so they loop cleanly)
def loop_wind(dur=2.0):
    n = int(dur * RATE)
    out = []
    lp = 0.0
    lp2 = 0.0
    for i in range(n):
        t = i / RATE
        nz = random.uniform(-1, 1)
        lp += (nz - lp) * 0.02
        lp2 += (lp - lp2) * 0.08
        m = 0.55 + 0.25 * math.sin(2 * math.pi * t / dur) + 0.2 * math.sin(2 * math.pi * 3 * t / dur + 1.0)
        out.append(lp2 * 6.0 * m)
    return out

def loop_fire(dur=2.0):
    n = int(dur * RATE)
    out = []
    lp = 0.0
    for i in range(n):
        t = i / RATE
        nz = random.uniform(-1, 1) * (0.55 + 0.45 * math.sin(2 * math.pi * t / dur * 5))
        # crackle
        if random.random() < 0.002:
            nz += random.uniform(-3.0, 3.0)
        lp += (nz - lp) * 0.35
        out.append(lp * 0.45 + 0.12 * math.sin(2 * math.pi * 55 * t))
    return out

write("wind.wav", loop_wind(), 0.7)
write("fire.wav", loop_fire(), 0.55)
write("water.wav", [0.25 * math.sin(2 * math.pi * 110 * i / RATE) * math.sin(2 * math.pi * 2 * i / RATE) + 0.05 * random.uniform(-1, 1) for i in range(int(2.0 * RATE))], 0.6)

# --- copies of gunshots from rustclone
GUNS = ["ak1", "ak2", "ak3", "ak4", "ar1", "bolt1", "hunting1", "pistol1", "revolver1", "shotgun1", "shotgun2", "sks1", "smg1", "sniper1"]
for g in GUNS:
    for ext in (".wav",):
        src = os.path.join(SIB, g + ext)
        if os.path.exists(src):
            shutil.copyfile(src, os.path.join(OUT, g + ext))
        elif os.path.exists(os.path.join(SIB, g + ".ogg")):
            shutil.copyfile(os.path.join(SIB, g + ".ogg"), os.path.join(OUT, g + ".ogg"))
files = sorted(os.listdir(OUT))
print("sfx files", len(files), "total KB", sum(os.path.getsize(os.path.join(OUT, f)) for f in files) // 1024)
print(files)
