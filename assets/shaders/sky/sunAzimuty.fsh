#version 460 core

#include "../includes/globals.glsl"


layout(location = 0) in float Alpha;
layout(location = 1) in vec3 Normal;

layout(location = 0) out vec4 FragColor;

void main()
{
    float yFac = min(1.0, pow(abs(Normal.y), 0.65));

    if (Normal.y > 0.0) {
        discard;
    }
    else {
        FragColor = vec4(globalUbo.sunAzimutyColor.rgb, min(Alpha, yFac));
    }
}
