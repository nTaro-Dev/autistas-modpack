package com.autistas.stats;

import net.minecraft.nbt.CompoundTag;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.entity.ai.attributes.Attribute;
import net.minecraft.world.entity.ai.attributes.AttributeInstance;
import net.minecraft.world.entity.ai.attributes.AttributeModifier;
import net.minecraft.world.entity.player.Player;

/** Niveles de cada jugador: se guardan con el y sobreviven a la muerte (PERSISTED_NBT_TAG). Nombres SRG. */
public final class Niveles {
    private Niveles() {}

    private static CompoundTag datos(Player p, boolean crear) {
        CompoundTag t = p.getPersistentData(), fijo = t.m_128469_(Player.PERSISTED_NBT_TAG), s = fijo.m_128469_(StatsMod.ID);
        if (crear) { t.m_128365_(Player.PERSISTED_NBT_TAG, fijo); fijo.m_128365_(StatsMod.ID, s); }
        return s;
    }

    public static int nivel(Player p, Stat s) { return Math.max(0, Math.min(Ajustes.nivelMax(), datos(p, false).m_128451_(s.id))); }

    public static int[] todos(Player p) {
        int[] r = new int[Stat.TODOS.length];
        for (Stat s : Stat.TODOS) r[s.ordinal()] = nivel(p, s);
        return r;
    }

    static void fijar(ServerPlayer p, Stat s, int nivel) {
        datos(p, true).m_128405_(s.id, Math.max(0, Math.min(Ajustes.nivelMax(), nivel)));
        aplicar(p, s);
        Red.enviar(p);
    }

    static void aplicar(ServerPlayer p) { for (Stat s : Stat.TODOS) aplicar(p, s); }

    private static void aplicar(ServerPlayer p, Stat s) {
        double bono = Ajustes.bono(nivel(p, s));
        for (Attribute a : s.atributos()) {
            AttributeInstance i = p.m_21051_(a);
            if (i == null) continue;
            AttributeModifier m = i.m_22111_(s.uuid);
            if (m != null && m.m_22218_() == bono) continue;
            i.m_22120_(s.uuid);
            // Permanente: se guarda con el jugador y al entrar la vida extra ya cuenta cuando el juego lee la vida que tenia.
            if (bono > 0) i.m_22125_(new AttributeModifier(s.uuid, StatsMod.ID + ":" + s.id, bono, AttributeModifier.Operation.MULTIPLY_BASE));
        }
        if (s == Stat.VIDA && p.m_21223_() > p.m_21233_()) p.m_21153_(p.m_21233_());
    }

    /** Puntos de experiencia que tiene de verdad: `totalExperience` no baja al gastar niveles en la mesa de encantar. */
    public static int xp(Player p) { return Xp.puntos(p.f_36078_, p.f_36080_); }

    /** Sube hasta `veces` niveles mientras alcance la experiencia. Devuelve cuantos subio. */
    static int subir(ServerPlayer p, Stat s, int veces) {
        int n = nivel(p, s), xp = xp(p), gasto = 0, sube = 0;
        while (sube < veces && n + sube < Ajustes.nivelMax() && gasto + Ajustes.coste(n + sube) <= xp) gasto += Ajustes.coste(n + sube++);
        if (sube == 0) return 0;
        int puntos = p.m_36344_();
        p.m_6756_(-gasto);
        p.m_36397_(puntos);   // dar experiencia negativa tambien baja la puntuacion: se deja como estaba
        fijar(p, s, n + sube);
        return sube;
    }
}
