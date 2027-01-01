package com.autistas.stats;

import com.mojang.brigadier.arguments.IntegerArgumentType;
import com.mojang.brigadier.arguments.StringArgumentType;
import com.mojang.brigadier.builder.RequiredArgumentBuilder;
import com.mojang.brigadier.context.CommandContext;
import com.mojang.brigadier.exceptions.CommandSyntaxException;
import java.util.Arrays;
import net.minecraft.commands.CommandSourceStack;
import net.minecraft.commands.Commands;
import net.minecraft.commands.SharedSuggestionProvider;
import net.minecraft.commands.arguments.EntityArgument;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.MutableComponent;
import net.minecraft.server.level.ServerPlayer;
import net.minecraftforge.event.RegisterCommandsEvent;

/** /stats, /stats subir STAT [VECES] y, para operadores, /stats fijar JUGADOR STAT NIVEL. */
final class Comandos {
    private Comandos() {}

    static void registrar(RegisterCommandsEvent e) {
        e.getDispatcher().register(Commands.m_82127_("stats").executes(c -> ver(c, c.getSource().m_81375_()))
            .then(Commands.m_82127_("subir").then(stat().executes(c -> subir(c, 1))
                .then(Commands.m_82129_("veces", IntegerArgumentType.integer(1, 100)).executes(c -> subir(c, IntegerArgumentType.getInteger(c, "veces"))))))
            .then(Commands.m_82127_("ver").requires(s -> s.m_6761_(2)).then(Commands.m_82129_("jugador", EntityArgument.m_91466_()).executes(c -> ver(c, EntityArgument.m_91474_(c, "jugador")))))
            .then(Commands.m_82127_("fijar").requires(s -> s.m_6761_(2)).then(Commands.m_82129_("jugador", EntityArgument.m_91466_())
                .then(stat().then(Commands.m_82129_("nivel", IntegerArgumentType.integer(0, 1000)).executes(Comandos::fijar))))));
    }

    private static RequiredArgumentBuilder<CommandSourceStack, String> stat() {
        return Commands.m_82129_("stat", StringArgumentType.word()).suggests((c, b) -> SharedSuggestionProvider.m_82981_(Arrays.stream(Stat.TODOS).map(s -> s.id), b));
    }

    /** null si el stat no existe (ya avisado). */
    private static Stat leer(CommandContext<CommandSourceStack> c) {
        Stat s = Stat.de(StringArgumentType.getString(c, "stat"));
        if (s == null) c.getSource().m_81352_(Component.m_237110_("stats.autistas.no_existe", String.join(", ", Arrays.stream(Stat.TODOS).map(x -> x.id).toList())));
        return s;
    }

    private static MutableComponent linea(ServerPlayer p, Stat s) {
        int n = Niveles.nivel(p, s);
        return Component.m_237110_("stats.autistas.linea", Component.m_237115_("stats.autistas." + s.id), n, Ajustes.nivelMax(), Math.round(Ajustes.bono(n) * 100));
    }

    private static int ver(CommandContext<CommandSourceStack> c, ServerPlayer p) {
        for (Stat s : Stat.TODOS) c.getSource().m_288197_(() -> linea(p, s), false);
        return 1;
    }

    private static int subir(CommandContext<CommandSourceStack> c, int veces) throws CommandSyntaxException {
        ServerPlayer p = c.getSource().m_81375_();
        Stat s = leer(c);
        if (s == null) return 0;
        int n = Niveles.nivel(p, s), sube = Niveles.subir(p, s, veces);
        if (sube > 0) c.getSource().m_288197_(() -> linea(p, s), false);
        else if (n >= Ajustes.nivelMax()) c.getSource().m_81352_(Component.m_237115_("stats.autistas.tope"));
        else c.getSource().m_81352_(Component.m_237110_("stats.autistas.falta", Ajustes.coste(n), Niveles.xp(p)));
        return sube;
    }

    private static int fijar(CommandContext<CommandSourceStack> c) throws CommandSyntaxException {
        ServerPlayer p = EntityArgument.m_91474_(c, "jugador");
        Stat s = leer(c);
        if (s == null) return 0;
        Niveles.fijar(p, s, IntegerArgumentType.getInteger(c, "nivel"));
        c.getSource().m_288197_(() -> Component.m_237113_(p.m_36316_().getName() + ": ").m_7220_(linea(p, s)), true);
        return 1;
    }
}
