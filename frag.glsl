#version 460

layout (binding = 0) uniform sampler2D[] samplers;

layout (location = 0) out vec4 o_color;
layout (location = 0) in vec3 v_color;

void main() {
    // vec4 col = texture(samplers[0], gl_FragCoord.xy / 100.0);
    
    o_color = vec4(v_color, 1.0);
}
