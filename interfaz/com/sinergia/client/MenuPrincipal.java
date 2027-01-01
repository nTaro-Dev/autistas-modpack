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

/** Menu principal: un atardecer por capas que se mueve con el raton. Hereda de TitleScreen para que los demas mods lo reconozcan. Nombres SRG. */
public class MenuPrincipal extends TitleScreen {
    static final ResourceLocation LOGO = Cliente.textura("logo");
    private static final String[] CAPA = {"cielo", "islas", "montes", "bosque", "frente"};
    private static final float[] FONDO = {0.25f, 0.55f, 0.8f, 1.15f, 1.7f}, SUBE = {0, 0.35f, 0.55f, 0.85f, 1.2f};
    private static final ResourceLocation[] TEXTURA = new ResourceLocation[CAPA.length];
    private static final int CONSEJOS = 10;
    private final Personaje.Escena heroe = Personaje.Tema.values()[new Random().nextInt(3)].alAzar();
    private final int primero = new Random().nextInt(CONSEJOS);
    private long inicio = -1;
    private float mirarX, mirarY;

    static { for (int i = 0; i < CAPA.length; i++) TEXTURA[i] = Cliente.textura("menu_" + CAPA[i]); }

    private int altoLogo() { return Math.min(f_96543_ / 2 - 8, Math.min(256, f_96544_)) / 4; }

    @Override
    protected void m_7856_() {
        int ancho = Math.min(176, f_96543_ / 3 + 24), alto = 22, paso = 27, x = Math.max(12, f_96543_ / 26), arriba = Math.max(8, f_96544_ / 18) + altoLogo() + 12;
        if (arriba + paso * 5 + 30 > f_96544_) { alto = 18; paso = 21; }
        int y = Math.max(arriba, (arriba + f_96544_ - 30 - paso * 5) / 2);
        Options o = f_96541_.f_91066_;
        String[] textos = {"menu.multiplayer", "menu.singleplayer", "fml.menu.mods", "menu.options", "menu.quit"};
        Runnable[] accion = {() -> ir(new JoinMultiplayerScreen(this)), () -> ir(new SelectWorldScreen(this)), () -> ir(new ModListScreen(this)), () -> ir(new OptionsScreen(this, o)), () -> f_96541_.m_91395_()};
        for (int i = 0; i < textos.length; i++) { Runnable r = accion[i]; m_142416_(new BotonManga(x, y + i * paso, ancho, alto, Component.m_237115_(textos[i]), b -> r.run())); }
        m_142416_(new BotonManga(f_96543_ - 176, 8, 76, 16, Component.m_237115_("options.language"), b -> ir(new LanguageSelectScreen(this, o, f_96541_.m_91102_()))));
        m_142416_(new BotonManga(f_96543_ - 96, 8, 88, 16, Component.m_237115_("menu.sinergia.accesibilidad"), b -> ir(new AccessibilityOptionsScreen(this, o))));
    }

    private void ir(Screen s) { f_96541_.m_91152_(s); }

    @Override
    public void m_88315_(GuiGraphics g, int mx, int my, float dt) {
        if (inicio < 0) inicio = Util.m_137550_();   // la intro crea esta pantalla antes de mostrarla
        float t = (Util.m_137550_() - inicio) / 1000f, k = Math.min(1, dt * 0.15f);
        mirarX += ((mx - f_96543_ / 2f) / f_96543_ - mirarX) * k;
        mirarY += ((my - f_96544_ / 2f) / f_96544_ - mirarY) * k;
        escena(g, f_96543_, f_96544_, mirarX * -14, mirarY * -8, 0);
        g.m_280024_(0, 0, f_96543_, f_96544_ / 3, 0x66060A12, 0x00060A12);
        int lw = altoLogo() * 4;
        RenderSystem.enableBlend();
        g.m_280411_(LOGO, Math.max(6, f_96543_ / 40), Math.max(8, f_96544_ / 18), lw, lw / 4, 0, 0, 512, 128, 512, 128);
        for (Renderable r : f_169369_) r.m_88315_(g, mx, my, dt);
        pie(g, t);
    }

    /** Franja de abajo: version, consejo que cambia cada 7 s y derechos de Mojang. */
    private void pie(GuiGraphics g, float t) {
        int y = f_96544_ - 18;
        g.m_280509_(0, y, f_96543_, f_96544_, 0xC8080E17);
        g.m_280509_(0, y, f_96543_, y + 1, BotonManga.LATON_OSCURO);
        String v = "Autistas 2.7 · " + SharedConstants.m_183709_().m_132493_() + " · " + ModList.get().size() + " mods";
        g.m_280488_(f_96547_, v, 8, y + 6, 0xFFA9B6B8);
        Component c = f_169438_;
        int iz = 8 + f_96547_.m_92895_(v) + 14, de = f_96543_ - f_96547_.m_92852_(c) - 8;
        g.m_280430_(f_96547_, c, de, y + 6, 0xFFA9B6B8);
        Component s = Component.m_237115_("consejo.sinergia." + (primero + (int) (t / 7)) % CONSEJOS);
        int w = f_96547_.m_92852_(s), hueco = de - 14 - iz;
        if (w + 12 <= hueco) {   // en pantallas estrechas no cabe y no se muestra
            float q = t % 7, a = Math.max(0.05f, Math.min(1, Math.min(q * 2, (7 - q) * 2)));
            int x = iz + (hueco - w) / 2;
            BotonManga.rombo(g, x - 7, y + 9, 2, BotonManga.conAlfa(BotonManga.AURORA, a));
            g.m_280614_(f_96547_, s, x, y + 6, BotonManga.conAlfa(BotonManga.HUESO, a), true);
        }
    }

    /** Las cinco capas de 640x360 cubren siempre la pantalla. {@code baja} (1 a 0) las hunde bajo el borde: asi amanece el paisaje en la intro. */
    void escena(GuiGraphics g, int w, int h, float dx, float dy, float baja) {
        float e = Math.max((w + 52) / 640f, (h + 30) / 360f), x0 = (w - 640 * e) / 2, y0 = h + 13 - 360 * e;
        RenderSystem.enableBlend();
        for (int i = 0; i < CAPA.length; i++) {
            float x = x0 + dx * FONDO[i], y = y0 + dy * FONDO[i] + baja * SUBE[i] * h;
            g.m_280168_().m_85836_();
            g.m_280168_().m_252880_(x, y, 0);
            g.m_280168_().m_85841_(e, e, 1);
            g.m_280163_(TEXTURA[i], 0, 0, 0, 0, 640, 360, 640, 360);
            g.m_280168_().m_85849_();
            if (i == 3) luciernagas(g, w, h, dx, baja);
        }
        Personaje.dibujar(g, x0 + dx * 1.7f + 497 * e, y0 + dy * 1.7f + 320 * e + baja * 1.2f * h, 118 * e, heroe);
        RenderSystem.enableBlend();
    }

    private static void luciernagas(GuiGraphics g, int w, int h, float dx, float baja) {
        double t = Util.m_137550_() / 1000d;
        for (int i = 0; i < 30; i++) {
            double f = i * 2.399, x = (i * 0.618034 % 1) * w + Math.sin(t * 0.31 + f) * 22 + dx * 1.3, y = h * (0.66 + 0.28 * (i * 0.381966 % 1)) + Math.cos(t * 0.43 + f * 1.7) * 11 + baja * h;
            float a = (float) Math.pow(Math.max(0, Math.sin(t * 0.9 + f * 3)), 2);
            if (a < 0.04f) continue;
            int px = (int) x, py = (int) y, c = i % 4 == 0 ? BotonManga.AURORA : 0xFFFFD27A;
            g.m_280509_(px - 1, py - 1, px + 2, py + 2, BotonManga.conAlfa(c, a * 0.28f));
            g.m_280509_(px, py, px + 1, py + 1, BotonManga.conAlfa(c, a));
        }
    }
}
