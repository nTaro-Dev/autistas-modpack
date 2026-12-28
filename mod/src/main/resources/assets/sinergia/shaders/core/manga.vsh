#version 150

in vec3 Position;
in vec4 Color;
in vec2 UV0;
in vec3 Normal;

uniform mat4 ModelViewMat;
uniform mat4 ProjMat;

out vec4 tinte;
out vec2 uv;
out float luz;

void main() {
    gl_Position = ProjMat * ModelViewMat * vec4(Position, 1.0);
    tinte = Color;
    uv = UV0;
    luz = dot(normalize(Normal), normalize(vec3(-0.55, -0.75, 0.7)));   // arriba a la izquierda y hacia quien mira
}
