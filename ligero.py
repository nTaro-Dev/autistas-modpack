"""Crea cache/rp/autistas-ligero.zip: las mismas texturas de los mods, mas pequenas donde son enormes. Ahorra memoria de video y RAM en PC modestas.
Solo toca objetos, bloques, entidades y particulas: el juego las estira solo, asi que se ven casi igual. Quitar el paquete devuelve las originales."""
import io, json, re, sys, zipfile
from pathlib import Path
from PIL import Image
ROOT = Path(__file__).parent; OUT = ROOT / "cache/rp/autistas-ligero.zip"
TOPE = {"item": 128, "block": 128, "entity": 512, "entities": 512, "particle": 256, "models": 512, "model": 512}   # lado mayor por tipo de textura


def main():
    F, antes, ahora = {}, 0, 0
    lock = json.loads((ROOT / "lock.json").read_text(encoding="utf-8"))
    for m in lock:
        if m["side"] == "server": continue
        z = zipfile.ZipFile(ROOT / "cache" / m["file"]); N = set(z.namelist())
        for n in N:
            c = re.match(r"assets/([^/]+)/textures/([^/]+)/.*\.png$", n)
            if not c or c[2] not in TOPE or n + ".mcmeta" in N: continue   # las animadas dependen de su tamano
            try: im = Image.open(io.BytesIO(z.read(n))); im.load()
            except Exception: continue
            w, h = im.size; t = TOPE[c[2]]
            if c[1] == "wraithon" and c[2] == "entity": t = 256          # cientos de cuadros de humo a 1024
            if max(w, h) <= t: continue
            k = t / max(w, h); nw, nh = max(1, round(w * k)), max(1, round(h * k))
            if c[2] in ("item", "block"): nw, nh = (max(16, 1 << round(__import__("math").log2(v))) for v in (nw, nh))   # potencias de dos: un tamano raro quita el suavizado a todo el juego
            r = im.convert("RGBA").resize((nw, nh), Image.LANCZOS if max(w, h) > 2 * t else Image.BOX)
            if c[2] in ("item", "block") and sum(im.convert("RGBA").getchannel("A").histogram()[8:248]) < w * h * .05: a = r.getchannel("A").point(lambda v: 255 if v > 110 else 0); r.putalpha(a)
            b = io.BytesIO(); r.save(b, "PNG"); F[n] = b.getvalue(); antes += w * h * 4; ahora += nw * nh * 4
    with zipfile.ZipFile(OUT, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("pack.mcmeta", json.dumps({"pack": {"pack_format": 15, "description": "§6Autistas§r · texturas ligeras (menos RAM)"}}, ensure_ascii=False)); z.write(ROOT / "arte/icono.png", "pack.png")
        for n in sorted(F): z.writestr(n, F[n])
    print(len(F), "texturas:", round(antes / 1e6), "MB ->", round(ahora / 1e6), "MB;", round(OUT.stat().st_size / 1e6, 1), "MB de archivo"); return F


if __name__ == "__main__": main()
