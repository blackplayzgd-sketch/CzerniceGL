#version 450 core
in vec2 fUV;
out vec4 outColor;

const uint focusCount = 30;

struct Point {
    float x;
    float y;
    float vx;
    float vy;
};

layout(std140, binding = 0) uniform foci {
    Point positions[focusCount];
};
uniform float costam;
uniform float seed;
uniform int velocityDisplay;

float rand(vec2 co)
{
    return fract(sin(dot(co.xy ,vec2(12.9898,78.233 + seed))) * 43758.5453);
}



vec3 hueToRgb(float h) {

    float kr = mod(5.0 + h * 6.0, 6.0);
    float kg = mod(3.0 + h * 6.0, 6.0);
    float kb = mod(1.0 + h * 6.0, 6.0);



    float r = 1 - max(min(kr, min(4-kr, 1)), 0);
    float g = 1 - max(min(kg, min(4-kg, 1)), 0);
    float b = 1 - max(min(kb, min(4-kb, 1)), 0);

    return vec3(r, g, b);
}

float rgbToHue(vec3 rgb) {
    float max_val = max(rgb.x, max(rgb.y, rgb.z));
    float min_val = min(rgb.x, min(rgb.y, rgb.z));

    if (max_val == rgb.x) {
        return (rgb.y - rgb.z) / (max_val - min_val);
    } else if (max_val == rgb.y) {
        return 2.0 + (rgb.z - rgb.x) / (max_val - min_val);
    } else {
        return 4.0 + (rgb.x - rgb.y) / (max_val - min_val);
    }
}

void main() {

    float minDist = 1000;
    float maxDist = 1;
    float velX = 0.0;
    float velY = 0.0;




    for (int i = 0; i < focusCount; i++) {
        Point focus = positions[i];

        vec2 diffVec = fUV - vec2(focus.x, focus.y);

        float dist = length(diffVec);


        if (dist > maxDist) {
            maxDist = dist;
        }

        if (dist < minDist) {
            minDist = dist;
            velX = 100 * focus.vx;
            velY = 100 * focus.vy;
        }
    }

    float l = 1 / (minDist * costam);

    vec3 rgb = vec3(l + minDist * rand(fUV));
    vec3 velRgb = vec3(abs(velX), abs(velY), velX + velY);

    vec3 final = rgb;

    if (velocityDisplay == 1) {
        final = velRgb;
    }




    outColor = vec4(final.x, final.y, final.z, 1);
}

