"""Turn upscaled, uneven 'pixel art' into a true-pixel image.
Fits K grid cells per axis to the colour edges (dynamic programming), takes each cell's median colour,
flood-fills the black outer background to transparent."""
import sys, numpy as np
from PIL import Image

src, K, out = sys.argv[1], int(sys.argv[2]), sys.argv[3]
a = np.asarray(Image.open(src).convert('RGB')).astype(np.int32)
N = a.shape[0]

def cuts(axis):
    d = np.abs(np.diff(a, axis=axis)).sum(axis=2).sum(axis=1 - axis if axis == 1 else 1).astype(float)
    e = np.zeros(N + 1); e[1:N] = d / d.max()          # edge strength at boundary i (between i-1 and i)
    t = N / K; lo, hi = int(t * 0.55), int(t * 1.6) + 1
    lam = 0.004
    NEG = -1e18
    best = np.full((K + 1, N + 1), NEG); prev = np.zeros((K + 1, N + 1), int)
    best[0, 0] = 0
    for k in range(1, K + 1):
        for i in range(1, N + 1):
            js = np.arange(max(0, i - hi), i - lo + 1)
            if len(js) == 0: continue
            v = best[k - 1, js] - lam * (i - js - t) ** 2
            j = np.argmax(v)
            if v[j] > NEG / 2:
                best[k, i] = v[j] + (e[i] if i < N else 0); prev[k, i] = js[j]
    c = [N]
    for k in range(K, 0, -1): c.append(prev[k, c[-1]])
    return c[::-1]

xs, ys = cuts(1), cuts(0)
img = np.zeros((K, K, 4), np.uint8)
for r in range(K):
    for q in range(K):
        y0, y1, x0, x1 = ys[r], ys[r + 1], xs[q], xs[q + 1]
        my, mx = max(1, (y1 - y0) // 4), max(1, (x1 - x0) // 4)
        cell = a[y0 + my:y1 - my, x0 + mx:x1 - mx].reshape(-1, 3)
        if len(cell) == 0: cell = a[y0:y1, x0:x1].reshape(-1, 3)
        img[r, q, :3] = np.median(cell, axis=0); img[r, q, 3] = 255

# outer black background -> transparent (flood fill from the border)
dark = img[:, :, :3].max(axis=2) < 110
seen = np.zeros_like(dark); stack = [(r, q) for r in range(K) for q in (0, K - 1)] + [(r, q) for q in range(K) for r in (0, K - 1)]
while stack:
    r, q = stack.pop()
    if 0 <= r < K and 0 <= q < K and dark[r, q] and not seen[r, q]:
        seen[r, q] = True; stack += [(r + 1, q), (r - 1, q), (r, q + 1), (r, q - 1)]
img[seen] = 0
Image.fromarray(img, 'RGBA').save(out)
Image.fromarray(img, 'RGBA').resize((K * 12, K * 12), Image.NEAREST).save(out.replace('.png', '-preview.png'))
print(K, 'cell widths x', sorted(set(np.diff(xs))), 'y', sorted(set(np.diff(ys))))

# reduce source noise to a fixed palette (transparent pixels stay transparent)
if len(sys.argv) > 4:
    n = int(sys.argv[4])
    im = Image.fromarray(img, 'RGBA')
    rgb = im.convert('RGB').quantize(colors=n, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE).convert('RGB')
    q = np.dstack([np.asarray(rgb), img[:, :, 3]]); q[img[:, :, 3] == 0] = 0
    Image.fromarray(q, 'RGBA').save(out)
    Image.fromarray(q, 'RGBA').resize((K * 12, K * 12), Image.NEAREST).save(out.replace('.png', '-preview.png'))
    print('colours', len(np.unique(q.reshape(-1, 4), axis=0)))
