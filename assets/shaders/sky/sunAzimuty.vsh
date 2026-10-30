#version 460 core

#include "../includes/globals.glsl"


layout(location = 0) in vec3 aVertex;

layout(push_constant) uniform PushConstants {
    mat4 model;
    float alpha;
} push;


layout(location = 0) out float Alpha;
layout(location = 1) out vec3 Normal;

void main()
{
	gl_Position = globalUbo.camProj * globalUbo.camViewNoTranslation * push.model * vec4(aVertex, 1.f);

	Alpha = push.alpha;
	Normal = aVertex;
}
