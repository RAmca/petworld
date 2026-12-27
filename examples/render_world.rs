//! Печатает экраны — для быстрой проверки вёрстки.
use petworld::battle::BattleKind;
use petworld::ui::app::{App, Screen};

fn main() {
    let mut gs = petworld::game::GameState::new("Тест");
    gs.eggs.clear();
    gs.last_tick = petworld::time::now_secs();
    let now = gs.last_tick;
    let pick = |el| {
        petworld::data::SPECIES
            .iter()
            .position(|s| s.element == el)
            .unwrap()
    };
    let mk = |gs: &mut petworld::game::GameState, el, lvl, name: &str| {
        let id = gs.new_id();
        let mut pet = petworld::pet::Pet::new(id, pick(el), [7, 6, 5, 8], now);
        pet.level = lvl;
        pet.stage = 4;
        pet.nickname = name.into();
        pet.bond = 80.0;
        pet.refresh_abilities();
        gs.pets.push(pet);
        id
    };
    let a = mk(&mut gs, petworld::element::Element::Fire, 40, "Искорка");
    let b = mk(&mut gs, petworld::element::Element::Water, 38, "Волна");
    gs.squads[0].members = vec![a, b];
    gs.start_battle(3, BattleKind::Mobs, now).unwrap();
    let mut app = App::new(gs, "x.save".into());
    app.autosave = false;
    app.tui = false;
    {
        let screen = Screen::Battle;
        app.screen = screen;
        println!("{}", app.render());
    }
}
