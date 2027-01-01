package com.sinergia.client;

import com.mojang.blaze3d.systems.RenderSystem;
import net.minecraft.Util;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.resources.sounds.SimpleSoundInstance;
import net.minecraft.network.chat.Component;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.sounds.SoundEvents;

/** Intro de 5 s: el paisaje sube capa a capa, cae el logo y lo cruza un destello. Acaba en la misma imagen que el menu. Se salta con una tecla o un clic. */
public class Intro extends Screen {
    private static final float SUBIDA = 2.4f, LOGO = 2.1f, FIN = 5f;
    private final MenuPrincipal menu = new MenuPrincipal();
    private long inicio = -1;
    private int golpes;

    public Intro() { super(Component.m_237113_("Autistas")); }

    private void suena(SoundEvent s, float tono) { f_96541_.m_91106_().m_120367_(SimpleSoundInstance.m_119755_(s, tono, 0.5f)); }

    @Override
    public void m_88315_(GuiGraphics g, int mx, int my, float dt) {
        int w = f_96543_, h = f_96544_;
        if (inicio < 0) {   // empieza cuando desaparece la pantalla de carga
            if (f_96541_.m_91265_() != null) { g.m_280509_(0, 0, w, h, BotonManga.NOCHE); return; }
            inicio = Util.m_137550_();
        }
        float t = (Util.m_137550_() - inicio) / 1000f;
        if (t >= FIN) { m_7379_(); return; }
        menu.escena(g, w, h, 0, 0, (float) Math.pow(1 - Math.min(1, t / SUBIDA), 3));
        float noche = 1 - t / 1.1f, q = t - LOGO;
        if (noche > 0) g.m_280509_(0, 0, w, h, BotonManga.conAlfa(BotonManga.NOCHE, noche));
        if (q > 0) logo(g, w, h, q);
        Component saltar = Component.m_237115_("intro.sinergia.saltar");
        g.m_280614_(f_96547_, saltar, w - f_96547_.m_92852_(saltar) - 8, h - 14, 0xFF8C9AA0, true);
    }

    private void logo(GuiGraphics g, int w, int h, float q) {
        if (golpes == 0) { golpes++; suena(SoundEvents.f_11668_, 0.7f); }
        float cae = Math.max(0, 1 - q / 0.22f), esc = 1 + 1.6f * cae * cae, sale = Math.max(0, (q - (FIN - LOGO - 0.5f)) / 0.5f);
        int lw = Math.min(w * 3 / 4, 384), lh = lw / 4, ty = h / 2 + lh / 2 + 10;
        g.m_280509_(0, 0, w, h, BotonManga.conAlfa(0xFF060A12, 0.45f * (1 - sale) * Math.min(1, q * 4)));
        RenderSystem.enableBlend();
        g.m_280168_().m_85836_();
        g.m_280168_().m_252880_(w / 2f, h / 2f - 10 + sale * sale * -h, 0);
        g.m_280168_().m_85841_(esc, esc, 1);
        g.m_280411_(MenuPrincipal.LOGO, -lw / 2, -lh / 2, lw, lh, 0, 0, 512, 128, 512, 128);
        g.m_280168_().m_85849_();
        float d = (q - 0.15f) / 0.45f;   // destello de aurora que se abre desde el centro
        if (d > 0 && d < 1) { int a = Math.round(w * 0.55f * d); g.m_280509_(w / 2 - a, ty - 6, w / 2 + a, ty - 5, BotonManga.conAlfa(BotonManga.AURORA, 1 - d)); }
        if (q > 0.5f && sale == 0) {
            Component c = Component.m_237115_("intro.sinergia.lema");
            int tw = f_96547_.m_92852_(c);
            BotonManga.placa(g, (w - tw) / 2 - 10, ty, tw + 20, 18, BotonManga.LATON, 0xE00D1420);
            g.m_280614_(f_96547_, c, (w - tw) / 2, ty + 5, BotonManga.HUESO, true);
        }
        float luz = 1 - q / 0.2f;
        if (luz > 0) g.m_280509_(0, 0, w, h, BotonManga.conAlfa(0xFFFFF2CF, luz * 0.6f));
    }

    @Override public boolean m_7933_(int tecla, int scan, int mod) { m_7379_(); return true; }
    @Override public boolean m_6375_(double x, double y, int boton) { m_7379_(); return true; }
    @Override public void m_7379_() { f_96541_.m_91152_(menu); }
}
