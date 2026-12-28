package com.sinergia;

import com.sinergia.arboles.Arboles;
import com.sinergia.client.Cliente;
import forge.net.conczin.mca.MCA;
import net.minecraftforge.api.distmarker.Dist;
import net.minecraftforge.common.MinecraftForge;
import net.minecraftforge.event.server.ServerStoppedEvent;
import net.minecraftforge.fml.DistExecutor;
import net.minecraftforge.fml.ModList;
import net.minecraftforge.fml.common.Mod;
import net.minecraftforge.fml.event.lifecycle.FMLLoadCompleteEvent;
import net.minecraftforge.fml.javafmlmod.FMLJavaModLoadingContext;

@Mod(Sinergia.ID)
public class Sinergia {
    public static final String ID = "sinergia";

    public Sinergia() {
        MinecraftForge.EVENT_BUS.register(Social.class);
        FMLJavaModLoadingContext.get().getModEventBus().addListener((FMLLoadCompleteEvent e) -> {
            if (ModList.get().isLoaded("fallingtrees")) Arboles.registrar();
        });
        // MCA abre un hilo cuando alguien elige su destino y no lo cierra: el proceso del servidor quedaba vivo tras "stop".
        MinecraftForge.EVENT_BUS.addListener((ServerStoppedEvent e) -> {
            if (e.getServer().isDedicatedServer() && ModList.get().isLoaded("mca")) MCA.executorService.shutdown();
        });
        DistExecutor.unsafeRunWhenOn(Dist.CLIENT, () -> Cliente::iniciar);
    }
}
