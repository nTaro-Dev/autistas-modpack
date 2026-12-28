import java.io.*; import java.nio.file.*; import java.util.zip.*;
import org.objectweb.asm.*;

/** MC-Epicly-A (MIT, Forixaim y fork Legacy Hitbox Fix): las lambdas de cliente devuelven subclases de Screen y
 *  PatchedEntityRenderer; al verificar la clase, el servidor dedicado intenta cargarlas y se cae.
 *  Un CHECKCAST al tipo de retorno evita que el verificador tenga que cargar esas clases. */
public class PatchEfmca {
    public static void main(String[] a) throws Exception {
        int[] n = {0};
        try (ZipInputStream in = new ZipInputStream(Files.newInputStream(Path.of(a[0])));
             ZipOutputStream out = new ZipOutputStream(Files.newOutputStream(Path.of(a[1])))) {
            for (ZipEntry e; (e = in.getNextEntry()) != null; ) {
                byte[] b = in.readAllBytes();
                if (e.getName().equals("net/forixaim/mcea/MinecraftComesEpiclyAlive.class")) {
                    ClassWriter w = new ClassWriter(0);
                    new ClassReader(b).accept(new ClassVisitor(Opcodes.ASM9, w) {
                        public MethodVisitor visitMethod(int acc, String name, String d, String s, String[] ex) {
                            MethodVisitor mv = super.visitMethod(acc, name, d, s, ex);
                            String r = Type.getReturnType(d).getSort() == Type.OBJECT ? Type.getReturnType(d).getInternalName() : "";
                            if (!r.endsWith("/Screen") && !r.endsWith("/PatchedEntityRenderer")) return mv;
                            return new MethodVisitor(Opcodes.ASM9, mv) {
                                public void visitInsn(int op) {
                                    if (op == Opcodes.ARETURN) { super.visitTypeInsn(Opcodes.CHECKCAST, r); n[0]++; }
                                    super.visitInsn(op);
                                }
                            };
                        }
                    }, 0);
                    b = w.toByteArray();
                }
                out.putNextEntry(new ZipEntry(e.getName())); out.write(b); out.closeEntry();
            }
        }
        if (n[0] != 3) throw new IllegalStateException("esperaba 3 parches, hice " + n[0]);
        System.out.println("parches: " + n[0]);
    }
}
