"""Compila stats/ en extra_mods/autistas-stats-VER.jar: stats de Epic Fight que se suben con experiencia y tres ranuras propias para las pasivas de Dodge Parry Reward.
Sin Gradle: nombres SRG, librerias del servidor de Forge en server/libraries, mods de cache/ y clases de cliente de mentira (stats/sim/gen.py). Con --foto CARPETA dibuja ademas la pantalla."""
import json, os, shutil, subprocess, sys, tempfile, zipfile
from pathlib import Path
ROOT = Path(__file__).parent; VER, ID = "1.0.0", "autistas_stats"
lock = {m["slug"]: m["file"] for m in json.loads((ROOT / "lock.json").read_text(encoding="utf-8"))}
DEPS = {"epicfight": ("[20.15,20.16)", "true"), "dodge_parry_reward": ("[20.14,)", "true"), "epicskills": ("[20.2,)", "false")}
TOML = f'''modLoader="javafml"
loaderVersion="[47,)"
license="MIT"
[[mods]]
modId="{ID}"
version="{VER}"
displayName="Autistas: stats de combate"
description="Seis stats que se suben con experiencia hasta el nivel 100 (+200 %) y tres ranuras propias para las pasivas de esquive y bloqueo."
''' + "".join(f'[[dependencies.{ID}]]\nmodId="{m}"\nmandatory={o}\nversionRange="{v}"\nordering="AFTER"\nside="BOTH"\n' for m, (v, o) in DEPS.items())
MIXINS = {"required": True, "minVersion": "0.8", "package": "com.autistas.stats.mixin", "compatibilityLevel": "JAVA_17", "mixins": ["RecompensaMixin", "GuardadoMixin"], "client": ["LibroMixin"], "injectors": {"defaultRequire": 1}}


def jdk(n):
    home = next(iter(sorted((ROOT / "tools").glob("jdk-17*"))), None) or os.environ.get("JAVA_HOME")
    return str(Path(home) / "bin" / n) if home else shutil.which(n) or n


def javac(cp, out, src):
    args = Path(out).with_suffix(".txt"); args.write_text('-cp "' + os.pathsep.join(map(str, cp)).replace("\\", "/") + '"\n', encoding="utf-8")
    subprocess.run([jdk("javac"), f"@{args}", "-proc:none", "-nowarn", "--release", "17", "-encoding", "UTF-8", "-d", str(out), *map(str, src)], check=True)


cp = [p for p in (ROOT / "server/libraries").rglob("*.jar") if not p.name.endswith(("-slim.jar", "-extra.jar"))] + [ROOT / "cache" / lock[s] for s in ("epic-fight", "epic-fight-dodge-parry-reward", "epic-fight-skill-tree")]
out = ROOT / f"extra_mods/autistas-stats-{VER}.jar"
with tempfile.TemporaryDirectory() as t:
    t = Path(t); subprocess.run([sys.executable, str(ROOT / "stats/sim/gen.py"), str(t / "src")], check=True)
    javac(cp, t / "falsas", (t / "src").rglob("*.java")); javac([t / "falsas", *cp], t / "c", sorted((ROOT / "stats/com").rglob("*.java")))
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("META-INF/MANIFEST.MF", f"Manifest-Version: 1.0\nMixinConfigs: {ID}.mixins.json\nImplementation-Version: {VER}\n")
        z.writestr("META-INF/mods.toml", TOML); z.writestr(f"{ID}.mixins.json", json.dumps(MIXINS, indent=1)); z.writestr("pack.mcmeta", json.dumps({"pack": {"pack_format": 15, "description": "Autistas: stats de combate"}}))
        for f in sorted((t / "c").rglob("*.class")): z.write(f, f.relative_to(t / "c").as_posix())
        for f in sorted((ROOT / "stats/recursos").rglob("*")):
            if f.is_file(): z.write(f, f.relative_to(ROOT / "stats/recursos").as_posix())
    if "--foto" in sys.argv:
        dst = Path(sys.argv[sys.argv.index("--foto") + 1]); dst.mkdir(parents=True, exist_ok=True)
        # Solo para la foto: Cliente y Red sin juego detras
        javac([t / "c", t / "falsas", *cp], t / "foto", (ROOT / "stats/sim/foto").rglob("*.java"))
        subprocess.run([jdk("java"), "-Djava.awt.headless=true", "-cp", os.pathsep.join(map(str, [t / "foto", t / "c", t / "falsas", *cp])), "com.autistas.stats.client.Foto", str(ROOT / "stats/recursos/assets/autistas_stats/lang/es_es.json"), str(dst)], check=True)
print(out.name, out.stat().st_size, "bytes")
