#version 150

uniform sampler2D Sampler0;

in vec4 tinte;
in vec2 uv;
in float luz;

out vec4 fragColor;

void main() {
    vec4 c = texture(Sampler0, uv);
    if (c.a < 0.1) discard;
    if (tinte.r + tinte.g + tinte.b < 2.99) {   // silueta del contorno: laton por fuera y noche por dentro
        fragColor = vec4(tinte.r > 0.5 ? vec3(0.87, 0.67, 0.30) : vec3(0.03, 0.05, 0.09), 1.0);
        return;
    }
    // luz de atardecer: la cara clara tira a dorado y la sombra a azul
    float l = clamp(luz * 0.5 + 0.55, 0.0, 1.0);
    fragColor = vec4(clamp(c.rgb * mix(vec3(0.42, 0.52, 0.72), vec3(1.12, 1.02, 0.88), l), 0.0, 1.0), 1.0);
}
