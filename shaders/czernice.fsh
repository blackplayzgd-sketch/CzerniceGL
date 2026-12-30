#version 450 core
in vec2 fUV;
out vec4 outColor;

float rand(vec2 co)
{
    return fract(sin(dot(co.xy ,vec2(12.9898,78.233))) * 43758.5453);
}
void main() {

    float l = rand(fUV);
    outColor = vec4(l, l, l, 1);
}