use std::sync::Arc;

use wgpu::{CurrentSurfaceTexture, util::DeviceExt};
use winit::{dpi::PhysicalSize, window::Window};

use crate::{camera, cube, vertex::Vertex};

/// Azul do Bolhas (#C4EFFF) em valores lineares, que é como a GPU calcula cor.
const BACKGROUND: wgpu::Color = wgpu::Color {
    r: 0.552,
    g: 0.863,
    b: 1.0,
    a: 1.0,
};

/// Tudo o que é preciso para desenhar numa janela.
pub struct Gpu {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,
}

impl Gpu {
    pub async fn new(window: Arc<Window>) -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());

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
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .expect("a GPU recusou a conexão");

        let size = window.inner_size();
        let config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("a GPU não suporta esta janela");
        surface.configure(&device, &config);

        let pipeline = create_pipeline(&device, config.format);

        // Copia o cubo para a memória da GPU.
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("vértices do cubo"),
            contents: bytemuck::cast_slice(&cube::VERTICES),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("índices do cubo"),
            contents: bytemuck::cast_slice(&cube::INDICES),
            usage: wgpu::BufferUsages::INDEX,
        });

        // A matriz da câmera muda com a janela, então o buffer aceita novas cópias.
        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("câmera"),
            contents: bytemuck::bytes_of(&camera_matrix(&config)),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        // Liga o buffer da câmera ao @group(0) @binding(0) do shader.
        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("câmera"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
        });

        window.request_redraw();

        Self {
            window,
            surface,
            config,
            device,
            queue,
            pipeline,
            vertex_buffer,
            index_buffer,
            camera_buffer,
            camera_bind_group,
        }
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        // Uma janela minimizada pode ter tamanho zero, que a GPU não aceita.
        if size.width == 0 || size.height == 0 {
            return;
        }
        self.config.width = size.width;
        self.config.height = size.height;
        self.surface.configure(&self.device, &self.config);
        self.queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::bytes_of(&camera_matrix(&self.config)),
        );
        self.window.request_redraw();
    }

    pub fn render(&mut self) {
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
        let view = frame.texture.create_view(&Default::default());

        // O encoder anota os comandos; nada é executado ainda.
        let mut encoder = self.device.create_command_encoder(&Default::default());

        // Limpa a tela e desenha o cubo.
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("fundo"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(BACKGROUND),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.camera_bind_group, &[]);
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        pass.draw_indexed(0..cube::INDICES.len() as u32, 0, 0..1);
        drop(pass);

        // Agora sim: envia os comandos e mostra o resultado na janela.
        self.queue.submit([encoder.finish()]);
        self.window.pre_present_notify();
        self.queue.present(frame);
    }
}

/// A matriz da câmera no formato que a GPU lê: 4 colunas de 4 números.
fn camera_matrix(config: &wgpu::SurfaceConfiguration) -> [[f32; 4]; 4] {
    camera::view_projection(config.width, config.height).to_cols_array_2d()
}

/// Monta o "programa de desenho": quais shaders usar e como interpretar o resultado.
fn create_pipeline(device: &wgpu::Device, format: wgpu::TextureFormat) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::include_wgsl!("shaders/scene.wgsl"));

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("cena"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(Vertex::LAYOUT)],
        },
        primitive: wgpu::PrimitiveState {
            // Não desenha os triângulos que estão de costas para a câmera.
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}
