#version 460

layout (binding = 0) uniform sampler2D[] samplers;

layout (location = 0) in vec2 v_texcoord;
layout (location = 0) out vec4 o_color;

void main() {
    vec4 col = texture(samplers[0], v_texcoord);
    
    col = pow(col, vec4(2.2));
    
    o_color = vec4(col.rgb, 1.0);
}
