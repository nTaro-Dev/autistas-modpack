package com.autistas.stats;

/** Experiencia de Minecraft en puntos. */
public final class Xp {
    private Xp() {}

    static int paraSubir(int nivel) { return nivel >= 30 ? 112 + (nivel - 30) * 9 : nivel >= 15 ? 37 + (nivel - 15) * 5 : 7 + nivel * 2; }

    public static int puntos(int nivel, float avance) {
        long t = Math.round(avance * (double) paraSubir(nivel));
        if (nivel <= 16) t += (long) nivel * nivel + 6L * nivel;
        else if (nivel <= 31) t += Math.round(2.5 * nivel * nivel - 40.5 * nivel + 360);
        else t += Math.round(4.5 * nivel * nivel - 162.5 * nivel + 2220);
        return (int) Math.min(Integer.MAX_VALUE, t);
    }
}
