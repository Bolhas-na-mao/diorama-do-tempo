// O que chega do buffer para cada vértice.
struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) color: vec3<f32>,
}

// O que o vertex shader entrega para cada vértice.
struct VertexOutput {
    // Posição na tela, em "clip space": de -1 a 1 nos dois eixos.
    @builtin(position) position: vec4<f32>,
    // Uma cor que a GPU vai misturar entre os vértices.
    @location(0) color: vec3<f32>,
}

// Roda uma vez para cada vértice.
@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    output.position = vec4<f32>(input.position, 0.0, 1.0);
    output.color = input.color;
    return output;
}

// Roda uma vez para cada pixel coberto pelo triângulo.
@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(input.color, 1.0);
}
