"""Junta capturas de tmp_probe en una hoja. Uso: python hoja.py a b c [--ancho 864]"""
import sys
from PIL import Image
n = [a for a in sys.argv[1:] if not a.startswith("--")]; W = 864; H = 506
s = Image.new("RGB", (W * 2, H * ((len(n) + 1) // 2)))
for i, f in enumerate(n):
    try: s.paste(Image.open(f"tmp_probe/{f}.png").convert("RGB").resize((W, H)), ((i % 2) * W, (i // 2) * H))
    except FileNotFoundError: print("falta", f)
s.save("tmp_probe/hoja.png")
