package com.autistas.arreglos.mixin;

import com.tacz.guns.client.event.RefreshClonePlayerDataEvent;
import net.minecraft.client.player.LocalPlayer;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Redirect;

/**
 * Al cambiar de dimension o reaparecer, TaCZ inutiliza los datos del jugador viejo antes de que los copien los demas mods.
 * Por eso Epic Fight y su arbol de habilidades empezaban vacios. El jugador viejo se descarta igual: no hace falta invalidarlo.
 */
@Mixin(value = RefreshClonePlayerDataEvent.class, remap = false)
public abstract class TaczCloneMixin {
    @Redirect(method = "onClientPlayerClone", at = @At(value = "INVOKE", target = "Lnet/minecraft/client/player/LocalPlayer;invalidateCaps()V"), require = 0)
    private static void autistas$noInvalidar(LocalPlayer viejo) { }
}
