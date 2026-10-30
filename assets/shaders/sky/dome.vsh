#version 460 core

#include "../includes/globals.glsl"


layout(location = 0) in vec3 aVertex;

layout(location = 0) out float NormalY;

void main()
{
	gl_Position = globalUbo.camProj * globalUbo.camViewNoTranslation * vec4(aVertex, 1.f);

	NormalY = aVertex.y;
}
