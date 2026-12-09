#version 460

vec3 vertices[3] = {
    vec3(-1.0, -3.0, 0.0),
    vec3(3.0, 1.0, 0.0),
    vec3(-1.0, 1.0, 0.0),
};

vec2 texcoords[3] = {
    vec2(0.0, -1.0),
    vec2(2.0, 1.0),
    vec2(0.0, 1.0),
};

layout (location = 0) out vec2 v_texcoord;

void main() {
    v_texcoord = texcoords[gl_VertexIndex];
    gl_Position = vec4(vertices[gl_VertexIndex], 1.0);
}
