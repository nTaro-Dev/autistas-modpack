"""Crea cache/rp/autistas-3d.zip: complemento de 3D Default que da volumen a las herramientas de Tinkers y a los objetos planos de los demas mods.
Solo genera modelos (JSON) a partir de la silueta de cada textura; las texturas siguen siendo las de cada mod. Uso: python tresd.py"""
import collections, io, json, re, zipfile
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).parent; OUT = ROOT / "cache/rp/autistas-3d.zip"; NS = "autistas3d"
# Medio grosor (en pixeles) segun la distancia al borde: 1.er valor en el contorno, luego hacia dentro.
GROSOR = {"filo": (.35, .7, .95), "mango": (.55, .75, .85), "guarda": (.95, 1.2, 1.3), "mazo": (1.5, 2.1, 2.5, 2.8), "hacha": (.4, .8, 1.15, 1.4),
          "pico": (.6, .95, 1.2), "placa": (.6, .8, .9), "gema": (.8, 1.4, 1.8), "objeto": (.5, .85, 1.15, 1.35)}
PIEZA = {"handle": "mango", "grip": "mango", "shaft": "mango", "guard": "guarda", "crossguard": "guarda", "binding": "guarda", "shield": "placa", "crystal": "gema", "barrel": "guarda", "feather": "filo"}
CABEZA = {"sledge_hammer": "mazo", "vein_hammer": "mazo", "hand_axe": "hacha", "broad_axe": "hacha", "throwing_axe": "hacha", "minotaur_axe": "hacha", "mattock": "pico", "pickaxe": "pico",
          "pickadze": "pico", "excavator": "pico", "battlesign": "placa", "melting_pan": "placa"}
TINKERS = ["sword", "cleaver", "dagger", "kama", "scythe", "swasher", "battlestaff", "javelin", "shuriken", "arrow", *CABEZA]   # arcos, ballestas, bastones y armaduras siguen planos
FUERA = re.compile(r"spawn_egg|_map$|scroll|manuscript|page|paper|banner_pattern|_icon|gui|debug|template_|/fluid|logo")
FILOS = re.compile(r"sword|knife|dagger|axe|pick|shovel|hoe|blade|scythe|staff|wand|spear|lance|katana|hammer|wrench|sickle|claw|fang|rod|stick|arrow|bow|tool")


def ruta(r, tipo, ext):
    ns, _, p = r.rpartition(":"); return f"assets/{ns or 'minecraft'}/{tipo}/{p}{ext}"


class Mods:
    """Archivos de todos los mods del cliente; si dos traen el mismo, manda el que Forge carga despues (el que depende del otro)."""
    def __init__(self):
        lock = json.loads((ROOT / "lock.json").read_text(encoding="utf-8")); extra = {p.name: p for p in (ROOT / "extra_mods").glob("*.jar")}
        jars = [extra.get(m["file"], ROOT / "cache" / m["file"]) for m in lock if m["side"] != "server"] + [p for n, p in extra.items() if n not in {m["file"] for m in lock}]
        jars.sort(key=lambda p: ("compat" in p.name.lower(), p.name.lower())); self.de = {}
        for j in jars:
            z = zipfile.ZipFile(j)
            for n in z.namelist():
                if n.startswith("assets/") and n.endswith((".json", ".png")): self.de[n] = z

    def json(self, n):
        try: return json.loads(self.de[n].read(n).decode("utf-8-sig"))
        except (KeyError, ValueError): return None

    def alfa(self, n):
        """(lado, {(x, y)}) con los pixeles visibles del primer cuadro."""
        if n not in self.de: return None
        im = Image.open(io.BytesIO(self.de[n].read(n))).convert("RGBA"); w = im.width
        if im.height < w or w not in (16, 32): return None
        return w, {(i % w, i // w) for i, a in enumerate(im.crop((0, 0, w, w)).getchannel("A").getdata()) if a > 20}


def capas(s):
    """Distancia al borde de la silueta: 1 en el contorno."""
    d, resto, k = {}, set(s), 1
    while resto:
        borde = {(x, y) for x, y in resto if any(v not in resto for v in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)))}
        for p in borde: d[p] = k
        resto -= borde; k += 1
    return d


def volumen(sil, clase, extra=1.0, debajo=None):
    g = GROSOR[clase]; r = {}
    for p, k in capas(sil).items():
        h = g[min(k, len(g)) - 1] * extra
        if debajo and p in debajo: h = max(h, debajo[p] + .15)   # la pieza de encima siempre sobresale: sin parpadeos
        r[p] = round(h, 3)
    return r


def elementos(alt, n, tex, tinte=None, unidad=None, off=(0, 0)):
    """Une pixeles vecinos del mismo grosor en rectangulos y les pone las seis caras (las laterales, solo donde se ven)."""
    u, t = unidad or 16 / n, 16 / n; falta, res = set(alt), []
    q = lambda v: round(v, 3)
    while falta:
        x, y = min(falta, key=lambda p: (p[1], p[0])); h = alt[x, y]; w = 1
        while (x + w, y) in falta and alt[x + w, y] == h: w += 1
        a = 1
        while all((x + i, y + a) in falta and alt[x + i, y + a] == h for i in range(w)): a += 1
        falta -= {(x + i, y + j) for i in range(w) for j in range(a)}
        U0, V0, U1, V1 = q(x * t), q(y * t), q((x + w) * t), q((y + a) * t)
        c = {"south": [U0, V0, U1, V1], "north": [U1, V0, U0, V1]}
        ve = lambda ps: any(alt.get(p, 0) < h for p in ps)
        if ve((x + i, y - 1) for i in range(w)): c["up"] = [U0, V0, U1, q(V0 + t)]
        if ve((x + i, y + a) for i in range(w)): c["down"] = [U0, q(V1 - t), U1, V1]
        if ve((x - 1, y + j) for j in range(a)): c["west"] = [U0, V0, q(U0 + t), V1]
        if ve((x + w, y + j) for j in range(a)): c["east"] = [q(U1 - t), V0, U1, V1]
        caras = {k: {"uv": v, "texture": tex} | ({"tintindex": tinte} if tinte is not None else {}) for k, v in c.items()}
        res.append({"from": [q(off[0] + x * u), q(off[1] + (n - y - a) * u), q(8 - h)], "to": [q(off[0] + (x + w) * u), q(off[1] + (n - y) * u), q(8 + h)], "faces": caras})
    return res


def tinkers(m, nombre, d, herr):
    grande = bool(d.get("large")); partes, tx, el, debajo, lado = [], {}, [], {}, None
    for p in d["parts"]:
        k = f"large_{p['name']}" if grande else p["name"]
        if k not in d["textures"]: return None
        tx[p["name"]] = d["textures"][k]
        base = ruta(tx[p["name"]], "textures", ".png"); s = m.alfa(base)
        if not s: return None
        cuenta = collections.Counter(q for f in m.de if f.startswith(base[:-4] + "_tconstruct_") and f.endswith(".png") for x in [m.alfa(f)] if x and x[0] == s[0] for q in x[1])
        sil = s[1] | {q for q, c in cuenta.items() if c >= 3}   # algunos materiales tienen un contorno algo mayor
        lado = lado or s[0]
        if s[0] != lado: return None
        alt = volumen(sil, PIEZA.get(p["name"]) or CABEZA.get(herr, "filo"), 1.25 if grande else 1, debajo)
        ox, oy = d.get("large_offset", [0, 0]) if grande else (8, -8)
        el += elementos(alt, lado, "#" + p["name"], unidad=(32 if grande else 16) / lado, off=((ox - 8) / 2, (-oy - 8) / 2) if grande else (0, 0))
        debajo |= {q: max(h, debajo.get(q, 0)) for q, h in alt.items()}
        if p.get("index", -1) >= 0:
            while len(partes) <= p["index"]: partes.append([])
            partes[p["index"]].append(p["name"])
    r = {"loader": "tconstruct:material_block", "parent": d["parent"], "gui_light": "front", "textures": {"particle": next(iter(tx.values())), **tx}, "parts": partes, "elements": el}
    disp = dict(d.get("display", {}))
    if grande:   # en la mano mide el doble; en el inventario se reduce para que quepa en su casilla
        disp["gui"] = {"rotation": [0, 0, 0], "translation": [round(-.5 * ((ox - 8) / 2 + 8), 3), round(-.5 * ((-oy - 8) / 2 + 8), 3), 0], "scale": [.5, .5, .5]}
    if disp: r["display"] = disp
    if "overrides" in d: r["overrides"] = d["overrides"]
    return r


def cadena(m, d):
    """(raiz, texturas, posiciones) siguiendo los padres hasta item/generated o item/handheld; None si por el camino ya hay otra forma."""
    tx, disp, p = dict(d.get("textures", {})), dict(d.get("display", {})), str(d.get("parent", ""))
    for _ in range(8):
        q = p.removeprefix("minecraft:")
        if q in ("item/generated", "item/handheld"): return q, tx, disp
        x = m.json(ruta(p, "models", ".json")) if p else None
        if not isinstance(x, dict) or "elements" in x or "loader" in x: return None
        tx = {**x.get("textures", {}), **tx}; disp = {**x.get("display", {}), **disp}; p = str(x.get("parent", ""))


def main():
    m, sale, cont = Mods(), {}, collections.Counter()
    # Modelos que otro hereda con textura propia: si cambian de forma, el hijo saldria con la silueta del padre
    padres = {ruta(str(d["parent"]), "models", ".json") for f in m.de if "/models/" in f and f.endswith(".json") and isinstance(d := m.json(f), dict) and "parent" in d and d.get("textures")}
    for f in list(m.de):
        g = re.fullmatch(r"assets/([^/]+)/models/item/(.+)\.json", f)
        if not g: continue
        ns, nombre = g.groups(); d = m.json(f)
        if not isinstance(d, dict): continue
        if d.get("loader") == "tconstruct:tool":
            herr = nombre.split("/")[1] if nombre.startswith("tool/") else nombre
            if herr in TINKERS and d.get("parts") and "ammo" not in d and "charged" not in nombre and (r := tinkers(m, nombre, d, herr)): sale[f] = r; cont["tinkers"] += 1
            continue
        if "loader" in d or "elements" in d or FUERA.search(nombre) or not (r := cadena(m, d)): continue
        padre, tx, disp = r; ls = sorted(k for k in tx if re.fullmatch(r"layer\d", k))
        if not ls or ls != [f"layer{i}" for i in range(len(ls))] or ns == "tconstruct" and nombre.startswith("tool/"): continue
        if f in padres: cont["heredado"] += 1; continue
        ss = [m.alfa(ruta(tx[k], "textures", ".png")) for k in ls]
        if any(not s or not s[1] for s in ss): continue
        filo = padre == "item/handheld" or bool(FILOS.search(nombre)); el, debajo = [], {}
        for i, s in enumerate(ss):   # cada capa conserva su tinte (pociones, cubos, orbes) y sobresale de la de abajo
            alt = volumen(s[1], "filo" if filo else "objeto", debajo={(x, y): debajo.get((x * 32 // s[0], y * 32 // s[0]), 0) for x, y in s[1]} if i else None)
            el += elementos(alt, s[0], "#" + ls[i], i)
            for (x, y), h in alt.items():
                for q in [(x, y)] if s[0] == 32 else [(2 * x + a, 2 * y + b) for a in (0, 1) for b in (0, 1)]: debajo[q] = max(h, debajo.get(q, 0))
        if len(el) > (170 if len(ls) == 1 else 260): cont["demasiado detalle"] += 1; continue
        r = {"parent": f"{NS}:item/" + ("mano" if padre == "item/handheld" else "plano"), "textures": {"particle": "#layer0", **{k: tx[k] for k in ls}}, "elements": el}
        if disp: r["display"] = disp
        if "overrides" in d: r["overrides"] = d["overrides"]
        sale[f] = r; cont[ns] += 1
    # Las posiciones en la mano de item/generated e item/handheld, sin heredar de ellos: si no, el juego ignora los elementos
    mano = lambda r, t, s: {"rotation": r, "translation": t, "scale": [s] * 3}
    plano = {"ground": mano([0, 0, 0], [0, 2, 0], .5), "head": mano([0, 180, 0], [0, 13, 7], 1), "thirdperson_righthand": mano([0, 0, 0], [0, 3, 1], .55),
             "firstperson_righthand": mano([0, -90, 25], [1.13, 3.2, 1.13], .68), "fixed": mano([0, 180, 0], [0, 0, 0], 1)}
    sale[f"assets/{NS}/models/item/plano.json"] = {"gui_light": "front", "display": plano}
    sale[f"assets/{NS}/models/item/mano.json"] = {"parent": f"{NS}:item/plano", "display": {"thirdperson_righthand": mano([0, -90, 55], [0, 4, .5], .85), "thirdperson_lefthand": mano([0, 90, -55], [0, 4, .5], .85),
        "firstperson_righthand": mano([0, -90, 25], [1.13, 3.2, 1.13], .68), "firstperson_lefthand": mano([0, 90, -25], [1.13, 3.2, 1.13], .68)}}
    fecha = lambda n: zipfile.ZipInfo(n, (2026, 1, 1, 0, 0, 0))   # mismo contenido = mismo archivo: el launcher no lo vuelve a bajar
    with zipfile.ZipFile(OUT, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr(fecha("pack.mcmeta"), json.dumps({"pack": {"pack_format": 15, "description": "Autistas 3D: Tinkers y objetos de los mods"}}), zipfile.ZIP_DEFLATED)
        z.writestr(fecha("LEEME.txt"), "Modelos generados por tresd.py (MIT). Complementa a 3D Default de GeForceLegend; no incluye texturas.\n", zipfile.ZIP_DEFLATED)
        for n in sorted(sale): z.writestr(fecha(n), json.dumps(sale[n], separators=(",", ":")), zipfile.ZIP_DEFLATED)
    print(len(sale), "modelos,", round(OUT.stat().st_size / 1e6, 2), "MB;", dict(cont.most_common()))


if __name__ == "__main__": main()
