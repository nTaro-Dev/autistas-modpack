"""Resuelve la version Forge 1.20.1 mas reciente de cada mod y sus dependencias.

Uso: python resolve.py               -> agrega o quita mods; los que ya estan en lock.json conservan su version probada
     python resolve.py --actualizar  -> sube todos a la mas reciente
mods.txt: `lado fuente:id [version fijada]`   lado = both|client|server, fuente = mr|cf
"""
import json, sys, time, urllib.parse, urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).parent
MC, LOADER = "1.20.1", "forge"
MR, CF = "https://api.modrinth.com/v2", "https://api.curse.tools/v1"
# Mod Loader ya instalado o sustituido a proposito: no arrastrar como dependencia.
SKIP = set(l.split()[0] for l in (ROOT / "skip.txt").read_text().splitlines() if l.strip()) if (ROOT / "skip.txt").exists() else set()


def get(url):
    for attempt in range(4):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "modpack-builder/1.0"})
            with urllib.request.urlopen(req, timeout=40) as r:
                return json.load(r)
        except urllib.error.HTTPError as e:
            if e.code == 404:
                return None
            time.sleep(2 * (attempt + 1))
        except OSError:
            time.sleep(2 * (attempt + 1))
    raise RuntimeError(f"sin respuesta: {url}")


def mr(pid, pin):
    q = urllib.parse.urlencode({"loaders": json.dumps([LOADER]), "game_versions": json.dumps([MC])})
    proj = get(f"{MR}/project/{pid}")
    if not proj:
        return None
    vs = get(f"{MR}/project/{pid}/version?{q}") or []
    if pin:
        vs = [v for v in vs if pin in (v["version_number"], v["id"])]
    if not vs:
        return {"key": f"mr:{pid}", "title": proj["title"], "error": "sin version forge 1.20.1"}
    # Preferir release; si no hay, la mas nueva de cualquier canal.
    v = next((x for x in vs if x["version_type"] == "release"), vs[0])
    f = next((x for x in v["files"] if x["primary"]), v["files"][0])
    return {"key": f"mr:{proj['id']}", "slug": proj["slug"], "title": proj["title"], "version": v["version_number"],
            "channel": v["version_type"], "date": v["date_published"][:10], "file": f["filename"], "url": f["url"],
            "sha1": f["hashes"]["sha1"], "sha512": f["hashes"]["sha512"], "size": f["size"],
            "client": proj["client_side"], "server": proj["server_side"],
            "deps": [f"mr:{d['project_id']}" for d in v["dependencies"] if d["dependency_type"] == "required" and d["project_id"]]}


def cf(pid, pin):
    proj = get(f"{CF}/mods/{pid}")["data"]
    fs = get(f"{CF}/mods/{pid}/files?gameVersion={MC}&modLoaderType=1&pageSize=50")["data"]
    if pin:
        fs = [f for f in fs if pin in (str(f["id"]), f["fileName"])]
    if not fs:
        return {"key": f"cf:{pid}", "title": proj["name"], "error": "sin archivo forge 1.20.1"}
    f = next((x for x in fs if x["releaseType"] == 1), fs[0])
    sha1 = next((h["value"] for h in f["hashes"] if h["algo"] == 1), None)
    return {"key": f"cf:{pid}", "slug": proj["slug"], "title": proj["name"], "version": f["displayName"],
            "channel": {1: "release", 2: "beta", 3: "alpha"}[f["releaseType"]], "date": f["fileDate"][:10],
            "file": f["fileName"],
            # Autor sin permiso de distribucion a terceros: solo se baja desde su pagina oficial.
            "url": f["downloadUrl"] if proj.get("allowModDistribution") else None, "sha1": sha1, "size": f["fileLength"], "fileID": f["id"],
            "client": "?", "server": "?", "deps": [],
            "cfdeps": [d["modId"] for d in f["dependencies"] if d["relationType"] == 3]}


def main():
    want = {}
    for line in (ROOT / "mods.txt").read_text(encoding="utf-8").splitlines():
        line = line.split("#")[0].split()
        if line:
            want[line[1]] = (line[0], line[2] if len(line) > 2 else None)
    done, queue = {}, [(k, s, p, "lista") for k, (s, p) in want.items()]
    while queue:
        with ThreadPoolExecutor(6) as ex:
            res = list(ex.map(lambda t: (mr if t[0].startswith("mr:") else cf)(t[0][3:], t[2]), queue))
        nxt = []
        for (k, side, _, why), r in zip(queue, res):
            if r is None:
                print("NO EXISTE", k); continue
            if r.get("error"):
                print("ERROR", k, r["title"], r["error"], "| pedido por", why); continue
            old = done.get(r["key"])
            if old:
                if old["side"] != side:
                    old["side"] = "both"
                continue
            r["side"], r["why"] = side, why
            done[r["key"]] = r
            nxt += [(d, side, None, r["slug"]) for d in r["deps"] if d not in done and d[3:] not in SKIP]
        seen, queue = set(), []
        for t in nxt:
            if (t[0], t[1]) not in seen:
                seen.add((t[0], t[1])); queue.append(t)
    if "--actualizar" not in sys.argv and (ROOT / "lock.json").exists():
        pins = {f"{k[:3]}{p}" for k, (_, p) in want.items() if p}   # una version fijada en mods.txt manda sobre el lock
        for m in json.loads((ROOT / "lock.json").read_text(encoding="utf-8")):
            r = done.get(m["key"])
            if r and not {f"{m['key'][:3]}{r['version']}", f"cf:{r.get('fileID')}"} & pins: done[m["key"]] = m | {"side": r["side"], "why": r["why"]}
    mods = sorted(done.values(), key=lambda r: r["slug"])
    (ROOT / "lock.json").write_text(json.dumps(mods, indent=1, ensure_ascii=False), encoding="utf-8")
    for r in mods:
        print(f"{r['side']:6} {r['slug'][:42]:42} {r['version'][:34]:34} {r['channel'][:7]:7} {r['date']} "
              f"{r['size']/1e6:6.1f}MB {'' if r['url'] else 'SIN-DESCARGA '}{'<- ' + r['why'] if r['why'] != 'lista' else ''}"
              f"{' cfdeps=' + str(r['cfdeps']) if r.get('cfdeps') else ''}")
    print(len(mods), "mods", round(sum(r["size"] for r in mods) / 1e6), "MB")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
