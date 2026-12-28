package com.sinergia.arboles;

import com.sinergia.Sinergia;
import dev.pandasystems.fallingtrees.tree.BlockMatcher;
import dev.pandasystems.fallingtrees.tree.TreeDefinition;
import dev.pandasystems.fallingtrees.tree.TreeRegistry;
import dev.pandasystems.fallingtrees.tree.analysis.TrunkShape;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.tags.BlockTags;

/** Compatibilidad de Falling Trees con Terralith y Tinkers. Solo se carga si el mod esta instalado. */
public final class Arboles {
    private Arboles() {}

    /**
     * Falling Trees toma por construccion todo tronco con *_wood o stripped_*, y Terralith los usa en sus arboles. Esta definicion los admite,
     * pero exige 8 hojas naturales (las que pone un jugador no cuentan) para no tirar casas. Se prueba despues de la normal.
     */
    public static void registrar() {
        BlockMatcher.Companion m = BlockMatcher.Companion;
        TreeRegistry.INSTANCE.register(new TreeDefinition(new ResourceLocation(Sinergia.ID, "arbol_de_bioma"), TrunkShape.BRANCHING_26,
                m.ofTags(BlockTags.LOGS), m.ofTags(BlockTags.LEAVES, BlockTags.WART_BLOCKS),
                TreeRegistry.INSTANCE.getSTANDARD_DECORATIONS().or(m.ofTags(BlockTags.create(new ResourceLocation("tconstruct", "slimy_vines")))), m.getNONE(), 8));
    }
}
