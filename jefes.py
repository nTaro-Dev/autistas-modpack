"""Crea extra_mods/autistas-jefes-VER.jar: los jefes humanoides del Twilight Forest con modelo, esqueleto y combate de Epic Fight.
La geometria sale de jefes/*.json (sacada de los propios modelos del mod, sin copiar sus texturas): cada caja se reparte entre los huesos."""
import json, math, sys, zipfile
from pathlib import Path
import numpy as np
ROOT = Path(__file__).parent; VER, ID = "1.0.0", "autistas_jefes"
lock = {m["slug"]: m["file"] for m in json.loads((ROOT / "lock.json").read_text(encoding="utf-8"))}
EF = zipfile.ZipFile(ROOT / "cache" / lock["epic-fight"])
BIPED = json.loads(EF.read("assets/epicfight/animmodels/entity/biped.json"))["armature"]
JOINTS = BIPED["joints"]
ef = lambda p: np.array([-p[0] / 16, -p[2] / 16, (24 - p[1]) / 16])   # de ejes de Minecraft (pixeles, y hacia abajo) a los de Epic Fight (bloques, z arriba)


def rot(a, b, c):
    X = np.array([[1, 0, 0], [0, math.cos(a), -math.sin(a)], [0, math.sin(a), math.cos(a)]]); Y = np.array([[math.cos(b), 0, math.sin(b)], [0, 1, 0], [-math.sin(b), 0, math.cos(b)]])
    return np.array([[math.cos(c), -math.sin(c), 0], [math.sin(c), math.cos(c), 0], [0, 0, 1]]) @ Y @ X


def esqueleto(mueve):
    """Copia el esqueleto humano y lleva los huesos de `mueve` a su sitio (posicion en bloques). Los demas siguen a su padre."""
    fuera = {}
    def rec(n, padre):
        m = np.array(n["transform"], float).reshape(4, 4); w = padre @ m
        if n["name"] in mueve: w[:3, 3] = mueve[n["name"]]
        fuera[n["name"]] = w[:3, 3].round(4).tolist()
        r = {"name": n["name"], "transform": (np.linalg.inv(padre) @ w).round(6).flatten().tolist()}
        if n.get("children"): r["children"] = [rec(c, w) for c in n["children"]]
        return r
    return {"joints": JOINTS, "hierarchy": [rec(BIPED["hierarchy"][0], np.eye(4))]}, fuera


class Malla:
    def __init__(s, w, h): s.w, s.h, s.P, s.U, s.N, s.W, s.partes = w, h, [], [], [], [], {}

    def cara(s, parte, pts, uvs, pesos):
        n = np.cross(pts[1] - pts[0], pts[2] - pts[0]); l = np.linalg.norm(n)
        if l < 1e-9: return
        b = len(s.P); s.P += pts; s.U += uvs; s.N.append(n / l); s.W += [pesos(p) for p in pts]; k = len(s.N) - 1
        for t in ((0, 1, 2), (0, 2, 3)):
            for i in t: s.partes.setdefault(parte, []).extend((b + i, b + i, k))

    def caja(s, parte, c, M, t, pesos, cortes):
        x, y, z, dx, dy, dz, ex, ey, ez, u, v, mir = c
        if dx * dy * dz == 0: return
        x0, x1, y0, y1, z0, z1 = x - ex, x + dx + ex, y - ey, y + dy + ey, z - ez, z + dz + ez
        if mir: x0, x1 = x1, x0
        q = lambda *p: ef(M @ np.array(p) + t)
        us = [u, u + dz, u + dz + dx, u + dz + dx + dx, u + dz + dx + dz, u + 2 * dz + 2 * dx]; v0, v1, v2 = v, v + dz, v + dz + dy
        # (v1, v2, v3, v4), u izquierda, v arriba, u derecha, v abajo: el orden de ModelPart.Cube
        A, B, C, D = (x0, y0, z0), (x1, y0, z0), (x1, y1, z0), (x0, y1, z0); E, F, G, H = (x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)
        for (a, b, c2, d), ua, va, ub, vb, lado in (((F, E, A, B), us[1], v0, us[2], v1, 0), ((C, D, H, G), us[2], v1, us[3], v0, 0), ((A, E, H, D), us[0], v1, us[1], v2, 1),
                                                    ((B, A, D, C), us[1], v1, us[2], v2, 1), ((F, B, C, G), us[2], v1, us[4], v2, 1), ((E, F, G, H), us[4], v1, us[5], v2, 1)):
            filas = [0, 1]
            if lado and cortes:
                za, zb = q(*a)[2], q(*d)[2]; filas = sorted({0, 1} | {(k - za) / (zb - za) for k in cortes if abs(zb - za) > 1e-6 and 0.01 < (k - za) / (zb - za) < 0.99})
            a, b, c2, d = map(np.array, (a, b, c2, d))
            for f0, f1 in zip(filas, filas[1:]):
                p = [b + (c2 - b) * f0, a + (d - a) * f0, a + (d - a) * f1, b + (c2 - b) * f1]; w0, w1 = va + (vb - va) * f0, va + (vb - va) * f1
                pts = [q(*i) for i in p]; uv = [[ua, w0], [ub, w0], [ub, w1], [ua, w1]]
                centro = q((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2)
                if np.dot(np.cross(pts[1] - pts[0], pts[2] - pts[0]), pts[0] - centro) < 0: pts.reverse(); uv.reverse()
                s.cara(parte, pts, [[i / s.w, j / s.h] for i, j in uv], pesos)

    def json(s, arm=None):
        W, vc, vi, ws, idx = [], [], [], [], {}
        for w in s.W:
            w = [(j, round(float(x), 3)) for j, x in w if x > 0.002]; vc.append(len(w))
            for j, x in w:
                if x not in idx: idx[x] = len(ws); ws.append(x)
                vi += [JOINTS.index(j), idx[x]]
        r = lambda a, n: {"stride": n, "count": len(a), "array": [round(float(x), 5) + 0.0 for p in a for x in p]}; e = lambda a: {"stride": 1, "count": len(a), "array": a}
        o = {"vertices": {"positions": r(s.P, 3), "uvs": r(s.U, 2), "normals": r(s.N, 3), "vcounts": e(vc), "weights": e(ws), "vindices": e(vi),
                          "parts": {k: {"stride": 3, "count": len(a) // 3, "array": a} for k, a in s.partes.items()}}}
        if arm: o["armature"] = arm
        return json.dumps(o, separators=(",", ":"))


def entre(alto, bajo, z, d=0.12):
    """Peso 1 en `alto` por encima de z, 1 en `bajo` por debajo y mezcla alrededor: la articulacion se dobla sin romperse."""
    def f(p):
        k = min(1, max(0, (p[2] - z) / (2 * d) + 0.5)); return [(alto, k), (bajo, 1 - k)]
    return f


def malla(nombre, mapa, mover=(), codo=1.125, rodilla=0.375, cintura=1.125, d=0.12):
    """mapa: pieza del modelo -> (parte de Epic Fight, hueso fijo o None para repartir por altura)."""
    g = json.loads((ROOT / f"jefes/{nombre}.json").read_text()); m = Malla(g["w"], g["h"]); nombres = []
    for n, xyz in dict(mover).items(): g["raiz"]["hijos"][n]["pose"][:3] = xyz
    def rec(n, p, M, t, hered):
        if mapa.get(n, 1) is None: return
        R = M @ rot(*p["pose"][3:]); T = t + M @ np.array(p["pose"][:3]); q = mapa.get(n, hered)
        if q:
            parte, hueso = q; L = {"right": "R", "left": "L"}.get(parte[:-3]); z = None
            if hueso: pesos = lambda _: [(hueso, 1)]
            elif parte.endswith("Arm"): z = codo; pesos = entre("Arm_" + L, "Hand_" + L, z, d)
            elif parte.endswith("Leg"): z = rodilla; L = {"righ": "R", "left": "L"}[parte[:4]]; pesos = entre("Thigh_" + L, "Leg_" + L, z, d)
            else: z = cintura; pesos = entre("Chest", "Torso", z, d * 2)
            k = d * 2 if parte == "torso" else d
            for c in p["cubes"]: m.caja(parte, c, R, T, pesos, [z - k, z, z + k] if z else [])
        if p["cubes"]: nombres.append((n, q and q[0]))
        for h, c in p["hijos"].items(): rec(h, c, R, T, mapa.get(n, hered))
    for n, p in g["raiz"]["hijos"].items(): rec(n, p, np.eye(3), np.zeros(3), ("torso", "Chest"))
    return m, nombres


HUM = {"head": ("head", "Head"), "hat": ("hat", "Head"), "body": ("torso", None), "right_arm": ("rightArm", None), "left_arm": ("leftArm", None), "right_leg": ("rightLeg", None), "left_leg": ("leftLeg", None)}
E3 = lambda x, y, z: ef((x, y, z)).tolist()
A = lambda n, *c, dist=(0, 3): {"animation": "epicfight:biped/combat/" + n, "conditions": list(c) + [{"predicate": "within_eye_height"}, {"predicate": "within_distance", "min": dist[0], "max": dist[1]}]}
S = lambda peso, *b, seguir=True, espera=0: {"weight": peso, "canBeInterrupted": not seguir, "looping": False, "cooldown": espera, "behaviors": list(b)}
ANDAR = {"idle": "epicfight:biped/living/idle", "walk": "epicfight:biped/living/walk", "chase": "epicfight:biped/living/run", "fall": "epicfight:biped/living/fall", "mount": "epicfight:biped/living/mount", "death": "epicfight:biped/living/death"}
STUN = {"short": "epicfight:biped/combat/hit_short", "long": "epicfight:biped/combat/hit_long", "knockdown": "epicfight:biped/combat/knockdown", "fall": "epicfight:biped/living/landing", "neutralized": "epicfight:biped/skill/guard_break1"}
GOLPES = {"fist": ["fist_auto1", "fist_auto2", "fist_auto3"], "espada": ["mob_onehand1", "mob_onehand2"], "grande": ["mob_greatsword1"], "hacha": ["axe_auto1", "axe_auto2"]}


def conducta(armas):
    """armas: lista de (categorias, golpes). Cada golpe encadena con el siguiente, como los mobs con arma de Epic Fight."""
    out = []
    for cats, golpes, alcance in armas:
        series = [S(60, *[A(x, dist=(0, alcance)) for x in golpes])]
        if len(golpes) > 1: series.append(S(40, A(golpes[-1], dist=(0, alcance))))
        out.append({"weapon_categories": cats, "style": "common", "behavior_series": series})
    return out


TODAS = ["not_weapon", "fist", "sword", "longsword", "tachi", "uchigatana", "spear", "axe", "greatsword", "dagger", "pickaxe", "hoe", "shovel", "ranged", "trident", "shield"]
# vida propia del jefe: no se toca. Aqui solo entra lo que usa Epic Fight.
JEFES = {
    "lich": dict(modelo="LichModel", mapa=HUM | {"collar": ("torso", "Chest"), "cloak": ("torso", None)}, mueve={}, op={},
                 attr=dict(impact=1.5, armor_negation=10, max_strikes=1, stun_armor=12, scale=1.0, chasing_speed=1.0), faccion="undead",
                 combate=[(TODAS, ["mob_onehand1", "mob_onehand2"], 2.5)]),
    "knight_phantom": dict(modelo="KnightPhantomModel", mapa=HUM, mueve={}, op={},
                 attr=dict(impact=2.0, armor_negation=20, max_strikes=2, stun_armor=8, scale=1.2, chasing_speed=1.0), faccion="undead",
                 combate=[(TODAS, ["mob_onehand1", "mob_onehand2"], 2.8)]),
    "snow_queen": dict(modelo="SnowQueenModel", mapa=HUM, mueve={}, op=dict(mover={"head": [0, 0, 0]}),   # el juego baja la cabeza al animar
                 attr=dict(impact=2.0, armor_negation=15, max_strikes=2, stun_armor=14, scale=1.2, chasing_speed=1.0), faccion="neutral",
                 combate=[(TODAS, ["fist_auto1", "fist_auto2", "fist_auto3"], 2.2)]),
    # El torso del minotauro va delante y mas alto que el de una persona; las patas de atras no tienen hueso propio y siguen al cuerpo.
    "minoshroom": dict(modelo="MinoshroomModel", mapa=HUM | {"cow_body": ("torso", "Root"), "udders": ("torso", "Root"), "leg_1": ("torso", "Root"), "leg_2": ("torso", "Root"), "leg_3": ("rightLeg", None), "leg_4": ("leftLeg", None), "right_leg": None, "left_leg": None},
                 mueve={"Root": E3(0, 11.8, -5), "Thigh_R": E3(-4, 12, -5), "Leg_R": E3(-4, 18, -5), "Knee_R": E3(-4, 18, -5), "Thigh_L": E3(4, 12, -5), "Leg_L": E3(4, 18, -5), "Knee_L": E3(4, 18, -5),
                        "Torso": E3(0, 5, -9), "Chest": E3(0, 0, -9), "Head": E3(0, -6, -9), "Arm_R": E3(-6, -5, -9), "Hand_R": E3(-6, 0, -9), "Elbow_R": E3(-6, 0, -9), "Tool_R": E3(-6, 4.4, -9), "Arm_L": E3(6, -5, -9), "Hand_L": E3(6, 0, -9), "Elbow_L": E3(6, 0, -9), "Tool_L": E3(6, 4.4, -9)},
                 op=dict(codo=1.5, cintura=1.5), attr=dict(impact=4.0, armor_negation=25, max_strikes=3, stun_armor=24, scale=1.0, chasing_speed=1.0), faccion="neutral",
                 combate=[(TODAS, ["axe_auto1", "axe_auto2", "mob_greatsword1"], 3.4)]),
    "alpha_yeti": dict(modelo="AlphaYetiModel", mapa=HUM,
                 mueve={"Root": E3(0, 4, 0), "Thigh_R": E3(-13.5, 4, 0), "Leg_R": E3(-13.5, 14, 0), "Knee_R": E3(-13.5, 14, 0), "Thigh_L": E3(13.5, 4, 0), "Leg_L": E3(13.5, 14, 0), "Knee_L": E3(13.5, 14, 0),
                        "Torso": E3(0, 0, 0), "Chest": E3(0, -20, 0), "Head": E3(0, -56, 0), "Shoulder_R": E3(0, -30, 0), "Shoulder_L": E3(0, -30, 0), "Arm_R": E3(-32, -28, 0), "Hand_R": E3(-32, -8, 0), "Elbow_R": E3(-32, -8, 0), "Tool_R": E3(-32, 12, 0),
                        "Arm_L": E3(32, -28, 0), "Hand_L": E3(32, -8, 0), "Elbow_L": E3(32, -8, 0), "Tool_L": E3(32, 12, 0)},
                 op=dict(codo=2.0, rodilla=0.625, cintura=2.0, d=0.3), attr=dict(impact=5.0, armor_negation=20, max_strikes=4, stun_armor=40, scale=1.0, chasing_speed=1.0), faccion="neutral",
                 combate=[(TODAS, ["fist_auto1", "fist_auto2", "greatsword_auto1"], 4.5)]),
}
# Criaturas del mod cuya forma es la de un zombi o esqueleto normal: usan el parche que ya trae Epic Fight.
IGUALES = {"rising_zombie": "minecraft:zombie", "loyal_zombie": "minecraft:zombie", "lich_minion": "minecraft:zombie", "skeleton_druid": "minecraft:skeleton",
           "swarm_spider": "minecraft:spider", "hedge_spider": "minecraft:spider", "king_spider": "minecraft:spider", "carminite_broodling": "minecraft:spider"}
ARMAS = {**{f"{m}_sword": ("sword", 0, 0.8, 1) for m in ("ironwood", "steeleaf")}, "knightmetal_sword": ("longsword", 20, 2.2, 2), "fiery_sword": ("longsword", 15, 2.5, 2), "ice_sword": ("longsword", 10, 2.0, 2),
         "glass_sword": ("sword", 60, 1.0, 1), "giant_sword": ("greatsword", 30, 5.0, 4), "diamond_minotaur_axe": ("greatsword", 30, 4.0, 3), "gold_minotaur_axe": ("greatsword", 20, 3.5, 3),
         **{f"{m}_axe": ("axe", 15, 2.5, 1) for m in ("ironwood", "steeleaf", "knightmetal")}}


def main():
    F, info = {}, {}
    for n, j in JEFES.items():
        arm, pos = esqueleto(j["mueve"]); m, nom = malla(j["modelo"], j["mapa"], **j["op"]); info[n] = (m, pos, nom)
        F[f"assets/{ID}/animmodels/entity/{n}.json"] = m.json(arm)
        F[f"data/{ID}/animmodels/entity/{n}.json"] = m.json(arm)   # el servidor lee de aqui el esqueleto
        F[f"data/twilightforest/epicfight_mobpatch/{n}.json"] = json.dumps({"isHumanoid": True, "renderer": "epicfight:custom", "humanoid": True, "model": f"{ID}:entity/{n}", "armature": f"{ID}:entity/{n}", "faction": j["faccion"],
            "attributes": j["attr"], "default_livingmotions": ANDAR, "stun_animations": STUN, "humanoid_weapon_motions": [], "combat_behavior": conducta(j["combate"])}, indent=1)
    for n, p in IGUALES.items(): F[f"data/twilightforest/epicfight_mobpatch/{n}.json"] = json.dumps({"preset": p})
    for n, (t, neg, imp, mx) in ARMAS.items():
        a = {"armor_negation": neg, "impact": imp, "max_strikes": mx}; F[f"data/twilightforest/capabilities/weapons/{n}.json"] = json.dumps({"type": "epicfight:" + t, "attributes": {"one_hand": a, "two_hand": a}}, indent=1)
    F["pack.mcmeta"] = json.dumps({"pack": {"pack_format": 15, "description": "Autistas: jefes del Twilight Forest para Epic Fight"}})
    F["META-INF/mods.toml"] = f'''modLoader="lowcodefml"
loaderVersion="[47,)"
license="MIT"
[[mods]]
modId="{ID}"
version="{VER}"
displayName="Autistas: jefes del Twilight para Epic Fight"
displayTest="IGNORE_ALL_VERSION"
description="Lich, Knight Phantom, Snow Queen, Minoshroom y Alpha Yeti pelean con las animaciones, el aturdimiento y la guardia de Epic Fight."
''' + "".join(f'[[dependencies.{ID}]]\nmodId="{m}"\nmandatory=true\nversionRange="{v}"\nordering="AFTER"\nside="BOTH"\n' for m, v in {"epicfight": "[20.15,)", "twilightforest": "[4.3,)"}.items())
    out = ROOT / f"extra_mods/autistas-jefes-{VER}.jar"
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        for n in sorted(F): z.writestr(n, F[n])
    print(out.name, out.stat().st_size, "bytes"); return info


if __name__ == "__main__": main()
