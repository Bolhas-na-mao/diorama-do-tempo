mod atmosphere;
mod camera;
mod color;
mod cube;
mod gpu;
// Os instrumentos só existem na página, mas os testes rodam no desktop.
#[cfg(any(target_arch = "wasm32", test))]
mod instruments;
#[cfg(any(target_arch = "wasm32", test))]
mod land;
mod mesh;
mod platform;
mod round;
mod scene;
mod shadow;
mod shape;
mod star;
mod stars;
mod sun;
mod sun_path;
mod text;
mod vertex;
mod yard;

use std::sync::Arc;

use winit::{
    application::ApplicationHandler,
    dpi::PhysicalPosition,
    event::{
        ElementState, KeyEvent, MouseButton, MouseScrollDelta, Touch, TouchPhase, WindowEvent,
    },
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    keyboard::{KeyCode, PhysicalKey},
    window::WindowId,
};

use gpu::Gpu;

/// O que chega ao loop de eventos vindo de fora dele.
/// No desktop não há página, e só a primeira mensagem é usada.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub enum Message {
    /// A GPU ficou pronta. Ela vem numa Box para a mensagem não ocupar o tamanho dela inteira.
    Ready(Box<Gpu>),
    /// Um instrumento mudou um campo do momento.
    Set(Field, f32),
    /// O globo foi arrastado de lado: gira o planeta, em graus.
    Spin(f32),
    /// O botão de animar foi apertado.
    ToggleTime,
    /// A opção do caminho do Sol mudou.
    ToggleSunPath,
}

/// Os campos do momento que a bancada muda.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub enum Field {
    Day,
    Hour,
    Latitude,
    Longitude,
    Tilt,
}

struct App {
    /// Um canal para mandar mensagens ao loop de eventos.
    proxy: EventLoopProxy<Message>,
    /// O aplicativo começa sem janela: o sistema avisa quando ela pode ser criada.
    gpu: Option<Gpu>,
    /// Onde o mouse está, em pixels.
    cursor: PhysicalPosition<f64>,
    /// Se o botão esquerdo está apertado.
    dragging: bool,
    /// O dedo que está girando a câmera, se houver: qual é e onde está.
    finger: Option<(u64, PhysicalPosition<f64>)>,
}

impl ApplicationHandler<Message> for App {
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
            let _ = proxy.send_event(Message::Ready(Box::new(gpu)));
        });
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, message: Message) {
        match message {
            Message::Ready(gpu) => {
                gpu.request_redraw();
                platform::connect_controls(&self.proxy);
                self.gpu = Some(*gpu);
            }
            Message::Set(field, value) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.set(field, value);
                }
            }
            Message::Spin(degrees) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.spin(degrees);
                }
            }
            Message::ToggleTime => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.toggle_time();
                }
            }
            Message::ToggleSunPath => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.toggle_sun_path();
                }
            }
        }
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
            // A roda do mouse aproxima e afasta. Ela chega em "linhas" ou, no touchpad, em pixels.
            WindowEvent::MouseWheel { delta, .. } => {
                let amount = match delta {
                    MouseScrollDelta::LineDelta(_, lines) => lines * 0.1,
                    MouseScrollDelta::PixelDelta(pixels) => pixels.y as f32 * 0.002,
                };
                gpu.zoom(amount);
            }
            // Um dedo na tela gira a câmera como o mouse. Os outros dedos são ignorados.
            WindowEvent::Touch(Touch {
                id,
                phase,
                location,
                ..
            }) => match (phase, self.finger) {
                (TouchPhase::Started, None) => self.finger = Some((id, location)),
                (TouchPhase::Moved, Some((finger, last))) if finger == id => {
                    gpu.drag(location.x - last.x, location.y - last.y);
                    self.finger = Some((id, location));
                }
                (TouchPhase::Ended | TouchPhase::Cancelled, Some((finger, _))) if finger == id => {
                    self.finger = None;
                }
                _ => {}
            },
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
        finger: None,
    };
    platform::run_app(event_loop, app);
}
