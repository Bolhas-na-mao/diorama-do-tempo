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
    use web_sys::{Element, HtmlCanvasElement, HtmlInputElement, PointerEvent};
    use winit::{
        event_loop::{EventLoop, EventLoopProxy},
        platform::web::{EventLoopExtWebSys, WindowAttributesExtWebSys},
        window::{Window, WindowAttributes},
    };

    use crate::{App, Field, Message, instruments, sun::Moment, text};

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

    /// Faz os controles da página mandarem mensagens ao loop de eventos.
    pub fn connect_controls(proxy: &EventLoopProxy<Message>) {
        drag("hour-dial", proxy, |x, y, _| {
            Message::Set(Field::Hour, instruments::hour_from(x, y))
        });
        drag("year-chart", proxy, |x, _, width| {
            Message::Set(Field::Day, instruments::day_from(x, width))
        });
        drag_globe(proxy);
        listen("tilt", "input", proxy, || {
            Message::Set(
                Field::Tilt,
                element::<HtmlInputElement>("tilt").value_as_number() as f32,
            )
        });
        listen("play", "click", proxy, || Message::ToggleTime);
        listen("sun-path", "change", proxy, || Message::ToggleSunPath);
    }

    /// Faz um instrumento mandar uma mensagem quando é tocado ou arrastado.
    /// A mensagem recebe a posição do toque, de 0 a 1 nos dois eixos, e a largura do instrumento.
    fn drag(id: &str, proxy: &EventLoopProxy<Message>, message: fn(f32, f32, f32) -> Message) {
        let instrument = element::<Element>(id);
        let target = instrument.clone();
        let proxy = proxy.clone();
        let closure = Closure::<dyn FnMut(PointerEvent)>::new(move |event: PointerEvent| {
            // Só conta com o botão apertado ou o dedo na tela.
            if event.buttons() & 1 == 0 {
                return;
            }
            // O arraste continua sendo deste instrumento mesmo se sair de cima dele.
            if event.type_() == "pointerdown" {
                let _ = target.set_pointer_capture(event.pointer_id());
            }
            let rect = target.get_bounding_client_rect();
            let x = (f64::from(event.client_x()) - rect.left()) / rect.width();
            let y = (f64::from(event.client_y()) - rect.top()) / rect.height();
            let _ = proxy.send_event(message(x as f32, y as f32, rect.width() as f32));
        });
        for name in ["pointerdown", "pointermove"] {
            instrument
                .add_event_listener_with_callback(name, closure.as_ref().unchecked_ref())
                .expect("não foi possível ouvir um instrumento");
        }
        closure.forget();
    }

    /// O globo: na vertical, o toque escolhe a latitude; de lado, gira o planeta embaixo do quintal.
    fn drag_globe(proxy: &EventLoopProxy<Message>) {
        let globe = element::<Element>("globe");
        let target = globe.clone();
        let proxy = proxy.clone();
        // Onde o dedo estava no último evento, para saber quanto ele andou de lado.
        // A closure guarda esse valor entre uma chamada e outra, e muda ele: por isso é FnMut.
        let mut last_x: Option<f32> = None;
        let closure = Closure::<dyn FnMut(PointerEvent)>::new(move |event: PointerEvent| {
            if event.buttons() & 1 == 0 {
                last_x = None;
                return;
            }
            if event.type_() == "pointerdown" {
                let _ = target.set_pointer_capture(event.pointer_id());
                last_x = None;
            }
            let rect = target.get_bounding_client_rect();
            let x = ((f64::from(event.client_x()) - rect.left()) / rect.width()) as f32;
            let y = ((f64::from(event.client_y()) - rect.top()) / rect.height()) as f32;

            let latitude = instruments::latitude_from(y);
            let _ = proxy.send_event(Message::Set(Field::Latitude, latitude));
            if let Some(last) = last_x {
                let _ = proxy.send_event(Message::Spin(instruments::spin_from(x - last)));
            }
            last_x = Some(x);
        });
        for name in ["pointerdown", "pointermove"] {
            globe
                .add_event_listener_with_callback(name, closure.as_ref().unchecked_ref())
                .expect("não foi possível ouvir o globo");
        }
        closure.forget();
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

    /// Mostra o estado atual nos seletores, nos textos e nos botões.
    pub fn show_state(_window: &Window, moment: &Moment, playing: bool, sun_path: bool) {
        element::<Element>("hour-dial").set_inner_html(&instruments::clock(moment));
        element::<Element>("globe").set_inner_html(&instruments::globe(moment));

        // O ano é desenhado na largura que ele tem na tela, para o texto não esticar.
        let year = element::<Element>("year-chart");
        let width = year.client_width() as f32;
        let view_box = format!("0 0 {width} {}", instruments::YEAR_HEIGHT);
        let _ = year.set_attribute("viewBox", &view_box);
        year.set_inner_html(&instruments::year(moment, width));

        element::<HtmlInputElement>("tilt").set_value_as_number(moment.tilt.into());
        for (id, text) in text::describe(moment) {
            element::<Element>(id).set_text_content(Some(&text));
        }

        let play = if playing { "Pausar" } else { "Animar" };
        element::<Element>("play").set_text_content(Some(play));
        element::<HtmlInputElement>("sun-path").set_checked(sun_path);

        // Com o Sol abaixo do horizonte, o texto sobre o céu precisa clarear.
        let night = moment.altitude() < 0.0;
        let _ = element::<Element>("stage")
            .class_list()
            .toggle_with_force("night", night);
    }
}
