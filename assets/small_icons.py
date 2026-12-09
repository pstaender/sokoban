"""Hand-drawn 16x16 and 32x32 versions of the Boxworks icon, in the palette of the 64x64 one."""
import sys
from PIL import Image

PAL = {
    '.': (0, 0, 0, 0),
    'F': (0xd7, 0xe0, 0xfb), 'f': (0xa7, 0xc8, 0xf0),   # light frame, its shade
    'K': (0x0d, 0x02, 0x35),                              # outline
    'H': (0xe3, 0x55, 0xe7), 'B': (0xa7, 0x2a, 0xc3),   # brick highlight, brick
    'D': (0x6d, 0x22, 0xae), 'm': (0x21, 0x02, 0x4a),   # dark brick, mortar
    's': (0x04, 0x65, 0xb7), 'S': (0x1c, 0xa4, 0xe3), 'L': (0x50, 0xd6, 0xf9),  # sky dark..light
    'P': (0xfb, 0x78, 0xfc), 'p': (0x8b, 0x24, 0xb6), 'W': (0xfd, 0xfd, 0xfd),  # worker
    'C': (0xd7, 0xe0, 0xfb), 'c': (0xa7, 0xc8, 0xf0), 'X': (0x05, 0x4c, 0x9a),  # crate
}

def to_image(rows):
    n = len(rows)
    assert all(len(r) == n for r in rows), [len(r) for r in rows]
    im = Image.new('RGBA', (n, n))
    for y, r in enumerate(rows):
        for x, ch in enumerate(r):
            c = PAL[ch]
            im.putpixel((x, y), c if len(c) == 4 else c + (255,))
    return im

ICON16 = [
    "..FFFFFFFFFFFF..",
    ".FHHHmHHHHHmHHF.",
    "FHDDDmDDDDDmDDHF",
    "FBssssssssssssDF",
    "FHSSKKSSSSSSSSHF",
    "FBSKPWKSKKKKKKDF",
    "FmSKWWKSKCCCCKmF",
    "FHLLKKLLKCccXKHF",
    "FBLKpPKLKCccXKDF",
    "FmLKpWKLKXXXXKmF",
    "FHLKLLKLKKKKKKHF",
    "FHHHHmHHHHHmHHHF",
    "FDDmDDDDDmDDDDDF",
    "fBBBBBmBBBBmBBBf",
    ".fDDDmDDDDDmDDf.",
    "..ffffffffffff..",
]

WORKER = [
    "..KKKK..",
    ".KPPWWK.",
    "KPPWWWWK",
    "KPWWWWWK",
    "KPPWWWWK",
    ".KPPPPK.",
    "..KppK..",
    ".KpPWpK.",
    ".KpWWpK.",
    "..KKKK..",
    ".KK..KK.",
]

CRATE = [
    "KKKKKKKKKKK",
    "KCCCCCCCCcK",
    "KCXcccccXcK",
    "KCcXcccXccK",
    "KCccXcXcccK",
    "KCcccXccccK",
    "KCccXcXcccK",
    "KCcXcccXccK",
    "KCXcccccXcK",
    "KcccccccccK",
    "KKKKKKKKKKK",
]

def icon32():
    n = 32
    g = [['.'] * n for _ in range(n)]
    r = 5.5  # corner radius of the frame
    def inside(x, y, inset):
        lo, hi = inset, n - 1 - inset
        if not (lo <= x <= hi and lo <= y <= hi): return False
        rr = r - inset
        cx = min(max(x, lo + rr), hi - rr); cy = min(max(y, lo + rr), hi - rr)
        return (x - cx) ** 2 + (y - cy) ** 2 <= rr * rr
    for y in range(n):
        for x in range(n):
            if not inside(x, y, 0): continue
            if not inside(x, y, 1):
                g[y][x] = 'F' if y < n // 2 else 'f'; continue
            # brick wall everywhere inside the frame, sky cut out below
            band, ry = divmod(y - 1, 3)
            shift = 3 if band % 2 else 0
            if ry == 2 or (x + shift) % 6 == 5:
                g[y][x] = 'm'
            else:
                light = 'H' if ry == 0 else 'B'
                g[y][x] = light if y < 26 else ('B' if ry == 0 else 'D')
    # sky: rows 7..21, cols 4..27, darker at the top
    for y in range(7, 22):
        for x in range(4, 28):
            g[y][x] = 's' if y < 10 else 'S' if y < 15 else 'L'
    for x in range(4, 28):  # shadow under the top wall
        g[7][x] = 'K'
    for sprite, x0, y0 in ((WORKER, 7, 11), (CRATE, 16, 11)):
        for dy, row in enumerate(sprite):
            for dx, ch in enumerate(row):
                if ch != '.': g[y0 + dy][x0 + dx] = ch
    return [''.join(row) for row in g]

out = sys.argv[1]
to_image(ICON16).save(f'{out}/icon-16.png')
to_image(icon32()).save(f'{out}/icon-32.png')
