#!/usr/bin/env python3
"""
draw.py
Draws proper pixel-art sprites for linuxpet and saves them as animated GIFs.
Run from the root of your linuxpet repo:
  python3 draw.py
"""

from PIL import Image, ImageDraw
import os, math

# ── Palette ───────────────────────────────────────────────────────────────────
T  = (0,   0,   0,   0)    # transparent
W  = (255, 255, 255, 255)  # white
BK = (30,  30,  30,  255)  # near-black (outline)

# Cat colours
CF = (220, 180, 130, 255)  # cat fur (orange-tan)
CD = (180, 130,  80, 255)  # cat fur dark
CN = (255, 160, 120, 255)  # cat nose / inner ear
CB = (80,  60,  40,  255)  # cat eye (brown)
CG = (60, 180,  80, 255)   # cat eye green
CW = (255, 255, 255, 255)  # cat white chest

# Dog colours
DF = (200, 150,  80, 255)  # dog fur (golden)
DD = (160, 110,  50, 255)  # dog dark
DN = (220, 100,  80, 255)  # dog nose
DB = (50,  50,  50, 255)   # dog eye

# Fish colours
FB = (60,  140, 220, 255)  # fish body blue
FL = (100, 180, 255, 255)  # fish light
FO = (255, 160,  40, 255)  # fish orange accent
FE = (20,  20,  20, 255)   # fish eye

SIZE = 96   # sprite canvas
SCALE = 4   # pixel size (each "pixel" = 4×4 real pixels)


def px(draw, x, y, color, s=SCALE):
    """Draw a scaled pixel."""
    draw.rectangle([x*s, y*s, x*s+s-1, y*s+s-1], fill=color)


def make_canvas():
    img = Image.new("RGBA", (SIZE, SIZE), T)
    draw = ImageDraw.Draw(img)
    return img, draw


# ── CAT sprites ───────────────────────────────────────────────────────────────

def draw_cat_body(draw, leg_phase=0, tail_phase=0, eye_open=True, blush=False):
    """
    leg_phase: 0=standing, 1=walk-a, 2=walk-b
    tail_phase: 0=up, 1=mid, 2=down
    eye_open: blink
    """
    s = SCALE

    # Body (torso) — 6×5 pixels at grid (3,5)
    body_pixels = [
        (3,5),(4,5),(5,5),(6,5),(7,5),(8,5),
        (3,6),(4,6),(5,6),(6,6),(7,6),(8,6),
        (3,7),(4,7),(5,7),(6,7),(7,7),(8,7),
        (3,8),(4,8),(5,8),(6,8),(7,8),(8,8),
        (4,9),(5,9),(6,9),(7,9),
    ]
    for (x,y) in body_pixels:
        px(draw, x, y, CF)

    # White chest patch
    chest = [(5,6),(6,6),(5,7),(6,7),(5,8),(6,8)]
    for (x,y) in chest:
        px(draw, x, y, CW)

    # Outline
    outline = [
        (2,5),(2,6),(2,7),(2,8),(2,9),
        (9,5),(9,6),(9,7),(9,8),(9,9),
        (3,4),(4,4),(5,4),(6,4),(7,4),(8,4),
        (4,10),(5,10),(6,10),(7,10),
    ]
    for (x,y) in outline:
        px(draw, x, y, BK)

    # Head — 6×5 at grid (3,0)
    head = [
        (3,1),(4,1),(5,1),(6,1),(7,1),(8,1),
        (3,2),(4,2),(5,2),(6,2),(7,2),(8,2),
        (3,3),(4,3),(5,3),(6,3),(7,3),(8,3),
        (3,4),(4,4),(5,4),(6,4),(7,4),(8,4),
    ]
    for (x,y) in head:
        px(draw, x, y, CF)

    # Head outline
    for x in range(3,9):
        px(draw, x, 0, BK)
    px(draw, 2, 1, BK); px(draw, 9, 1, BK)
    px(draw, 2, 2, BK); px(draw, 9, 2, BK)
    px(draw, 2, 3, BK); px(draw, 9, 3, BK)

    # Ears
    ear_l = [(3,0),(4,0),(3,1)]
    ear_r = [(7,0),(8,0),(8,1)]
    for (x,y) in ear_l + ear_r:
        px(draw, x, y, CF)
    px(draw, 3, 0, CD); px(draw, 8, 0, CD)  # ear tips darker
    # Inner ear
    px(draw, 4, 1, CN)
    px(draw, 7, 1, CN)

    # Eyes
    if eye_open:
        px(draw, 4, 2, CG)  # left eye
        px(draw, 7, 2, CG)  # right eye
        px(draw, 4, 2, CB)
        px(draw, 7, 2, CB)
        # Eye shine
        draw.rectangle([4*s+1, 2*s+1, 4*s+2, 2*s+2], fill=W)
        draw.rectangle([7*s+1, 2*s+1, 7*s+2, 2*s+2], fill=W)
    else:
        # Blink — just a line
        draw.rectangle([4*s, 2*s+s//2-1, 4*s+s-1, 2*s+s//2], fill=BK)
        draw.rectangle([7*s, 2*s+s//2-1, 7*s+s-1, 2*s+s//2], fill=BK)

    # Nose
    px(draw, 5, 3, CN)
    px(draw, 6, 3, CN)

    # Whiskers (1px lines)
    wc = (150, 120, 80, 200)
    draw.line([0, 3*s+s//2, 3*s-1, 3*s+s//2], fill=wc, width=1)
    draw.line([0, 3*s+s//2+3, 3*s-1, 3*s+s//2+2], fill=wc, width=1)
    draw.line([9*s+s, 3*s+s//2, SIZE-1, 3*s+s//2], fill=wc, width=1)
    draw.line([9*s+s, 3*s+s//2+3, SIZE-1, 3*s+s//2+2], fill=wc, width=1)

    # Legs
    if leg_phase == 0:
        legs = [(4,10),(5,10),(6,10),(7,10),
                (4,11),(7,11),(4,12),(7,12)]
    elif leg_phase == 1:
        legs = [(4,10),(5,10),(6,10),(7,10),
                (3,11),(7,11),(3,12),(8,12)]
    else:
        legs = [(4,10),(5,10),(6,10),(7,10),
                (5,11),(7,11),(5,12),(6,12),(7,12)]
    for (x,y) in legs:
        px(draw, x, y, CF)
    # Paws
    paw_color = CD
    if leg_phase == 0:
        for x in [4,5,7,8]: px(draw, x, 12, paw_color)
    elif leg_phase == 1:
        for x in [3,4,8,9]: px(draw, x, 12, paw_color)
    else:
        for x in [4,5,6,7,8]: px(draw, x, 12, paw_color)

    # Tail
    if tail_phase == 0:
        tail = [(9,8),(10,7),(10,6),(10,5),(9,4),(9,3)]
    elif tail_phase == 1:
        tail = [(9,8),(10,8),(10,7),(10,6),(9,5),(9,4)]
    else:
        tail = [(9,9),(10,9),(10,8),(10,7),(10,6),(9,6)]
    for (x,y) in tail:
        px(draw, x, y, CD)
    if tail:
        px(draw, tail[-1][0], tail[-1][1], CW)  # tail tip white


def cat_idle():
    """4-frame idle: slow blink + tail sway"""
    frames = []
    configs = [
        (0, 0, True),   # standing, tail up, eyes open
        (0, 0, True),   # same (hold)
        (0, 1, True),   # tail mid
        (0, 1, False),  # blink
    ]
    delays = [120, 80, 120, 60]
    for (leg, tail, eye), delay in zip(configs, delays):
        img, draw = make_canvas()
        draw_cat_body(draw, leg_phase=leg, tail_phase=tail, eye_open=eye)
        frames.append((img, delay))
    return frames


def cat_walk():
    """4-frame walk cycle"""
    frames = []
    configs = [(1,0,True), (0,1,True), (2,0,True), (0,2,True)]
    for (leg, tail, eye) in configs:
        img, draw = make_canvas()
        draw_cat_body(draw, leg_phase=leg, tail_phase=tail, eye_open=eye)
        frames.append((img, 80))
    return frames


def cat_sleep():
    """3-frame sleep: closed eyes, curled"""
    frames = []
    for i in range(3):
        img, draw = make_canvas()
        # Draw curled body
        curl = [
            (3,6),(4,6),(5,6),(6,6),(7,6),
            (3,7),(4,7),(5,7),(6,7),(7,7),(8,7),
            (4,8),(5,8),(6,8),(7,8),
            # head resting
            (4,5),(5,5),(6,5),(7,5),
            (4,4),(5,4),(6,4),(7,4),
        ]
        for (x,y) in curl:
            px(draw, x, y, CF)
        # Closed eyes (zzz pose)
        draw.rectangle([4*SCALE, 4*SCALE+SCALE//2-1, 5*SCALE-1, 4*SCALE+SCALE//2], fill=BK)
        draw.rectangle([6*SCALE, 4*SCALE+SCALE//2-1, 7*SCALE-1, 4*SCALE+SCALE//2], fill=BK)
        # Tail curled around
        for (x,y) in [(8,7),(9,8),(9,9),(8,9),(7,9),(6,9)]:
            px(draw, x, y, CD)
        # Zzz
        if i == 1:
            draw.text((10*SCALE, 2*SCALE), "z", fill=(180,180,255,200))
        elif i == 2:
            draw.text((11*SCALE, 1*SCALE), "Z", fill=(180,180,255,220))
        frames.append((img, 400 if i == 0 else 200))
    return frames


def cat_interact():
    """3-frame happy jump"""
    frames = []
    offsets = [0, -2, -4]
    for off in offsets:
        img, draw = make_canvas()
        # Shift body up by off pixels
        tmp_img = Image.new("RGBA", (SIZE, SIZE), T)
        tmp_draw = ImageDraw.Draw(tmp_img)
        draw_cat_body(tmp_draw, leg_phase=1, tail_phase=0, eye_open=True)
        # Paste shifted
        img.paste(tmp_img, (0, off * SCALE), tmp_img)
        # Stars / sparkles
        star_c = (255, 220, 50, 230)
        r = 2
        for sx, sy in [(1,1),(SIZE-5,1),(1,10)]:
            draw2 = ImageDraw.Draw(img)
            draw2.line([sx, sy-r, sx, sy+r], fill=star_c, width=1)
            draw2.line([sx-r, sy, sx+r, sy], fill=star_c, width=1)
        frames.append((img, 80))
    return frames


def cat_alert():
    """3-frame panic"""
    frames = []
    for i in range(3):
        img, draw = make_canvas()
        draw_cat_body(draw, leg_phase=i%2, tail_phase=2, eye_open=True)
        # Sweat drop
        sw = (100, 180, 255, 200)
        px(draw, 9, 1, sw)
        px(draw, 9, 2, sw)
        # Wide eyes (override)
        px(draw, 4, 2, (255, 255, 255, 255))
        px(draw, 7, 2, (255, 255, 255, 255))
        px(draw, 4, 2, (0, 0, 0, 255))
        px(draw, 7, 2, (0, 0, 0, 255))
        frames.append((img, 60))
    return frames


# ── DOG sprites ───────────────────────────────────────────────────────────────

def draw_dog_body(draw, leg_phase=0, tail_up=True, eye_open=True):
    # Body — slightly rounder than cat
    body = [
        (3,5),(4,5),(5,5),(6,5),(7,5),(8,5),
        (2,6),(3,6),(4,6),(5,6),(6,6),(7,6),(8,6),(9,6),
        (2,7),(3,7),(4,7),(5,7),(6,7),(7,7),(8,7),(9,7),
        (3,8),(4,8),(5,8),(6,8),(7,8),(8,8),
        (3,9),(4,9),(5,9),(6,9),(7,9),(8,9),
    ]
    for (x,y) in body:
        px(draw, x, y, DF)
    # Belly patch
    for (x,y) in [(5,7),(6,7),(5,8),(6,8)]:
        px(draw, x, y, (240,210,160,255))

    # Outline
    for x in range(3,9): px(draw, x, 4, BK)
    for y in range(5,10): px(draw, 1, y, BK); px(draw, 10, y, BK)
    for x in range(3,9): px(draw, x, 10, BK)

    # Head — bigger, rounder
    head = [
        (3,1),(4,1),(5,1),(6,1),(7,1),(8,1),
        (2,2),(3,2),(4,2),(5,2),(6,2),(7,2),(8,2),(9,2),
        (2,3),(3,3),(4,3),(5,3),(6,3),(7,3),(8,3),(9,3),
        (3,4),(4,4),(5,4),(6,4),(7,4),(8,4),
    ]
    for (x,y) in head:
        px(draw, x, y, DF)
    # Head outline
    for x in range(3,9): px(draw, x, 0, BK)
    px(draw, 1,2,BK); px(draw, 10,2,BK)
    px(draw, 1,3,BK); px(draw, 10,3,BK)

    # Floppy ears
    ear_l = [(1,1),(2,1),(1,2),(1,3),(2,3),(1,4),(2,4)]
    ear_r = [(9,1),(10,1),(10,2),(10,3),(9,3),(10,4),(9,4)]
    for (x,y) in ear_l+ear_r:
        px(draw, x, y, DD)

    # Snout
    snout = [(4,3),(5,3),(6,3),(7,3),(4,4),(5,4),(6,4),(7,4)]
    for (x,y) in snout:
        px(draw, x, y, (230,190,140,255))
    # Nose
    px(draw, 5, 3, DN); px(draw, 6, 3, DN)

    # Eyes
    if eye_open:
        px(draw, 4, 2, DB); px(draw, 8, 2, DB)
        draw.rectangle([4*SCALE+1, 2*SCALE+1, 4*SCALE+2, 2*SCALE+2], fill=W)
        draw.rectangle([8*SCALE+1, 2*SCALE+1, 8*SCALE+2, 2*SCALE+2], fill=W)
    else:
        draw.rectangle([4*SCALE, 2*SCALE+SCALE//2-1, 4*SCALE+SCALE-1, 2*SCALE+SCALE//2], fill=BK)
        draw.rectangle([8*SCALE, 2*SCALE+SCALE//2-1, 8*SCALE+SCALE-1, 2*SCALE+SCALE//2], fill=BK)

    # Legs
    if leg_phase == 0:
        for (x,y) in [(4,10),(5,10),(6,10),(7,10),(4,11),(7,11),(4,12),(7,12)]:
            px(draw, x, y, DF)
    elif leg_phase == 1:
        for (x,y) in [(3,10),(4,10),(6,10),(8,10),(3,11),(8,11),(3,12),(8,12)]:
            px(draw, x, y, DF)
    else:
        for (x,y) in [(4,10),(5,10),(6,10),(7,10),(5,11),(6,11),(5,12),(6,12)]:
            px(draw, x, y, DF)

    # Tail
    if tail_up:
        for (x,y) in [(9,9),(10,8),(10,7),(9,6),(9,5)]:
            px(draw, x, y, DF)
        px(draw, 9, 5, W)  # tip
    else:
        for (x,y) in [(9,9),(9,10),(10,10),(10,11)]:
            px(draw, x, y, DF)


def dog_idle():
    frames = []
    for i, (eye, tail) in enumerate([(True,True),(True,True),(True,False),(True,True)]):
        img, draw = make_canvas()
        draw_dog_body(draw, leg_phase=0, tail_up=tail, eye_open=eye)
        frames.append((img, 120 if i!=2 else 60))
    return frames

def dog_walk():
    frames = []
    for leg in [1, 0, 2, 0]:
        img, draw = make_canvas()
        draw_dog_body(draw, leg_phase=leg, tail_up=True, eye_open=True)
        frames.append((img, 90))
    return frames

def dog_sleep():
    frames = []
    for i in range(3):
        img, draw = make_canvas()
        for (x,y) in [(3,7),(4,7),(5,7),(6,7),(7,7),(8,7),
                       (3,8),(4,8),(5,8),(6,8),(7,8),
                       (3,6),(4,6),(5,6),(6,6),(7,6)]:
            px(draw, x, y, DF)
        # head resting on paws
        for (x,y) in [(4,5),(5,5),(6,5),(4,4),(5,4),(6,4)]:
            px(draw, x, y, DF)
        draw.rectangle([4*SCALE, 4*SCALE+SCALE//2, 5*SCALE-1, 4*SCALE+SCALE//2+1], fill=BK)
        draw.rectangle([6*SCALE, 4*SCALE+SCALE//2, 7*SCALE-1, 4*SCALE+SCALE//2+1], fill=BK)
        frames.append((img, 350 if i==0 else 200))
    return frames

def dog_interact():
    frames = []
    for i, leg in enumerate([1, 2, 1]):
        img, draw = make_canvas()
        draw_dog_body(draw, leg_phase=leg, tail_up=True, eye_open=True)
        # Tongue out on frame 1
        if i == 1:
            for (x,y) in [(5,4),(6,4),(5,5)]:
                px(draw, x, y, (255,100,100,255))
        frames.append((img, 80))
    return frames

def dog_alert():
    frames = []
    for i in range(3):
        img, draw = make_canvas()
        draw_dog_body(draw, leg_phase=i%2, tail_up=False, eye_open=True)
        px(draw, 10, 1, (100,180,255,200))
        px(draw, 10, 2, (100,180,255,200))
        frames.append((img, 70))
    return frames


# ── FISH sprites ──────────────────────────────────────────────────────────────

def draw_fish(draw, fin_up=True, mouth_open=False, offset_y=0):
    o = offset_y
    # Body — oval
    body = [
        (4,4+o),(5,4+o),(6,4+o),(7,4+o),(8,4+o),
        (3,5+o),(4,5+o),(5,5+o),(6,5+o),(7,5+o),(8,5+o),(9,5+o),
        (3,6+o),(4,6+o),(5,6+o),(6,6+o),(7,6+o),(8,6+o),(9,6+o),
        (3,7+o),(4,7+o),(5,7+o),(6,7+o),(7,7+o),(8,7+o),(9,7+o),
        (4,8+o),(5,8+o),(6,8+o),(7,8+o),(8,8+o),
    ]
    for (x,y) in body:
        px(draw, x, y, FB)
    # Shimmer
    for (x,y) in [(5,5+o),(6,5+o),(7,5+o),(5,6+o),(6,6+o)]:
        px(draw, x, y, FL)

    # Tail
    tail = [(1,4+o),(2,4+o),(1,5+o),(2,5+o),(1,6+o),(2,6+o),
            (1,7+o),(2,7+o),(1,8+o),(2,8+o)]
    for (x,y) in tail:
        px(draw, x, y, FO)

    # Outline
    for x in range(3,10): px(draw, x, 3+o, BK); px(draw, x, 9+o, BK)
    for y in range(4,9): px(draw, 2+o, y, BK); px(draw, 10, y+o, BK)
    px(draw,0,5+o,BK); px(draw,0,6+o,BK); px(draw,0,7+o,BK)

    # Dorsal fin
    if fin_up:
        fin = [(5,2+o),(6,2+o),(7,2+o),(6,3+o),(7,3+o)]
    else:
        fin = [(6,3+o),(7,3+o)]
    for (x,y) in fin:
        px(draw, x, y, FO)

    # Eye
    px(draw, 9, 6+o, FE)
    draw.rectangle([9*SCALE+1, (6+o)*SCALE+1, 9*SCALE+2, (6+o)*SCALE+2], fill=W)

    # Mouth
    if mouth_open:
        px(draw, 10, 6+o, (255,200,150,255))
    else:
        draw.rectangle([10*SCALE, (6+o)*SCALE+SCALE//2, 10*SCALE+SCALE//2, (6+o)*SCALE+SCALE//2+1], fill=BK)

    # Bubbles (small circles)
    bc = (150, 200, 255, 180)
    draw.ellipse([11*SCALE, (4+o)*SCALE, 11*SCALE+SCALE-1, (4+o)*SCALE+SCALE-1], outline=bc)
    draw.ellipse([12*SCALE+2, (3+o)*SCALE, 12*SCALE+SCALE+1, (3+o)*SCALE+SCALE-1], outline=bc)


def fish_idle():
    frames = []
    for fin_up, off in [(True,0),(True,0),(False,0),(True,0)]:
        img, draw = make_canvas()
        draw_fish(draw, fin_up=fin_up, mouth_open=False, offset_y=off)
        frames.append((img, 120))
    return frames

def fish_swim():
    frames = []
    for fin_up, off in [(True,-1),(False,0),(True,1),(False,0)]:
        img, draw = make_canvas()
        draw_fish(draw, fin_up=fin_up, mouth_open=False, offset_y=off)
        frames.append((img, 100))
    return frames

def fish_alert():
    frames = []
    for i in range(3):
        img, draw = make_canvas()
        draw_fish(draw, fin_up=True, mouth_open=(i%2==0), offset_y=0)
        frames.append((img, 70))
    return frames


# ── Save GIF ──────────────────────────────────────────────────────────────────

def save_gif(frames, path):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    pil_frames = []
    durations  = []
    for (img, delay) in frames:
        # Convert to palette mode for GIF (keep transparency)
        converted = img.convert("RGBA")
        pil_frames.append(converted)
        durations.append(delay)

    pil_frames[0].save(
        path,
        save_all=True,
        append_images=pil_frames[1:],
        loop=0,
        duration=durations,
        disposal=2,
    )
    print(f"  saved  {path}  ({len(frames)} frames)")


# ── Main ──────────────────────────────────────────────────────────────────────

def main():
    print("🎨 Drawing pixel art sprites...\n")

    sprites = {
        "assets/cat/idle.gif":     cat_idle(),
        "assets/cat/walk.gif":     cat_walk(),
        "assets/cat/sleep.gif":    cat_sleep(),
        "assets/cat/interact.gif": cat_interact(),
        "assets/cat/alert.gif":    cat_alert(),

        "assets/dog/idle.gif":     dog_idle(),
        "assets/dog/walk.gif":     dog_walk(),
        "assets/dog/sleep.gif":    dog_sleep(),
        "assets/dog/interact.gif": dog_interact(),
        "assets/dog/alert.gif":    dog_alert(),

        "assets/fish/idle.gif":    fish_idle(),
        "assets/fish/swim.gif":    fish_swim(),
        "assets/fish/alert.gif":   fish_alert(),
    }

    for path, frames in sprites.items():
        save_gif(frames, path)

    print(f"\n✅ All {len(sprites)} sprites generated!")
    print("Run: cargo run")

if __name__ == "__main__":
    main()
