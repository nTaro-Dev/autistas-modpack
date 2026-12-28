package com.sinergia.client;

import com.mojang.blaze3d.systems.RenderSystem;
import java.util.Random;
import net.minecraft.SharedConstants;
import net.minecraft.Util;
import net.minecraft.client.Options;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Renderable;
import net.minecraft.client.gui.screens.AccessibilityOptionsScreen;
import net.minecraft.client.gui.screens.LanguageSelectScreen;
import net.minecraft.client.gui.screens.OptionsScreen;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.gui.screens.multiplayer.JoinMultiplayerScreen;
import net.minecraft.client.gui.screens.worldselection.SelectWorldScreen;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceLocation;
import net.minecraftforge.client.gui.ModListScreen;
import net.minecraftforge.fml.ModList;

/** Hereda de TitleScreen para que el resto de mods la reconozcan como menu principal, pero dibuja todo por su cuenta. */
public class MenuPrincipal extends TitleScreen {
    static final ResourceLocation FONDO = Cliente.textura("fondo"), LOGO = Cliente.textura("logo");
    private final Personaje.Escena heroe = Personaje.Tema.values()[new Random().nextInt(3)].alAzar();
    private long inicio = -1;

    @Override
    protected void init() {
        int ancho = Math.min(170, width / 3 + 20), alto = 22, paso = alto + 5, x = Math.max(14, width / 24), y = Math.max(height / 2 - 24, 84);
        if (y + paso * 5 + 24 > height) { alto = 18; paso = 21; y = Math.max(70, height - paso * 5 - 28); }
        Options o = minecraft.options;
        String[] textos = {"menu.singleplayer", "menu.multiplayer", "fml.menu.mods", "menu.options", "menu.quit"};
        Runnable[] accion = {() -> ir(new SelectWorldScreen(this)), () -> ir(new JoinMultiplayerScreen(this)), () -> ir(new ModListScreen(this)),
                () -> ir(new OptionsScreen(this, o)), () -> minecraft.stop()};
        for (int i = 0; i < textos.length; i++) {
            Runnable r = accion[i];
            addRenderableWidget(new BotonManga(x + i * 5, y + i * paso, ancho, alto, Component.translatable(textos[i]), b -> r.run()));
        }
        addRenderableWidget(new BotonManga(width - 172, height - 34, 66, 16, Component.translatable("options.language").copy(), b -> ir(new LanguageSelectScreen(this, o, minecraft.getLanguageManager()))));
        addRenderableWidget(new BotonManga(width - 100, height - 34, 90, 16, Component.translatable("menu.sinergia.accesibilidad"), b -> ir(new AccessibilityOptionsScreen(this, o))));
    }

    private void ir(Screen s) { minecraft.setScreen(s); }

    @Override
    public void render(GuiGraphics g, int mx, int my, float dt) {
        if (inicio < 0) inicio = Util.getMillis();   // la intro crea esta pantalla antes de mostrarla
        float t = (Util.getMillis() - inicio) / 1000f;
        fondo(g, width, height, (float) Math.sin(t * 0.25) * 6 + (mx - width / 2f) * -0.012f, (float) Math.cos(t * 0.2) * 4 + (my - height / 2f) * -0.012f);
        int lw = Math.min(width / 2, 260), lh = lw / 4;
        RenderSystem.enableBlend();
        g.blit(LOGO, Math.max(8, width / 40), Math.max(8, height / 14), lw, lh, 0, 0, 1024, 256, 1024, 256);
        for (Renderable r : renderables) r.render(g, mx, my, dt);
        g.drawString(font, "Autistas 2.2 · Minecraft " + SharedConstants.getCurrentVersion().getName() + " · " + ModList.get().size() + " mods", 6, height - 11, 0xFFB8B8C0);
        Component c = COPYRIGHT_TEXT;
        g.drawString(font, c, width - font.width(c) - 6, height - 11, 0xFFB8B8C0);
        float velo = 1 - Math.min(1, t * 2);
        if (velo > 0) g.fill(0, 0, width, height, (int) (velo * 255) << 24);
    }

    /** Fondo 16:9 con el jugador delante; siempre cubre la pantalla, con un margen para el movimiento. */
    void fondo(GuiGraphics g, int w, int h, float dx, float dy) {
        float e = Math.max((w + 24) / 1280f, (h + 24) / 720f);
        g.pose().pushPose();
        g.pose().translate((w - 1280 * e) / 2 + dx, (h - 720 * e) / 2 + dy, 0);
        g.pose().scale(e, e, 1);
        g.blit(FONDO, 0, 0, 0, 0, 1280, 720, 1280, 720);
        g.pose().popPose();
        // se mueve algo mas que el fondo: da profundidad
        Personaje.dibujar(g, (w - 1280 * e) / 2 + dx * 1.8f + 890 * e, (h - 720 * e) / 2 + dy * 1.8f + 676 * e, 500 * e, heroe);
    }
}
