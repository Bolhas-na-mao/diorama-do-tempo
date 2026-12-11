// Direção que aponta da cena para o Sol: leste, bem alto e um pouco ao sul.
const TO_SUN = vec3<f32>(0.5, 0.8, 0.25);

// A luz que chega de todos os lados, para a sombra não ficar preta.
const AMBIENT = 0.15;

// Leva um ponto do mundo para a tela. É igual para todos os vértices.
@group(0) @binding(0) var<uniform> view_projection: mat4x4<f32>;

// O que chega do buffer para cada vértice.
struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) normal: vec3<f32>,
}

// O que o vertex shader entrega para cada vértice.
struct VertexOutput {
    // Posição em clip space.
    @builtin(position) position: vec4<f32>,
    // Valores que a GPU vai misturar entre os vértices.
    @location(0) color: vec3<f32>,
    @location(1) normal: vec3<f32>,
}

// Roda uma vez para cada vértice.
@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    output.position = view_projection * vec4<f32>(input.position, 1.0);
    output.color = input.color;
    output.normal = input.normal;
    return output;
}

// Roda uma vez para cada pixel coberto por um triângulo.
@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    // 1 se a face aponta para o Sol, 0 se está de lado ou de costas.
    let sunlight = max(dot(normalize(input.normal), normalize(TO_SUN)), 0.0);

    let color = input.color * (sunlight + AMBIENT);
    return vec4<f32>(color, 1.0);
}
