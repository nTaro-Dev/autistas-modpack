package com.autistas.arreglos.vistamixin;

import org.spongepowered.asm.mixin.Mixin;

/** Solo marca la clase: VistaPlugin.postApply hace que el puente Epic Fight x First Person Model quite los brazos de Epic Fight unicamente si se ve el cuerpo. */
@Mixin(targets = "yesman.epicfight.client.renderer.FirstPersonRenderer", remap = false, priority = 1500)
public abstract class BrazosMixin { }
