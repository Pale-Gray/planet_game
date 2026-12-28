#version 460

// layout (binding = 0) uniform sampler2D[] samplers;

layout (location = 0) out vec4 o_color;
layout (location = 0) in vec3 normal;

vec3 sun = normalize(vec3(0, 0.6, 1));

void main() {
    float fac = mix(0.25, 1.0, (dot(normal, sun) + 1.0) * 0.5);
    
    o_color = vec4(vec3(fac), 1.0);
}
