"""Entrada y captura sobre la ventana del juego por mensajes de Windows: no mueve el raton ni el foco del usuario."""
import ctypes, subprocess, time
from ctypes import wintypes as w

u = ctypes.windll.user32
u.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
VK = {"esc": (0x1B, 1), "enter": (0x0D, 28), "tab": (0x09, 15), "space": (0x20, 57), "f1": (0x70, 59), "f3": (0x72, 61), "f5": (0x74, 63), "f6": (0x75, 64)}


def hwnd(pid):
    found = []
    @ctypes.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    def cb(h, _):
        p = w.DWORD(); u.GetWindowThreadProcessId(h, ctypes.byref(p))
        if p.value == pid and u.IsWindowVisible(h): found.append(h)
        return True
    u.EnumWindows(cb, 0); return found[0]


def key(h, name, hold=0.08):
    vk, sc = VK.get(name) or (ord(name.upper()), u.MapVirtualKeyW(ord(name.upper()), 0))
    u.PostMessageW(h, 0x100, vk, 1 | sc << 16); time.sleep(hold); u.PostMessageW(h, 0x101, vk, 1 | sc << 16 | 0xC0000000)


def click(h, x, y, right=False, hold=0.08):
    pos = y << 16 | x; d, up, f = (0x204, 0x205, 2) if right else (0x201, 0x202, 1)
    u.PostMessageW(h, 0x200, 0, pos); time.sleep(0.05); u.PostMessageW(h, d, f, pos); time.sleep(hold); u.PostMessageW(h, up, 0, pos)


def text(h, s):
    for c in s: u.PostMessageW(h, 0x102, ord(c), 1); time.sleep(0.01)


def captura(h, ruta):
    """PrintWindow a un mapa de bits en memoria: rapido y sin traer la ventana al frente."""
    from PIL import Image
    g = ctypes.windll.gdi32; r = w.RECT(); u.GetWindowRect(h, ctypes.byref(r)); W, H = r.right - r.left, r.bottom - r.top
    for f in (u.GetWindowDC, g.CreateCompatibleDC, g.CreateCompatibleBitmap, g.SelectObject): f.restype = ctypes.c_void_p
    p = ctypes.c_void_p; dc = p(u.GetWindowDC(h)); mem = p(g.CreateCompatibleDC(dc)); bmp = p(g.CreateCompatibleBitmap(dc, W, H)); g.SelectObject(mem, bmp)
    u.PrintWindow(h, mem, 2)
    cab = (ctypes.c_uint32 * 10)(40, W, ctypes.c_uint32(-H).value, 1 | 32 << 16, 0, 0, 0, 0, 0, 0); buf = ctypes.create_string_buffer(W * H * 4)
    g.GetDIBits(mem, bmp, 0, H, buf, cab, 0); g.DeleteObject(bmp); g.DeleteDC(mem); u.ReleaseDC(h, dc)
    Image.frombuffer("RGB", (W, H), buf, "raw", "BGRX", 0, 1).save(ruta)
