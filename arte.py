"""Compone el arte manga del menu y la intro a partir de capturas del propio juego (arte/fuente, fondo verde) y dibujo por codigo."""
import math, random
from pathlib import Path
import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).parent; SRC = ROOT / "arte/fuente"; OUT = ROOT / "mod/src/main/resources/assets/sinergia/textures/gui"; OUT.mkdir(parents=True, exist_ok=True)
TINTA, PAPEL, ROJO = (11, 11, 14), (242, 239, 230), (195, 18, 47)
FUENTES = Path("C:/Windows/Fonts"); random.seed(7)


def tono(h, w, nivel, paso=7):
    """Trama de puntos: nivel 0..1 (matriz o numero) es la cantidad de tinta."""
    y, x = np.mgrid[0:h, 0:w]; u, v = (x + y) % paso - paso / 2, (x - y) % paso - paso / 2
    return np.hypot(u, v) < np.sqrt(np.broadcast_to(nivel, (h, w))) * paso * 0.72


def figura(nombre, alto, caja=None, contorno=5):
    """Recorta el verde, pasa a tinta con trama y deja el pelo en rojo. Devuelve RGBA con contorno negro y halo blanco."""
    im = Image.open(SRC / f"{nombre}.png").convert("RGB"); im = im.crop((10, 34, im.width - 10, im.height - 10)); a = np.asarray(im).astype(int)
    r, g, b = a[..., 0], a[..., 1], a[..., 2]
    m = ~((g > r * 1.12 + 6) & (g > b * 1.5 + 8)); m = np.asarray(Image.fromarray((m * 255).astype("uint8")).filter(ImageFilter.MedianFilter(5))) > 127
    ys, xs = np.nonzero(m); y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    if caja: x0, y0, x1, y1 = x0 + int((x1 - x0) * caja[0]), y0 + int((y1 - y0) * caja[1]), x0 + int((x1 - x0) * caja[2]), y0 + int((y1 - y0) * caja[3])
    a, m = a[y0:y1, x0:x1], m[y0:y1, x0:x1]; k = alto / a.shape[0]; t = (round(a.shape[1] * k), alto)
    a = np.asarray(Image.fromarray(a.astype("uint8")).resize(t, Image.BICUBIC)).astype(int); m = np.asarray(Image.fromarray((m * 255).astype("uint8")).resize(t, Image.BICUBIC)) > 127
    r, g, b = a[..., 0], a[..., 1], a[..., 2]; lum = (0.3 * r + 0.59 * g + 0.11 * b) / 255; lum = np.clip((lum - 0.05) / 0.45, 0, 1) ** 0.8
    h, w = lum.shape; out = np.zeros((h, w, 4), "uint8"); out[..., :3] = PAPEL
    out[tono(h, w, np.clip(0.95 - lum * 1.35, 0, 1), 6), :3] = TINTA; out[lum < 0.16, :3] = TINTA
    pelo = (b > g * 1.18) & (r > g * 1.02) & (b > 55) & (np.mgrid[0:h, 0:w][0] < h * 0.62)
    out[pelo, :3] = ROJO; out[pelo & (lum < 0.36), :3] = (120, 8, 28)
    # lineas de tinta en los cambios fuertes de luz
    L = Image.fromarray((lum * 255).astype("uint8")).filter(ImageFilter.GaussianBlur(1.2)); e = np.abs(np.gradient(np.asarray(L).astype(float))[0]) + np.abs(np.gradient(np.asarray(L).astype(float))[1])
    out[(e > 26), :3] = TINTA
    pad = contorno * 3; masc = Image.new("L", (w + pad * 2, h + pad * 2)); masc.paste(Image.fromarray((m * 255).astype("uint8")), (pad, pad))
    gordo = lambda n: masc.filter(ImageFilter.MaxFilter(n * 2 + 1)); res = Image.new("RGBA", masc.size)
    res.paste(PAPEL + (255,), mask=gordo(contorno + 3)); res.paste(TINTA + (255,), mask=gordo(contorno)); cuerpo = Image.fromarray(out[..., :3]); res.paste(cuerpo, (pad, pad), Image.fromarray((m * 255).astype("uint8")))
    return res


def lineas(w, h, cx, cy, n, hueco, color, grosor=(0.4, 1.6)):
    """Lineas de velocidad radiales hacia (cx, cy)."""
    im = Image.new("RGBA", (w * 2, h * 2)); d = ImageDraw.Draw(im); R = math.hypot(w, h) * 2.2
    for i in range(n):
        a = math.tau * (i + random.random()) / n; g = math.radians(random.uniform(*grosor)); r = hueco * 2 * random.uniform(0.8, 1.5)
        d.polygon([(cx * 2 + r * math.cos(a), cy * 2 + r * math.sin(a)), (cx * 2 + R * math.cos(a - g), cy * 2 + R * math.sin(a - g)), (cx * 2 + R * math.cos(a + g), cy * 2 + R * math.sin(a + g))], fill=color)
    return im.resize((w, h), Image.LANCZOS)


def pega(f, s, x, y): f.alpha_composite(s, (max(0, x), max(0, y)), (max(0, -x), max(0, -y)))


def aplica(im, mascara, color):
    a = np.array(im); a[mascara, :3] = color; return Image.fromarray(a)


def engranaje(r, dientes, color, borde):
    im = Image.new("RGBA", (r * 4 + 40,) * 2); d = ImageDraw.Draw(im); c = im.width / 2; pts = []
    for i in range(dientes * 4):
        a = math.tau * i / (dientes * 4); q = r * 2 if i % 4 in (0, 1) else r * 1.66; pts.append((c + q * math.cos(a), c + q * math.sin(a)))
    d.polygon(pts, fill=color, outline=borde, width=10)
    d.ellipse([c - r * 1.2, c - r * 1.2, c + r * 1.2, c + r * 1.2], outline=borde, width=10)
    for i in range(6):
        a = math.tau * i / 6; x, y = c + r * 0.86 * math.cos(a), c + r * 0.86 * math.sin(a); d.ellipse([x - r * .22, y - r * .22, x + r * .22, y + r * .22], fill=borde)
    d.ellipse([c - r * .35, c - r * .35, c + r * .35, c + r * .35], fill=borde); return im.resize((r * 2 + 20,) * 2, Image.LANCZOS)


def fondo():
    W, H = 1280, 720; f = Image.new("RGBA", (W, H), TINTA + (255,)); y, x = np.mgrid[0:H, 0:W]
    f = aplica(f, tono(H, W, np.clip((x / W - 0.25) * 0.55, 0, 0.5) * np.clip(1.15 - y / H, 0, 1), 8), (58, 58, 68))
    luna = np.hypot(x - 880, y - 270); f = aplica(f, luna < 262, PAPEL); f = aplica(f, (luna < 262) & tono(H, W, np.clip((x - 880 + (y - 270) * 0.7) / 560, 0, 0.45), 7), (150, 147, 142))
    for cx, cy, cr in ((790, 180, 42), (960, 150, 24), (1010, 330, 50), (820, 370, 30)): f = aplica(f, (np.hypot(x - cx, y - cy) < cr) & tono(H, W, 0.22, 6), (128, 125, 121))
    f.alpha_composite(lineas(W, H, 880, 270, 130, 330, PAPEL + (70,), (0.05, 0.35)))
    for base, amp, col, sem in ((520, 150, (44, 44, 53), 3), (600, 110, (24, 24, 30), 9)):     # cordilleras
        rnd = random.Random(sem); p = [(0, H)]; px = -40
        while px < W + 80: p.append((px, base - rnd.uniform(0.1, 1) * amp)); px += rnd.uniform(40, 110); p.append((px, base + rnd.uniform(-10, 30))); px += rnd.uniform(30, 80)
        capa = Image.new("RGBA", (W, H)); d = ImageDraw.Draw(capa); d.polygon(p + [(W + 80, H)], fill=col + (255,)); d.line(p, fill=PAPEL + (255,), width=2); f.alpha_composite(capa)
    d = ImageDraw.Draw(f)
    d.polygon([(560, 720), (700, 640), (1130, 628), (1280, 660), (1280, 720)], fill=TINTA + (255,)); d.line([(560, 720), (700, 640), (1130, 628), (1280, 660)], fill=PAPEL + (255,), width=3)
    s = figura("espada", 640, contorno=5); pega(f, s, 905 - s.width // 2, 70)
    d = ImageDraw.Draw(f)
    for i in range(150):                                                                     # hierba de tinta sobre los pies
        bx = random.uniform(600, 1280); d.line([(bx, 722), (bx + random.uniform(-14, 14), random.uniform(655, 700))], fill=TINTA + (255,), width=4)
    osc = np.clip(1 - (x + y * 0.25) / 640, 0, 1); a = np.array(f).astype(float); a[..., :3] = a[..., :3] * (1 - osc[..., None] * 0.9) + np.array(TINTA) * osc[..., None] * 0.9; f = Image.fromarray(a.astype("uint8"))
    d = ImageDraw.Draw(f, "RGBA"); d.polygon([(560, 0), (590, 0), (400, 720), (370, 720)], fill=ROJO + (255,)); d.polygon([(602, 0), (608, 0), (418, 720), (412, 720)], fill=PAPEL + (255,))
    f.convert("RGB").save(OUT / "fondo.png", optimize=True)


def vinetas():
    W, H = 512, 1024; y, x = np.mgrid[0:H, 0:W]
    v = Image.new("RGBA", (W, H), PAPEL + (255,)); v.alpha_composite(lineas(W, H, 256, 400, 150, 230, TINTA + (255,), (0.3, 1.5)))
    s = figura("espada", 1180, contorno=8); pega(v, s, 256 - int(s.width * 0.52), 60); v.convert("RGB").save(OUT / "intro_1.png", optimize=True)

    v = Image.new("RGBA", (W, H), TINTA + (255,)); v = aplica(v, tono(H, W, np.clip(np.hypot(x - 256, y - 380) / 900, 0, 0.4), 8), (52, 52, 62)); v.alpha_composite(lineas(W, H, 256, 380, 60, 150, ROJO + (235,), (0.4, 2.2)))
    c = Image.new("RGBA", (W * 2, H * 2)); d = ImageDraw.Draw(c); C = (512, 760)                    # circulo magico
    for r, g in ((470, 10), (430, 4), (300, 8), (285, 3)): d.ellipse([C[0] - r, C[1] - r, C[0] + r, C[1] + r], outline=PAPEL + (255,), width=g)
    for k in (0, 1):
        p = [(C[0] + 430 * math.cos(math.tau * i / 3 + k * math.pi - math.pi / 2), C[1] + 430 * math.sin(math.tau * i / 3 + k * math.pi - math.pi / 2)) for i in range(3)]; d.polygon(p, outline=PAPEL + (255,), width=6)
    for i in range(24):
        a = math.tau * i / 24; px, py = C[0] + 450 * math.cos(a), C[1] + 450 * math.sin(a); L = 13; d.polygon([(px, py - L), (px + L, py), (px, py + L), (px - L, py)], fill=(ROJO if i % 3 == 0 else PAPEL) + (255,))
    v.alpha_composite(c.resize((W, H), Image.LANCZOS)); s = figura("ritual", 860, contorno=7); pega(v, s, 256 - int(s.width * 0.5), 210); v.convert("RGB").save(OUT / "intro_2.png", optimize=True)

    v = Image.new("RGBA", (W, H), PAPEL + (255,)); v = aplica(v, tono(H, W, np.clip(y / H * 0.75 - 0.08, 0, 0.7), 8), (96, 94, 92))
    for r, n, px, py, col, bo in ((230, 18, 330, 60, TINTA, PAPEL), (150, 14, -70, 330, (58, 58, 66), PAPEL), (175, 16, 290, 560, TINTA, PAPEL), (95, 12, 60, 40, ROJO, TINTA), (90, 11, 20, 770, ROJO, TINTA)):
        pega(v, engranaje(r, n, col + (255,), bo + (255,)), px - 60, py)
    s = figura("arma", 800, contorno=7); pega(v, s, 256 - int(s.width * 0.52), 250); v.convert("RGB").save(OUT / "intro_3.png", optimize=True)


def logo():
    W, H = 2048, 512; im = Image.new("RGBA", (W, H)); d = ImageDraw.Draw(im); rnd = random.Random(4)
    for i in range(26):                                                                      # brochazo rojo
        yy = 300 + i * 5 + rnd.uniform(-4, 4); d.line([(60 + rnd.uniform(0, 160), yy + 26), (1960 - rnd.uniform(0, 260), yy - 26)], fill=ROJO + (255,), width=rnd.randint(5, 11))
    t = Image.new("L", (W, H)); td = ImageDraw.Draw(t); fnt = ImageFont.truetype(str(FUENTES / "impact.ttf"), 380); px = 90
    for i, ch in enumerate("AUTISTAS"):
        td.text((px, 10 + (6 if i % 2 else 0)), ch, font=fnt, fill=255); px += int(td.textlength(ch, font=fnt)) + 14
    t = t.transform((W, H), Image.AFFINE, (1, 0.16, -50, 0, 1, 0), Image.BICUBIC)
    im.paste(TINTA + (255,), (14, 16), t.filter(ImageFilter.MaxFilter(25))); im.paste(TINTA + (255,), mask=t.filter(ImageFilter.MaxFilter(27))); im.paste(PAPEL + (255,), mask=t)
    y, x = np.mgrid[0:H, 0:W]; a = np.array(im); m = (np.array(t) > 128) & tono(H, W, np.clip((y - 230) / 330, 0, 0.62), 13); a[m, :3] = (150, 146, 140); im = Image.fromarray(a); d = ImageDraw.Draw(im)
    d.line([(70, 268), (1900, 168)], fill=TINTA + (255,), width=9); d.line([(70, 274), (1900, 174)], fill=(0, 0, 0, 0), width=3)   # corte de espada
    f2 = ImageFont.truetype(str(FUENTES / "YuGothB.ttc"), 74); txt = "アウティスタス"; x0 = 1690 - int(d.textlength(txt, font=f2)); d.rectangle([x0 - 22, 398, x0 + d.textlength(txt, font=f2) + 22, 496], fill=PAPEL + (255,), outline=TINTA + (255,), width=6); d.text((x0, 402), txt, font=f2, fill=TINTA + (255,))
    im.resize((1024, 256), Image.LANCZOS).save(OUT / "logo.png", optimize=True)


def icono():
    v = Image.new("RGBA", (512, 512), TINTA + (255,)); v.alpha_composite(lineas(512, 512, 256, 230, 70, 150, ROJO + (255,), (0.6, 2.4)))
    s = figura("espada", 900, contorno=9); pega(v, s, 256 - int(s.width * 0.54), -40); ImageDraw.Draw(v).rectangle([0, 0, 511, 511], outline=PAPEL + (255,), width=14)
    v = v.convert("RGB").resize((256, 256), Image.LANCZOS); v.save(ROOT / "arte/icono.png"); v.save(ROOT / "mod/src/main/resources/logo.png")


if __name__ == "__main__":
    fondo(); vinetas(); logo(); icono()
    print({p.name: round(p.stat().st_size / 1024) for p in OUT.glob("*.png")})
