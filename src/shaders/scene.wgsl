// Leva um ponto do mundo para a tela. É igual para todos os vértices.
@group(0) @binding(0) var<uniform> view_projection: mat4x4<f32>;

// O que chega do buffer para cada vértice.
struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
}

// O que o vertex shader entrega para cada vértice.
struct VertexOutput {
    // Posição em clip space.
    @builtin(position) position: vec4<f32>,
    // Uma cor que a GPU vai misturar entre os vértices.
    @location(0) color: vec3<f32>,
}

// Roda uma vez para cada vértice.
@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    output.position = view_projection * vec4<f32>(input.position, 1.0);
    output.color = input.color;
    return output;
}

// Roda uma vez para cada pixel coberto por um triângulo.
@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(input.color, 1.0);
}
