#version 460

vec3 vertices[3] = {
    vec3(0.0, -0.5, 0.0),
    vec3(0.5, 0.5, 0.0),
    vec3(-0.5, 0.5, 0.0),
};

vec3 colors[3] = {
    vec3(1.0, 0.0, 0.0),
    vec3(0.0, 1.0, 0.0),
    vec3(0.0, 0.0, 1.0),
};

layout (location = 0) out vec3 v_color;

void main() {
    v_color = colors[gl_VertexIndex];
    gl_Position = vec4(vertices[gl_VertexIndex], 1.0);
}
