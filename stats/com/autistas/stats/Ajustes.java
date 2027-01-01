package com.autistas.stats;

import net.minecraftforge.common.ForgeConfigSpec;

/** world/serverconfig/autistas_stats-server.toml. Forge lo envia a cada cliente al entrar. */
public final class Ajustes {
    static final ForgeConfigSpec SPEC;
    private static final ForgeConfigSpec.IntValue NIVEL_MAX, BONO_MAX, COSTE, COSTE_NIVEL;

    static {
        ForgeConfigSpec.Builder b = new ForgeConfigSpec.Builder();
        NIVEL_MAX = b.comment("Nivel maximo de cada stat").defineInRange("nivel_maximo", 100, 1, 1000);
        BONO_MAX = b.comment("Aumento en % al nivel maximo: 200 = el triple. Sube igual en cada nivel").defineInRange("aumento_al_maximo", 200, 1, 10000);
        COSTE = b.comment("Puntos de experiencia que cuesta el primer nivel").defineInRange("coste_primer_nivel", 10, 0, 100000);
        COSTE_NIVEL = b.comment("Puntos de experiencia que se suman al coste con cada nivel").defineInRange("coste_por_nivel", 2, 0, 100000);
        SPEC = b.build();
    }

    private Ajustes() {}

    /** Antes de que llegue la configuracion (menu principal) valen los de serie. */
    private static int v(ForgeConfigSpec.IntValue c) { return SPEC.isLoaded() ? c.get() : c.getDefault(); }

    public static int nivelMax() { return v(NIVEL_MAX); }
    /** Aumento de un stat a ese nivel: 2.0 = +200 %. */
    public static double bono(int nivel) { return v(BONO_MAX) / 100.0 * nivel / nivelMax(); }
    /** Experiencia para pasar de `nivel` al siguiente. */
    public static int coste(int nivel) { return v(COSTE) + v(COSTE_NIVEL) * nivel; }
}
