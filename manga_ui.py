"""Genera cache/rp/autistas-manga.zip: interfaz oscura de tinta y trama a partir de las texturas de vanilla y de los mods del pack.
Trabaja a 2x. Los paneles claros pasan a tinta con marco blanco; los iconos se redondean (Scale2x) y se posterizan con trama."""
import colorsys, io, json, re, sys, zipfile
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw

sys.stdout.reconfigure(encoding="utf-8")
ROOT = Path(__file__).parent
CLIENTE = Path.home() / "curseforge/minecraft/Install/versions/1.20.1/1.20.1.jar"
TINTA, PAPEL, ROJO, HUECO, PANEL, PUNTO = (0, 0, 0), (242, 239, 230), (195, 18, 47), (38, 38, 46), (19, 19, 23), (42, 42, 52)


def es(a, c, tol=5): return (np.abs(a[..., :3].astype(int) - c).max(-1) <= tol) & (a[..., 3] > 200)


def scale2x(a):
    """EPX: duplica pixel art redondeando diagonales."""
    p = np.pad(a, ((1, 1), (1, 1), (0, 0)), mode="edge")
    c, u, d, l, r = p[1:-1, 1:-1], p[:-2, 1:-1], p[2:, 1:-1], p[1:-1, :-2], p[1:-1, 2:]
    eq = lambda x, y: (x == y).all(-1)
    ok = ~eq(u, d) & ~eq(l, r)
    out = np.repeat(np.repeat(a, 2, 0), 2, 1)
    for (dy, dx), (x, y) in {(0, 0): (l, u), (0, 1): (u, r), (1, 0): (d, l), (1, 1): (r, d)}.items():
        m = ok & eq(x, y)
        s = out[dy::2, dx::2]; s[m] = x[m]
    return out


def trama(h, w, fuerza):
    """Mascara de puntos a 45 grados; fuerza (h, w) en 0..1 decide el tamaño del punto."""
    y, x = np.mgrid[0:h, 0:w]
    u, v = (x + y) % 6 - 2.5, (x - y) % 6 - 2.5
    return np.hypot(u, v) < fuerza * 3.4


def iconos(a):
    """Filtro de tinta para todo lo que no es panel: grises a contraste alto, colores en tres tonos."""
    rgb = a[..., :3].astype(float) / 255; mx, mn = rgb.max(-1), rgb.min(-1)
    sat = np.where(mx > 0, (mx - mn) / np.maximum(mx, 1e-6), 0)
    y, x = np.mgrid[0:a.shape[0], 0:a.shape[1]]
    out = rgb.copy(); gris = sat < 0.18
    g = np.clip((mx - 0.12) * 1.25, 0, 1); g = np.where(g > 0.8, 0.95, np.where(g > 0.5, 0.68, np.where(g > 0.25, 0.3, 0.05)))
    out[gris] = (g[..., None] * np.array([1, 0.985, 0.95]))[gris]
    # color: satura y posteriza; el tono medio lleva trama negra fina
    nivel = np.where(mx > 0.72, 1.0, np.where(mx > 0.4, 0.72, 0.16))
    vivo = (rgb - mn[..., None]) / np.maximum((mx - mn)[..., None], 1e-6)
    s = np.clip(sat * 1.25, 0, 0.95)[..., None]
    col = (vivo * s + (1 - s)) * nivel[..., None]
    col[(nivel == 0.72) & ((x + y) % 4 == 0)] *= 0.55
    out[~gris] = col[~gris]
    r = a.copy(); r[..., :3] = np.clip(out * 255, 0, 255).astype(np.uint8)
    return r


def panel(a):
    """Convierte una GUI de paleta vanilla. Devuelve None si no la usa."""
    fondo = es(a, 0xC6)
    if fondo.sum() < 0.12 * max(1, (a[..., 3] > 0).sum()) or fondo.sum() < 150: return None
    hueco = es(a, 0x8B)
    b = np.repeat(np.repeat(a, 2, 0), 2, 1); H, W = b.shape[:2]
    up = lambda m: np.repeat(np.repeat(m, 2, 0), 2, 1)
    out = iconos(scale2x(a))
    cerca = lambda m: np.pad(m, 1)[2:, 1:-1] | np.pad(m, 1)[:-2, 1:-1] | np.pad(m, 1)[1:-1, 2:] | np.pad(m, 1)[1:-1, :-2] | np.pad(m, 1)[:-2, :-2] | np.pad(m, 1)[2:, 2:]
    blanco, sombra, borde = es(a, 0xFF), es(a, 0x55), es(a, 0x37)
    ys, xs = np.nonzero(fondo); y0, y1, x0, x1 = ys.min() * 2, ys.max() * 2 + 2, xs.min() * 2, xs.max() * 2 + 2
    y, x = np.mgrid[0:H, 0:W]
    grad = np.clip(((x - x0) / max(1, x1 - x0) + (y - y0) / max(1, y1 - y0)) / 2 - 0.25, 0, 0.75)
    f = up(fondo); out[f, :3] = PANEL; out[f & trama(H, W, grad), :3] = PUNTO
    k = up(hueco); out[k, :3] = HUECO; out[k & ((x + y) % 8 < 1), :3] = (46, 46, 56)
    out[up(borde), :3] = TINTA
    out[up(blanco | sombra), :3] = PAPEL
    out[up(blanco & cerca(hueco)), :3] = (74, 74, 86)
    # acento rojo bajo el titulo, solo sobre panel liso
    for yy in (y0 + 25, y0 + 26):
        if yy < H:
            m = np.zeros((H, W), bool); m[yy, x0 + 8:x0 + 72] = True
            if f[yy, x0 + 8:x0 + 72].all(): out[m, :3] = ROJO
    return out


def lienzo(w, h): return Image.new("RGBA", (w * 2, h * 2), (0, 0, 0, 0))


def boton(estado):
    """200x20 que se repite en horizontal: la trama crece hacia abajo."""
    W, H = 400, 40; y, x = np.mgrid[0:H, 0:W]; a = np.zeros((H, W, 4), np.uint8); a[..., 3] = 255
    base, punto, marco = {"no": ((26, 26, 31), (33, 33, 40), (58, 58, 68)), "normal": ((12, 12, 15), (44, 44, 54), PAPEL), "sobre": (ROJO, (120, 6, 26), PAPEL)}[estado]
    a[..., :3] = base; u, v = (x + y) % 8 - 3.5, (x - y) % 8 - 3.5
    a[np.hypot(u, v) < np.clip((y - 10) / 30, 0, 1) * 4.2, :3] = punto
    if estado == "sobre": a[((x + 2 * y) % 80 < 3) & (y < 20), :3] = (226, 60, 84)
    a[2:-2, 2:4, :3] = a[2:-2, -4:-2, :3] = marco; a[2:4, 2:-2, :3] = a[-4:-2, 2:-2, :3] = marco
    a[:2, :, :3] = a[-2:, :, :3] = a[:, :2, :3] = a[:, -2:, :3] = 0
    return Image.fromarray(a)


def widgets(src):
    im = Image.fromarray(iconos(scale2x(np.array(src)))); d = ImageDraw.Draw(im)
    for i, e in enumerate(("no", "normal", "sobre")): im.paste(boton(e), (0, (46 + 20 * i) * 2))
    # barra rapida: nueve viñetas
    d.rectangle((0, 0, 363, 43), (0, 0, 0, 255)); d.rectangle((2, 2, 361, 41), PAPEL + (255,))
    for i in range(9):
        x = 4 + i * 40; d.rectangle((x, 4, x + 35 + (2 if i == 8 else 0), 39), (14, 14, 18, 235))
        for k in range(10): d.point([(x + 34 - k * 3, 37 - j * 3) for j in range(max(0, 5 - k))], (60, 60, 72, 255))
    d.rectangle((0, 44, 47, 91), (0, 0, 0, 0))      # seleccion
    d.rectangle((0, 44, 47, 87), (0, 0, 0, 255)); d.rectangle((2, 46, 45, 85), ROJO + (255,)); d.rectangle((6, 50, 41, 81), (0, 0, 0, 255)); d.rectangle((8, 52, 39, 79), (0, 0, 0, 0))
    for x, y in ((2, 46), (36, 46), (2, 80), (36, 80)): d.rectangle((x, y, x + 9, y + 5), PAPEL + (255,))
    for x0 in (24, 60):                              # mano secundaria
        x = x0 * 2; d.rectangle((x, 46, x + 43, 89), (0, 0, 0, 255)); d.rectangle((x + 2, 48, x + 41, 87), PAPEL + (255,)); d.rectangle((x + 4, 50, x + 39, 85), (14, 14, 18, 235))
    return im


def icons(src):
    im = Image.fromarray(iconos(scale2x(np.array(src)))); d = ImageDraw.Draw(im); a = np.array(src)
    d.rectangle((0, 0, 31, 31), (0, 0, 0, 0))        # mira
    for r in ((14, 2, 15, 9), (14, 20, 15, 27), (2, 14, 9, 15), (20, 14, 27, 15), (14, 14, 15, 15)): d.rectangle(r, (255, 255, 255, 255))
    for y, c in ((64, None), (69, ROJO), (74, None), (79, (235, 190, 60)), (84, None), (89, PAPEL)):   # barras de experiencia, jefe y salto
        if y in (74, 79) and a[y, 5, 3] == 0: continue
        d.rectangle((0, y * 2, 363, y * 2 + 9), (0, 0, 0, 255)); d.rectangle((2, y * 2 + 2, 361, y * 2 + 7), (c or (44, 44, 54)) + (255,))
        if c:
            for x in range(2, 361, 6): d.line((x, y * 2 + 7, x + 5, y * 2 + 2), tuple(int(v * 0.6) for v in c) + (255,))
        for x in range(20, 361, 20): d.line((x, y * 2 + 2, x, y * 2 + 7), (0, 0, 0, 255))
    return im


def deslizador():
    """slider.png: pista, pista con foco, tirador y tirador con foco (200x20 cada uno)."""
    im = lienzo(256, 256)
    for i, e in enumerate(("no", "no", "normal", "sobre")): im.paste(boton(e), (0, 40 * i))
    ImageDraw.Draw(im).rectangle((2, 42, 397, 77), outline=PAPEL + (255,), width=2)
    return im


def main():
    hechos = {}
    z = zipfile.ZipFile(CLIENTE); abre = lambda q, n: Image.open(io.BytesIO(q.read(n))).convert("RGBA")
    omite = re.compile(r"/gui/(title/|book\.png|presets|hanging_signs|demo_background)|credits|/options_background")
    fuentes = [(z, "minecraft", True)] + [(zipfile.ZipFile(ROOT / "cache" / m["file"]), m["slug"], False) for m in json.loads((ROOT / "lock.json").read_text(encoding="utf-8"))]
    for q, nombre, vanilla in fuentes:
        for n in q.namelist():
            if not re.match(r"assets/[^/]+/textures/gui/.*\.png$", n) or omite.search(n) or (not vanilla and n.startswith("assets/minecraft/")): continue
            try: a = np.array(abre(q, n))
            except Exception: continue
            if max(a.shape[:2]) > 1024 or min(a.shape[:2]) < 8: continue
            r = panel(a)
            if r is None and vanilla: r = iconos(scale2x(a))
            if r is not None: hechos[n] = Image.fromarray(r); origen[n] = nombre
            if n + ".mcmeta" in q.namelist(): extra[n + ".mcmeta"] = q.read(n + ".mcmeta").decode()
    g = "assets/minecraft/textures/gui/"
    hechos[g + "widgets.png"] = widgets(abre(z, g + "widgets.png")); hechos[g + "icons.png"] = icons(abre(z, g + "icons.png"))
    hechos[g + "slider.png"] = deslizador()
    for n in ("tab_button.png", "header_separator.png", "footer_separator.png"):   # pestañas de crear mundo: de tierra a tinta
        a = np.array(abre(z, g + n)); gris = a[..., :3].mean(-1); a[..., :3] = np.where(gris > 90, 200, np.clip(gris * 0.55 + 8, 0, 60))[..., None]; hechos[g + n] = Image.fromarray(a)
    y, x = np.mgrid[0:64, 0:64]; t = np.full((64, 64, 4), 255, np.uint8); t[..., :3] = PANEL; t[np.hypot((x + y) % 16 - 7.5, (x - y) % 16 - 7.5) < 3.2, :3] = PUNTO
    hechos[g + "light_dirt_background.png"] = Image.fromarray(t)
    # fondo de menus: trama (el juego lo oscurece a la cuarta parte)
    y, x = np.mgrid[0:64, 0:64]; t = np.full((64, 64, 4), 255, np.uint8); t[..., :3] = 58; t[np.hypot((x + y) % 16 - 7.5, (x - y) % 16 - 7.5) < 3.2, :3] = 96
    hechos[g + "options_background.png"] = Image.fromarray(t)
    # texto 0x404040 (rotulos de contenedores) en claro
    s = z.read("assets/minecraft/shaders/core/rendertype_text.vsh").decode()
    nuevo = s.replace("vertexColor = Color *", "vec4 c = Color;\n    if (abs(c.r - 0.2509) < 0.003 && abs(c.g - 0.2509) < 0.003 && abs(c.b - 0.2509) < 0.003) c.rgb = vec3(0.95, 0.94, 0.90);\n    vertexColor = c *")
    assert nuevo != s, "cambio el shader de texto"
    extra["assets/minecraft/shaders/core/rendertype_text.vsh"] = nuevo
    extra["pack.mcmeta"] = json.dumps({"pack": {"pack_format": 15, "description": "§cAutistas§r · interfaz manga oscura"}}, ensure_ascii=False)
    with zipfile.ZipFile(ROOT / "cache/rp/autistas-manga.zip", "w", zipfile.ZIP_DEFLATED) as o:
        for n, im in hechos.items():
            b = io.BytesIO(); im.save(b, "PNG", optimize=True); o.writestr(n, b.getvalue())
        for n, t in extra.items(): o.writestr(n, t)
        b = io.BytesIO(); Image.open(ROOT / "arte/icono.png").save(b, "PNG") if (ROOT / "arte/icono.png").exists() else None
        if b.getvalue(): o.writestr("pack.png", b.getvalue())
    c = {}
    for n in hechos: c[origen.get(n, "minecraft")] = c.get(origen.get(n, "minecraft"), 0) + 1
    print(len(hechos), "texturas", dict(sorted(c.items(), key=lambda t: -t[1])))


origen, extra = {}, {}
if __name__ == "__main__": main()
