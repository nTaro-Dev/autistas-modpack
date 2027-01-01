package com.autistas.stats.client;

import com.autistas.stats.StatsMod;
import com.yesman.epicskills.client.gui.screen.CategorySlotTexture;

/** Marco de las pasivas de esquive y bloqueo en el arbol de habilidades: el mismo que el de las pasivas. Sin el, el arbol cerraria el juego al dibujarlas. */
public final class Arbol {
    private Arbol() {}

    static void registrar() { CategorySlotTexture.ENUM_MANAGER.registerEnumCls("z_" + StatsMod.ID, Marco.class); }

    /** Mismo nombre que la categoria: el arbol lo busca por el. Publico: Epic Fight lo lee por reflexion. */
    public enum Marco implements CategorySlotTexture {
        DODGE_PARRY_REWARD;

        private final int id = CategorySlotTexture.ENUM_MANAGER.assign(this);

        @Override public int universalOrdinal() { return id; }
        @Override public int offsetX() { return 3; }
        @Override public int offsetY() { return 3; }
        @Override public int texWidth() { return 38; }
        @Override public int texHeight() { return 38; }
    }
}
