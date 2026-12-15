use super::*;
use wasm_bindgen::prelude::*;
use winit::platform::web::{EventLoopExtWebSys, WindowAttributesExtWebSys};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = virajRaceBytes)]
    pub fn race_bytes(name: &str) -> Vec<u8>;
    #[wasm_bindgen(js_name = virajRaceReady)]
    fn race_ready(route: usize, player: usize, a: usize, b: usize, c: usize) -> bool;
    #[wasm_bindgen(js_name = virajAudio)]
    pub fn audio(params: &[f32], music: f32, voice: f32, file: &str, trim: f32, next: &str) -> f32;
    #[wasm_bindgen(js_name = virajSpeak)]
    pub fn speak(samples: &[f32]);
    #[wasm_bindgen(js_name = virajReady)]
    pub fn ready();
    #[wasm_bindgen(js_name = virajPreview953)]
    fn preview_953() -> bool;
    #[wasm_bindgen(js_name = virajTurns)]
    fn turns() -> bool;
    #[wasm_bindgen(js_name=virajNight)]
    fn night() -> bool;
    #[wasm_bindgen(js_name=virajStage)]
    fn stage_number() -> usize;
    #[wasm_bindgen(js_name=virajCar)]
    fn car_number() -> usize;
    #[wasm_bindgen(js_name = virajZoom)]
    pub fn zoom(on: bool);
}

pub type Pending = std::rc::Rc<std::cell::RefCell<Option<Display>>>;

pub fn start(app: &App, el: &ActiveEventLoop) {
    let canvas = web_sys::window()
        .unwrap()
        .document()
        .unwrap()
        .get_element_by_id("game")
        .unwrap()
        .dyn_into()
        .unwrap();
    let window = Arc::new(
        el.create_window(Window::default_attributes().with_canvas(Some(canvas)))
            .unwrap(),
    );
    let assets = app.assets.clone();
    let pending = app.pending.clone();
    wasm_bindgen_futures::spawn_local(async move {
        let display = Display::init(window.clone(), &assets).await;
        *pending.borrow_mut() = Some(display);
        window.request_redraw();
    });
}

#[wasm_bindgen]
pub fn run(pack: Vec<u8>) {
    console_error_panic_hook::set_once();
    snowdrop::files::mount(&pack).unwrap();
    drop(pack);
    let mut assets = assets::load(std::path::Path::new("art"), None).unwrap();
    swim::install(&mut assets.sprites);
    let mut g = Game::new(&assets);
    g.night = night();
    let stage = stage_number();
    if (1..=track::STAGES.len()).contains(&stage) {
        g.road = track::Road::stage(stage - 1);
    }
    let car = car_number();
    if (1..=physics::CARS.len()).contains(&car) {
        g.selected = car - 1;
    }
    if turns() {
        if !(1..=physics::CARS.len()).contains(&car) {
            g.selected = 4;
        }
        g.start_turns(&assets, g.selected);
        zoom(true);
    } else if preview_953() {
        g.selected = 4;
        g.traffic = false;
        g.start(&assets);
    }
    EventLoop::new().unwrap().spawn_app(App::new(assets, g));
}

pub fn grid_ready(g: &Game) -> bool {
    if g.mode == Mode::Garage {
        return race_ready(255, 255, 255, 255, 255);
    }
    let id = |i: usize| g.rivals.get(i).map_or(255, |r| r.id);
    race_ready(g.road.route, g.selected, id(0), id(1), id(2))
}
