package com.sinergia.prueba;

import com.mojang.authlib.GameProfile;
import com.sinergia.RegaloMenu;
import com.sinergia.Sinergia;
import com.sinergia.TruequeMenu;
import java.util.UUID;
import net.minecraft.gametest.framework.GameTest;
import net.minecraft.gametest.framework.GameTestHelper;
import net.minecraft.world.SimpleContainer;
import net.minecraft.world.inventory.ClickType;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.minecraftforge.common.util.FakePlayer;
import net.minecraftforge.gametest.GameTestHolder;
import net.minecraftforge.gametest.PrefixGameTestTemplate;

/** Los objetos no se duplican ni se pierden. No va en el jar final. Ejecutar: sh gradle.sh runGameTestServer */
@GameTestHolder(Sinergia.ID)
@PrefixGameTestTemplate(false)
public class Pruebas {
    private static final String NS = "minecraft", T = "igloo/top";

    private static FakePlayer jugador(GameTestHelper h, String n) { return new FakePlayer(h.getLevel(), new GameProfile(UUID.randomUUID(), n)); }
    private static int cuenta(FakePlayer p, Item i) { return p.getInventory().countItem(i); }
    private static void igual(GameTestHelper h, int esperado, int real, String que) { if (esperado != real) h.fail(que + ": esperaba " + esperado + ", hay " + real); }

    @GameTest(templateNamespace = NS, template = T)
    public static void regalo(GameTestHelper h) {
        FakePlayer a = jugador(h, "a"), b = jugador(h, "b");
        a.getInventory().setItem(9, new ItemStack(Items.DIAMOND, 10));
        RegaloMenu m = new RegaloMenu(1, a.getInventory(), b, new SimpleContainer(9));
        a.containerMenu = m;
        m.clicked(9, 1, ClickType.PICKUP, a);
        igual(h, 9, cuenta(a, Items.DIAMOND), "tras regalar 1"); igual(h, 1, cuenta(b, Items.DIAMOND), "recibe 1");
        for (ClickType t : new ClickType[] {ClickType.THROW, ClickType.SWAP, ClickType.QUICK_MOVE, ClickType.CLONE, ClickType.PICKUP_ALL, ClickType.QUICK_CRAFT}) m.clicked(9, 0, t, a);
        igual(h, 9, cuenta(a, Items.DIAMOND), "otros clics no mueven nada");
        m.clicked(9, 0, ClickType.PICKUP, a);
        igual(h, 0, cuenta(a, Items.DIAMOND), "tras regalar todo"); igual(h, 10, cuenta(b, Items.DIAMOND), "recibe todo");
        a.getInventory().setItem(9, new ItemStack(Items.EMERALD, 5));
        for (int i = 0; i < 36; i++) b.getInventory().setItem(i, new ItemStack(Items.STONE, 64));
        m.clicked(9, 0, ClickType.PICKUP, a);
        igual(h, 5, cuenta(a, Items.EMERALD), "destino lleno: conserva"); igual(h, 0, cuenta(b, Items.EMERALD), "destino lleno: no recibe");
        b.getInventory().setItem(0, new ItemStack(Items.EMERALD, 62));
        m.clicked(9, 0, ClickType.PICKUP, a);
        igual(h, 3, cuenta(a, Items.EMERALD), "cabe solo parte: conserva el resto"); igual(h, 64, cuenta(b, Items.EMERALD), "cabe solo parte: recibe 2");
        h.succeed();
    }

    @GameTest(templateNamespace = NS, template = T, timeoutTicks = 200)
    public static void trueque(GameTestHelper h) {
        FakePlayer a = jugador(h, "a"), b = jugador(h, "b");
        a.getInventory().setItem(9, new ItemStack(Items.DIAMOND, 5)); b.getInventory().setItem(9, new ItemStack(Items.EMERALD, 3));
        TruequeMenu.Trato t = new TruequeMenu.Trato(a, b);
        TruequeMenu ma = new TruequeMenu(1, a.getInventory(), t, 0), mb = new TruequeMenu(1, b.getInventory(), t, 1);
        a.containerMenu = ma; b.containerMenu = mb;
        ma.clicked(45, 0, ClickType.QUICK_MOVE, a);
        igual(h, 0, cuenta(a, Items.DIAMOND), "a ofrece");
        ma.clicked(5, 0, ClickType.PICKUP, a);
        mb.clicked(5, 0, ClickType.PICKUP, b); mb.clicked(5, 0, ClickType.QUICK_MOVE, b); mb.clicked(5, 0, ClickType.THROW, b); mb.clicked(5, 1, ClickType.SWAP, b);
        igual(h, 0, cuenta(b, Items.DIAMOND), "b no puede tomar la oferta de a");
        ma.confirmar(); mb.confirmar();
        igual(h, 0, cuenta(b, Items.DIAMOND), "sin espera no se confirma");
        h.runAfterDelay(30, () -> {
            ma.confirmar();
            mb.clicked(45, 0, ClickType.QUICK_MOVE, b);   // b cambia su oferta: a deja de estar confirmado
            mb.confirmar();
            igual(h, 0, cuenta(b, Items.DIAMOND), "cambiar la oferta anula la confirmacion");
            h.runAfterDelay(30, () -> {
                ma.confirmar(); mb.confirmar();
                igual(h, 3, cuenta(a, Items.EMERALD), "a recibe"); igual(h, 0, cuenta(a, Items.DIAMOND), "a entrega");
                igual(h, 5, cuenta(b, Items.DIAMOND), "b recibe"); igual(h, 0, cuenta(b, Items.EMERALD), "b entrega");
                ma.cancelar();
                igual(h, 3, cuenta(a, Items.EMERALD), "cancelar despues no duplica");
                h.succeed();
            });
        });
    }

    @GameTest(templateNamespace = NS, template = T)
    public static void cancelarDevuelve(GameTestHelper h) {
        FakePlayer a = jugador(h, "a"), b = jugador(h, "b");
        a.getInventory().setItem(9, new ItemStack(Items.DIAMOND, 5)); b.getInventory().setItem(9, new ItemStack(Items.EMERALD, 3));
        TruequeMenu.Trato t = new TruequeMenu.Trato(a, b);
        TruequeMenu ma = new TruequeMenu(1, a.getInventory(), t, 0), mb = new TruequeMenu(1, b.getInventory(), t, 1);
        a.containerMenu = ma; b.containerMenu = mb;
        ma.clicked(45, 0, ClickType.QUICK_MOVE, a); mb.clicked(45, 0, ClickType.QUICK_MOVE, b);
        ma.removed(a); mb.removed(b); ma.cancelar();
        igual(h, 5, cuenta(a, Items.DIAMOND), "a recupera"); igual(h, 3, cuenta(b, Items.EMERALD), "b recupera");
        h.succeed();
    }
}
