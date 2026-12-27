//! Точка входа: разбор аргументов, загрузка сохранения и запуск интерфейса.

use std::path::PathBuf;
use std::process::ExitCode;

use petworld::data::items::{Potion, Resource};
use petworld::data::species::Rarity;
use petworld::egg::Egg;
use petworld::element::Element;
use petworld::expedition::Expedition;
use petworld::game::{GameState, Squad};
use petworld::pet::Pet;
use petworld::save::{default_save_path, load_game, save_exists, save_game};
use petworld::ui::app::App;
use petworld::ui::fmt;

const HELP: &str = "\
PetWorld — тамагочи-RPG в терминале.

Использование:
  petworld [опции]

Опции:
  --save <путь>   путь к файлу сохранения (по умолчанию ./save/petworld.save)
  --new           начать новую игру в профиле (старое сохранение → .bak)
  --no-color      отключить ANSI-цвета
  --no-clear      не очищать экран между командами
  --classic       обычный построчный ввод (без мыши и мгновенных клавиш)
  --demo          напечатать примеры экранов и выйти
  --self-test [N] прогнать N шагов автотеста (по умолчанию 300)
  -h, --help      эта справка
  -V, --version   версия

При запуске показывается меню: продолжить, профили (три сохранения в save/),
проверка обновлений на GitHub. Внутри игры: цифры — выбор, буквы — действия,
«?» — помощь, «q» — выход.
Прогресс сохраняется автоматически после каждой команды.
";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{} {}", fmt::c("Ошибка:", fmt::RED), err);
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut save_path = default_save_path();
    let mut explicit_save = false;
    let mut fresh = false;
    let mut demo = false;
    let mut self_test: Option<u64> = None;
    let mut no_color = false;
    let mut no_clear = false;
    let mut classic = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!("{}", HELP);
                return Ok(());
            }
            "-V" | "--version" => {
                println!("PetWorld {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--save" => {
                i += 1;
                let path = args.get(i).ok_or("--save требует путь к файлу")?;
                save_path = PathBuf::from(path);
                explicit_save = true;
            }
            "--new" => fresh = true,
            "--demo" => demo = true,
            "--self-test" => {
                let n = args.get(i + 1).and_then(|v| v.parse::<u64>().ok());
                if n.is_some() {
                    i += 1;
                }
                self_test = Some(n.unwrap_or(300));
            }
            "--no-color" | "--plain" => no_color = true,
            "--no-clear" => no_clear = true,
            "--classic" | "--no-mouse" => classic = true,
            other => {
                return Err(format!(
                    "неизвестный аргумент «{}». Попробуйте --help",
                    other
                ))
            }
        }
        i += 1;
    }

    if no_color || std::env::var_os("NO_COLOR").is_some() {
        fmt::set_color(false);
    }

    if let Some(steps) = self_test {
        return run_self_test(steps);
    }

    if demo {
        return print_demo();
    }

    // --- стартовое меню и выбор профиля ---
    let save_dir = PathBuf::from("save");
    let interactive = {
        use std::io::IsTerminal;
        std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
    };
    if !explicit_save {
        save_path = if interactive && !fresh {
            match petworld::start::run(&save_dir, !classic && petworld::ui::tui::supported()) {
                Some(path) => path,
                None => return Ok(()),
            }
        } else if fresh {
            petworld::start::profile_path(&save_dir, petworld::start::last_profile(&save_dir))
        } else {
            petworld::start::profile_path(&save_dir, 1)
        };
    }

    // --- загрузка или новая игра ---
    let gs = if !fresh && save_exists(&save_path) {
        let mut gs = load_game(&save_path)?;
        let now = petworld::time::now_secs();
        let elapsed = now.saturating_sub(gs.last_tick);
        let events = gs.tick(now);
        if elapsed >= 300 {
            let mut report = vec![format!(
                "Вы отсутствовали {}.",
                petworld::time::fmt_len(elapsed)
            )];
            report.extend(events.iter().cloned());
            if report.len() == 1 {
                report.push("С питомцами всё в порядке.".to_string());
            }
            gs.offline_report = report;
        }
        gs
    } else {
        if save_exists(&save_path) {
            let backup = save_path.with_extension("bak");
            std::fs::copy(&save_path, &backup)
                .map_err(|e| format!("не удалось сделать резервную копию: {}", e))?;
        }
        let gs = GameState::new("Странник");
        save_game(&gs, &save_path)?;
        gs
    };

    let mut app = App::new(gs, save_path.clone());
    app.clear_screen = !no_clear;
    let result = if classic { app.run() } else { app.run_tui() };
    result.map_err(|e| format!("терминал: {}", e))?;
    Ok(())
}

fn run_self_test(steps: u64) -> Result<(), String> {
    let report = petworld::sim::run_selftest(steps, 12345)?;
    let text = format!(
        "Автотест: {} шагов…\n\
         Шагов: {}\n\
         Боёв: {} (побед: {})\n\
         Походов: {}\n\
         Вылуплено яиц: {}\n\
         Эволюций: {}\n\
         Питомцев: {} (макс. уровень {}, макс. стадия {}), яиц: {}\n\
         Монет: {}\n",
        steps,
        report.steps,
        report.battles,
        report.battles_won,
        report.expeditions,
        report.eggs_hatched,
        report.evolutions,
        report.pets,
        report.max_level,
        report.max_stage,
        report.eggs,
        report.coins
    );
    use std::io::Write;
    let mut stdout = std::io::stdout();
    match stdout
        .write_all(text.as_bytes())
        .and_then(|_| stdout.flush())
    {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
        Err(err) => Err(format!("вывод: {}", err)),
    }
}

// ------------------------------------------------------------ демо-режим ---

fn demo_state() -> GameState {
    let now = petworld::time::now_secs();
    let mut gs = GameState::new("Странник");
    gs.eggs.clear();
    gs.squads.clear();
    gs.last_tick = now;

    let add_pet = |gs: &mut GameState,
                   element: Element,
                   stage: u8,
                   level: u32,
                   hate: bool,
                   name: &str|
     -> u64 {
        let idx = petworld::data::SPECIES
            .iter()
            .position(|s| s.element == element)
            .unwrap();
        let id = gs.new_id();
        let mut pet = Pet::new(id, idx, [7, 6, 5, 8], now);
        pet.stage = stage;
        pet.level = level;
        pet.hate = hate;
        pet.nickname = name.to_string();
        if hate {
            pet.hate_meter = 71.0;
            pet.bond = 18.0;
        } else {
            pet.bond = 74.0;
            pet.hate_meter = 6.0;
        }
        pet.care.satiety = 63.0;
        pet.care.hydration = 58.0;
        pet.care.joy = 81.0;
        pet.care.hygiene = 74.0;
        pet.care.vigor = 66.0;
        pet.care.health = 92.0;
        pet.refresh_abilities();
        gs.pets.push(pet);
        id
    };

    let blaz = add_pet(&mut gs, Element::Fire, 4, 21, false, "Пламехвост");
    let tide = add_pet(&mut gs, Element::Water, 5, 34, false, "Цунамидух");
    let umbra = add_pet(&mut gs, Element::Dark, 4, 19, true, "Пожиратель");
    let moss = add_pet(&mut gs, Element::Nature, 3, 12, false, "Дубравик");
    let spark = add_pet(&mut gs, Element::Electric, 2, 5, false, "Искрун");
    // легендарная Аврора: на пороге выбора светлой ветки
    let aurora_id = {
        let idx = petworld::data::species_index("light_sun").unwrap();
        let id = gs.new_id();
        let mut pet = Pet::new(id, idx, [9, 8, 8, 7], now);
        pet.stage = 4;
        pet.level = 20;
        pet.bond = 88.0;
        pet.nickname = "Аврора".to_string();
        pet.care.satiety = 85.0;
        pet.care.hydration = 80.0;
        pet.care.joy = 90.0;
        pet.refresh_abilities();
        gs.pets.push(pet);
        id
    };
    let _ = (moss, spark, aurora_id);

    for (id, role) in [
        (blaz, petworld::pet::Role::Warrior),
        (tide, petworld::pet::Role::Hunter),
        (umbra, petworld::pet::Role::Assassin),
        (moss, petworld::pet::Role::Forager),
    ] {
        if let Some(p) = gs.pets.iter_mut().find(|p| p.id == id) {
            p.role = Some(role);
        }
    }
    gs.squads.push(Squad {
        name: "Основной".to_string(),
        members: vec![blaz, tide, umbra],
    });
    gs.squads.push(Squad {
        name: "Сборщики".to_string(),
        members: vec![moss, spark],
    });
    gs.squads[0].members = vec![blaz, tide, umbra];
    gs.active_squad = 0;

    gs.player.inventory.add_coins(1_240);
    for (id, n) in [
        ("beef", 6),
        ("chicken", 4),
        ("carrot", 5),
        ("apple", 4),
        ("rice", 4),
        ("honey", 2),
    ] {
        if let Some(i) = petworld::data::food_index(id) {
            gs.player.inventory.add_food(i, n);
        }
    }
    gs.player.inventory.add_dish(0, 1);
    gs.player.inventory.add_dish(2, 1);
    gs.player.inventory.add(Resource::Water, 9);
    gs.player.inventory.add(Resource::Herb, 5);
    gs.player.inventory.add(Resource::Ore, 3);
    gs.player.inventory.add(Resource::Crystal, 7);
    gs.player.inventory.add(Resource::Essence, 12);
    gs.player.inventory.add_potion(Potion::Medkit, 2);
    gs.player.inventory.add_potion(Potion::Tonic, 1);
    gs.player.inventory.add_potion(Potion::Incubator, 3);
    gs.player.inventory.add_artifact("fang");
    gs.player.inventory.add_artifact("storm_eye");
    gs.player.inventory.add_artifact("dark_thorn");
    if let Some(pet) = gs.pets.iter_mut().find(|p| p.nickname == "Пламехвост") {
        pet.artifact = Some("dark_thorn");
    }
    gs.player.inventory.add_toy("ball");
    gs.player.inventory.add_toy("music");
    gs.player.inventory.add_toy("plush");

    let egg_a = gs.new_id();
    gs.eggs.push(Egg {
        id: egg_a,
        rarity: Rarity::Rare,
        species: 4,
        ivs: [6, 5, 7, 4],
        shiny: false,
        laid_at: now - 1800,
        ready_at: now + 600,
        sex: petworld::pet::Sex::Female,
        lineage: 0.0,
        parents: None,
        parent_names: None,
        fav_category: petworld::data::FoodCategory::Meat,
        fav_item: 0,
        barren: false,
    });
    let egg_b = gs.new_id();
    gs.eggs.push(Egg {
        id: egg_b,
        rarity: Rarity::Epic,
        species: 8,
        ivs: [8, 8, 6, 9],
        shiny: true,
        laid_at: now - 200,
        ready_at: now + 4200,
        sex: petworld::pet::Sex::Male,
        lineage: 0.05,
        parents: None,
        parent_names: None,
        fav_category: petworld::data::FoodCategory::Meat,
        fav_item: 0,
        barren: false,
    });

    let exp1 = gs.new_id();
    gs.expeditions.push(Expedition {
        id: exp1,
        kind: 0,
        dur_idx: 1,
        members: vec![moss, spark],
        started: now - 900,
        seed: 4242,
    });

    gs.stats.battles_won = 17;
    gs.stats.battles_lost = 4;
    gs.stats.eggs_hatched = 9;
    gs.stats.evolutions = 6;
    gs.stats.expeditions = 23;
    gs.stats.coins_earned = 8_400;
    gs.stats.bosses_beaten = vec![0, 1, 2];
    gs.stats.rare_bosses_beaten = vec![0];
    gs.event = Some(petworld::events::WorldEvent {
        kind: 0,
        started: now - 600,
        ends: now + 900,
    });

    gs.shop.ensure_fresh(now);
    gs.log.clear();
    for line in [
        "Победа! +96 монет, +184 опыта, добыча: 4 еды, 2 руды.",
        "Пожиратель вне себя от ярости и применяет Укус тьмы!",
        "Дубравику доступна эволюция!",
        "Аврора, Длань Света повержен!",
        "Найдено яйцо: Древнее яйцо!",
    ] {
        gs.log.push(line.to_string());
    }
    gs
}

fn print_demo() -> Result<(), String> {
    let mut gs = demo_state();
    let mut frames = App::demo_frames(&gs);
    if let Some(frame) = battle_frame(&mut gs) {
        frames.push(("Бой".to_string(), frame));
    }
    let mut text = String::new();
    for (title, frame) in frames {
        text.push_str(&format!("\n===== {} =====\n\n{}\n", title, frame));
    }
    use std::io::Write;
    let mut stdout = std::io::stdout();
    match stdout
        .write_all(text.as_bytes())
        .and_then(|_| stdout.flush())
    {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
        Err(err) => Err(format!("вывод: {}", err)),
    }
}

fn battle_frame(gs: &mut GameState) -> Option<String> {
    let _ = gs.start_battle(
        2,
        petworld::battle::BattleKind::Mobs,
        petworld::time::now_secs(),
    );
    let _ = gs.battle_ability(0);
    let mut app = App::new(gs.clone(), PathBuf::from("demo.save"));
    app.autosave = false;
    app.clear_screen = false;
    app.screen = petworld::ui::app::Screen::Battle;
    Some(app.render())
}
