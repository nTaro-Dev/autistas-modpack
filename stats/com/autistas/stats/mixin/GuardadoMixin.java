package com.autistas.stats.mixin;

import com.autistas.stats.Ranura;
import net.minecraft.nbt.CompoundTag;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import yesman.epicfight.world.capabilities.skill.CapabilitySkill;

@Mixin(value = CapabilitySkill.class, remap = false)
abstract class GuardadoMixin {
    @Inject(method = "deserialize", at = @At("HEAD"))
    private void autistas$mudar(CompoundTag t, CallbackInfo ci) { Ranura.mudar(t); }
}
