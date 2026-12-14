use std::sync::Arc;

use glam::Vec2;
use web_time::Instant;
use wgpu::{CurrentSurfaceTexture, util::DeviceExt};
use winit::{dpi::PhysicalSize, window::Window};

use crate::{
    Field, atmosphere,
    camera::Camera,
    mesh::Mesh,
    platform,
    scene::{Scene, SceneUniform},
    shadow::{self, ShadowMap},
    star::Star,
    stars::STARS,
    sun::Moment,
    sun_path,
    vertex::Vertex,
    yard,
};

/// Azul do Bolhas (#C4EFFF) em valores lineares, que é como a GPU calcula cor.
const BACKGROUND: wgpu::Color = wgpu::Color {
    r: 0.552,
    g: 0.863,
    b: 1.0,
    a: 1.0,
};

/// O momento em que a cena começa: 9h de 11 de dezembro, em São Paulo, no trópico de Capricórnio.
const START: Moment = Moment {
    day: 345.0,
    hour: 9.0,
    latitude: -23.44,
    longitude: -46.6,
    tilt: 23.44,
};

/// Cada pixel do depth buffer é um número de 32 bits.
pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// Quantas amostras cada pixel recebe. 4 é o que toda GPU, e também o WebGL, garante.
const SAMPLES: u32 = 4;

/// Com o tempo correndo, cada segundo na tela é uma hora na cena.
const HOURS_PER_SECOND: f32 = 1.0;

/// Tudo o que é preciso para desenhar numa janela.
pub struct Gpu {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    camera: Camera,
    meshes: Vec<Mesh>,
    color_view: wgpu::TextureView,
    depth_view: wgpu::TextureView,
    shadow_map: ShadowMap,
    moment: Moment,
    /// Se o tempo está correndo.
    playing: bool,
    /// Quando o último quadro foi desenhado.
    last_frame: Instant,
    sun_path: Mesh,
    show_sun_path: bool,
    glow_pipeline: wgpu::RenderPipeline,
    glow_bind_group: wgpu::BindGroup,
    sky_pipeline: wgpu::RenderPipeline,
    sun_pipeline: wgpu::RenderPipeline,
    sun_bind_group: wgpu::BindGroup,
    star_pipeline: wgpu::RenderPipeline,
    star_bind_group: wgpu::BindGroup,
    star_buffer: wgpu::Buffer,
    sky_bind_group: wgpu::BindGroup,
    scene_buffer: wgpu::Buffer,
    scene_bind_group: wgpu::BindGroup,
}

impl Gpu {
    pub async fn new(window: Arc<Window>) -> Self {
        // No navegador, usa WebGPU se houver; senão, WebGL.
        let instance = wgpu::util::new_instance_with_webgpu_detection(
            wgpu::InstanceDescriptor::new_without_display_handle(),
        )
        .await;

        // Surface: a área da janela onde a GPU pode desenhar.
        let surface = instance
            .create_surface(window.clone())
            .expect("não foi possível desenhar nesta janela");

        // Adapter: a placa de vídeo física.
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .expect("nenhuma GPU compatível encontrada");

        let info = adapter.get_info();
        println!("GPU: {} ({:?})", info.name, info.backend);

        // Device cria recursos na GPU; Queue envia trabalho para ela.
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                // Pede só o que o WebGL também oferece, exceto no tamanho da imagem.
                required_limits: wgpu::Limits::downlevel_webgl2_defaults()
                    .using_resolution(adapter.limits()),
                ..Default::default()
            })
            .await
            .expect("a GPU recusou a conexão");

        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("a GPU não suporta esta janela");
        // O navegador não converte as cores para sRGB sozinho: pedimos uma view que converta.
        config.view_formats.push(config.format.add_srgb_suffix());
        surface.configure(&device, &config);

        let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/scene.wgsl"));
        let format = config.format.add_srgb_suffix();
        let pipeline = create_pipeline(&device, &shader, format, "fs_main");
        let glow_pipeline = create_pipeline(&device, &shader, format, "fs_glow");
        // O céu fica atrás de tudo: passa sempre no teste de profundidade.
        let sky_pipeline = create_sky_layer_pipeline(
            &device,
            &shader,
            format,
            "sky",
            &[],
            wgpu::CompareFunction::Always,
            None,
        );
        // As estrelas ficam no fundo, logo depois do céu, e a luz delas se soma a ele.
        let star_pipeline = create_sky_layer_pipeline(
            &device,
            &shader,
            format,
            "star",
            &[Some(Star::LAYOUT)],
            wgpu::CompareFunction::Always,
            Some(ADD),
        );
        // O Sol fica escondido atrás do quintal, mas sua luz se soma ao céu.
        let sun_pipeline = create_sky_layer_pipeline(
            &device,
            &shader,
            format,
            "sun",
            &[],
            wgpu::CompareFunction::Less,
            Some(ADD),
        );

        let camera = Camera::default();
        let moment = START;

        // Monta o quintal e o copia para a memória da GPU.
        let yard = yard::build();
        let meshes = vec![Mesh::new(&device, &yard.vertices, &yard.indices)];

        let path = sun_path::build(&moment);
        let sun_path = Mesh::new(&device, &path.vertices, &path.indices);

        let color_view = create_target(&device, &config, format, "cor");
        let depth_view = create_target(&device, &config, DEPTH_FORMAT, "profundidade");

        // A câmera se move, então o buffer aceita novas cópias.
        let scene_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("valores da cena"),
            contents: bytemuck::bytes_of(&scene_uniform(
                &camera,
                &config,
                &moment,
                window.scale_factor() as f32,
            )),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let shadow_map = ShadowMap::new(&device, &shader, &scene_buffer);

        // Liga cada recurso ao seu @binding no @group(0) do shader.
        let scene_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("valores da cena"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: scene_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&shadow_map.view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&shadow_map.sampler),
                },
            ],
        });

        // O caminho do Sol e o céu só usam os valores da cena.
        let glow_bind_group = scene_only_bind_group(&device, &glow_pipeline, &scene_buffer);
        let sky_bind_group = scene_only_bind_group(&device, &sky_pipeline, &scene_buffer);
        let sun_bind_group = scene_only_bind_group(&device, &sun_pipeline, &scene_buffer);
        let star_bind_group = scene_only_bind_group(&device, &star_pipeline, &scene_buffer);

        // As estrelas vão uma vez para a GPU e nunca mudam: é o céu que gira.
        let star_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("estrelas"),
            contents: bytemuck::cast_slice(&STARS),
            usage: wgpu::BufferUsages::VERTEX,
        });

        Self {
            window,
            surface,
            config,
            device,
            queue,
            pipeline,
            camera,
            meshes,
            color_view,
            depth_view,
            shadow_map,
            moment,
            playing: false,
            last_frame: Instant::now(),
            sun_path,
            show_sun_path: true,
            glow_pipeline,
            glow_bind_group,
            sky_pipeline,
            sun_pipeline,
            sun_bind_group,
            star_pipeline,
            star_bind_group,
            star_buffer,
            sky_bind_group,
            scene_buffer,
            scene_bind_group,
        }
    }

    pub fn request_redraw(&self) {
        self.window.request_redraw();
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        // Uma janela minimizada pode ter tamanho zero, que a GPU não aceita.
        if size.width == 0 || size.height == 0 {
            return;
        }
        self.config.width = size.width;
        self.config.height = size.height;
        self.surface.configure(&self.device, &self.config);
        let format = self.config.format.add_srgb_suffix();
        self.color_view = create_target(&self.device, &self.config, format, "cor");
        self.depth_view = create_target(&self.device, &self.config, DEPTH_FORMAT, "profundidade");
        self.update_scene();
        self.window.request_redraw();
    }

    /// Gira a câmera. Arrastar por toda a altura da janela dá meia-volta.
    pub fn drag(&mut self, dx: f64, dy: f64) {
        let degrees_per_pixel = 180.0 / self.config.height as f32;
        // O cenário segue o mouse, então a câmera vai para o lado oposto.
        self.camera.orbit(
            -dx as f32 * degrees_per_pixel,
            dy as f32 * degrees_per_pixel,
        );
        self.update_scene();
        self.window.request_redraw();
    }

    /// Aproxima ou afasta a câmera. Valores positivos aproximam.
    pub fn zoom(&mut self, amount: f32) {
        // Cada passo muda a distância numa proporção: o zoom parece igual de perto e de longe.
        self.camera.zoom((-amount).exp());
        self.update_scene();
        self.window.request_redraw();
    }

    /// Mostra ou esconde o caminho do Sol.
    pub fn toggle_sun_path(&mut self) {
        self.show_sun_path = !self.show_sun_path;
        self.window.request_redraw();
    }

    /// Faz o tempo correr ou parar.
    pub fn toggle_time(&mut self) {
        self.playing = !self.playing;
        // Sem isso, o primeiro passo contaria todo o tempo em que a cena ficou parada.
        self.last_frame = Instant::now();
        self.window.request_redraw();
    }

    /// Avança a hora conforme o tempo que passou desde o último quadro.
    fn advance_time(&mut self) {
        let now = Instant::now();
        let seconds = now.duration_since(self.last_frame).as_secs_f32();
        self.last_frame = now;
        if !self.playing {
            return;
        }

        // Como set_moment pede um novo quadro, a animação continua no próximo.
        let hour = self.moment.hour + seconds * HOURS_PER_SECOND;
        self.set_moment(self.moment.at_hour(hour));
    }

    /// Muda um campo do momento.
    pub fn set(&mut self, field: Field, value: f32) {
        let mut moment = self.moment;
        match field {
            Field::Day => moment.day = value,
            Field::Hour => moment.hour = value,
            Field::Latitude => moment.latitude = value,
            Field::Tilt => moment.tilt = value,
            // A longitude dá a volta: passar de 180 a leste é chegar a -180, a oeste.
            Field::Longitude => moment.longitude = (value + 180.0).rem_euclid(360.0) - 180.0,
        }
        self.set_moment(moment);
    }

    /// Gira o planeta embaixo do quintal: soma graus à longitude.
    pub fn spin(&mut self, degrees: f32) {
        self.set(Field::Longitude, self.moment.longitude + degrees);
    }

    /// Muda o momento da cena e redesenha.
    fn set_moment(&mut self, moment: Moment) {
        // O caminho não depende da hora: só é refeito se o resto mudou.
        if moment.at_hour(0.0) != self.moment.at_hour(0.0) {
            let path = sun_path::build(&moment);
            self.sun_path = Mesh::new(&self.device, &path.vertices, &path.indices);
        }
        // Depois das 24h, volta para 0h do mesmo dia.
        self.moment = moment.at_hour(moment.hour % 24.0);
        self.update_scene();
        self.window.request_redraw();
    }

    /// Envia à GPU os valores atuais da cena.
    fn update_scene(&self) {
        let scene = scene_uniform(
            &self.camera,
            &self.config,
            &self.moment,
            self.window.scale_factor() as f32,
        );
        self.queue
            .write_buffer(&self.scene_buffer, 0, bytemuck::bytes_of(&scene));
    }

    pub fn render(&mut self) {
        self.advance_time();

        // Pega a próxima imagem em que podemos desenhar.
        let frame = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(frame) | CurrentSurfaceTexture::Suboptimal(frame) => {
                frame
            }
            CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                self.window.request_redraw();
                return;
            }
            CurrentSurfaceTexture::Timeout => {
                self.window.request_redraw();
                return;
            }
            CurrentSurfaceTexture::Occluded => return,
            CurrentSurfaceTexture::Lost | CurrentSurfaceTexture::Validation => {
                eprintln!("não foi possível obter a imagem da janela");
                return;
            }
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.config.format.add_srgb_suffix()),
            ..Default::default()
        });

        // O encoder anota os comandos; nada é executado ainda.
        let mut encoder = self.device.create_command_encoder(&Default::default());

        // Primeiro a cena vista do Sol, para saber o que está na sombra.
        self.shadow_map.draw(&mut encoder, &self.meshes);

        // Desenha com várias amostras por pixel; no fim, a média de cada pixel vai para a janela.
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("fundo"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.color_view,
                depth_slice: None,
                resolve_target: Some(&view),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(BACKGROUND),
                    // As amostras não são mais necessárias depois da média.
                    store: wgpu::StoreOp::Discard,
                },
            })],
            // 1 é a maior distância possível: no início, nada está na frente de nada.
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        // Primeiro o céu, atrás de tudo: um triângulo, três vértices.
        pass.set_pipeline(&self.sky_pipeline);
        pass.set_bind_group(0, &self.sky_bind_group, &[]);
        pass.draw(0..3, 0..1);

        // Depois as estrelas: o mesmo quadrado de 6 vértices, uma vez para cada estrela.
        pass.set_pipeline(&self.star_pipeline);
        pass.set_bind_group(0, &self.star_bind_group, &[]);
        pass.set_vertex_buffer(0, self.star_buffer.slice(..));
        pass.draw(0..6, 0..STARS.len() as u32);

        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.scene_bind_group, &[]);
        for mesh in &self.meshes {
            mesh.draw(&mut pass);
        }
        if self.show_sun_path {
            pass.set_pipeline(&self.glow_pipeline);
            pass.set_bind_group(0, &self.glow_bind_group, &[]);
            self.sun_path.draw(&mut pass);
        }

        // Por último, o Sol: a mistura soma a luz dele ao que já foi desenhado.
        pass.set_pipeline(&self.sun_pipeline);
        pass.set_bind_group(0, &self.sun_bind_group, &[]);
        pass.draw(0..6, 0..1);
        drop(pass);

        // Agora sim: envia os comandos e mostra o resultado na janela.
        self.queue.submit([encoder.finish()]);
        self.window.pre_present_notify();
        self.queue.present(frame);

        platform::show_state(&self.window, &self.moment, self.playing, self.show_sun_path);
    }
}

/// Calcula os valores da cena: a visão da câmera e a posição do Sol.
fn scene_uniform(
    camera: &Camera,
    config: &wgpu::SurfaceConfiguration,
    moment: &Moment,
    scale_factor: f32,
) -> SceneUniform {
    let to_sun = moment.sun_direction();
    let (camera_right, camera_up) = camera.axes();
    Scene {
        view_projection: camera.view_projection(config.width, config.height),
        camera_position: camera.eye(config.width, config.height),
        sun_view_projection: shadow::sun_view_projection(to_sun),
        camera_right,
        camera_up,
        to_sun,
        sun_position: to_sun * sun_path::RADIUS,
        sunlight: atmosphere::sunlight(to_sun),
        ambient: atmosphere::ambient(to_sun),
        sidereal_angle: moment.sidereal_angle(),
        latitude: moment.latitude.to_radians(),
        // A janela mede em pixels da tela; dividir pela densidade dá os pixels do CSS.
        screen: Vec2::new(config.width as f32, config.height as f32) / scale_factor,
    }
    .to_uniform()
}

/// Cria uma imagem do tamanho da janela, com várias amostras por pixel.
/// Serve para as cores e para o depth buffer, que guarda distâncias.
fn create_target(
    device: &wgpu::Device,
    config: &wgpu::SurfaceConfiguration,
    format: wgpu::TextureFormat,
    label: &str,
) -> wgpu::TextureView {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: config.width,
            height: config.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: SAMPLES,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    texture.create_view(&Default::default())
}

/// Liga só os valores da cena, para os shaders que não usam o mapa de sombra.
fn scene_only_bind_group(
    device: &wgpu::Device,
    pipeline: &wgpu::RenderPipeline,
    scene_buffer: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("valores da cena"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: scene_buffer.as_entire_binding(),
        }],
    })
}

/// Soma a cor nova à que já está na tela, como a luz faz quando se junta.
const ADD: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent::REPLACE,
};

/// Um pipeline para as camadas do céu: o fundo, as estrelas e o disco do Sol.
/// Os cantos saem do próprio shader, pelo número de cada vértice; o buffer, se houver,
/// traz um item por instância. Elas mudam nos shaders, na profundidade e na mistura.
fn create_sky_layer_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    format: wgpu::TextureFormat,
    name: &str,
    buffers: &[Option<wgpu::VertexBufferLayout>],
    depth_compare: wgpu::CompareFunction,
    blend: Option<wgpu::BlendState>,
) -> wgpu::RenderPipeline {
    let vertex = format!("vs_{name}");
    let fragment = format!("fs_{name}");
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(name),
        layout: None,
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some(&vertex),
            compilation_options: Default::default(),
            buffers,
        },
        primitive: Default::default(),
        // O pass tem depth buffer, então o pipeline precisa declará-lo. Mas nenhum
        // dos dois grava distância: o que vier depois não fica escondido por eles.
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(depth_compare),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: SAMPLES,
            ..Default::default()
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(&fragment),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// Monta o "programa de desenho": quais shaders usar e como interpretar o resultado.
fn create_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    format: wgpu::TextureFormat,
    fragment: &str,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("cena"),
        layout: None,
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(Vertex::LAYOUT)],
        },
        primitive: wgpu::PrimitiveState {
            // Não desenha os triângulos que estão de costas para a câmera.
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
        },
        // Só desenha o pixel se ele estiver mais perto que o anterior.
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        // Precisa bater com as imagens em que o pipeline desenha.
        multisample: wgpu::MultisampleState {
            count: SAMPLES,
            ..Default::default()
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fragment),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}
