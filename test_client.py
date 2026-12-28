"""Arranca el cliente con los mods del pack, espera al menu (o entra al servidor local), captura la ventana y resume el log.
Uso: python test_client.py [--join] [--hold SEG] [--xmx 4G] [--cores N]"""
import win
import json, os, re, shutil, subprocess, sys, tempfile, time
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8")
ROOT = Path(__file__).parent; CLI = ROOT / os.environ.get("CLI", "client"); CLEAN = "CLI" in os.environ; CLI.mkdir(exist_ok=True)
INST = Path.home() / r"curseforge\minecraft\Install"   # solo lectura: Forge 47.4.29, librerias y assets ya instalados
JAVA = INST / r"java\java-runtime-gamma\bin\java.exe"
opt = lambda n, d: sys.argv[sys.argv.index(n) + 1] if n in sys.argv else d
single = opt("--single", ""); hold, join = int(opt("--hold", 15)), "--join" in sys.argv or bool(single)

lock = json.loads((ROOT / "lock.json").read_text(encoding="utf-8"))
mods = CLI / "mods"; mods.mkdir(exist_ok=True)
extra = {p.name: p for p in (ROOT / "extra_mods").glob("*.jar")}
want = {m["file"] for m in lock if m["side"] in ("both", "client")} | set(extra)
if "--without" in sys.argv: want = {n for n in want if opt("--without", "") not in n.lower()}
if CLEAN: want = set()
for p in ([] if CLEAN else mods.glob("*.jar")):
    if p.name not in want or p.name in extra: p.unlink()
for n in want:
    src = extra.get(n, ROOT / "cache" / n)
    if not src.exists(): print("SIN JAR:", n)
    elif not (mods / n).exists(): shutil.copy2(src, mods / n)

rp = CLI / "resourcepacks"; rp.mkdir(exist_ok=True)
for f in ([] if CLEAN else (ROOT / "cache/rp").glob("*.zip")): shutil.copy2(f, rp / f.name)
V = INST / "versions"
base, forge = (json.loads((V / d / f"{d}.json").read_text()) for d in ("1.20.1", "forge-47.4.29"))
allowed = lambda l: not l.get("rules") or any(r["action"] == "allow" and r.get("os", {}).get("name", "windows") == "windows" for r in l["rules"])
paths, seen = [], set()
for l in forge["libraries"] + base["libraries"]:
    art = l.get("downloads", {}).get("artifact")
    key = ":".join(l["name"].split(":")[:2] + l["name"].split(":")[3:])
    if art and allowed(l) and key not in seen and "arm64" not in key and "x86" not in key.split(":")[-1]:
        seen.add(key); paths.append(str(INST / "libraries" / art["path"]))
paths.append(str(V / "forge-47.4.29/forge-47.4.29.jar"))
nat = Path(tempfile.gettempdir()) / "mc-natives-test"; nat.mkdir(exist_ok=True)
sub = {"library_directory": str(INST / "libraries"), "classpath_separator": ";", "version_name": "forge-47.4.29", "natives_directory": str(nat),
       "launcher_name": "test", "launcher_version": "1", "classpath": ";".join(paths)}
fill = lambda s: re.sub(r"\$\{(\w+)\}", lambda m: sub.get(m[1], ""), s)
jvm = [fill(a) for a in base["arguments"]["jvm"] + forge["arguments"]["jvm"] if isinstance(a, str)]
cmd = [str(JAVA), f"-Xmx{opt('--xmx', '4G')}", "-Xms512M", "-XX:+UseG1GC", *jvm, forge["mainClass"], "--username", opt("--user", "Dev"), "--version", "1.20.1", "--gameDir", str(CLI),
       "--assetsDir", str(INST / "assets"), "--assetIndex", base["assetIndex"]["id"], "--uuid", opt("--user", "Dev").encode().hex().rjust(32, "0")[-32:], "--accessToken", "0",
       "--userType", "legacy", "--versionType", "release", "--width", opt("--width", "1280"), "--height", opt("--height", "720"), *forge["arguments"]["game"]]
if single: cmd += ["--quickPlaySingleplayer", single]
elif join: cmd += ["--quickPlayMultiplayer", "127.0.0.1:25565"]
PS = r'''
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public class W { [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
[DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r); public struct R { public int L,T,Ri,B; } }
"@
$p = Get-Process -Id %d; $r = New-Object W+R; [void][W]::GetWindowRect($p.MainWindowHandle, [ref]$r)
$b = New-Object Drawing.Bitmap ($r.Ri-$r.L), ($r.B-$r.T); $g = [Drawing.Graphics]::FromImage($b); $dc = $g.GetHdc()
[void][W]::PrintWindow($p.MainWindowHandle, $dc, 2); $g.ReleaseHdc($dc); $b.Save("%s"); if (%s) { [void]$p.CloseMainWindow() }
'''
shot = lambda name, close="$false": subprocess.run(["powershell", "-NoProfile", "-Command", PS % (p.pid, ROOT / "tmp_probe" / name, close)], capture_output=True, text=True).stderr[:300]

t0 = time.time(); log = CLI / "logs/latest.log"
if log.exists(): log.unlink()
out = open(ROOT / f"tmp_probe/client_{opt('--user', 'Dev')}.txt", "w", encoding="utf-8", errors="replace")
p = subprocess.Popen(cmd, cwd=CLI, stdout=out, stderr=subprocess.STDOUT)
(ROOT / f"tmp_probe/pid_{opt('--user', 'Dev')}.txt").write_text(str(p.pid))
if "--cores" in sys.argv:
    subprocess.run(["powershell", "-NoProfile", "-Command", f"(Get-Process -Id {p.pid}).ProcessorAffinity = {(1 << int(opt('--cores', 4))) - 1}"])
text = lambda: log.read_text(encoding="utf-8", errors="replace") if log.exists() else ""
mark = r"\[CHAT\].*(joined the game|uni)|Loaded \d+ advancements" if join else r"Sound engine started"
while p.poll() is None and time.time() - t0 < int(opt("--limit", 180)) and not re.search(mark + "|Caught exception during event|Failed to complete lifecycle", text()): time.sleep(1)
ok = bool(re.search(mark, text())) and p.poll() is None
if not ok and p.poll() is None:
    try: win.captura(win.hwnd(p.pid), ROOT / "tmp_probe/fallo.png")
    except IndexError: pass
    (ROOT / "tmp_probe/fallo_hilos.txt").write_text(subprocess.run([str(next((ROOT / "tools").glob("jdk-17*")) / "bin/jstack.exe"), str(p.pid)], capture_output=True, text=True).stdout)
print(f"CLIENTE {'OK' if ok else 'FALLO'} en {time.time()-t0:.0f}s")
if ok:
    time.sleep(hold)
    # --do "click 640 500; key esc; wait 2; shot nombre; hold w 3; text /cmd"
    for step in filter(None, (x.strip() for x in opt("--do", "").split(";"))):
        if p.poll() is not None: break
        a = step.split(); h = win.hwnd(p.pid)
        if a[0].startswith("@"): h = win.hwnd(int((ROOT / f"tmp_probe/pid_{a[0][1:]}.txt").read_text())); a = a[1:]   # @Usuario accion: sobre la ventana de otro cliente
        if a[0] == "click": win.click(h, int(a[1]), int(a[2]), "right" in a)
        elif a[0] == "mina": win.click(h, 640, 360, hold=float(a[1]))
        elif a[0] == "hold": win.key(h, a[1], float(a[2]))
        elif a[0] == "key": win.key(h, a[1])
        elif a[0] == "text": win.text(h, step[5:])
        elif a[0] == "srv": open(ROOT / "tmp_probe/cmds.txt", "a", encoding="utf-8").write(step[4:] + "\n")
        elif a[0] == "wait": time.sleep(float(a[1]))
        elif a[0] == "shot": win.captura(h, ROOT / "tmp_probe" / (a[1] + ".png")); continue
        elif a[0] == "serie":   # serie nombre cantidad intervalo
            for i in range(int(a[2])): win.captura(h, ROOT / f"tmp_probe/{a[1]}{i}.png"); time.sleep(float(a[3]))
            continue
        time.sleep(0.4)
    alive = p.poll() is None
    print("sigue vivo:", alive)
    if alive:
        ws = subprocess.run(["powershell", "-NoProfile", "-Command", f"[int]((Get-Process -Id {p.pid}).WorkingSet64/1MB)"], capture_output=True, text=True).stdout.strip()
        print("RAM del proceso MB:", ws); print("captura:", shot("client.png", "$true") or "ok")
if not ok: p.kill()
try: p.wait(40)
except subprocess.TimeoutExpired: p.kill(); print("no cerro solo: proceso matado")
print("codigo de salida", p.returncode)
NOISE = r"was corrected|minVersion|refmap|@Final|Static binding|ModFileParser|ForgeConfigSpec|ClassNotFoundException|was not found (epic|mixins.epic)|Radium Config|overwrite conflict|BCCE.Recipes|epicfighttinkercompat:|specified a duration|authlib|Realms|realms|Failed to verify auth|profile properties"
seen = {}
for l in text().splitlines():
    if re.search(r"/(ERROR|FATAL)\]", l) and not re.search(NOISE, l):
        k = re.sub(r"\d+", "N", re.sub(r"^\[[^\]]*\] ", "", l))[:140]; seen.setdefault(k, [0, l[:300]])[0] += 1
print(f"--- {len(seen)} tipos de error"); [print(f"x{n} {l}") for n, l in list(seen.values())[:50]]
for c in (CLI / "crash-reports").glob("*") if (CLI / "crash-reports").exists() else []:
    if c.stat().st_mtime > t0: print("CRASH", c); print("\n".join(l[:240] for l in c.read_text(encoding="utf-8", errors="replace").splitlines()[:60]))
