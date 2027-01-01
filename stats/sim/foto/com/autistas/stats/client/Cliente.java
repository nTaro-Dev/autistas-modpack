package com.autistas.stats.client;
import com.autistas.stats.Stat;
final class Cliente { static net.minecraft.client.KeyMapping TECLA; static int[] n = {12, 37, 5, 100, 0, 64}; static int xp = 120; static int nivel(Stat s) { return n[s.ordinal()]; } static int xp() { return xp; } }
