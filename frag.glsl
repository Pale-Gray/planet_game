#version 460

// layout (binding = 0) uniform sampler2D[] samplers;

layout (location = 0) out vec4 o_color;

void main() {
    o_color = vec4(1.0, 1.0, 1.0, 1.0);
}
