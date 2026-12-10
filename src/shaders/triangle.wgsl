// O que o vertex shader entrega para cada vértice.
struct VertexOutput {
    // Posição na tela, em "clip space": de -1 a 1 nos dois eixos.
    @builtin(position) position: vec4<f32>,
    // Uma cor que a GPU vai misturar entre os vértices.
    @location(0) color: vec3<f32>,
}

// Roda uma vez para cada vértice.
@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(0.0, 0.6),
        vec2<f32>(-0.6, -0.5),
        vec2<f32>(0.6, -0.5),
    );

    // Rosa do Bolhas, amarelo do Sol e um roxo escuro, em valores lineares.
    var colors = array<vec3<f32>, 3>(
        vec3<f32>(0.879, 0.386, 0.991),
        vec3<f32>(1.0, 0.630, 0.188),
        vec3<f32>(0.033, 0.025, 0.034),
    );

    var output: VertexOutput;
    output.position = vec4<f32>(positions[index], 0.0, 1.0);
    output.color = colors[index];
    return output;
}

// Roda uma vez para cada pixel coberto pelo triângulo.
@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(input.color, 1.0);
}
