package com.sinergia;

import com.sinergia.client.Cliente;
import net.minecraftforge.api.distmarker.Dist;
import net.minecraftforge.common.MinecraftForge;
import net.minecraftforge.fml.DistExecutor;
import net.minecraftforge.fml.common.Mod;

@Mod(Sinergia.ID)
public class Sinergia {
    public static final String ID = "sinergia";

    public Sinergia() {
        MinecraftForge.EVENT_BUS.register(Social.class);
        DistExecutor.unsafeRunWhenOn(Dist.CLIENT, () -> Cliente::iniciar);
    }
}
