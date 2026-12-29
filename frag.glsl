#version 460

layout (binding = 0) uniform sampler2D[] samplers;

layout (location = 0) out vec4 o_color;
layout (location = 0) in vec3 normal;
layout (location = 1) in vec3 world_position;
layout (location = 2) in vec2 uv;

vec3 sun = normalize(vec3(0, 0.6, 1));
vec2 atlas_size = vec2(textureSize(samplers[0], 0));

void main() {
    vec2 uv = uv / atlas_size;
    
    vec3 color = texture(samplers[0], uv).rgb;
    
    float fac = mix(0.25, 1.0, (dot(normal, sun) + 1.0) * 0.5);
    
    o_color = vec4(color * fac, 1.0);
}
