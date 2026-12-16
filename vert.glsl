#version 460

#extension GL_EXT_buffer_reference : require
#extension GL_EXT_scalar_block_layout : require

struct Rect {
    vec2 position;
    vec2 size;
};

layout (buffer_reference, scalar, buffer_reference_align = 8) readonly buffer RectangleBuffer {
    Rect rects[];
};

layout (buffer_reference, scalar, buffer_reference_align = 8) readonly buffer ShaderDataBuffer {
    RectangleBuffer rect_buffer;
    vec3 position;
    mat3 rotation;
    mat4 projection;
};

layout (push_constant, scalar) uniform UniformData {
    ShaderDataBuffer shader_data_buffer;
} uniform_data;

vec2 size_muls[6] = {
    vec2(0, 0),
    vec2(1, 0),
    vec2(1, 1),
    vec2(1, 1),
    vec2(0, 1),
    vec2(0, 0)
};

void main() {
    vec2 position = uniform_data.shader_data_buffer.rect_buffer.rects[0].position + (uniform_data.shader_data_buffer.rect_buffer.rects[0].size * size_muls[gl_VertexIndex]);
    
    mat3 rot = uniform_data.shader_data_buffer.rotation;
    mat4 proj = uniform_data.shader_data_buffer.projection;
    
    gl_Position = proj * vec4(rot * vec3(position.xy, -5.0), 1.0);
}
