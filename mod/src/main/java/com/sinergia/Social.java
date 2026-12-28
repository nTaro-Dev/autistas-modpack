package com.sinergia;

import com.mojang.brigadier.Command;
import com.mojang.brigadier.CommandDispatcher;
import com.mojang.brigadier.builder.LiteralArgumentBuilder;
import com.mojang.brigadier.exceptions.CommandSyntaxException;
import java.util.ArrayDeque;
import java.util.Deque;
import java.util.HashMap;
import java.util.Map;
import java.util.UUID;
import java.util.function.BiConsumer;
import net.minecraft.ChatFormatting;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.Commands;
import net.minecraft.commands.arguments.EntityArgument;
import net.minecraft.network.chat.ClickEvent;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.HoverEvent;
import net.minecraft.network.chat.MutableComponent;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.sounds.SoundEvents;
import net.minecraftforge.event.RegisterCommandsEvent;
import net.minecraftforge.event.entity.living.LivingDeathEvent;
import net.minecraftforge.event.entity.player.PlayerEvent;
import net.minecraftforge.eventbus.api.EventPriority;
import net.minecraftforge.eventbus.api.SubscribeEvent;

/** Comandos sociales. Todo ocurre en el servidor con menus vanilla, sin paquetes propios. */
public final class Social {
    private static final int CADUCA = 60 * 20, ESPERA_TPA = 30 * 20, COMBATE = 10 * 20;

    enum Tipo { TPA, TPA_AQUI, TRUEQUE }

    record Peticion(UUID de, Tipo tipo, int caduca) {}

    /** Peticiones recibidas por cada jugador; la mas reciente va primero. */
    private static final Map<UUID, Deque<Peticion>> PETICIONES = new HashMap<>();
    private static final Map<UUID, Integer> ULTIMO_TPA = new HashMap<>();

    private Social() {}

    @SubscribeEvent
    public static void comandos(RegisterCommandsEvent e) {
        CommandDispatcher<CommandSourceStack> d = e.getDispatcher();
        conJugador(d, (yo, otro) -> pedir(yo, otro, Tipo.TPA), "tpa");
        conJugador(d, (yo, otro) -> pedir(yo, otro, Tipo.TPA_AQUI), "tpahere", "tpaaqui");
        conJugador(d, (yo, otro) -> pedir(yo, otro, Tipo.TRUEQUE), "trueque", "trade");
        conJugador(d, RegaloMenu::abrir, "regalar", "gift");
        for (String n : new String[] {"tpaceptar", "tpaccept"}) d.register(respuesta(n, true));
        for (String n : new String[] {"tpdenegar", "tpdeny"}) d.register(respuesta(n, false));
    }

    private static void conJugador(CommandDispatcher<CommandSourceStack> d, BiConsumer<ServerPlayer, ServerPlayer> accion, String... nombres) {
        for (String n : nombres) d.register(Commands.literal(n)
                .executes(c -> { SelectorMenu.abrir(c.getSource().getPlayerOrException(), accion); return Command.SINGLE_SUCCESS; })
                .then(Commands.argument("jugador", EntityArgument.player()).executes(c -> {
                    ServerPlayer yo = c.getSource().getPlayerOrException(), otro = EntityArgument.getPlayer(c, "jugador");
                    if (yo == otro) return aviso(yo, "No puedes elegirte a ti.");
                    accion.accept(yo, otro);
                    return Command.SINGLE_SUCCESS;
                })));
    }

    private static LiteralArgumentBuilder<CommandSourceStack> respuesta(String nombre, boolean aceptar) {
        return Commands.literal(nombre)
                .executes(c -> responder(c.getSource().getPlayerOrException(), null, aceptar))
                .then(Commands.argument("jugador", EntityArgument.player())
                        .executes(c -> responder(c.getSource().getPlayerOrException(), EntityArgument.getPlayer(c, "jugador"), aceptar)));
    }

    static int aviso(ServerPlayer p, String texto) {
        p.displayClientMessage(Component.literal(texto).withStyle(ChatFormatting.RED), false);
        return 0;
    }

    static void info(ServerPlayer p, String texto) {
        p.displayClientMessage(Component.literal("» ").withStyle(ChatFormatting.DARK_RED).append(Component.literal(texto).withStyle(ChatFormatting.WHITE)), false);
    }

    static void pedir(ServerPlayer yo, ServerPlayer otro, Tipo tipo) {
        int ahora = yo.server.getTickCount();
        if (tipo != Tipo.TRUEQUE) {
            int falta = ULTIMO_TPA.getOrDefault(yo.getUUID(), -ESPERA_TPA) + ESPERA_TPA - ahora;
            if (falta > 0) { aviso(yo, "Espera " + (falta / 20 + 1) + " s para pedir otro TPA."); return; }
            ULTIMO_TPA.put(yo.getUUID(), ahora);
        }
        Deque<Peticion> cola = PETICIONES.computeIfAbsent(otro.getUUID(), k -> new ArrayDeque<>());
        cola.removeIf(p -> p.caduca < ahora || p.de.equals(yo.getUUID()));
        cola.addFirst(new Peticion(yo.getUUID(), tipo, ahora + CADUCA));
        String nombre = yo.getGameProfile().getName();
        String que = switch (tipo) {
            case TPA -> " quiere teletransportarse hacia ti ";
            case TPA_AQUI -> " quiere que vayas a su posición ";
            case TRUEQUE -> " quiere hacer un trueque contigo ";
        };
        MutableComponent m = Component.literal("» ").withStyle(ChatFormatting.DARK_RED).append(Component.literal(nombre).withStyle(ChatFormatting.WHITE, ChatFormatting.BOLD))
                .append(Component.literal(que).withStyle(ChatFormatting.GRAY)).append(boton("[Aceptar]", "/tpaceptar " + nombre, ChatFormatting.GREEN)).append(" ")
                .append(boton("[Rechazar]", "/tpdenegar " + nombre, ChatFormatting.RED));
        otro.displayClientMessage(m, false);
        otro.playNotifySound(SoundEvents.NOTE_BLOCK_BELL.value(), otro.getSoundSource(), 0.7f, 1.4f);
        info(yo, "Petición enviada a " + otro.getGameProfile().getName() + ". Caduca en 60 s.");
    }

    private static Component boton(String texto, String comando, ChatFormatting color) {
        return Component.literal(texto).withStyle(s -> s.withColor(color).withBold(true).withClickEvent(new ClickEvent(ClickEvent.Action.RUN_COMMAND, comando))
                .withHoverEvent(new HoverEvent(HoverEvent.Action.SHOW_TEXT, Component.literal(comando))));
    }

    static int responder(ServerPlayer yo, ServerPlayer de, boolean aceptar) {
        int ahora = yo.server.getTickCount();
        Deque<Peticion> cola = PETICIONES.getOrDefault(yo.getUUID(), new ArrayDeque<>());
        cola.removeIf(p -> p.caduca < ahora);
        Peticion pet = cola.stream().filter(p -> de == null || p.de.equals(de.getUUID())).findFirst().orElse(null);
        if (pet == null) return aviso(yo, "No tienes peticiones pendientes.");
        cola.remove(pet);
        ServerPlayer otro = yo.server.getPlayerList().getPlayer(pet.de);
        if (otro == null || aceptar && !otro.isAlive()) return aviso(yo, "Ese jugador no está disponible ahora.");
        if (!aceptar) {
            info(yo, "Petición rechazada.");
            return aviso(otro, yo.getGameProfile().getName() + " rechazó tu petición.");
        }
        if (pet.tipo == Tipo.TRUEQUE) {
            TruequeMenu.abrir(otro, yo);
        } else {
            ServerPlayer viaja = pet.tipo == Tipo.TPA ? otro : yo, destino = viaja == otro ? yo : otro;
            if (enCombate(viaja)) {
                aviso(viaja, "No puedes teletransportarte en combate.");
                return viaja == yo ? 0 : aviso(yo, viaja.getGameProfile().getName() + " está en combate.");
            }
            viaja.stopRiding();
            viaja.teleportTo(destino.serverLevel(), destino.getX(), destino.getY(), destino.getZ(), destino.getYRot(), destino.getXRot());
            viaja.fallDistance = 0;
            destino.serverLevel().playSound(null, destino.blockPosition(), SoundEvents.ENDERMAN_TELEPORT, destino.getSoundSource(), 0.6f, 1.2f);
        }
        return Command.SINGLE_SUCCESS;
    }

    private static boolean enCombate(ServerPlayer p) {
        return p.getLastHurtByMob() != null && p.tickCount - p.getLastHurtByMobTimestamp() < COMBATE;
    }

    /** Antes de guardar o soltar el inventario, los objetos ofrecidos vuelven a su dueño. */
    @SubscribeEvent(priority = EventPriority.HIGHEST)
    public static void salir(PlayerEvent.PlayerLoggedOutEvent e) {
        if (e.getEntity().containerMenu instanceof TruequeMenu m) m.cancelar();
        PETICIONES.remove(e.getEntity().getUUID());
        ULTIMO_TPA.remove(e.getEntity().getUUID());
    }

    @SubscribeEvent(priority = EventPriority.HIGHEST)
    public static void morir(LivingDeathEvent e) {
        if (e.getEntity() instanceof ServerPlayer p && p.containerMenu instanceof TruequeMenu m) m.cancelar();
    }
}
