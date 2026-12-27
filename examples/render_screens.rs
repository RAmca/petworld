//! Печатает экраны по именам аргументов — для проверки вёрстки.
//!
//! `cargo run --quiet --example render_screens -- world trip pets`
use petworld::ui::app::{App, Screen};

fn main() {
    let mut gs = petworld::game::GameState::new("Тест");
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

    let mut app = App::new(gs, "x.save".into());
    app.autosave = false;

    let args: Vec<String> = std::env::args().skip(1).collect();
    let names: Vec<&str> = if args.is_empty() {
        vec!["world", "trip", "trippets"]
    } else {
        args.iter().map(|s| s.as_str()).collect()
    };
    for name in names {
        // походы: три шага сборки показываются отдельными именами
        if let Some(rest) = name.strip_prefix("trip") {
            app.screen = Screen::Expeditions;
            if let Ok(step) = rest.parse::<usize>() {
                for _ in 0..step.saturating_sub(1) {
                    app.handle("1");
                }
            }
            println!("===== {name} =====\n{}", app.render());
            continue;
        }
        let screen = match name {
            "world" => Screen::World,
            "zones" => Screen::Zones,
            "trip" => Screen::Expeditions,
            "home" => Screen::Home,
            "storage" => Screen::Storage,
            "kitchen" => Screen::Kitchen,
            "deals" => Screen::Deals,
            "main" => Screen::Main,
            "pets" => Screen::Pets,
            "help" => Screen::Help,
            other => {
                eprintln!("неизвестный экран: {other}");
                continue;
            }
        };
        app.screen = screen;
        println!("===== {name} =====\n{}", app.render());
    }
}
