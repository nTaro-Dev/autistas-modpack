package com.autistas.stats.client;

import com.autistas.stats.Niveles;
import com.autistas.stats.Stat;
import com.autistas.stats.StatsMod;
import com.mojang.blaze3d.platform.InputConstants;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraftforge.client.event.RegisterKeyMappingsEvent;
import net.minecraftforge.client.settings.KeyConflictContext;
import net.minecraftforge.client.settings.KeyModifier;
import net.minecraftforge.common.MinecraftForge;
import net.minecraftforge.event.TickEvent;
import net.minecraftforge.fml.ModList;
import net.minecraftforge.fml.javafmlmod.FMLJavaModLoadingContext;

/** Tecla y niveles que manda el servidor. */
public final class Cliente {
    /** Mayus+K: la K sola abre las habilidades de Epic Fight. */
    static final KeyMapping TECLA = new KeyMapping("key.autistas_stats.abrir", KeyConflictContext.IN_GAME, KeyModifier.SHIFT, InputConstants.Type.KEYSYM, 75, "key.categories.autistas_stats");
    private static int[] niveles = new int[Stat.TODOS.length];

    private Cliente() {}

    public static void iniciar() {
        FMLJavaModLoadingContext.get().getModEventBus().addListener(Cliente::teclas);
        MinecraftForge.EVENT_BUS.addListener(Cliente::tick);
        if (ModList.get().isLoaded("epicskills")) Arbol.registrar();
    }

    private static void teclas(RegisterKeyMappingsEvent e) { e.register(TECLA); }

    private static void tick(TickEvent.ClientTickEvent e) {
        Minecraft m = Minecraft.m_91087_();
        if (e.phase != TickEvent.Phase.END || m.f_91074_ == null) return;
        while (TECLA.m_90859_()) if (m.f_91080_ == null) m.m_91152_(new PantallaStats());
    }

    public static void recibir(int[] n) { niveles = n; }

    static int nivel(Stat s) { return s.ordinal() < niveles.length ? niveles[s.ordinal()] : 0; }

    static int xp() { return Niveles.xp(Minecraft.m_91087_().f_91074_); }
}
