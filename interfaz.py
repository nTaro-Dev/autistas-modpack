"""Genera cache/rp/autistas-crepusculo.zip: la interfaz del pack en azul noche, laton y aurora.
Parte de la clasificacion por zonas de manga_ui.py (fondo, hueco, marco, texto) y la vuelve a pintar entera; botones, barra rapida, corazones y barras se dibujan aqui."""
import io, json, re, sys, zipfile
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw
import manga_ui as M
ROOT = Path(__file__).parent; RP = ROOT / "cache/rp"
NOCHE, FONDO_A, FONDO_B, HUECO, FILO, LATON, LATON_O, AURORA, HUESO = (8, 13, 21), (31, 46, 64), (18, 28, 42), (10, 17, 27), (61, 82, 97), (222, 170, 76), (138, 98, 50), (92, 214, 184), (240, 230, 207)
igual = lambda a, *cs, t=2: np.any([(np.abs(a[..., :3].astype(int) - c).max(-1) <= t) for c in cs], 0) & (a[..., 3] > 120)
mueve = lambda m, dx, dy: np.pad(m, 2)[2 - dy:2 - dy + m.shape[0], 2 - dx:2 - dx + m.shape[1]]
mez = lambda a, b, k: np.array(a) + (np.array(b) - np.array(a)) * k


def iconos(a):
    """Grises a hueso, laton en los medios y azul en las sombras; los colores se suavizan y pierden la trama negra."""
    r = a.copy(); c = a[..., :3].astype(float); mx, mn = c.max(-1), c.min(-1); gris = (mx - mn) < 26; v = (mx / 255)[..., None]
    tono = np.where(v > .8, mez(HUESO, (255, 250, 232), (v - .8) * 5), np.where(v > .5, mez((150, 152, 146), HUESO, (v - .5) / .3), np.where(v > .2, mez((48, 66, 82), (150, 152, 146), (v - .2) / .3), mez(NOCHE, (48, 66, 82), v / .2))))
    r[gris, :3] = tono[gris].clip(0, 255).astype("uint8"); col = ~gris; r[col, :3] = (c[col] * 0.94 + np.array((14, 14, 10))).clip(0, 255).astype("uint8"); return r


def panel(a):
    """Vuelve a pintar una ventana ya clasificada. None si no lo es."""
    fondo = igual(a, M.PANEL, M.PUNTO)
    if fondo.sum() < 500: return None
    H, W = a.shape[:2]; y, x = np.mgrid[0:H, 0:W]; ys, xs = np.nonzero(fondo); y0, y1 = ys.min(), ys.max()
    hueco, luz, tinta, marco, rojo = igual(a, M.HUECO, (46, 46, 56)), igual(a, (74, 74, 86)), igual(a, M.TINTA, t=0), igual(a, M.PAPEL), igual(a, M.ROJO)
    o = iconos(a); k = ((y - y0) / max(1, y1 - y0)).clip(0, 1)[..., None]; g = mez(FONDO_A, FONDO_B, k) + (((x // 2 + y // 2) % 2) * 2 - 1)[..., None]
    o[fondo, :3] = g[fondo].clip(0, 255).astype("uint8"); brillo = fondo & mueve(marco, 0, 2) ; o[brillo, :3] = (58, 80, 100)
    o[hueco, :3] = HUECO; som = hueco & ~(mueve(hueco, 0, 2) & mueve(hueco, 2, 0)); o[som, :3] = (4, 8, 14); pie = hueco & ~mueve(hueco, 0, -2); o[pie, :3] = (24, 38, 54)
    o[tinta, :3] = NOCHE; lat = mez((244, 202, 116), LATON_O, k); borde = marco & (mueve(fondo | tinta, 2, 0) | mueve(fondo | tinta, -2, 0) | mueve(fondo | tinta, 0, 2) | mueve(fondo | tinta, 0, -2) | mueve(marco, 1, 0) | mueve(marco, 0, 1))
    o[borde, :3] = lat[borde].astype("uint8"); o[luz, :3] = FILO; o[rojo, :3] = AURORA; return o


def placa(w, h, estado, filo=None):
    """Boton de w x h pixeles (a 2x) con esquinas recortadas, como los del menu."""
    f, a, b = {"no": ((42, 55, 66), (20, 28, 38), (14, 21, 30)), "normal": (FILO, (31, 46, 64), (17, 27, 40)), "sobre": (LATON, (44, 112, 116), (22, 60, 74))}[estado]; f = filo or f
    im = np.zeros((h, w, 4), "uint8"); y, x = np.mgrid[0:h, 0:w]; im[..., :3] = mez(a, b, (y / (h - 1))[..., None]).astype("uint8"); im[..., 3] = 255
    im[2:4, :, :3] = mez(a, (255, 255, 255), .16).astype("uint8"); im[-6:-4, :, :3] = mez(b, (0, 0, 0), .3).astype("uint8")
    im[:2, :, :3] = im[-4:-2, :, :3] = f; im[-2:, :, :3] = (5, 9, 15); im[:-2, :2, :3] = im[:-2, -2:, :3] = f
    for cy, cx in ((slice(0, 2), slice(0, 2)), (slice(0, 2), slice(-2, None)), (slice(-4, None), slice(0, 2)), (slice(-4, None), slice(-2, None))): im[cy, cx] = 0
    return Image.fromarray(im)


def widgets(im):
    im = Image.fromarray(iconos(np.array(im))); d = ImageDraw.Draw(im)
    for i, e in enumerate(("no", "normal", "sobre")):   # el juego estira el centro: las esquinas quedan en los extremos
        b = placa(400, 40, e); im.paste((0, 0, 0, 0), (0, (46 + 20 * i) * 2, 400, (66 + 20 * i) * 2)); im.paste(b, (0, (46 + 20 * i) * 2))
    d.rectangle((0, 0, 363, 43), (0, 0, 0, 0)); d.rectangle((2, 0, 361, 43), (*NOCHE, 235)); d.rectangle((0, 2, 363, 41), (*NOCHE, 235))
    for a, c in (((4, 2, 359, 3), (244, 202, 116)), ((4, 40, 359, 41), LATON_O), ((2, 4, 3, 39), LATON), ((360, 4, 361, 39), LATON_O)): d.rectangle(a, c + (255,))
    for i in range(9):
        x = 6 + i * 40; d.rectangle((x, 6, x + 31, 37), (24, 37, 53, 225)); d.rectangle((x, 6, x + 31, 7), (5, 9, 15, 255)); d.rectangle((x, 6, x + 1, 37), (5, 9, 15, 255)); d.rectangle((x, 36, x + 31, 37), (*FILO, 255))
        if i: d.polygon([(x - 4, 19), (x - 3, 19), (x - 2, 21), (x - 3, 23), (x - 4, 23), (x - 5, 21)], fill=(*LATON_O, 255))
    d.rectangle((0, 44, 47, 91), (0, 0, 0, 0)); d.rectangle((2, 44, 45, 87), (*NOCHE, 255)); d.rectangle((0, 46, 47, 85), (*NOCHE, 255)); d.rectangle((2, 46, 45, 85), (*AURORA, 255)); d.rectangle((4, 48, 43, 83), (34, 120, 116, 255)); d.rectangle((6, 50, 41, 81), (0, 0, 0, 0))
    for x, y in ((2, 46), (40, 46), (2, 80), (40, 80)): d.rectangle((x, y, x + 5, y + 5), (214, 255, 240, 255))
    for a in ((6, 50, 7, 51), (40, 50, 41, 51), (6, 80, 7, 81), (40, 80, 41, 81)): d.rectangle(a, (*AURORA, 255))
    for x0 in (24, 60):                                  # mano secundaria
        x = x0 * 2; d.rectangle((x, 46, x + 43, 89), (0, 0, 0, 0)); d.rectangle((x + 2, 46, x + 41, 89), (*NOCHE, 235)); d.rectangle((x, 48, x + 43, 87), (*NOCHE, 235)); d.rectangle((x + 2, 48, x + 41, 87), outline=(*LATON, 255), width=2); d.rectangle((x + 6, 52, x + 37, 83), (24, 37, 53, 225))
    return im


CORAZON = ["..ooo.ooo..", ".o111o111o.", "o111111111o", "o111111111o", "o111111111o", ".o1111111o.", "..o11111o..", "...o111o...", "....o1o....", ".....o....."]


def corazon(base, medio=False, vacio=False, hc=False):
    """Gema de 9x9 (18x18 a 2x): luz arriba a la izquierda y filo oscuro."""
    im = np.zeros((18, 18, 4), "uint8"); y, x = np.mgrid[0:18, 0:18]; px, py = (x + .5 - 9) / 8.4, (9.2 - y - .5) / 8.4
    f = lambda e: ((px / e) ** 2 + (py / e + .1) ** 2 - .62) ** 3 - (px / e) ** 2 * (py / e + .1) ** 3 * 1.15 <= 0
    fuera, dentro = f(1.0), f(.78)
    if vacio: im[fuera] = (*NOCHE, 255); im[dentro] = (*((44, 56, 70) if base is None else base), 200); return im
    if medio: dentro &= x < 9
    k = ((x + y * 1.4 - 8) / 26).clip(0, 1)[..., None]; c = np.where(k < .35, mez(mez(base, (255, 255, 255), .45), base, k / .35), mez(base, mez(base, (10, 8, 24), .6), (k - .35) / .65))
    im[dentro] = np.concatenate([c, np.full((18, 18, 1), 255)], -1)[dentro].astype("uint8"); m = dentro & (np.hypot(x - 5.2, y - 5.2) < 1.5); im[m] = (255, 250, 240, 255)
    if hc: im[dentro & (((x // 2) + (y // 2)) % 3 == 0), :3] = (im[dentro & (((x // 2) + (y // 2)) % 3 == 0), :3] * .72).astype("uint8")
    return im


def icons(im):
    src = np.array(im); a = iconos(src); rojos = (src[..., 0] > 150) & (src[..., 1] < 90)
    for fila, hc in ((0, False), (45, True)):
        pon = lambda u, c: a.__setitem__((slice(fila * 2, fila * 2 + 18), slice(u * 2, u * 2 + 18)), c)
        pon(16, corazon(None, vacio=True)); pon(25, corazon((236, 226, 204), vacio=True)); pon(34, corazon(None, vacio=True)); pon(43, corazon((236, 226, 204), vacio=True))
        for u, c in ((52, (226, 52, 74)), (70, (255, 150, 150)), (88, (126, 176, 62)), (106, (190, 226, 120)), (124, (72, 66, 78)), (142, (120, 112, 126)), (160, (240, 190, 70)), (178, (120, 208, 240))):
            pon(u, corazon(c, hc=hc)); pon(u + 9, corazon(c, True, hc=hc))
    im = Image.fromarray(a); d = ImageDraw.Draw(im); d.rectangle((0, 0, 31, 31), (0, 0, 0, 0))     # mira: cuatro trazos y un punto
    for r in ((14, 4, 15, 9), (14, 20, 15, 25), (4, 14, 9, 15), (20, 14, 25, 15), (14, 14, 15, 15)): d.rectangle(r, (255, 255, 255, 255))
    for y, c in ((64, None), (69, AURORA), (74, None), (79, LATON), (84, None), (89, HUESO)):       # experiencia, jinete y salto
        if y in (74, 79) and src[y * 2 + 2, 20, 3] == 0: continue
        d.rectangle((0, y * 2, 363, y * 2 + 9), (0, 0, 0, 0)); d.rectangle((2, y * 2, 361, y * 2 + 9), (*NOCHE, 255)); d.rectangle((0, y * 2 + 2, 363, y * 2 + 7), (*NOCHE, 255)); d.rectangle((2, y * 2 + 2, 361, y * 2 + 7), (*((28, 42, 58) if not c else c), 255))
        if c: d.rectangle((2, y * 2 + 2, 361, y * 2 + 3), tuple(int(v) for v in mez(c, (255, 255, 255), .5)) + (255,)); d.rectangle((2, y * 2 + 6, 361, y * 2 + 7), tuple(int(v) for v in mez(c, NOCHE, .45)) + (255,))
        for x in range(36, 350, 36): d.rectangle((x, y * 2 + 2, x + 1, y * 2 + 7), (*NOCHE, 255))
    return im


def jefes(im):
    """bars.png: barras de jefe. Filas de 5 px: fondo y relleno de cada color y las muescas."""
    a = np.array(im); d = ImageDraw.Draw(im); cols = [(214, 92, 160), (70, 140, 220), (214, 52, 66), (86, 190, 110), LATON, (150, 90, 210), HUESO]; e = im.width // 256
    for i, c in enumerate(cols):
        for j, y in enumerate((i * 10, i * 10 + 5)):
            d.rectangle((0, y * e, 182 * e - 1, (y + 5) * e - 1), (*NOCHE, 255)); q = (26, 38, 54) if not j else c; d.rectangle((e, y * e + e // 1, 182 * e - 1 - e, (y + 5) * e - 1 - e), (*q, 255))
            if j: d.rectangle((e, y * e + e, 182 * e - 1 - e, y * e + e + max(0, e // 2 - 1) + 1), tuple(int(v) for v in mez(c, (255, 255, 255), .45)) + (255,))
    return im


def main():
    zm = zipfile.ZipFile(RP / "autistas-manga.zip"); F, cuenta = {}, [0, 0]
    def pinta(n, a):
        r = panel(a); cuenta[r is None] += 1; F[n] = Image.fromarray(iconos(a) if r is None else r)
    for n in zm.namelist():
        if n.endswith(".png") and n != "pack.png": pinta(n, np.array(Image.open(io.BytesIO(zm.read(n))).convert("RGBA")))
        elif not n.endswith((".png", "/")) and n != "pack.mcmeta": F[n] = zm.read(n)
    nuevas = 0                                            # ventanas de los mods que no estaban en la version manga
    for m in json.loads((ROOT / "lock.json").read_text(encoding="utf-8")):
        if m["side"] == "server": continue
        q = zipfile.ZipFile(ROOT / "cache" / m["file"]); S = set(q.namelist())
        for n in S:
            if n in F or not re.match(r"assets/(?!minecraft/)[^/]+/textures/gui/.*\.png$", n): continue
            try: a = np.array(Image.open(io.BytesIO(q.read(n))).convert("RGBA"))
            except Exception: continue
            if max(a.shape[:2]) > 1024 or min(a.shape[:2]) < 8: continue
            r = M.panel(a); r = None if r is None else panel(r)
            if r is not None:
                F[n] = Image.fromarray(r); nuevas += 1
                if n + ".mcmeta" in S: F[n + ".mcmeta"] = q.read(n + ".mcmeta")
    g = "assets/minecraft/textures/gui/"; abre = lambda n: Image.open(io.BytesIO(zm.read(g + n))).convert("RGBA")
    F[g + "widgets.png"] = widgets(abre("widgets.png")); F[g + "icons.png"] = icons(abre("icons.png"))
    if g + "bars.png" in zm.namelist(): F[g + "bars.png"] = jefes(abre("bars.png"))
    s = Image.new("RGBA", (512, 512)); pista = placa(400, 40, "no"); [s.paste(b, (0, 40 * i)) for i, b in enumerate((pista, placa(400, 40, "no", LATON), placa(400, 40, "normal", LATON), placa(400, 40, "sobre", (214, 255, 240))))]; F[g + "slider.png"] = s
    y, x = np.mgrid[0:64, 0:64]; t = np.full((64, 64, 4), 255, "uint8"); rombo = (np.abs(x - 31.5) + np.abs(y - 31.5)); t[..., :3] = (26, 38, 54); t[((rombo > 29) & (rombo < 32)), :3] = (36, 53, 72); t[rombo < 3, :3] = (70, 84, 84)
    F[g + "light_dirt_background.png"] = Image.fromarray(t); o = t.copy(); o[..., :3] = (t[..., :3].astype(int) * 2.6).clip(0, 255).astype("uint8"); F[g + "options_background.png"] = Image.fromarray(o)   # el juego lo oscurece a la cuarta parte
    F["pack.mcmeta"] = json.dumps({"pack": {"pack_format": 15, "description": "§6Autistas§r · interfaz Crepúsculo"}}, ensure_ascii=False); F["pack.png"] = Image.open(ROOT / "arte/icono.png")
    with zipfile.ZipFile(RP / "autistas-crepusculo.zip", "w", zipfile.ZIP_DEFLATED) as z:
        for n in sorted(F):
            if isinstance(F[n], Image.Image): b = io.BytesIO(); F[n].save(b, "PNG"); z.writestr(n, b.getvalue())
            else: z.writestr(n, F[n])
    print("ventanas", cuenta[0] + nuevas, "(nuevas", nuevas, ") otras", cuenta[1], round((RP / "autistas-crepusculo.zip").stat().st_size / 1e6, 1), "MB"); return F


if __name__ == "__main__": main()
