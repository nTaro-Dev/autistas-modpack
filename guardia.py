"""Compila guardia/*.java en extra_mods/autistas-tinkers-guardia-VER.jar: deja bloquear en Epic Fight con las armas de Tinkers.
Sin Gradle: usa los nombres SRG del servidor de Forge ya instalado en server/libraries y los mods de cache/. Necesita un JDK 17."""
import json, os, shutil, subprocess, tempfile, zipfile
from pathlib import Path

ROOT = Path(__file__).parent; VER, ID = "1.0.0", "autistas_tinkers_guardia"
lock = {m["slug"]: m["file"] for m in json.loads((ROOT / "lock.json").read_text(encoding="utf-8"))}
DEPS = {"epicfight": "[20.15,)", "tconstruct": "[3.11,)", "epicfighttinkercompat": "[20.2.10,)"}
# displayTest: quien no lo tenga entra igual al servidor, solo que no puede bloquear con Tinkers.
TOML = f'''modLoader="javafml"
loaderVersion="[47,)"
license="MIT"
[[mods]]
modId="{ID}"
version="{VER}"
displayName="Autistas: guardia con Tinkers"
displayTest="IGNORE_ALL_VERSION"
description="Permite bloquear en Epic Fight con las armas de Tinkers' Construct sin la mejora Blocking."
''' + "".join(f'[[dependencies.{ID}]]\nmodId="{m}"\nmandatory=true\nversionRange="{v}"\nordering="AFTER"\nside="BOTH"\n' for m, v in DEPS.items())
MIXINS = {"required": True, "minVersion": "0.8", "package": "com.autistas.guardia.mixin", "compatibilityLevel": "JAVA_17",
          "mixins": ["GuardSkillMixin"], "injectors": {"defaultRequire": 1}}


def javac():
    home = next(iter(sorted((ROOT / "tools").glob("jdk-17*"))), None) or os.environ.get("JAVA_HOME")
    return str(Path(home) / "bin" / "javac") if home else shutil.which("javac") or "javac"


cp = [str(p) for p in (ROOT / "server/libraries").rglob("*.jar") if not p.name.endswith(("-slim.jar", "-extra.jar"))]
cp += [str(ROOT / "cache" / lock[s]) for s in ("epic-fight", "tinkers-construct", "mantle", "epic-fight-tinker-compat")]
out = ROOT / f"extra_mods/autistas-tinkers-guardia-{VER}.jar"
with tempfile.TemporaryDirectory() as t:
    args = Path(t) / "args.txt"   # por fichero: la lista de jars no cabe en la linea de comandos de Windows
    args.write_text('-cp "' + os.pathsep.join(cp).replace("\\", "/") + '"\n', encoding="utf-8")
    subprocess.run([javac(), f"@{args}", "-proc:none", "-nowarn", "--release", "17", "-encoding", "UTF-8", "-d", f"{t}/c",
                    *map(str, sorted((ROOT / "guardia").glob("*.java")))], check=True)
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("META-INF/MANIFEST.MF", f"Manifest-Version: 1.0\nMixinConfigs: {ID}.mixins.json\nImplementation-Version: {VER}\n")
        z.writestr("META-INF/mods.toml", TOML); z.writestr(f"{ID}.mixins.json", json.dumps(MIXINS, indent=1))
        z.writestr("pack.mcmeta", json.dumps({"pack": {"pack_format": 15, "description": "Autistas: guardia con Tinkers"}}))
        for f in sorted(Path(t, "c").rglob("*.class")): z.write(f, f.relative_to(Path(t, "c")).as_posix())
print(out.name, out.stat().st_size, "bytes")
