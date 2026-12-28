package com.sinergia.client;

import com.mojang.blaze3d.platform.InputConstants;
import com.mojang.blaze3d.vertex.DefaultVertexFormat;
import com.mojang.logging.LogUtils;
import com.sinergia.Sinergia;
import java.io.IOException;
import java.lang.reflect.Field;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.ConnectScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.renderer.ShaderInstance;
import net.minecraft.network.Connection;
import net.minecraft.resources.ResourceLocation;
import net.minecraftforge.client.event.ClientPlayerNetworkEvent;
import net.minecraftforge.client.event.RegisterKeyMappingsEvent;
import net.minecraftforge.client.event.RegisterShadersEvent;
import net.minecraftforge.client.event.ScreenEvent;
import net.minecraftforge.common.ForgeConfigSpec;
import net.minecraftforge.common.MinecraftForge;
import net.minecraftforge.event.TickEvent;
import net.minecraftforge.eventbus.api.SubscribeEvent;
import net.minecraftforge.fml.ModLoadingContext;
import net.minecraftforge.fml.config.ModConfig;
import net.minecraftforge.fml.javafmlmod.FMLJavaModLoadingContext;

public final class Cliente {
    private static final KeyMapping SOCIAL = new KeyMapping("key.sinergia.social", InputConstants.KEY_P, "key.categories.sinergia");
    private static final ForgeConfigSpec.BooleanValue INTRO;
    private static final ForgeConfigSpec SPEC;
    private static boolean introVista;
    private static int ticks;

    static {
        ForgeConfigSpec.Builder b = new ForgeConfigSpec.Builder();
        INTRO = b.comment("Mostrar la intro al abrir el juego").define("intro", true);
        SPEC = b.build();
    }

    private Cliente() {}

    public static void iniciar() {
        ModLoadingContext.get().registerConfig(ModConfig.Type.CLIENT, SPEC);
        FMLJavaModLoadingContext.get().getModEventBus().addListener((RegisterKeyMappingsEvent e) -> e.register(SOCIAL));
        FMLJavaModLoadingContext.get().getModEventBus().addListener(Cliente::sombreadores);
        MinecraftForge.EVENT_BUS.register(Cliente.class);
    }

    private static void sombreadores(RegisterShadersEvent e) {
        try {
            e.registerShader(new ShaderInstance(e.getResourceProvider(), new ResourceLocation(Sinergia.ID, "manga"), DefaultVertexFormat.NEW_ENTITY), s -> Personaje.shader = s);
        } catch (IOException x) {
            LogUtils.getLogger().error("Sin shader manga: el menu se vera sin personaje", x);
        }
    }

    static ResourceLocation textura(String n) { return new ResourceLocation(Sinergia.ID, "textures/gui/" + n + ".png"); }

    @SubscribeEvent
    public static void abrir(ScreenEvent.Opening e) {
        Screen s = e.getNewScreen();
        if (s == null || s.getClass() != TitleScreen.class) return;
        e.setNewScreen(introVista || !INTRO.get() ? new MenuPrincipal() : new Intro());
        introVista = true;
    }

    /** Entrar directo a un mundo (quick play) cuenta como intro vista. */
    @SubscribeEvent
    public static void entrar(ClientPlayerNetworkEvent.LoggingIn e) { introVista = true; }

    @SubscribeEvent
    public static void tick(TickEvent.ClientTickEvent e) {
        Minecraft mc = Minecraft.getInstance();
        if (e.phase != TickEvent.Phase.END) return;
        if (mc.screen instanceof ConnectScreen c && ++ticks % 20 == 0) despertar(c);
        while (SOCIAL.consumeClick()) if (mc.player != null && mc.screen == null) mc.setScreen(new PantallaSocial());
    }

    /**
     * Carrera de Minecraft 1.20.1: Connection.sendPacket apaga autoRead desde un hilo mientras netty lo enciende desde otro. A veces queda
     * encendido pero sin leer, y el jugador se queda en "Conectando con el servidor". Pedir otra lectura lo reanuda; si ya leia, no hace nada.
     */
    private static void despertar(ConnectScreen c) {
        for (Field f : ConnectScreen.class.getDeclaredFields()) {
            if (f.getType() != Connection.class) continue;
            try {
                f.setAccessible(true);
                if (f.get(c) instanceof Connection con && con.isConnected() && con.channel().config().isAutoRead()) con.channel().read();
            } catch (IllegalAccessException x) {
                throw new IllegalStateException(x);
            }
        }
    }
}
