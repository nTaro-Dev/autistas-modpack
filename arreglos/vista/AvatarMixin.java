package com.autistas.arreglos.vistamixin;

import com.autistas.arreglos.Vista;
import org.figuramc.figura.model.FiguraModelPart;
import org.figuramc.figura.model.ParentType;
import org.figuramc.figura.model.rendering.AvatarRenderer;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/** First-person Model esconde la cabeza de Minecraft, pero no la del avatar de Figura, que tapaba la camara. Vale con y sin modo combate. */
@Mixin(targets = "org.figuramc.figura.model.rendering.ImmediateAvatarRenderer", remap = false)
public abstract class AvatarMixin {
    @Inject(method = "renderPart", at = @At("HEAD"), cancellable = true, require = 0)
    private void autistas$sinCabeza(FiguraModelPart pieza, int[] complejidad, boolean previo, CallbackInfoReturnable<Boolean> cir) {
        ParentType t = pieza.parentType;
        if (t != ParentType.Head && t != ParentType.LeftArm && t != ParentType.RightArm) return;
        Object quien = ((AvatarRenderer) (Object) this).entity;
        if (t == ParentType.Head ? Vista.cuerpo(quien) : Vista.sinBrazos(quien)) cir.setReturnValue(true);
    }
}
