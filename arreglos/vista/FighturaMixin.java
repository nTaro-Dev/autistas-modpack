package com.autistas.arreglos.vistamixin;

import com.autistas.arreglos.Vista;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import yesman.epicfight.api.client.forgeevent.RenderEpicFightPlayerEvent;

/**
 * Fightura apaga el modelo de Epic Fight en primera persona porque ahi solo se ven los brazos.
 * Con First-person Model si se ve el cuerpo: sin esto, el avatar salia sin las animaciones de combate.
 */
@Mixin(targets = "com.fightura.fightura.client.FighturaForgeEvents", remap = false)
public abstract class FighturaMixin {
    @Inject(method = "onRenderEpicFightPlayer", at = @At("HEAD"), cancellable = true, require = 0)
    private static void autistas$cuerpoConAnimaciones(RenderEpicFightPlayerEvent e, CallbackInfo ci) {
        if (Vista.cuerpo(e.getPlayerPatch().getOriginal())) ci.cancel();
    }
}
