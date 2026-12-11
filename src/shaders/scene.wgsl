// A luz que chega de todos os lados, para a sombra não ficar preta.
const AMBIENT = 0.3;

// Os valores que valem para a cena inteira.
struct Scene {
    // Leva um ponto do mundo para a tela.
    view_projection: mat4x4<f32>,
    // Leva um ponto do mundo para o mapa de sombra.
    sun_view_projection: mat4x4<f32>,
    // Direção que aponta da cena para o Sol.
    to_sun: vec4<f32>,
}

@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var shadow_map: texture_depth_2d;
@group(0) @binding(2) var shadow_sampler: sampler_comparison;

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
    @location(2) world_position: vec3<f32>,
}

// Roda uma vez para cada vértice.
@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    output.position = scene.view_projection * vec4<f32>(input.position, 1.0);
    output.color = input.color;
    output.normal = input.normal;
    output.world_position = input.position;
    return output;
}

// Como o de cima, mas visto do Sol. Usado para desenhar o mapa de sombra.
@vertex
fn vs_shadow(input: VertexInput) -> @builtin(position) vec4<f32> {
    return scene.sun_view_projection * vec4<f32>(input.position, 1.0);
}

// 1 se o Sol enxerga este ponto, 0 se há algo no caminho.
fn sun_visibility(world_position: vec3<f32>) -> f32 {
    // Onde o ponto cai no mapa, em clip space.
    let position = scene.sun_view_projection * vec4<f32>(world_position, 1.0);

    // De clip space (-1 a 1, y para cima) para textura (0 a 1, y para baixo).
    let uv = position.xy * vec2<f32>(0.5, -0.5) + 0.5;

    return textureSampleCompare(shadow_map, shadow_sampler, uv, position.z);
}

// Roda uma vez para cada pixel coberto por um triângulo.
@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    // 1 se a face aponta para o Sol, 0 se está de lado ou de costas.
    var sunlight = max(dot(normalize(input.normal), scene.to_sun.xyz), 0.0);
    sunlight *= sun_visibility(input.world_position);

    // Com o Sol abaixo do horizonte, é noite.
    if (scene.to_sun.y < 0.0) {
        sunlight = 0.0;
    }

    let color = input.color * (sunlight + AMBIENT);
    return vec4<f32>(color, 1.0);
}

// Para o que brilha por conta própria: a cor sai como é, sem luz nem sombra.
@fragment
fn fs_glow(input: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(input.color, 1.0);
}
