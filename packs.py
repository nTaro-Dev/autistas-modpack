"""Baja los resource packs a cache/rp y los registra en rp.json (orden = prioridad, el ultimo gana)."""
import hashlib, json, urllib.parse, urllib.request
from resolve import MR, ROOT, get
d = ROOT / "cache/rp"; d.mkdir(parents=True, exist_ok=True); out = []
for slug in ("fast-better-grass", "3d-default", "low-on-fire", "epic-fight-plus-better-trails", "ef-plus-pierced-animations"):
    v = get(f"{MR}/project/{slug}/version?" + urllib.parse.urlencode({"game_versions": '["1.20.1"]'}))[0]
    fn = slug + ".zip"
    f = next((x for x in v["files"] if x["primary"]), v["files"][0])
    data = urllib.request.urlopen(urllib.request.Request(f["url"], headers={"User-Agent": "modpack-builder/1.0"}), timeout=60).read()
    assert hashlib.sha1(data).hexdigest() == f["hashes"]["sha1"], slug
    (d / fn).write_bytes(data)
    out.append({"slug": slug, "file": fn, "url": f["url"], "sha1": f["hashes"]["sha1"], "sha512": f["hashes"]["sha512"], "size": f["size"]})
(ROOT / "rp.json").write_text(json.dumps(out, indent=1)); print([o["file"] for o in out])
