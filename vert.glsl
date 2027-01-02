#version 460

#extension GL_EXT_buffer_reference : require
#extension GL_EXT_scalar_block_layout : require

struct TextureLocation {
    int rotation_state;
    ivec2 position;
    ivec2 size;
};

struct Rect {
    vec3 position;
    vec3 tangent;
    vec3 bitangent;
    TextureLocation texture_location;
};

layout (buffer_reference, scalar, buffer_reference_align = 8) readonly buffer Rects {
    Rect rects[];
};

layout (buffer_reference, scalar, buffer_reference_align = 8) readonly buffer ShaderData {
    Rects rects;
    vec3 chunk_position;
    mat4 camera_position;
    mat4 camera_rotation;
    mat4 camera_projection;
};

layout (push_constant, scalar) uniform push_constants {
    ShaderData data;
};

// note: this is clockwise
vec2 size_multipliers[] = vec2[] (
    vec2(0.0, 1.0),
    vec2(1.0, 1.0),
    vec2(1.0, 0.0),
    vec2(1.0, 0.0),
    vec2(0.0, 0.0),
    vec2(0.0, 1.0)
);

vec3 emit_vertex_from_rect(Rect rect) {
    int vertex_index = gl_VertexIndex % 6;
    vec2 size_multiplier = size_multipliers[vertex_index];
    
    vec3 position = rect.position;
    vec3 tangent = rect.tangent * size_multiplier.y;
    vec3 bitangent = rect.bitangent * size_multiplier.x;
    
    return vec3(position + tangent + bitangent);
}

// note: clockwise from top left
ivec2 uv_multipliers[][6] = ivec2[][6] (
    // rotation state none
    ivec2[6] (
        ivec2(0, 0),
        ivec2(1, 0),
        ivec2(1, 1),
        ivec2(1, 1),
        ivec2(0, 1),
        ivec2(0, 0)
    ),
    // rotation state clockwise once
    ivec2[6] (
        ivec2(0, 0),
        ivec2(0, -1),
        ivec2(1, -1),
        ivec2(1, -1),
        ivec2(1, 0),
        ivec2(0, 0)
    ),
    // rotation state clockwise twice
    ivec2[6] (
        ivec2(0, 0),
        ivec2(-1, 0),
        ivec2(-1, -1),
        ivec2(-1, -1),
        ivec2(0, -1),
        ivec2(0, 0)
    ),
    // rotation state clockwise thrice
    ivec2[6] (
        ivec2(0, 0),
        ivec2(0, 1),
        ivec2(-1, 1),
        ivec2(-1, 1),
        ivec2(-1, 0),
        ivec2(0, 0)
    )
);

vec2 emit_uv_from_rect(Rect rect) {
    int index = gl_VertexIndex % 6;
    
    TextureLocation texture_location = rect.texture_location;
    
    return vec2(ivec2(texture_location.position + (texture_location.size * uv_multipliers[rect.texture_location.rotation_state][index])));
}

mat3 world_to_lh = mat3(vec3(1.0, 0.0, 0.0), vec3(0.0, 0.0, 1.0), vec3(0.0, 1.0, 0.0));

layout (location = 0) out vec3 normal;
layout (location = 1) out vec3 world_position;
layout (location = 2) out vec2 uv;

void main() {
    int rect_index = gl_VertexIndex / 6;
    Rect rect = data.rects.rects[rect_index];
    
    vec3 vertex = emit_vertex_from_rect(rect);
    uv = emit_uv_from_rect(rect);
    normal = cross(normalize(rect.bitangent), normalize(rect.tangent));
    world_position = vertex;
    // transform vertex in worldspace coordinats (+Z up, +Y forward, +X right)
    vertex = (data.camera_rotation * data.camera_position * vec4(vertex, 1.0)).xyz;
    // transform vertex from worldspace to a left-handed coordinate system (+Z up, +Y foward, +X right) to (Y up, -Z foward, +X right)
    vertex = world_to_lh * vertex;
    
    gl_Position = data.camera_projection * vec4(vertex, 1.0);
}
