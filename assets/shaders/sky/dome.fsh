#version 460 core

#include "../includes/globals.glsl"


layout(location = 0) in float NormalY;

layout(location = 0) out vec4 FragColor;

void main()
{
    if (NormalY >= 0.1) {
        float yFac = min(1.0, pow(abs(NormalY) - 0.1, 0.75) * 4.0);

        FragColor.rgb = mix(globalUbo.fogColor.rgb, globalUbo.skyColor.rgb, yFac);
        FragColor.a = 1.0;
    }
    else {
        FragColor = vec4(globalUbo.fogColor.rgb, 1.0);
    }
}
