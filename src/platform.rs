//! O que muda entre o desktop e o navegador. O resto do código é igual nos dois.

use winit::window::{Window, WindowAttributes};

#[cfg(not(target_arch = "wasm32"))]
pub use desktop::*;
#[cfg(target_arch = "wasm32")]
pub use web::*;

fn base_attributes() -> WindowAttributes {
    Window::default_attributes().with_title("Diorama do Tempo")
}

#[cfg(not(target_arch = "wasm32"))]
mod desktop {
    use winit::{
        event_loop::{EventLoop, EventLoopProxy},
        window::{Window, WindowAttributes},
    };

    use crate::{App, Message, sun::Moment, text};

    pub fn init_logging() {
        env_logger::init();
    }

    pub fn window_attributes() -> WindowAttributes {
        super::base_attributes()
    }

    /// Espera a tarefa terminar.
    pub fn run_async(task: impl Future<Output = ()> + 'static) {
        pollster::block_on(task);
    }

    /// Só volta quando a janela fecha.
    pub fn run_app(event_loop: EventLoop<Message>, mut app: App) {
        event_loop
            .run_app(&mut app)
            .expect("o loop de eventos falhou");
    }

    /// No desktop não há controles na tela, só as teclas.
    pub fn connect_controls(_proxy: &EventLoopProxy<Message>) {}

    /// Sem página, os textos aparecem no título da janela.
    pub fn show_state(window: &Window, moment: &Moment, _playing: bool, _sun_path: bool) {
        let texts = text::describe(moment).map(|(_, text)| text);
        window.set_title(&format!("Diorama do Tempo · {}", texts.join(" · ")));
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::{JsCast, closure::Closure};
    use web_sys::{Element, HtmlCanvasElement, HtmlInputElement};
    use winit::{
        event_loop::{EventLoop, EventLoopProxy},
        platform::web::{EventLoopExtWebSys, WindowAttributesExtWebSys},
        window::{Window, WindowAttributes},
    };

    use crate::{App, Message, sun::Moment, text};

    /// Mostra os erros do Rust no console do navegador.
    pub fn init_logging() {
        console_error_panic_hook::set_once();
    }

    /// A "janela" é o canvas que já está na página.
    pub fn window_attributes() -> WindowAttributes {
        super::base_attributes().with_canvas(Some(element::<HtmlCanvasElement>("scene")))
    }

    /// Entrega a tarefa ao navegador, que a executa aos poucos.
    pub fn run_async(task: impl Future<Output = ()> + 'static) {
        wasm_bindgen_futures::spawn_local(task);
    }

    /// Entrega o loop ao navegador e volta na hora.
    pub fn run_app(event_loop: EventLoop<Message>, app: App) {
        event_loop.spawn_app(app);
    }

    /// Procura um elemento da página pelo id, já com o tipo certo.
    fn element<T: JsCast>(id: &str) -> T {
        web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(id))
            .and_then(|element| element.dyn_into().ok())
            .unwrap_or_else(|| panic!("a página não tem o elemento #{id} esperado"))
    }

    /// Os ids dos seletores na página, um para cada campo do momento.
    const SLIDERS: [&str; 4] = ["day", "hour", "latitude", "tilt"];

    /// Faz os controles da página mandarem mensagens ao loop de eventos.
    pub fn connect_controls(proxy: &EventLoopProxy<Message>) {
        // Qualquer seletor que mude manda o momento inteiro, lido da página.
        for id in SLIDERS {
            listen(id, "input", proxy, || Message::SetMoment(read_moment()));
        }
        listen("play", "click", proxy, || Message::ToggleTime);
        listen("sun-path", "change", proxy, || Message::ToggleSunPath);
    }

    /// Faz um elemento mandar uma mensagem sempre que o evento acontecer.
    fn listen(id: &str, event: &str, proxy: &EventLoopProxy<Message>, message: fn() -> Message) {
        let proxy = proxy.clone();
        let closure = Closure::<dyn FnMut()>::new(move || {
            let _ = proxy.send_event(message());
        });
        element::<Element>(id)
            .add_event_listener_with_callback(event, closure.as_ref().unchecked_ref())
            .expect("não foi possível ouvir um elemento da página");
        // O navegador vai chamar a função para sempre: ela não pode ser apagada no fim daqui.
        closure.forget();
    }

    /// Monta o momento com os valores dos seletores.
    fn read_moment() -> Moment {
        let value = |id| element::<HtmlInputElement>(id).value_as_number() as f32;
        Moment {
            day: value("day"),
            hour: value("hour"),
            latitude: value("latitude"),
            tilt: value("tilt"),
        }
    }

    /// Mostra o estado atual nos seletores, nos textos e nos botões.
    pub fn show_state(_window: &Window, moment: &Moment, playing: bool, sun_path: bool) {
        let values = [moment.day, moment.hour, moment.latitude, moment.tilt];
        for (id, value) in SLIDERS.iter().zip(values) {
            element::<HtmlInputElement>(id).set_value_as_number(value.into());
        }

        for (id, text) in text::describe(moment) {
            element::<Element>(id).set_text_content(Some(&text));
        }

        let play = if playing { "Pausar" } else { "Animar" };
        element::<Element>("play").set_text_content(Some(play));
        element::<HtmlInputElement>("sun-path").set_checked(sun_path);
    }
}
