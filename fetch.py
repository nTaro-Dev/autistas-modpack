"""Descarga lock.json a cache/ verificando SHA-1 y revisa las dependencias declaradas en cada mods.toml."""
import hashlib, io, json, re, sys, tomllib, urllib.parse, urllib.request, zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).parent
CACHE = ROOT / "cache"; CACHE.mkdir(exist_ok=True)
sys.stdout.reconfigure(encoding="utf-8")


def dl(m):
    p = CACHE / m["file"]
    if not m["url"]:
        return None if p.exists() else f"MANUAL {m['slug']}: {m['file']}"
    if not (p.exists() and hashlib.sha1(p.read_bytes()).hexdigest() == m["sha1"]):
        req = urllib.request.Request(urllib.parse.quote(m["url"], safe=":/%+"), headers={"User-Agent": "modpack-builder/1.0"})
        with urllib.request.urlopen(req, timeout=180) as r:
            data = r.read()
        if hashlib.sha1(data).hexdigest() != m["sha1"]:
            return f"SHA1 MAL {m['slug']}"
        p.write_bytes(data)


def scan(data, name, out, nested=False):
    z = zipfile.ZipFile(io.BytesIO(data)); names = set(z.namelist())
    if "META-INF/mods.toml" in names:
        txt = z.read("META-INF/mods.toml").decode("utf-8", "replace").lstrip("\ufeff")
        try:
            t = tomllib.loads(txt)
        except tomllib.TOMLDecodeError:
            t = {"mods": [{"modId": x} for x in re.findall(r'^\s*modId\s*=\s*"([^"]+)"', txt, re.M)[:1]]}
            print("toml raro:", name)
        jv = re.search(r"Implementation-Version:\s*(\S+)", z.read("META-INF/MANIFEST.MF").decode("utf-8", "replace")) if "META-INF/MANIFEST.MF" in names else None
        for m in t.get("mods", []):
            v = str(m.get("version", "?"))
            if "${file.jarVersion}" in v:
                v = jv.group(1) if jv else "0.0NONE"
            out.append({"id": m["modId"], "v": v, "jar": name, "nested": nested, "deps": t.get("dependencies", {}).get(m["modId"], []) if isinstance(t.get("dependencies", {}), dict) else []})
    for n in names:
        if n.startswith("META-INF/jarjar/") and n.endswith(".jar"):
            scan(z.read(n), f"{name}!{n.split('/')[-1]}", out, True)


def key(v):  # aproximacion a ComparableVersion de Maven, suficiente para detectar rangos rotos
    v = re.sub(r"^(mc)?1\.20(\.1)?-(?=\d)", "", v)
    return [int(x) for x in re.findall(r"\d+", re.split(r"[-+](?:mc|forge|1\.20)", v)[0])]


def in_range(v, rng):
    rng = rng.replace(" ", "")
    if not rng or rng == "*" or not re.search(r"\d", rng): return True
    if rng[0] not in "[(": return key(v) >= key(rng)
    for lo_b, lo, sep, hi, hi_b in re.findall(r"([\[(])([^,\[\]()]*)(,?)([^,\[\]()]*)([\])])", rng):
        k = key(v)
        if not sep:
            if k == key(lo): return True
            continue
        if (not lo or k > key(lo) or (lo_b == "[" and k == key(lo))) and (not hi or k < key(hi) or (hi_b == "]" and k == key(hi))): return True
    return False


def main():
    lock = json.loads((ROOT / "lock.json").read_text(encoding="utf-8"))
    with ThreadPoolExecutor(14) as ex:
        for e in ex.map(dl, lock):
            if e: print(e)
    for side in ("server", "client"):
        mods = []
        for m in lock:
            if m["side"] in ("both", side) and (CACHE / m["file"]).exists():
                scan((CACHE / m["file"]).read_bytes(), m["file"], mods)
        have = {m["id"]: m for m in mods} | {"minecraft": {"v": "1.20.1"}, "forge": {"v": "47.4.29"}, "java": {"v": "17"}}
        print(f"== {side}: {len({m['jar'].split('!')[0] for m in mods})} jars, {len(mods)} modids")
        for m in mods:
            for d in m["deps"]:
                i, r = d.get("modId"), d.get("versionRange", "")
                if d.get("side", "BOTH").upper() not in ("BOTH", side.upper()): continue
                if i not in have:
                    if d.get("mandatory", False): print(f"  FALTA {i} {r}  (pedido por {m['id']} {m['jar']})")
                elif i not in ("minecraft", "java") and not in_range(have[i]["v"], r):
                    print(f"  RANGO {m['id']} quiere {i} {r}, hay {have[i]['v']}{'' if d.get('mandatory') else ' (opcional)'}")


main()
