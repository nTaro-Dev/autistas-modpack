package com.autistas.stats;

import com.autistas.stats.client.Cliente;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.tags.DamageTypeTags;
import net.minecraftforge.api.distmarker.Dist;
import net.minecraftforge.common.MinecraftForge;
import net.minecraftforge.event.entity.living.LivingHurtEvent;
import net.minecraftforge.event.entity.player.PlayerEvent;
import net.minecraftforge.fml.ModLoadingContext;
import net.minecraftforge.fml.common.Mod;
import net.minecraftforge.fml.config.ModConfig;
import net.minecraftforge.fml.loading.FMLEnvironment;
import yesman.epicfight.skill.SkillCategory;
import yesman.epicfight.skill.SkillSlot;

/** Stats de Epic Fight que se suben con experiencia, y tres ranuras propias para las pasivas de Dodge Parry Reward. Nombres SRG. */
@Mod(StatsMod.ID)
public class StatsMod {
    public static final String ID = "autistas_stats";

    public StatsMod() {
        // Epic Fight numera las ranuras por orden alfabetico de esta clave: con "z_" las suyas y las de otros mods no cambian de numero.
        SkillCategory.ENUM_MANAGER.registerEnumCls("z_" + ID, Categoria.class);
        SkillSlot.ENUM_MANAGER.registerEnumCls("z_" + ID, Ranura.class);
        ModLoadingContext.get().registerConfig(ModConfig.Type.SERVER, Ajustes.SPEC);
        Red.registrar();
        MinecraftForge.EVENT_BUS.addListener(Comandos::registrar);
        MinecraftForge.EVENT_BUS.addListener(StatsMod::entrar);
        MinecraftForge.EVENT_BUS.addListener(StatsMod::copiar);
        MinecraftForge.EVENT_BUS.addListener(StatsMod::renacer);
        MinecraftForge.EVENT_BUS.addListener(StatsMod::dimension);
        MinecraftForge.EVENT_BUS.addListener(StatsMod::herir);
        if (FMLEnvironment.dist == Dist.CLIENT) Cliente.iniciar();
    }

    private static void entrar(PlayerEvent.PlayerLoggedInEvent e) { poner(e.getEntity()); }

    private static void dimension(PlayerEvent.PlayerChangedDimensionEvent e) { poner(e.getEntity()); }

    /** Al morir o volver del End el juego crea un jugador nuevo sin los modificadores del anterior. */
    private static void copiar(PlayerEvent.Clone e) {
        if (!(e.getEntity() instanceof ServerPlayer p)) return;
        Niveles.aplicar(p);
        if (!e.isWasDeath()) p.m_21153_(e.getOriginal().m_21223_());   // el juego la copio antes, con el tope de 20
    }

    /** +200 % de defensa = un tercio del dano, igual que cuenta la suya el Shin. No frena el vacio ni /kill. */
    private static void herir(LivingHurtEvent e) {
        if (e.getEntity() instanceof ServerPlayer p && !e.getSource().m_269533_(DamageTypeTags.f_268738_)) e.setAmount((float) (e.getAmount() / (1 + Ajustes.bono(Niveles.nivel(p, Stat.DEFENSA)))));
    }

    private static void renacer(PlayerEvent.PlayerRespawnEvent e) {
        poner(e.getEntity());
        if (!e.isEndConquered() && e.getEntity() instanceof ServerPlayer p) p.m_21153_(p.m_21233_());   // renace con toda la vida, tambien la de mas
    }

    private static void poner(net.minecraft.world.entity.player.Player j) {
        if (j instanceof ServerPlayer p) { Niveles.aplicar(p); Red.enviar(p); }
    }
}
