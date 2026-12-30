#version 450 core
out vec2 fUV;

vec2 p1 = vec2(0, 0);
vec2 p2 = vec2(0, 0);

float scale = 1;

vec2 positions[6] = vec2[](
        vec2(-scale, -scale) + p1,
        vec2(scale, -scale) + p1,
        vec2(-scale,  scale) + p1,

        vec2(-scale, scale) + p2,
        vec2(scale, scale) + p2,
        vec2(scale,  -scale) + p2
);

vec2 uvs[6] = vec2[](
        vec2(0.0, 0.0),
        vec2(1.0, 0.0),
        vec2(0.0, 1.0),

        vec2(0, 1),
        vec2(1, 1),
        vec2(1, 0)

);

void main() {
    gl_Position = vec4(positions[gl_VertexID], 0.0, 1.0);
    fUV = uvs[gl_VertexID];
}