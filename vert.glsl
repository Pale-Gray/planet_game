#version 460

#extension GL_EXT_buffer_reference : require
#extension GL_EXT_scalar_block_layout : require

struct Rect {
    vec3 position;
    vec3 tangent;
    vec3 bitangent;
};

layout (buffer_reference, scalar, buffer_reference_align = 8) readonly buffer Rects {
    Rect rects[];
};

layout (buffer_reference, scalar, buffer_reference_align = 8) readonly buffer ShaderData {
    Rects rects;
    mat4 camera_position;
    mat4 camera_rotation;
    mat4 camera_projection;
};

layout (push_constant, scalar) uniform push_constants {
    ShaderData data;
};

vec2 size_multipliers[] = vec2[] (
    vec2(0.0, 1.0),
    vec2(1.0, 1.0),
    vec2(1.0, 0.0),
    vec2(1.0, 0.0),
    vec2(0.0, 0.0),
    vec2(0.0, 1.0)
);

vec3 emit_vertex_from_rect(Rect rect) {
    int vertex_index = int(gl_VertexIndex % 6);
    vec2 size_multiplier = size_multipliers[vertex_index];
    
    return vec3(rect.position + (normalize(rect.tangent) * (length(rect.tangent) * size_multiplier.y)) + (normalize(rect.bitangent) * (length(rect.tangent) * size_multiplier.x)));
}

mat3 world_to_lh = mat3(vec3(1.0, 0.0, 0.0), vec3(0.0, 0.0, 1.0), vec3(0.0, 1.0, 0.0));

void main() {
    int rect_index = int(gl_VertexIndex / 6);
    Rect rect = data.rects.rects[rect_index];
    
    vec3 vertex = emit_vertex_from_rect(rect);
    // transform vertex in worldspace coordinats (+Z up, +Y forward, +X right)
    vertex = (data.camera_rotation * data.camera_position * vec4(vertex, 1.0)).xyz;
    // transform vertex from worldspace to a left-handed coordinate system (+Z up, +Y foward, +X right) to (Y up, -Z foward, +X right)
    vertex = world_to_lh * vertex;
    
    gl_Position = data.camera_projection * vec4(vertex, 1.0);
}
