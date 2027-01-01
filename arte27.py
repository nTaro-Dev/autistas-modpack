"""Pinta el menu nuevo en pixel art de 640x360 por capas (el juego las mueve a distinta velocidad), el logo y el icono. Solo numpy y Pillow."""
import math, random, sys
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw
ROOT = Path(__file__).parent; OUT = ROOT / "mod/src/main/resources/assets/sinergia/textures/gui"; W, H = 640, 360
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16 - 0.47
NOCHE, LATON, AURORA, HUESO = (13, 20, 32), (222, 170, 76), (92, 214, 184), (240, 230, 207)
# del cenit al horizonte
CIELO = [(10, 13, 30), (14, 20, 44), (18, 31, 60), (22, 46, 74), (28, 66, 88), (42, 92, 100), (78, 122, 108), (140, 148, 108), (206, 168, 104), (236, 188, 118)]


def rampa(v, colores):
    """Lleva v (0..1) a una paleta con tramado ordenado: bandas limpias de pixel art, no degradado liso."""
    h, w = v.shape; t = np.tile(BAYER, (h // 4 + 1, w // 4 + 1))[:h, :w]; n = len(colores)
    return np.array(colores)[np.clip(np.floor(v * (n - 1) + 0.5 + t * 0.9), 0, n - 1).astype(int)]


def ruido(w, sem, *octavas):
    r = np.random.default_rng(sem); x = np.arange(w); y = np.zeros(w)
    for paso, amp in octavas:
        p = r.uniform(-1, 1, w // paso + 3); k = x / paso; i = k.astype(int); f = k - i; f = f * f * (3 - 2 * f); y += amp * (p[i] * (1 - f) + p[i + 1] * f)
    return y


def capa(): return Image.new("RGBA", (W, H))


def cielo():
    y, x = np.mgrid[0:H, 0:W]; cx, cy, R = 418, 128, 78; d = np.hypot(x - cx, y - cy)
    v = np.clip((y / 285) ** 1.25 + 0.16 * np.exp(-(d / 150) ** 2), 0, 1); a = rampa(v, CIELO)
    onda = ruido(W, 5, (90, 20), (34, 7)); cort = np.clip(1 - np.abs(y - (74 + onda[None])) / 46, 0, 1) * (0.5 + 0.5 * np.sin(x * 0.21 + onda[None] * 0.5)) * (x < 330) * np.clip((330 - x) / 120, 0, 1)
    t = np.tile(BAYER, (90, 160)) + 0.47; a[(cort > 0.25 + t * 0.9)] = (38, 104, 110); a[(cort > 0.62 + t * 0.7)] = AURORA   # aurora
    r = random.Random(11)
    for _ in range(330):
        px, py = r.randrange(W), int(r.random() ** 1.6 * 210); c = r.choice([(96, 116, 140), (150, 168, 176), (240, 236, 214)])
        if d[py, px] > R + 6: a[py, px] = c
        if r.random() < 0.05 and 2 < px < W - 2 and 2 < py and d[py, px] > R + 10: a[py, px - 1:px + 2] = c; a[py - 1:py + 2, px] = c
    im = Image.fromarray(a.astype("uint8")).convert("RGBA"); g = ImageDraw.Draw(im)
    # astrolabio: aro dentado de laton alrededor de la luna
    for i in range(48):
        q = math.tau * i / 48; r0 = R + 13; r1 = r0 + (7 if i % 4 == 0 else 3); g.line([(cx + r0 * math.cos(q), cy + r0 * math.sin(q)), (cx + r1 * math.cos(q), cy + r1 * math.sin(q))], fill=(150, 112, 62) if i % 4 else LATON, width=2 if i % 4 == 0 else 1)
    g.ellipse([cx - R - 13, cy - R - 13, cx + R + 13, cy + R + 13], outline=(150, 112, 62), width=2); g.arc([cx - R - 13, cy - R - 13, cx + R + 13, cy + R + 13], 170, 300, fill=LATON, width=2)
    a = np.array(im); sombra = np.clip(((x - cx) * 0.75 + (y - cy) * 0.66) / (2 * R) + 0.5, 0, 1); luna = rampa(sombra, [(250, 240, 212), (240, 224, 186), (222, 200, 160), (190, 168, 140), (146, 132, 128), (100, 102, 118)]); a[d < R, :3] = luna[d < R]
    for mx, my, mr in ((-30, -26, 15), (14, -40, 9), (26, 4, 18), (-14, 24, 12), (-48, 8, 7), (6, 48, 8), (44, -22, 6), (-4, -6, 5)):
        e = np.hypot(x - cx - mx, y - cy - my); m = (e < mr) & (d < R - 1); a[m, :3] = (a[m, :3] * 0.86).astype("uint8"); m = (e < mr) & (e > mr - 2) & ((x - cx - mx) + (y - cy - my) > 0) & (d < R - 1); a[m, :3] = np.minimum(255, a[m, :3] * 1.28).astype("uint8")
    return Image.fromarray(a)


def isla(g, cx, cy, w, sem, torre):
    """Isla flotante del End con su ciudad y coros."""
    r = random.Random(sem); P, S, L = (214, 208, 150), (112, 106, 96), (240, 236, 184)
    for i in range(-w, w + 1):
        k = abs(i) / w; fondo = int((1 - k ** 1.7) * w * 0.62 + r.uniform(-3, 3)); top = int(3 * k * k)
        if fondo < 2: continue
        g.line([(cx + i, cy + top), (cx + i, cy + top + fondo)], fill=S); g.line([(cx + i, cy + top + 2), (cx + i, cy + top + 2 + fondo // 3)], fill=(150, 142, 116)); g.line([(cx + i, cy + top), (cx + i, cy + top + 2)], fill=P); g.point((cx + i, cy + top), fill=L)
    for dx, alto, an in torre:
        M, MS, ML = (126, 84, 138), (84, 56, 104), (170, 122, 176); x = cx + dx
        g.rectangle([x - an, cy - alto, x + an, cy + 2], fill=M); g.rectangle([x + an // 2, cy - alto, x + an, cy + 2], fill=MS); g.line([(x - an, cy - alto), (x - an, cy + 1)], fill=ML)
        for k in range(8, alto, 13): g.rectangle([x - an - 2, cy - k, x + an + 2, cy - k + 1], fill=ML); g.rectangle([x - 1, cy - k - 6, x, cy - k - 4], fill=(255, 214, 130))
        g.rectangle([x - an - 3, cy - alto - 4, x + an + 3, cy - alto], fill=M); g.line([(x - an - 3, cy - alto - 4), (x + an + 3, cy - alto - 4)], fill=ML)
        for k in range(-an - 3, an + 4, 4): g.rectangle([x + k, cy - alto - 7, x + k + 1, cy - alto - 4], fill=M)
    for _ in range(w // 9):
        x = cx + r.randint(-w + 10, w - 10); h = r.randint(7, 15); g.line([(x, cy + 1), (x, cy - h)], fill=(104, 70, 112))
        for s in (-1, 1):
            k = r.randint(3, h - 2); g.line([(x, cy - k), (x + s * 3, cy - k), (x + s * 3, cy - k - 4)], fill=(104, 70, 112)); g.rectangle([x + s * 3 - 1, cy - k - 6, x + s * 3 + 1, cy - k - 4], fill=(206, 176, 214))


def islas():
    im = capa(); g = ImageDraw.Draw(im); isla(g, 312, 96, 40, 3, [(-12, 42, 5), (10, 26, 4)]); isla(g, 566, 86, 34, 8, [(6, 30, 4)]); isla(g, 300, 190, 16, 5, []); isla(g, 498, 176, 13, 9, []); return im


def castillo(g, x, base, C, L, V):
    """Castillo final del Twilight a lo lejos: torres con agujas."""
    for dx, w, h, aguja in ((-44, 8, 46, 20), (-26, 12, 66, 26), (0, 17, 92, 36), (26, 12, 72, 26), (46, 8, 50, 20), (-62, 6, 30, 14), (62, 6, 34, 14)):
        g.rectangle([x + dx - w, base - h, x + dx + w, base + 40], fill=C); g.line([(x + dx - w, base - h), (x + dx - w, base + 40)], fill=L); g.rectangle([x + dx - w - 2, base - h - 3, x + dx + w + 2, base - h], fill=C)
        g.polygon([(x + dx - w, base - h - 3), (x + dx, base - h - 3 - aguja), (x + dx + w, base - h - 3)], fill=C); g.line([(x + dx - w, base - h - 3), (x + dx, base - h - 3 - aguja)], fill=L)
        for k in range(10, h - 4, 15): g.rectangle([x + dx - 1, base - h + k, x + dx, base - h + k + 3], fill=V)


def montes():
    im = capa(); g = ImageDraw.Draw(im)
    for base, oct_, c, l in ((246, ((120, 30), (40, 12), (12, 4)), (58, 92, 104), (98, 132, 124)), (272, ((90, 24), (30, 9), (9, 3)), (38, 68, 84), (66, 100, 104))):
        y = base + ruido(W, base, *oct_)
        if base == 272: castillo(g, 452, 246, (36, 58, 78), (74, 104, 112), (255, 206, 120))
        for x in range(W): g.line([(x, y[x]), (x, H)], fill=c); g.point((x, int(y[x])), fill=l)
    a = np.array(im); yy, xx = np.mgrid[0:H, 0:W]; t = np.tile(BAYER, (90, 160)) + 0.47; n = np.clip(1 - np.abs(yy - 296 - ruido(W, 2, (70, 6))[None]) / 26, 0, 1); m = (n > 0.3 + t * 0.7) & (a[..., 3] > 0); a[m, :3] = (70, 110, 114); return Image.fromarray(a)   # niebla


def arbol(g, x, base, alto, grosor, C, L, r):
    """Roble gigante del bosque crepuscular: raices, tronco y copa en manchas."""
    for i in range(int(alto)):
        k = i / alto; w = grosor * (1 - 0.55 * k) + max(0, 1 - i / 14) ** 2 * grosor * 1.3; g.line([(x - w, base - i), (x + w, base - i)], fill=C); g.line([(x - w, base - i), (x - w + max(1, w * 0.3), base - i)], fill=L)
    bolas = [(x + r.uniform(-1, 1) * alto * 0.36, base - alto - r.uniform(-0.12, 0.2) * alto, r.uniform(0.1, 0.19) * alto) for _ in range(13)]
    for bx, by, br in bolas: mancha(g, bx, by, br, C, r)
    for bx, by, br in bolas: mancha(g, bx - br * 0.28, by - br * 0.42, br * 0.5, L, r)


def mancha(g, x, y, R, c, r):
    for i in range(int(-R), int(R) + 1):
        w = math.sqrt(max(0, R * R - i * i)) * r.uniform(0.9, 1.14); g.line([(x - w * 1.25, y + i * 0.8), (x + w * 1.25, y + i * 0.8)], fill=c)


def bosque():
    im = capa(); g = ImageDraw.Draw(im); r = random.Random(21); C, L = (20, 42, 54), (36, 70, 74)
    for x in range(-10, W + 20, 34): arbol(g, x + r.uniform(-9, 9), 318 + r.uniform(-4, 6), r.uniform(44, 74), r.uniform(2, 4), C, L, r)
    y = 306 + ruido(W, 31, (60, 6), (14, 3))
    for x in range(W): g.line([(x, y[x]), (x, H)], fill=C)
    return im


def frente():
    """Primer plano: risco a la derecha para el personaje y rueda de laton."""
    im = capa(); g = ImageDraw.Draw(im); r = random.Random(77); C, L, M = (9, 20, 29), (24, 50, 54), (46, 88, 76)
    ex, ey, R = 604, 300, 44                                             # engranaje de Create medio enterrado
    for i in range(16):
        q = math.tau * i / 16; g.polygon([(ex + (R + 9) * math.cos(q + s) if abs(s) < 0.09 else ex + R * math.cos(q + s), ey + (R + 9) * math.sin(q + s) if abs(s) < 0.09 else ey + R * math.sin(q + s)) for s in (-0.13, -0.08, 0.08, 0.13)], fill=(138, 98, 50))
    g.ellipse([ex - R, ey - R, ex + R, ey + R], fill=(138, 98, 50)); g.arc([ex - R, ey - R, ex + R, ey + R], 150, 310, fill=LATON, width=2); g.ellipse([ex - 31, ey - 31, ex + 31, ey + 31], fill=(70, 52, 38)); g.ellipse([ex - 12, ey - 12, ex + 12, ey + 12], fill=(138, 98, 50))
    for i in range(6): q = math.tau * i / 6 + 0.3; g.line([(ex, ey), (ex + 33 * math.cos(q), ey + 33 * math.sin(q))], fill=(138, 98, 50), width=6)
    g.ellipse([ex - 5, ey - 5, ex + 5, ey + 5], fill=(40, 32, 28))
    x = np.arange(W); y = 346 - 30 / (1 + np.exp(-(x - 400) / 14)) + ruido(W, 41, (50, 4), (11, 2)); y[x > 560] += (x[x > 560] - 560) * 0.12
    for i in range(W): g.line([(i, y[i]), (i, H)], fill=C); g.line([(i, y[i]), (i, y[i] + 1 + (i * 7 % 3))], fill=M if i > 385 else L)
    for _ in range(260):
        i = r.randrange(W); h = r.randint(2, 7); g.line([(i, y[i]), (i + r.randint(-2, 2), y[i] - h)], fill=r.choice((C, L, M) if i > 385 else (C, C, L)))
    for i in (432, 455, 548): g.line([(i, y[i]), (i, y[i] - 6)], fill=(210, 200, 170)); g.rectangle([i - 4, y[i] - 9, i + 4, y[i] - 6], fill=(96, 196, 168)); g.line([(i - 3, y[i] - 10), (i + 3, y[i] - 10)], fill=(170, 240, 210))   # setas luminosas
    return im


LETRAS = {"A": ["01110", "11011", "11011", "11111", "11011", "11011", "11011"], "U": ["11011", "11011", "11011", "11011", "11011", "11111", "01110"], "T": ["11111", "11111", "01110", "01110", "01110", "01110", "01110"],
          "I": ["111", "111", "111", "111", "111", "111", "111"], "S": ["01111", "11111", "11000", "01110", "00011", "11111", "11110"]}


def logo():
    """Letras de bloque talladas en laton, con bisel, remaches y un corte de aurora. 512x128."""
    E = 11; w = sum(len(LETRAS[c][0]) * E + 7 for c in "AUTISTAS") - 7; im = Image.new("RGBA", (512, 128)); x0 = (512 - w) // 2; y0 = 18; m = np.zeros((128, 512), bool); x = x0
    for c in "AUTISTAS":
        for j, f in enumerate(LETRAS[c]):
            for i, v in enumerate(f):
                if v == "1": m[y0 + j * E:y0 + (j + 1) * E, x + i * E:x + (i + 1) * E] = True
        x += len(LETRAS[c][0]) * E + 7
    mueve = lambda q, dx, dy: np.roll(np.roll(q, dx, 1), dy, 0); gordo = np.zeros_like(m)
    for dx in range(-4, 5):
        for dy in range(-4, 5): gordo |= mueve(m, dx, dy)
    a = np.zeros((128, 512, 4), "uint8"); fondo = gordo.copy()
    for k in range(1, 8): fondo |= mueve(gordo, 0, k)
    a[fondo] = (*NOCHE, 255); a[mueve(gordo, 0, 7) & ~gordo] = (6, 10, 18, 255); prof = np.zeros_like(m)
    for k in range(1, 5): prof |= mueve(m, 0, k)
    a[prof] = (104, 66, 34, 255); yy, xx = np.mgrid[0:128, 0:512]; v = np.clip((yy - y0) / (7 * E), 0, 1)
    cara = rampa(v, [(255, 236, 176), (250, 214, 130), (232, 182, 88), (206, 148, 62), (176, 116, 50)]); a[m, :3] = cara[m]; a[m, 3] = 255
    luz = m & ~mueve(m, 0, 2); a[luz, :3] = (255, 250, 222); iz = m & ~mueve(m, 2, 0); a[iz, :3] = np.minimum(255, a[iz, :3] * 1.12).astype("uint8"); som = m & ~mueve(m, 0, -2); a[som, :3] = (138, 88, 42); de = m & ~mueve(m, -2, 0); a[de, :3] = (a[de, :3] * 0.8).astype("uint8")
    t = np.tile(BAYER, (32, 128)) + 0.47; corte = np.abs(yy - (y0 + 46) + (xx - 256) * 0.045); q = m & (corte < 5); a[q & (corte < 1.5)] = (214, 255, 240, 255); z = q & (corte >= 1.5) & (corte < 3.6); a[z] = (*AURORA, 255); z = q & (corte >= 3.6) & (t > 0.5); a[z] = (40, 120, 116, 255)
    im = Image.fromarray(a); g = ImageDraw.Draw(im); g.line([(x0 + 20, 118), (492 - x0, 118)], fill=(*LATON, 255)); g.polygon([(256, 113), (262, 118), (256, 123), (250, 118)], fill=(*AURORA, 255)); g.line([(x0 + 20, 120), (492 - x0, 120)], fill=(104, 66, 34, 255)); return im


def icono(c, i, b, f):
    im = Image.alpha_composite(Image.alpha_composite(c, i), b).crop((330, 40, 510, 220)).resize((256, 256), Image.NEAREST); g = ImageDraw.Draw(im); E = 20; x, y = 78, 60
    for dx, dy, col in ((0, 10, NOCHE), (-6, 0, NOCHE), (6, 0, NOCHE), (0, -6, NOCHE), (0, 6, (104, 66, 34)), (0, 0, None)):
        for j, fila in enumerate(LETRAS["A"]):
            for k, v in enumerate(fila):
                if v == "1": g.rectangle([x + dx + k * E, y + dy + j * E, x + dx + k * E + E - 1, y + dy + j * E + E - 1], fill=col or [(255, 236, 176), (250, 214, 130), (240, 196, 104), (232, 182, 88), (214, 158, 70), (196, 136, 58), (176, 116, 50)][j])
    for k, col in ((0, NOCHE), (4, LATON), (9, NOCHE)): g.rectangle([k, k, 255 - k, 255 - k], outline=col, width=5)
    return im.convert("RGB")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True); capas = {"cielo": cielo(), "islas": islas(), "montes": montes(), "bosque": bosque(), "frente": frente()}
    for n in ("fondo", "intro_1", "intro_2", "intro_3"): (OUT / f"{n}.png").unlink(missing_ok=True)
    for n, im in capas.items(): (im.convert("RGB") if n == "cielo" else im).save(OUT / f"menu_{n}.png", optimize=True)
    logo().save(OUT / "logo.png", optimize=True); ic = icono(capas["cielo"], capas["islas"], capas["montes"], None); (ROOT / "arte").mkdir(exist_ok=True); ic.save(ROOT / "arte/icono.png"); ic.save(ROOT / "mod/src/main/resources/logo.png")
    t = capas["cielo"]
    for n in ("islas", "montes", "bosque", "frente"): t = Image.alpha_composite(t, capas[n])
    l = logo(); t = t.resize((1280, 720), Image.NEAREST); t.alpha_composite(l, (40, 40)); t.save(sys.argv[1] if len(sys.argv) > 1 else ROOT / "arte/menu.png"); ic.save(ROOT / "arte/icono.png")
