"""Sincroniza mods, arranca el servidor, ejecuta comandos y resume los errores del log.
Uso: python test_server.py [--keep-world] [--hold SEG] [comando ...]"""
import json, re, shutil, subprocess, sys, threading, time
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8")
ROOT = Path(__file__).parent; SRV = ROOT / __import__("os").environ.get("SRV", "server"); CLEAN = SRV.name != "server" or SRV.parent != ROOT
JAVA = str(Path.home() / r"curseforge\minecraft\Install\java\java-runtime-gamma\bin\java.exe")
args = sys.argv[1:]
keep = "--keep-world" in args; args = [a for a in args if a != "--keep-world"]
hold = 0
if "--hold" in args:
    i = args.index("--hold"); hold = int(args[i + 1]); del args[i:i + 2]

lock = json.loads((ROOT / "lock.json").read_text(encoding="utf-8"))
mods = SRV / "mods"; mods.mkdir(exist_ok=True)
want = {m["file"] for m in lock if m["side"] in ("both", "server")} | {p.name for p in (ROOT / "extra_mods").glob("*.jar")}
if CLEAN: want = set()
for p in ([] if CLEAN else mods.glob("*.jar")):
    if p.name not in want or (ROOT / "extra_mods" / p.name).exists(): p.unlink()
for n in want:
    src = ROOT / "extra_mods" / n
    src = src if src.exists() else ROOT / "cache" / n
    if src.exists() and not (mods / n).exists(): shutil.copy2(src, mods / n)
(SRV / "eula.txt").write_text("eula=true\n")   # aceptado por el usuario
props = SRV / "server.properties"
if not props.exists():
    props.write_text("server-ip=127.0.0.1\nonline-mode=false\nview-distance=8\nsimulation-distance=5\nlevel-seed=20261227\n"
                     "difficulty=normal\nallow-flight=true\nmax-tick-time=180000\nsync-chunk-writes=false\nspawn-protection=0\n")
if not keep and (SRV / "world").exists(): shutil.rmtree(SRV / "world")

t0 = time.time()
p = subprocess.Popen(["cmd", "/c", ".\\iniciar.bat"] if CLEAN else [JAVA, "-Xmx4G", "-Xms2G", "-XX:+UseG1GC", "@libraries/net/minecraftforge/forge/1.20.1-47.4.29/win_args.txt", "nogui"],
                     cwd=SRV, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace")
lines, ready, started = [], threading.Event(), []


def pump():
    for l in p.stdout:
        lines.append(l.rstrip())
        if re.search(r"\]: Done \(", l): started.append(1); ready.set()
    ready.set()


threading.Thread(target=pump, daemon=True).start()
ready.wait(420); ok = bool(started)
print(f"ARRANQUE {'OK' if ok else 'FALLO'} en {time.time()-t0:.0f}s")
if ok:
    mark = len(lines)
    for c in args:
        p.stdin.write(c + "\n"); p.stdin.flush(); time.sleep(2)
    if "PIPE" in __import__("os").environ:   # modo interactivo: lee comandos de cmds.txt hasta "stop"
        f = ROOT / "tmp_probe/cmds.txt"; f.write_text(""); n = 0; print("LISTO", flush=True)
        while p.poll() is None:
            new = f.read_text(encoding="utf-8").splitlines()[n:]; n += len(new)
            if "stop" in new: break
            for c in new: p.stdin.write(c + "\n"); p.stdin.flush(); time.sleep(0.15)
            time.sleep(0.3)
    time.sleep(3 + hold)
    print("--- salida de comandos"); print("\n".join(l[:260] for l in lines[mark:][:80]))
    p.stdin.write("stop\n\n"); p.stdin.flush()
for _ in range(90 if CLEAN else 0):
    if p.poll() is not None: break
    try: p.stdin.write("\n"); p.stdin.flush()
    except OSError: break
    time.sleep(1)
try: p.wait(90)
except subprocess.TimeoutExpired: p.kill(); print("STOP NO RESPONDE: proceso matado")
print("codigo de salida", p.returncode)
seen = {}
NOISE = r"was corrected|specified a duration|minVersion|refmap|@Final|Static binding|ModFileParser|ForgeConfigSpec|recipe epicfighttinkercompat:|ClassNotFoundException|was not found (epic|mixins.epic)|RuntimeDistCleaner|epicfighttinkercompat:moveset|Radium Config|overwrite conflict|BCCE.Recipes"
for l in lines:
    if re.search(NOISE, l): continue
    if re.search(r"/(ERROR|FATAL)\]|/WARN\].*(mixin|recipe|loot|Couldn't|Failed|Unable|Missing)", l, re.I):
        k = re.sub(r"^\[[^\]]*\] ", "", l); k = re.sub(r"\d+", "N", k)[:150]
        seen.setdefault(k, [0, l[:330]])[0] += 1
print(f"--- {len(seen)} tipos de error/aviso")
for n, l in list(seen.values())[:70]: print(f"x{n} {l}")
new = [c for c in (SRV / "crash-reports").glob("*") if c.stat().st_mtime > t0] if (SRV / "crash-reports").exists() else []
for c in new: print("CRASH", c); print("\n".join(c.read_text(encoding="utf-8", errors="replace").splitlines()[:45]))
