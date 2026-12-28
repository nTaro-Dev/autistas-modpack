package com.sinergia.mixin;

import dev.pandasystems.fallingtrees.tree.analysis.AnalysisParams;
import dev.pandasystems.fallingtrees.tree.analysis.Structures;
import dev.pandasystems.fallingtrees.tree.analysis.TreeWorld;
import java.util.Collection;
import java.util.Set;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Redirect;

/** Este paquete es solo para mixins: Forge no arranca si otra clase vive en el. Un plano de 3x3 troncos cuenta como pared, y eso descarta baobabs y arboles gigantes. Con 40 hojas naturales o mas es un arbol. */
@Mixin(value = Structures.class, remap = false)
abstract class TroncoGruesoMixin {
    @Shadow
    private boolean hasFlatLogSlab(Set<Long> troncos) { throw new AssertionError(); }

    @Redirect(method = "analyze", at = @At(value = "INVOKE", target = "Ldev/pandasystems/fallingtrees/tree/analysis/Structures;hasFlatLogSlab(Ljava/util/Set;)Z"))
    private boolean sinergia$pared(Structures yo, Set<Long> troncos, TreeWorld mundo, Set<Long> t, Collection<Long> hojas, AnalysisParams p) {
        return hojas.size() < 40 && hasFlatLogSlab(troncos);
    }
}
