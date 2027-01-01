package com.sinergia.client;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.network.chat.Component;

/** Placa oscura con esquinas recortadas y filo de laton. Al pasar el raton se enciende, se desplaza y aparece un rombo de aurora. Nombres SRG: se compila sin Gradle. */
class BotonManga extends Button {
    static final int NOCHE = 0xFF0D1420, PLACA = 0xD8111C2A, FILO = 0xFF3D5261, LATON = 0xFFDEAA4C, LATON_OSCURO = 0xFF8A6232, AURORA = 0xFF5CD6B8, HUESO = 0xFFF0E6CF, GRIS = 0xFF7D8A92;
    private float avance;

    BotonManga(int x, int y, int ancho, int alto, Component texto, OnPress accion) { super(x, y, ancho, alto, texto, accion, f_252438_); }

    @Override
    public void m_87963_(GuiGraphics g, int mx, int my, float dt) {
        boolean sobre = m_198029_() && f_93623_, grande = m_5711_() > 120;
        avance += ((sobre ? 1 : 0) - avance) * Math.min(1, dt * 0.5f);
        int a = m_5711_(), h = m_93694_(), x = m_252754_() + Math.round(avance * (grande ? 6 : 0)), y = m_252907_();
        g.m_280509_(x + 2, y + h, x + a, y + h + 2, 0x70000000);
        placa(g, x, y, a, h, f_93623_ ? mezcla(FILO, LATON, avance) : 0xFF2A3742, f_93623_ ? mezcla(PLACA, 0xF0205058, avance) : 0xB0101722);
        if (avance > 0.02f) g.m_280024_(x + 2, y + 2, x + a - 2, y + h / 2, conAlfa(AURORA, avance * 0.28f), 0x005CD6B8);   // brillo de arriba
        if (grande) {
            g.m_280509_(x + 2, y + 3, x + 4, y + h - 3, mezcla(LATON_OSCURO, LATON, avance));
            if (avance > 0.05f) rombo(g, x + a - 12, y + h / 2, Math.round(3 * avance), AURORA);
        }
        Font f = Minecraft.m_91087_().f_91062_;
        int c = !f_93623_ ? GRIS : mezcla(HUESO, 0xFFFFF6DC, avance), ty = y + (h - 8) / 2;
        g.m_280614_(f, m_6035_(), grande ? x + 13 : x + (a - f.m_92852_(m_6035_())) / 2, ty, c, true);
    }

    /** Rectangulo con las cuatro esquinas quitadas, filo de 1 px y una linea de luz arriba. */
    static void placa(GuiGraphics g, int x, int y, int a, int h, int filo, int dentro) {
        g.m_280509_(x + 2, y, x + a - 2, y + 1, filo); g.m_280509_(x + 2, y + h - 1, x + a - 2, y + h, filo);
        g.m_280509_(x, y + 2, x + 1, y + h - 2, filo); g.m_280509_(x + a - 1, y + 2, x + a, y + h - 2, filo);
        g.m_280509_(x + 1, y + 1, x + 2, y + 2, filo); g.m_280509_(x + a - 2, y + 1, x + a - 1, y + 2, filo);
        g.m_280509_(x + 1, y + h - 2, x + 2, y + h - 1, filo); g.m_280509_(x + a - 2, y + h - 2, x + a - 1, y + h - 1, filo);
        g.m_280509_(x + 2, y + 1, x + a - 2, y + 2, dentro); g.m_280509_(x + 1, y + 2, x + a - 1, y + h - 2, dentro); g.m_280509_(x + 2, y + h - 2, x + a - 2, y + h - 1, dentro);
    }

    static void rombo(GuiGraphics g, int x, int y, int r, int c) { for (int i = -r; i <= r; i++) { int w = r - Math.abs(i); g.m_280509_(x - w, y + i, x + w + 1, y + i + 1, c); } }

    static int conAlfa(int c, float a) { return (Math.round(Math.max(0, Math.min(1, a)) * 255) << 24) | (c & 0xFFFFFF); }

    static int mezcla(int a, int b, float k) {
        int r = 0;
        for (int s = 0; s < 32; s += 8) { int p = a >>> s & 255, q = b >>> s & 255; r |= (Math.round(p + (q - p) * k) & 255) << s; }
        return r;
    }
}
