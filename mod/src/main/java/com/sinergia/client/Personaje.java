package com.sinergia.client;

import com.mojang.authlib.Agent;
import com.mojang.authlib.GameProfile;
import com.mojang.authlib.ProfileLookupCallback;
import com.mojang.authlib.minecraft.MinecraftProfileTexture;
import com.mojang.authlib.yggdrasil.YggdrasilAuthenticationService;
import com.mojang.blaze3d.systems.RenderSystem;
import com.mojang.blaze3d.vertex.DefaultVertexFormat;
import com.mojang.blaze3d.vertex.PoseStack;
import com.mojang.blaze3d.vertex.VertexFormat;
import com.mojang.math.Axis;
import java.util.Random;
import java.util.function.Function;
import net.minecraft.Util;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.model.PlayerModel;
import net.minecraft.client.model.geom.ModelLayers;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.player.AbstractClientPlayer;
import net.minecraft.client.renderer.LightTexture;
import net.minecraft.client.renderer.MultiBufferSource;
import net.minecraft.client.renderer.RenderType;
import net.minecraft.client.renderer.ShaderInstance;
import net.minecraft.client.renderer.texture.OverlayTexture;
import net.minecraft.client.renderer.texture.TextureAtlas;
import net.minecraft.client.resources.DefaultPlayerSkin;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.world.entity.HumanoidArm;
import net.minecraft.world.item.ItemDisplayContext;
import net.minecraft.world.item.ItemStack;

/** El jugador con su propia skin, posado y dibujado con tinta y trama (shader sinergia:manga) para la intro y el menu. */
final class Personaje {
    /**
     * Angulos en grados (x, y, z) de cada parte. {@code giro} y {@code ladeo} mueven el cuerpo entero y {@code sube} lo levanta, en bloques.
     * {@code arma} orienta el objeto en la mano: con y = 80 se ve la hoja y no el canto; x la inclina hacia atras.
     * {@code centro} es su sitio a lo ancho de la viñeta (0 a 1), para que el arma no quede fuera del recorte.
     */
    record Pose(float centro, float giro, float ladeo, float sube, int[] cabeza, int[] brazoD, int[] brazoI, int[] piernaD, int[] piernaI, int[] arma) {}

    /** Lo que se dibuja: una pose y lo que lleva en la mano. */
    record Escena(Pose pose, ItemStack arma) {}

    private static int[] a(int x, int y, int z) { return new int[] {x, y, z}; }

    enum Tema {
        ESPADA(new Pose[] {
                new Pose(0.4f, 24, 0, 0, a(4, -18, 0), a(-58, 26, 6), a(14, 0, -20), a(16, 6, 4), a(-20, -6, -5), a(48, 80, 0)),   // al hombro
                new Pose(0.54f, 16, -4, 0, a(-6, -10, 0), a(-160, 0, -22), a(22, 0, -30), a(-14, 0, 6), a(16, 0, -6), a(-50, 80, 60)),   // en alto
                new Pose(0.5f, 0, 0, 0, a(6, 0, 0), a(-60, -20, 0), a(-60, 20, 0), a(-14, 0, 6), a(16, 0, -6), a(10, 80, 80)),   // guardia a dos manos
                new Pose(0.38f, 10, 0, 0, a(2, -12, 0), a(-80, 30, 0), a(20, 0, -26), a(-14, 0, 6), a(16, 0, -6), a(20, 80, 0)),   // saludo
                new Pose(0.55f, 10, 0, 0, a(6, -8, 0), a(-30, -30, 0), a(20, 0, -30), a(-26, 0, 4), a(26, 0, -4), a(60, 80, 90)),   // hoja baja
        }, "netherite_sword", "epicfight:netherite_greatsword", "epicfight:uchigatana", "epicfight:netherite_tachi", "epicfight:netherite_longsword", "irons_spellbooks:claymore"),
        MAGIA(new Pose[] {
                new Pose(0.42f, -14, 0, 0, a(-4, 10, 0), a(-72, 40, 8), a(-98, -22, -14), a(4, 6, 4), a(-6, -6, -5), a(22, 30, 0)),   // lanzando
                new Pose(0.44f, 8, 0, 0.1f, a(-14, 0, 0), a(-150, 0, -18), a(-150, 0, 18), a(10, 0, 5), a(-8, 0, -5), a(0, 30, 60)),   // invocando al cielo
                new Pose(0.45f, -30, -5, 0, a(2, 28, 0), a(-36, 52, 14), a(-88, 6, 0), a(24, 0, 6), a(-26, 0, -6), a(58, 30, 0)),   // palma al frente
                new Pose(0.33f, 18, 6, 0.16f, a(-10, -14, 0), a(-60, 20, 0), a(28, 0, -44), a(-62, 8, 4), a(14, 0, -6), a(30, 30, 0)),   // levitando
        }, "blaze_rod", "irons_spellbooks:blood_staff", "irons_spellbooks:ice_staff", "irons_spellbooks:graybeard_staff"),
        MAQUINA(new Pose[] {
                new Pose(0.5f, -32, 0, 0, a(4, 22, 0), a(-40, 0, 14), a(18, 0, -22), a(-24, 0, 3), a(22, 0, -4), a(0, 70, 0)),   // lista para usar
                new Pose(0.4f, 10, 0, 0, a(0, -10, 0), a(-80, 20, 0), a(34, 0, -30), a(10, 0, 5), a(-8, 0, -5), a(30, 70, 0)),   // mostrando la herramienta
                new Pose(0.42f, -12, -4, 0, a(-14, 14, 0), a(-50, 0, 0), a(-160, 0, 14), a(-12, 0, 5), a(14, 0, -5), a(20, 70, 0)),   // ¡eureka!
                new Pose(0.48f, 0, 5, 0, a(12, -8, 0), a(-42, -10, 0), a(-42, 20, 0), a(18, 0, 5), a(-20, 0, -5), a(14, 70, 40)),   // ajustando una pieza
        }, "netherite_pickaxe", "buildcraftcore:wrench", "minecraft:netherite_pickaxe", "minecraft:netherite_axe");

        final Pose[] poses;
        private final String vanilla;
        private final String[] objetos;

        Tema(Pose[] poses, String vanilla, String... objetos) { this.poses = poses; this.vanilla = vanilla; this.objetos = objetos; }

        /** Otra pose y otro objeto cada vez. Si el mod del objeto no esta, usa uno vanilla. */
        Escena alAzar() {
            Random r = new Random();
            ResourceLocation id = new ResourceLocation(objetos[r.nextInt(objetos.length)]);
            return new Escena(poses[r.nextInt(poses.length)], new ItemStack(BuiltInRegistries.ITEM.getOptional(id).orElseGet(() -> BuiltInRegistries.ITEM.get(new ResourceLocation(vanilla)))));
        }
    }

    static ShaderInstance shader;
    private static final Function<ResourceLocation, RenderType> TINTA = Util.memoize(Tipos::manga);
    private static ResourceLocation skin;
    private static boolean fino;
    private static PlayerModel<AbstractClientPlayer> modelo;

    private Personaje() {}

    /** RenderType.create y sus estados son protegidos. */
    private abstract static class Tipos extends RenderType {
        private Tipos() { super(null, null, null, 0, false, false, null, null); }

        static RenderType manga(ResourceLocation textura) {
            return create("sinergia_manga", DefaultVertexFormat.NEW_ENTITY, VertexFormat.Mode.QUADS, 1536, false, false, CompositeState.builder()
                    .setShaderState(new ShaderStateShard(() -> shader)).setTextureState(new TextureStateShard(textura, false, false)).setCullState(NO_CULL).createCompositeState(false));
        }
    }

    /** Empieza con la skin por defecto y la cambia en cuanto llega la de la cuenta. */
    private static void cargarSkin() {
        Minecraft mc = Minecraft.getInstance();
        GameProfile yo = mc.getUser().getGameProfile();
        skin = DefaultPlayerSkin.getDefaultSkin(yo.getId());
        fino = DefaultPlayerSkin.getSkinModelName(yo.getId()).equals("slim");
        if (yo.getId().version() == 4) { pedir(yo); return; }
        // Cuenta no premium: se busca por nombre, igual que hace el mod de skins del servidor.
        Util.backgroundExecutor().execute(() -> new YggdrasilAuthenticationService(mc.getProxy()).createProfileRepository()
                .findProfilesByNames(new String[] {yo.getName()}, Agent.MINECRAFT, new ProfileLookupCallback() {
                    @Override public void onProfileLookupSucceeded(GameProfile p) { pedir(p); }
                    @Override public void onProfileLookupFailed(GameProfile p, Exception e) {}   // sin skin publica: queda la de por defecto
                }));
    }

    private static void pedir(GameProfile p) {
        Minecraft.getInstance().getSkinManager().registerSkins(p, (tipo, textura, datos) -> {
            if (tipo != MinecraftProfileTexture.Type.SKIN) return;
            skin = textura;
            fino = "slim".equals(datos.getMetadata("model"));
            modelo = null;
        }, false);
    }

    /** Dibuja al personaje con los pies en (x, y) y un alto aproximado de cuerpo en pixeles de interfaz. */
    static void dibujar(GuiGraphics g, float x, float y, float alto, Escena escena) {
        if (shader == null) return;
        if (skin == null) cargarSkin();
        if (modelo == null) {
            modelo = new PlayerModel<>(Minecraft.getInstance().getEntityModels().bakeLayer(fino ? ModelLayers.PLAYER_SLIM : ModelLayers.PLAYER), fino);
            modelo.young = false;
        }
        posar(escena.pose);
        float e = alto / 2;   // el modelo mide dos bloques
        g.flush();
        MultiBufferSource.BufferSource b = g.bufferSource();
        PoseStack p = g.pose();
        p.pushPose();
        p.translate(x, y - e * 1.5f, 400);
        float grosor = Math.max(1, alto / 130);
        for (int capa = 2; capa > 0; capa--) for (int i = 0; i < 8; i++) {   // contorno: borde de papel y, encima, borde de tinta
            double a = Math.PI * i / 4;
            float d = capa == 2 ? grosor * 2.2f : grosor * 1.3f, c = capa == 2 ? 1 : 0;
            p.pushPose();
            p.translate(Math.cos(a) * d, Math.sin(a) * d, -160 * capa);
            cuerpo(p, b, e, escena, 0.95f * c, 0.937f * c, 0.9f * c);
            p.popPose();
        }
        cuerpo(p, b, e, escena, 1, 1, 1);
        p.popPose();
        b.endBatch();
        RenderSystem.clear(256, Minecraft.ON_OSX);   // GL_DEPTH_BUFFER_BIT: lo que se dibuje despues va encima
    }

    private static void cuerpo(PoseStack p, MultiBufferSource b, float e, Escena escena, float r, float v, float a) {
        p.pushPose();
        Pose q = escena.pose;
        p.scale(e, e, e);
        p.translate(0, 1.5f - q.sube, 0);   // gira y se ladea sobre los pies
        p.mulPose(Axis.ZP.rotationDegrees(q.ladeo));
        p.translate(0, -1.5f, 0);
        p.mulPose(Axis.YP.rotationDegrees(180 + q.giro));   // el modelo mira hacia -Z y la interfaz se ve desde +Z
        modelo.renderToBuffer(p, b.getBuffer(TINTA.apply(skin)), LightTexture.FULL_BRIGHT, OverlayTexture.NO_OVERLAY, r, v, a, 1);
        modelo.translateToHand(HumanoidArm.RIGHT, p);
        p.mulPose(Axis.XP.rotationDegrees(-90));
        p.mulPose(Axis.YP.rotationDegrees(180));
        p.translate(1 / 16f, 0.125f, -0.625f);
        p.mulPose(Axis.XP.rotationDegrees(q.arma[0]));
        p.mulPose(Axis.ZP.rotationDegrees(q.arma[2]));
        p.mulPose(Axis.YP.rotationDegrees(q.arma[1]));
        // El contorno tambien rodea el arma: se tinen sus vertices. Los objetos usan el atlas de bloques.
        MultiBufferSource tinta = tipo -> r == 1 ? b.getBuffer(TINTA.apply(TextureAtlas.LOCATION_BLOCKS)) : new Silueta(b.getBuffer(TINTA.apply(TextureAtlas.LOCATION_BLOCKS)), r, v, a);
        Minecraft.getInstance().getItemRenderer().renderStatic(escena.arma, ItemDisplayContext.THIRD_PERSON_RIGHT_HAND, LightTexture.FULL_BRIGHT, OverlayTexture.NO_OVERLAY, p, tinta, null, 0);
        p.popPose();
    }

    private static void rotar(ModelPart m, int[] g) { m.setRotation((float) Math.toRadians(g[0]), (float) Math.toRadians(g[1]), (float) Math.toRadians(g[2])); }

    private static void posar(Pose q) {
        PlayerModel<?> m = modelo;
        rotar(m.head, q.cabeza); rotar(m.rightArm, q.brazoD); rotar(m.leftArm, q.brazoI); rotar(m.rightLeg, q.piernaD); rotar(m.leftLeg, q.piernaI);
        m.hat.copyFrom(m.head);
        m.rightSleeve.copyFrom(m.rightArm); m.leftSleeve.copyFrom(m.leftArm);
        m.rightPants.copyFrom(m.rightLeg); m.leftPants.copyFrom(m.leftLeg);
    }
}
