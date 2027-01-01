package com.autistas.arreglos;

import com.stereowalker.tiered.Reforged;
import com.stereowalker.tiered.network.protocol.game.ClientboundTierSyncerPacket;
import com.mojang.brigadier.arguments.StringArgumentType;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.Commands;
import net.minecraft.nbt.StringTag;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.AnvilMenu;
import net.minecraftforge.common.MinecraftForge;
import net.minecraftforge.event.OnDatapackSyncEvent;
import net.minecraftforge.event.RegisterCommandsEvent;
import net.minecraftforge.event.entity.player.PlayerContainerEvent;
import net.minecraftforge.event.entity.player.PlayerEvent;
import net.minecraftforge.api.distmarker.Dist;
import net.minecraftforge.fml.ModList;
import net.minecraftforge.fml.common.Mod;
import net.minecraftforge.fml.loading.FMLEnvironment;
import yesman.epicfight.network.EpicFightNetworkManager;
import yesman.epicfight.network.server.SPInitSkills;
import yesman.epicfight.world.capabilities.EpicFightCapabilities;
import yesman.epicfight.world.capabilities.entitypatch.player.ServerPlayerPatch;

/** Arreglos entre mods del pack. Lo de aqui corre en el servidor; lo del cliente esta en Vista y en los mixins. */
@Mod("autistas_arreglos")
public class Arreglos {
    public Arreglos() {
        MinecraftForge.EVENT_BUS.addListener(this::recargar);
        MinecraftForge.EVENT_BUS.addListener(this::abrirYunque);
        MinecraftForge.EVENT_BUS.addListener(this::reaparecer);
        MinecraftForge.EVENT_BUS.addListener(this::cambiarDimension);
        MinecraftForge.EVENT_BUS.addListener(this::comandos);
        if (FMLEnvironment.dist == Dist.CLIENT && ModList.get().isLoaded("firstperson")) Vista.registrar();
    }

    /** Reforged solo manda sus cualidades al entrar. Si el cliente las pierde, sus objetos quedan sin nombre y el yunque cerraba el juego. */
    public static void cualidades(Player p) {
        if (p instanceof ServerPlayer s && s.f_8906_ != null) new ClientboundTierSyncerPacket(Reforged.TIER_DATA.getTiers()).send(s);
    }

    private void recargar(OnDatapackSyncEvent e) { if (e.getPlayer() == null) e.getPlayers().forEach(Arreglos::cualidades); }

    private void abrirYunque(PlayerContainerEvent.Open e) { if (e.getContainer() instanceof AnvilMenu) cualidades(e.getEntity()); }

    private void reaparecer(PlayerEvent.PlayerRespawnEvent e) { cualidades(e.getEntity()); }

    /** Epic Fight solo manda las habilidades la primera vez que entras: al cambiar de dimension el cliente estrena jugador y se quedaba sin ellas. */
    private void cambiarDimension(PlayerEvent.PlayerChangedDimensionEvent e) {
        cualidades(e.getEntity());
        if (e.getEntity() instanceof ServerPlayer s) EpicFightCapabilities.getUnparameterizedEntityPatch(s, ServerPlayerPatch.class)
            .ifPresent(p -> EpicFightNetworkManager.sendToPlayer(new SPInitSkills(p.getSkillCapability()), s));
    }

    /** {@code anuncio Texto}: lo deja en el almacen que lee el datapack autistas-anuncios, que lo muestra en grande. Consola y operadores. */
    private void comandos(RegisterCommandsEvent e) {
        e.getDispatcher().register(Commands.m_82127_("anuncio").requires(c -> c.m_6761_(2)).then(Commands.m_82129_("texto", StringArgumentType.greedyString()).executes(c -> {
            CommandSourceStack f = c.getSource();
            return f.m_81377_().m_129892_().m_230957_(f.m_81324_(), "data modify storage autistas:anuncio texto set value " + StringTag.m_129303_(StringArgumentType.getString(c, "texto")));
        })));
    }
}
