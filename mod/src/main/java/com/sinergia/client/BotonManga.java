package com.sinergia.client;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.network.chat.Component;

/** Boton inclinado de tinta: negro con borde blanco; al pasar el raton se vuelve rojo y se desplaza. */
class BotonManga extends Button {
    static final int TINTA = 0xFF0B0B0E, PAPEL = 0xFFF2EFE6, ROJO = 0xFFC3122F, GRIS = 0xFF3A3A42;
    private float avance;

    BotonManga(int x, int y, int ancho, int alto, Component texto, OnPress accion) { super(x, y, ancho, alto, texto, accion, DEFAULT_NARRATION); }

    @Override
    public void renderWidget(GuiGraphics g, int mx, int my, float dt) {
        boolean sobre = isHoveredOrFocused() && active;
        avance += ((sobre ? 1 : 0) - avance) * Math.min(1, dt * 0.45f);
        int dx = Math.round(avance * Math.min(8, getWidth() / 12f));
        inclinado(g, getX() + dx + 2, getY() + 2, getWidth(), getHeight(), 0x90000000);
        inclinado(g, getX() + dx, getY(), getWidth(), getHeight(), active ? PAPEL : GRIS);
        inclinado(g, getX() + dx + 1, getY() + 1, getWidth() - 2, getHeight() - 2, sobre ? ROJO : TINTA);
        Font f = Minecraft.getInstance().font;
        g.drawString(f, getMessage(), getX() + dx + (getWidth() - f.width(getMessage())) / 2, getY() + (getHeight() - 8) / 2, active ? 0xFFFFFF : 0x77777F, sobre);
    }

    /** Paralelogramo hecho por filas: cada 3 px de alto se desplaza 1 px. */
    static void inclinado(GuiGraphics g, int x, int y, int ancho, int alto, int color) {
        for (int f = 0; f < alto; f++) {
            int s = (alto - f) / 3;
            g.fill(x + s - alto / 6, y + f, x + s - alto / 6 + ancho, y + f + 1, color);
        }
    }
}
