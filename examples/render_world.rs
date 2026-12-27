//! Печатает экран карты — для быстрой проверки вёрстки.
fn main() {
    use petworld::ui::app::{App, Screen};
    let _ = Screen::World;
    let mut gs = petworld::game::GameState::new("Тест");
    gs.eggs.clear();
    gs.last_tick = petworld::time::now_secs();
    let mut app = App::new(gs, "x.save".into());
    app.autosave = false;
    app.tui = false;
    for screen in [Screen::World, Screen::Home, Screen::Kitchen, Screen::Deals] {
        app.screen = screen;
        println!("{}", app.render());
    }
}
