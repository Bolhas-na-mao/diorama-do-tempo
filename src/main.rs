mod camera;
mod color;
mod cube;
mod gpu;
mod mesh;
mod platform;
mod round;
mod scene;
mod shadow;
mod shape;
mod sun;
mod sun_path;
mod vertex;
mod yard;

use std::sync::Arc;

use winit::{
    application::ApplicationHandler,
    dpi::PhysicalPosition,
    event::{ElementState, KeyEvent, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    keyboard::{KeyCode, PhysicalKey},
    window::WindowId,
};

use gpu::Gpu;

struct App {
    /// Um canal para mandar a GPU ao loop de eventos quando ela ficar pronta.
    proxy: EventLoopProxy<Gpu>,
    /// O aplicativo começa sem janela: o sistema avisa quando ela pode ser criada.
    gpu: Option<Gpu>,
    /// Onde o mouse está, em pixels.
    cursor: PhysicalPosition<f64>,
    /// Se o botão esquerdo está apertado.
    dragging: bool,
}

impl ApplicationHandler<Gpu> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        let window = event_loop
            .create_window(platform::window_attributes())
            .expect("não foi possível criar a janela");

        // No navegador não dá para parar e esperar: a GPU avisa quando estiver pronta.
        let proxy = self.proxy.clone();
        platform::run_async(async move {
            let gpu = Gpu::new(Arc::new(window)).await;
            // Só falha se o aplicativo já fechou, e aí não há o que fazer.
            let _ = proxy.send_event(gpu);
        });
    }

    /// A GPU ficou pronta.
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, gpu: Gpu) {
        gpu.request_redraw();
        self.gpu = Some(gpu);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(gpu) = &mut self.gpu else { return };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => gpu.resize(size),
            WindowEvent::RedrawRequested => gpu.render(),
            // A tecla C mostra ou esconde o caminho do Sol.
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(KeyCode::KeyC),
                        state: ElementState::Pressed,
                        repeat: false,
                        ..
                    },
                ..
            } => gpu.toggle_sun_path(),
            // A barra de espaço faz o tempo correr ou parar.
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(KeyCode::Space),
                        state: ElementState::Pressed,
                        repeat: false,
                        ..
                    },
                ..
            } => gpu.toggle_time(),
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => self.dragging = state.is_pressed(),
            WindowEvent::CursorMoved { position, .. } => {
                if self.dragging {
                    gpu.drag(position.x - self.cursor.x, position.y - self.cursor.y);
                }
                self.cursor = position;
            }
            _ => {}
        }
    }
}

fn main() {
    platform::init_logging();

    let event_loop = EventLoop::with_user_event()
        .build()
        .expect("não foi possível iniciar o loop de eventos");
    let app = App {
        proxy: event_loop.create_proxy(),
        gpu: None,
        cursor: PhysicalPosition::default(),
        dragging: false,
    };
    platform::run_app(event_loop, app);
}
