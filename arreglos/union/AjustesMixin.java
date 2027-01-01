package com.autistas.arreglos.unionmixin;

import org.spongepowered.asm.mixin.Mixin;

/** Vacio a proposito: el cambio lo hace UnionPlugin. */
@Mixin(value = com.stereowalker.unionlib.config.ConfigBuilder.class, remap = false)
public abstract class AjustesMixin { }
