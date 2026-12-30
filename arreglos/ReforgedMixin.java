package com.autistas.arreglos.mixin;

import com.mojang.logging.LogUtils;
import com.stereowalker.tiered.Reforged;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.item.ItemStack;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/**
 * Reforged da por hecho que la cualidad de un objeto siempre existe. Si no la encuentra, el yunque usa un nulo y se cierra el juego.
 * Un objeto con una cualidad desconocida cuenta aqui como objeto sin cualidad: el cliente no se cierra y el servidor le asigna otra.
 */
@Mixin(value = Reforged.class, remap = false)
public abstract class ReforgedMixin {
    @Unique private static boolean autistas$avisado;

    @Inject(method = "hasModifier", at = @At("RETURN"), cancellable = true)
    private static void autistas$cualidadQueExista(ItemStack objeto, CallbackInfoReturnable<Boolean> cir) {
        if (!cir.getReturnValueZ()) return;
        ResourceLocation id = ResourceLocation.m_135820_(objeto.m_41698_("Reforged").m_128461_("Tier"));
        var todas = Reforged.TIER_DATA.getTiers();
        if (id != null && todas.get(id) != null) return;
        if (!autistas$avisado) {
            autistas$avisado = true;
            LogUtils.getLogger().warn("[Autistas] Reforged no conoce la cualidad '{}' de {} (hay {} cargadas): se ignora", id, objeto.m_41720_(), todas.size());
        }
        cir.setReturnValue(false);
    }
}
