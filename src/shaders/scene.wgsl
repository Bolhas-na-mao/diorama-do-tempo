// Os valores que valem para a cena inteira.
struct Scene {
    // Leva um ponto do mundo para a tela.
    view_projection: mat4x4<f32>,
    // Leva um ponto do mundo para o mapa de sombra.
    sun_view_projection: mat4x4<f32>,
    // Leva um ponto da tela de volta para o mundo.
    inverse_view_projection: mat4x4<f32>,
    // Onde a câmera está, e para a direita e para cima do ponto de vista dela.
    camera_position: vec4<f32>,
    camera_right: vec4<f32>,
    camera_up: vec4<f32>,
    // Direção que aponta da cena para o Sol.
    to_sun: vec4<f32>,
    // Onde o disco do Sol é desenhado, sobre o caminho.
    sun_position: vec4<f32>,
    // A cor da luz direta do Sol, depois de atravessar o ar.
    sunlight: vec4<f32>,
    // A luz que vem do céu inteiro e ilumina as sombras.
    ambient: vec4<f32>,
    // A cor média do horizonte em volta, igual de todos os lados.
    horizon: vec4<f32>,
    // x: quanto o céu girou; y: a latitude, em radianos. z e w: o tamanho da tela, em pixels.
    sky: vec4<f32>,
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
    let facing = max(dot(normalize(input.normal), scene.to_sun.xyz), 0.0);
    let direct = facing * sun_visibility(input.world_position);

    // O Sol pinta com a cor dele; o céu, com a dele. À noite, a cor do Sol é zero.
    let light = scene.sunlight.rgb * direct + scene.ambient.rgb;
    let color = input.color * light;
    return vec4<f32>(color, 1.0);
}

// Para o que brilha por conta própria: a cor sai como é, sem luz nem sombra.
@fragment
fn fs_glow(input: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(input.color, 1.0);
}

// O céu: um triângulo grande o bastante para cobrir a tela inteira.
struct SkyOutput {
    @builtin(position) position: vec4<f32>,
    // A posição na tela, de -1 a 1, para cada pixel saber para onde olha.
    @location(0) screen: vec2<f32>,
}

// Não há vertex buffer: os três vértices saem do próprio número de cada um.
@vertex
fn vs_sky(@builtin(vertex_index) index: u32) -> SkyOutput {
    // Os vértices 0, 1 e 2 viram (-1, -1), (3, -1) e (-1, 3).
    let screen = vec2<f32>(f32(index % 2u), f32(index / 2u)) * 4.0 - 1.0;
    var output: SkyOutput;
    output.position = vec4<f32>(screen, 1.0, 1.0);
    output.screen = screen;
    return output;
}

// Para onde se olha a partir de um ponto da tela, no mundo, com comprimento 1.
fn view_direction(screen: vec2<f32>) -> vec3<f32> {
    // O mesmo ponto da tela, no plano mais perto e no mais longe da câmera.
    let near = scene.inverse_view_projection * vec4<f32>(screen, 0.0, 1.0);
    let far = scene.inverse_view_projection * vec4<f32>(screen, 1.0, 1.0);
    return normalize(far.xyz / far.w - near.xyz / near.w);
}

// O ar da Terra. Distâncias em metros.
const PI = 3.14159265;
const EARTH_RADIUS = 6360e3;
const ATMOSPHERE_RADIUS = 6420e3;

// Rayleigh: as moléculas do ar. Desviam o azul bem mais que o vermelho.
const RAYLEIGH = vec3<f32>(5.8e-6, 13.5e-6, 33.1e-6);
// A cada 8 km de subida, as moléculas ficam cerca de 2,7 vezes mais raras.
const RAYLEIGH_HEIGHT = 8000.0;

// Mie: as partículas maiores, como poeira e gotículas. Desviam todas as cores igual.
const MIE = 21e-6;
// Elas também absorvem um pouco: a luz perdida é 10% maior que a desviada.
const MIE_EXTINCTION = MIE * 1.1;
// Ficam perto do chão: a cada 1,2 km de subida, 2,7 vezes mais raras.
const MIE_HEIGHT = 1200.0;
// O quanto o Mie desvia para a frente: 0 seria igual para todos os lados, 1, só para a frente.
const MIE_FORWARD = 0.76;

// O brilho do Sol, numa escala só nossa.
const SUN_INTENSITY = 30.0;
// Quantos pontos se olham no caminho do olhar e, de cada um, no caminho até o Sol.
const VIEW_STEPS = 16;
const SUN_STEPS = 8;
// Um fio de luz na noite: quase o preto do espaço.
const NIGHT = vec3<f32>(0.0008, 0.001, 0.003);
// O olhar mais baixo, uns 6 graus acima do horizonte. Rente ao chão, o caminho pelo ar é
// tão longo que o modelo, com um desvio só por raio de luz, escurece e esverdeia demais.
const LOWEST_VIEW = 0.1;

// Distância de um ponto dentro de uma esfera, centrada no meio do planeta, até a borda dela.
fn distance_to_edge(origin: vec3<f32>, direction: vec3<f32>, radius: f32) -> f32 {
    // Os pontos da reta são origin + t * direction. A borda é onde a distância ao centro vale radius.
    let b = dot(origin, direction);
    let c = dot(origin, origin) - radius * radius;
    return -b + sqrt(b * b - c);
}

// Se o caminho de um ponto numa direção bate no chão do planeta.
fn hits_ground(origin: vec3<f32>, direction: vec3<f32>) -> bool {
    let b = dot(origin, direction);
    let c = dot(origin, origin) - EARTH_RADIUS * EARTH_RADIUS;
    // Só bate se estiver indo em direção ao centro e passar perto o bastante dele.
    return b < 0.0 && b * b - c > 0.0;
}

// Quanto há de moléculas (x) e de partículas (y) num ponto, comparado ao nível do mar.
fn air_density(point: vec3<f32>) -> vec2<f32> {
    let height = length(point) - EARTH_RADIUS;
    return exp(-height / vec2<f32>(RAYLEIGH_HEIGHT, MIE_HEIGHT));
}

// Quanto ar a luz do Sol atravessa até chegar a um ponto, em metros de ar ao nível do mar.
fn air_toward_sun(point: vec3<f32>, to_sun: vec3<f32>) -> vec2<f32> {
    let step = distance_to_edge(point, to_sun, ATMOSPHERE_RADIUS) / f32(SUN_STEPS);
    var air = vec2<f32>(0.0);
    for (var i = 0; i < SUN_STEPS; i++) {
        air += air_density(point + to_sun * (f32(i) + 0.5) * step) * step;
    }
    return air;
}

// Quanto de cada cor sobra depois de atravessar o ar.
fn transmittance(air: vec2<f32>) -> vec3<f32> {
    return exp(-(RAYLEIGH * air.x + MIE_EXTINCTION * air.y));
}

// A luz do Sol que o ar desvia para o olho, vinda de uma direção do céu.
fn sky_light(direction: vec3<f32>, to_sun: vec3<f32>) -> vec3<f32> {
    // O olho fica 1 m acima do chão.
    let eye = vec3<f32>(0.0, EARTH_RADIUS + 1.0, 0.0);
    let step = distance_to_edge(eye, direction, ATMOSPHERE_RADIUS) / f32(VIEW_STEPS);

    // O que as moléculas e as partículas desviam, somado separadamente.
    var rayleigh_light = vec3<f32>(0.0);
    var mie_light = vec3<f32>(0.0);
    // Quanto ar há entre o olho e o ponto atual.
    var air_to_eye = vec2<f32>(0.0);
    for (var i = 0; i < VIEW_STEPS; i++) {
        let point = eye + direction * (f32(i) + 0.5) * step;
        let air = air_density(point) * step;
        air_to_eye += air;

        // Se o planeta está entre este ponto e o Sol, ele está na sombra e não desvia nada.
        if (hits_ground(point, to_sun)) {
            continue;
        }

        // A luz perde cor no caminho: do Sol até o ponto, e do ponto até o olho.
        let reaches_eye = transmittance(air_toward_sun(point, to_sun) + air_to_eye);
        rayleigh_light += air.x * reaches_eye;
        mie_light += air.y * reaches_eye;
    }

    // Para que lado cada um desvia. As moléculas, quase por igual.
    let cos_angle = dot(direction, to_sun);
    let rayleigh_phase = 3.0 / (16.0 * PI) * (1.0 + cos_angle * cos_angle);
    // As partículas, quase tudo para a frente: daí o brilho em volta do Sol.
    let g = MIE_FORWARD;
    let mie_phase = 3.0 / (8.0 * PI) * ((1.0 - g * g) * (1.0 + cos_angle * cos_angle))
        / ((2.0 + g * g) * pow(1.0 + g * g - 2.0 * g * cos_angle, 1.5));

    return SUN_INTENSITY
        * (rayleigh_phase * RAYLEIGH * rayleigh_light + mie_phase * MIE * mie_light);
}

@fragment
fn fs_sky(input: SkyOutput) -> @location(0) vec4<f32> {
    // O quintal flutua, sem chão em volta: abaixo do olhar mais baixo, repete-se a cor dele,
    // do mesmo lado do horizonte. Só subir o y e normalizar não serve: olhando quase reto
    // para baixo, x e z são quase zero, e a direção viraria "quase reto para cima", com o Sol.
    let view = view_direction(input.screen);
    var direction = view;
    if (direction.y < LOWEST_VIEW) {
        // O lado do horizonte para onde se olha. Reto para baixo não há lado: vale qualquer um.
        let ground = length(direction.xz);
        let side = select(vec2<f32>(1.0, 0.0), direction.xz / ground, ground > 1e-4);
        let along = sqrt(1.0 - LOWEST_VIEW * LOWEST_VIEW);
        direction = vec3<f32>(side.x * along, LOWEST_VIEW, side.y * along);
    }

    // Olhando para baixo, todos os lados se encontram num ponto. Para não fazer um bico ali,
    // a cor se mistura com a média do horizonte, igual de todos os lados, quanto mais baixo.
    let down = smoothstep(0.0, 0.6, -view.y);
    let sky = mix(sky_light(direction, scene.to_sun.xyz), scene.horizon.rgb, down) + NIGHT;

    // Leva o brilho, que não tem limite, para o intervalo de 0 a 1 da tela, sem estourar.
    return vec4<f32>(1.0 - exp(-sky), 1.0);
}

// O disco do Sol: um quadrado sempre de frente para a câmera, pintado pelo fragment shader.
struct SunOutput {
    @builtin(position) position: vec4<f32>,
    // Onde o pixel está no quadrado, de -1 a 1 nos dois eixos.
    @location(0) corner: vec2<f32>,
}

// Meia largura do quadrado, em metros. O disco e o halo cabem dentro dele.
const SUN_SIZE = 2.0;
// O raio do disco, como fração do quadrado. O resto é halo.
const SUN_DISC = 0.22;
// Quanto o disco apaga abaixo do horizonte, como o caminho.
const SUN_BELOW_HORIZON = 0.3;

// Sem vertex buffer: seis vértices, dois triângulos, montados aqui.
@vertex
fn vs_sun(@builtin(vertex_index) index: u32) -> SunOutput {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0),
    );
    let corner = corners[index];

    // Andar para a direita e para cima da câmera mantém o quadrado sempre de frente para ela.
    let offset = scene.camera_right.xyz * corner.x + scene.camera_up.xyz * corner.y;
    // Um pouco mais perto da câmera, para o disco ficar na frente do próprio caminho.
    let toward_camera = cross(scene.camera_right.xyz, scene.camera_up.xyz);
    let world = scene.sun_position.xyz + offset * SUN_SIZE + toward_camera * 0.5;

    var output: SunOutput;
    output.position = scene.view_projection * vec4<f32>(world, 1.0);
    output.corner = corner;
    return output;
}

@fragment
fn fs_sun(input: SunOutput) -> @location(0) vec4<f32> {
    let distance = length(input.corner);

    // O disco: cheio no meio, com a borda suavizada num pedacinho.
    let disc = 1.0 - smoothstep(SUN_DISC - 0.03, SUN_DISC, distance);
    // O halo: um brilho que cai rápido ao se afastar e some antes da borda do quadrado.
    let halo = 0.6 * exp(-distance * 5.0) * (1.0 - smoothstep(0.7, 1.0, distance));

    // A cor da luz do Sol, mas sempre com o brilho máximo: branca ao meio-dia, laranja no fim da tarde.
    let light = scene.sunlight.rgb;
    let above = light / max(max(light.r, light.g), max(light.b, 0.001));

    // Abaixo do horizonte, não chega luz: o disco aparece apagado, sem halo, como o caminho.
    let below = vec3<f32>(1.0, 0.94, 0.72) * SUN_BELOW_HORIZON * disc;
    let color = select(below, above * (disc + halo), scene.to_sun.y > 0.0);

    // A mistura soma esta cor ao que já está na tela, então o alfa não é usado.
    return vec4<f32>(color, 1.0);
}

// As estrelas: um quadradinho para cada uma, como o Sol, mas muito menores.
struct StarOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) corner: vec2<f32>,
    // A cor e o brilho da estrela, já prontos.
    @location(1) light: vec3<f32>,
}

// Longe o bastante para não haver diferença de ponto de vista, e antes do fim da visão (100 m).
const STAR_DISTANCE = 80.0;
// O raio do brilho de uma estrela de magnitude 0, em pixels: o mesmo em qualquer tela e zoom.
const STAR_PIXELS = 1.1;
// O quadradinho cobre três raios, para o brilho se apagar antes da borda dele.
const STAR_REACH = 3.0;

// A cor aproximada pelo índice B-V: azulada, branca ou alaranjada.
fn star_color(color_index: f32) -> vec3<f32> {
    let blue = vec3<f32>(0.70, 0.80, 1.00);
    let white = vec3<f32>(1.00, 0.98, 0.95);
    let orange = vec3<f32>(1.00, 0.75, 0.50);
    let cool = smoothstep(-0.3, 0.4, color_index);
    let warm = smoothstep(0.4, 1.6, color_index);
    return mix(mix(blue, white, cool), orange, warm);
}

// Roda seis vezes para cada estrela: o instancing repete o quadrado, uma estrela por vez.
@vertex
fn vs_star(@builtin(vertex_index) index: u32, @location(0) star: vec4<f32>) -> StarOutput {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0),
    );
    let corner = corners[index];

    // A mesma conta da direção do Sol: o ângulo horário é o giro do céu menos a ascensão reta.
    let hour_angle = scene.sky.x - radians(star.x);
    let declination = radians(star.y);
    let latitude = scene.sky.y;
    let direction = vec3<f32>(
        -cos(declination) * sin(hour_angle),
        sin(latitude) * sin(declination) + cos(latitude) * cos(declination) * cos(hour_angle),
        sin(latitude) * cos(declination) * cos(hour_angle) - cos(latitude) * sin(declination),
    );

    // A magnitude já é a escala do olho, que sente o brilho em proporção, e não em quantidade:
    // basta diminuir o brilho em linha reta conforme ela cresce.
    let magnitude = star.z;
    let brightness = clamp(1.1 - 0.2 * magnitude, 0.1, 1.4);
    let radius = STAR_PIXELS * clamp(1.4 - 0.2 * magnitude, 0.55, 1.8);

    // Abaixo do horizonte, apagadas como o caminho. De dia, somem: o céu claro as esconde.
    let below = select(0.3, 1.0, direction.y > 0.0);
    let night = 1.0 - smoothstep(-0.18, -0.03, scene.to_sun.y);

    // Em volta da câmera, e não do quintal: assim parecem estar no infinito, como as de verdade.
    let center = scene.camera_position.xyz + direction * STAR_DISTANCE;
    let clip = scene.view_projection * vec4<f32>(center, 1.0);

    // Os cantos andam em pixels, já na tela. A tela vai de -1 a 1, então um pixel vale
    // 2 dividido pelo tamanho dela; vezes w, porque a GPU ainda vai dividir tudo por w.
    let pixel = 2.0 / scene.sky.zw;
    let offset = corner * radius * STAR_REACH * pixel * clip.w;

    var output: StarOutput;
    output.position = clip + vec4<f32>(offset, 0.0, 0.0);
    // No fragment shader, o canto é medido em raios da estrela.
    output.corner = corner * STAR_REACH;
    output.light = star_color(star.w) * brightness * below * night;
    return output;
}

@fragment
fn fs_star(input: StarOutput) -> @location(0) vec4<f32> {
    // Um ponto que se apaga do centro para fora, sem borda dura. Num raio, sobra 30%.
    let glow = exp(-dot(input.corner, input.corner) * 1.2);
    return vec4<f32>(input.light * glow, 1.0);
}
