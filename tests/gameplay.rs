//! Интеграционные тесты: игра проходит полный цикл без интерфейса.

use petworld::data::items::{Potion, Resource, EXPEDITION_DURATIONS};
use petworld::data::species::Rarity;
use petworld::egg::Egg;
use petworld::element::Element;
use petworld::game::{GameState, MAX_EGGS};
use petworld::pet::{stage_name, Pet};
use petworld::save::{from_save, to_save};
use petworld::ui::app::App;
use petworld::ui::art;
use petworld::ui::fmt;
use petworld::ui::Screen;

fn fresh_game() -> GameState {
    let mut gs = GameState::new("Интеграция");
    gs.eggs.clear();
    gs
}

fn add_pet(gs: &mut GameState, element: Element, level: u32, stage: u8) -> u64 {
    let idx = petworld::data::SPECIES
        .iter()
        .position(|s| s.element == element)
        .unwrap();
    let id = gs.new_id();
    let mut pet = Pet::new(id, idx, [6, 6, 6, 6], gs.last_tick);
    pet.level = level;
    pet.stage = stage;
    pet.refresh_abilities();
    gs.pets.push(pet);
    id
}

#[test]
fn egg_to_battle_to_expedition_to_save() {
    let mut gs = GameState::new("Полный цикл");
    let now = gs.eggs[0].ready_at + 5;
    let egg_id = gs.eggs[0].id;

    // яйцо вылупляется
    gs.hatch_egg(egg_id, now).unwrap();
    assert_eq!(gs.pets.len(), 1);
    let pet_id = gs.pets[0].id;

    // отряд
    gs.squad_add(pet_id).unwrap();
    assert_eq!(gs.squad_ids(), vec![pet_id]);

    // качаем до эволюции
    for _ in 0..8 {
        gs.player.inventory.add_food(0, 1);
        gs.player.inventory.add_food(10, 1);
        gs.player.inventory.add(Resource::Water, 2);
        gs.player.inventory.add_coins(30);
        gs.train(pet_id).unwrap();
    }
    assert!(gs.pets[0].level >= 4, "должен докачаться до эволюции");
    gs.pets[0].battles_won = 3;
    gs.pets[0].born_at = now.saturating_sub(6 * 3600);
    gs.player.inventory.add(Resource::Core, 10);
    gs.evolve_pet(pet_id).unwrap();
    assert_eq!(gs.pets[0].stage, 3);

    // бой
    gs.pets[0].care.vigor = 80.0;
    gs.pets[0].care.health = 90.0;
    let now2 = now + 10;
    gs.start_battle(0, petworld::battle::BattleKind::Mobs, now2)
        .unwrap();
    let mut guard = 0;
    while gs
        .battle
        .as_ref()
        .map(|b| b.finished.is_none())
        .unwrap_or(false)
        && guard < 100
    {
        gs.battle_ability(0).unwrap();
        guard += 1;
    }
    assert!(gs.battle.as_ref().unwrap().finished.is_some());
    assert!(gs.battle_rewards_applied);
    gs.close_battle();

    // поход
    gs.player.inventory.add(Resource::Food, 5);
    gs.player.inventory.add(Resource::Water, 5);
    gs.pets[0].care.satiety = 80.0;
    gs.pets[0].care.hydration = 80.0;
    let now3 = now2 + 10;
    gs.start_expedition(0, 0, vec![pet_id], now3).unwrap();
    let exp_id = gs.expeditions[0].id;
    let later = now3 + EXPEDITION_DURATIONS[0].0;
    let report = gs.claim_expedition(exp_id, later).unwrap();
    assert!(report.contains("Поход завершён"));

    // сохранение и загрузка
    let text = to_save(&gs);
    let back = from_save(&text).unwrap();
    assert_eq!(back.pets.len(), gs.pets.len());
    assert_eq!(back.pets[0].stage, 3);
    assert_eq!(back.pets[0].level, gs.pets[0].level);
    assert_eq!(back.squad_ids(), gs.squad_ids());
}

#[test]
fn hate_path_changes_everything() {
    let mut gs = fresh_game();
    let id = add_pet(&mut gs, Element::Light, 10, 3);
    {
        let pet = gs.pet_mut(id).unwrap();
        pet.care.satiety = 5.0;
        pet.care.hydration = 5.0;
        pet.care.hygiene = 5.0;
        pet.care.joy = 10.0;
        pet.neglect_secs = pet.hate_trigger_secs as f64 + 1.0;
        pet.bond = 10.0;
    }
    let start = gs.last_tick;
    gs.tick(start + 3600);
    let pet = gs.pet(id).unwrap();
    assert!(pet.hate, "запущение должно уводить в злую ветку");
    assert!(pet.knows("light_hate"));
    assert!(pet.chaos_chance() > 0.0);
    assert_eq!(pet.display_name(), "Меркнущий");
}

#[test]
fn neglect_leads_to_sickness_and_bond_loss() {
    let mut gs = fresh_game();
    let id = add_pet(&mut gs, Element::Toxic, 8, 3);
    {
        let pet = gs.pet_mut(id).unwrap();
        pet.care.satiety = 5.0;
        pet.care.hydration = 5.0;
        pet.care.hygiene = 5.0;
        pet.bond = 60.0;
    }
    let start = gs.last_tick;
    for h in 0..26 {
        gs.tick(start + (h + 1) * 3600);
    }
    let pet = gs.pet(id).unwrap();
    assert!(pet.sick, "питомец должен заболеть");
    assert!(pet.hate_meter > 10.0);
    assert!(pet.care.health < 50.0);
}

#[test]
fn offline_progress_is_capped_but_expeditions_complete() {
    let mut gs = fresh_game();
    let id = add_pet(&mut gs, Element::Earth, 10, 3);
    gs.pets[0].care.satiety = 100.0;
    gs.pets[0].care.hydration = 100.0;
    gs.pets[0].care.joy = 100.0;
    let start = gs.last_tick;
    gs.start_expedition(1, 0, vec![id], start).unwrap();
    // сутки оффлайна
    let events = gs.tick(start + 24 * 3600);
    assert!(!events.is_empty());
    let pet = gs.pet(id).unwrap();
    assert!(pet.care.satiety >= 0.0 && pet.care.satiety < 100.0);
    // поход завершился по времени, его можно забрать
    let exp_id = gs.expeditions[0].id;
    assert!(gs.claim_expedition(exp_id, start + 24 * 3600).is_ok());
}

#[test]
fn shop_is_stable_across_save_and_load() {
    let mut gs = fresh_game();
    let now = petworld::time::now_secs();
    gs.shop.ensure_fresh(now);
    let before: Vec<String> = gs.shop.hourly.iter().map(|o| o.name.clone()).collect();
    let back = from_save(&to_save(&gs)).unwrap();
    let after: Vec<String> = back.shop.hourly.iter().map(|o| o.name.clone()).collect();
    assert_eq!(before, after);
}

#[test]
fn eggs_from_wild_fill_incubator_and_hatch() {
    let mut gs = fresh_game();
    let now = gs.last_tick;
    for _ in 0..3 {
        let id = gs.next_egg_id();
        let egg = Egg::new(id, Rarity::Common, &mut gs.rng, now, &[], 1.0);
        gs.add_egg(egg).unwrap();
    }
    assert_eq!(gs.eggs.len(), 3);
    let egg = gs.eggs[0].clone();
    let id = egg.id;
    gs.hatch_egg(id, now + 8 * 3600).unwrap();
    assert_eq!(gs.pets.len(), 1);
    assert_eq!(gs.pets[0].species, egg.species);
}

#[test]
fn incubator_capacity_is_enforced() {
    let mut gs = fresh_game();
    let now = gs.last_tick;
    for _ in 0..MAX_EGGS {
        let id = gs.next_egg_id();
        let egg = Egg::new(id, Rarity::Common, &mut gs.rng, now, &[], 1.0);
        gs.add_egg(egg).unwrap();
    }
    let id = gs.next_egg_id();
    let egg = Egg::new(id, Rarity::Common, &mut gs.rng, now, &[], 1.0);
    assert!(gs.add_egg(egg).is_err());
}

#[test]
fn abilities_can_be_upgraded_with_resources() {
    let mut gs = fresh_game();
    let id = add_pet(&mut gs, Element::Fire, 5, 2);
    gs.player.inventory.add(Resource::Essence, 50);
    gs.player.inventory.add(Resource::Crystal, 50);
    let before = gs.pet(id).unwrap().abilities[0].level;
    gs.upgrade_ability(id, 0).unwrap();
    assert_eq!(gs.pet(id).unwrap().abilities[0].level, before + 1);
    for _ in 0..10 {
        let _ = gs.upgrade_ability(id, 0);
    }
    assert_eq!(gs.pet(id).unwrap().abilities[0].level, 5);
}

#[test]
fn ui_renders_all_screens_without_panic() {
    fmt::set_color(false);
    let mut gs = fresh_game();
    let fire = add_pet(&mut gs, Element::Fire, 12, 3);
    let water = add_pet(&mut gs, Element::Water, 20, 4);
    let dark = add_pet(&mut gs, Element::Dark, 24, 4);
    gs.squads[0].members = vec![fire, water];
    gs.player.inventory.add(Resource::Crystal, 4);
    gs.player.inventory.add(Resource::Essence, 6);
    gs.player.inventory.add_toy("ball");
    gs.player.inventory.add_potion(Potion::Medkit, 2);
    let laid = gs.last_tick;
    let egg_id = gs.new_id();
    gs.eggs.push(petworld::egg::Egg {
        id: egg_id,
        rarity: petworld::data::Rarity::Rare,
        species: 1,
        ivs: [3, 3, 3, 3],
        shiny: true,
        laid_at: laid,
        ready_at: laid + 600,
        sex: petworld::pet::Sex::Female,
        lineage: 0.0,
        parents: None,
        parent_names: None,
        fav_category: petworld::data::FoodCategory::Meat,
        fav_item: 0,
        barren: false,
    });
    gs.start_expedition(0, 0, vec![dark], gs.last_tick).unwrap();
    gs.shop.ensure_fresh(gs.last_tick);

    let screens = vec![
        Screen::Main,
        Screen::Pets,
        Screen::PetDetail(fire),
        Screen::Squad,
        Screen::World,
        Screen::Zones,
        Screen::Expeditions,
        Screen::Trek,
        Screen::Mail,
        Screen::Chronicle,
        Screen::Feed(fire),
        Screen::Home,
        Screen::Shop,
        Screen::Incubator,
        Screen::Storage,
        Screen::Kitchen,
        Screen::Deals,
        Screen::Help,
    ];
    let mut app = App::new(gs.clone(), "test.save".into());
    app.autosave = false;
    app.clear_screen = false;
    let width = fmt::width();
    for screen in screens {
        app.screen = screen;
        let rendered = app.render();
        for line in rendered.lines() {
            assert!(
                fmt::visible_len(line) <= width,
                "строка длиннее экрана ({} > {}): {:?}",
                fmt::visible_len(line),
                width,
                line
            );
        }
    }
    // экран боя тоже должен рисоваться
    gs.start_battle(0, petworld::battle::BattleKind::Mobs, gs.last_tick)
        .unwrap();
    app.gs = gs;
    app.screen = Screen::Battle;
    let rendered = app.render();
    assert!(rendered.contains("Ваш ход"));
    fmt::set_color(true);
}

/// Кадр обязан помещаться в терминал на любой вменяемой ширине.
///
/// Ровно этот дефект был в багрепорте: на окне в 66 колонок кадр рисовался
/// шириной 64 плюс колонка хроники, терминал переносил строки, и левая часть
/// интерфейса уезжала под правую.
#[test]
fn frame_fits_terminal_at_any_width() {
    fmt::set_color(false);
    let mut gs = fresh_game();
    let fire = add_pet(&mut gs, Element::Fire, 12, 3);
    let water = add_pet(&mut gs, Element::Water, 20, 4);
    gs.squads[0].members = vec![fire, water];
    for pet in gs.pets.iter_mut() {
        pet.asleep = true;
    }
    // хроника не пустая: именно она в баге вылезала поверх левой части кадра
    for i in 0..6 {
        gs.chronicle.say_now(
            1_000 + i * petworld::chronicle::MIN_GAP,
            Some("Искра"),
            "проверяет, не осталось ли чего в миске",
            petworld::chronicle::Kind::World,
            petworld::pet::Mood::Asleep,
            Some("(сквозь сон)"),
        );
    }
    let mut app = App::new(gs, "test.save".into());
    app.autosave = false;
    app.clear_screen = false;

    let screens = [
        Screen::Main,
        Screen::Pets,
        Screen::PetDetail(fire),
        Screen::World,
        Screen::Zones,
        Screen::Expeditions,
        Screen::Trek,
        Screen::Mail,
        Screen::Chronicle,
        Screen::Home,
        Screen::Kitchen,
        Screen::Shop,
        Screen::Altar,
        Screen::Help,
    ];
    for cols in [66usize, 70, 80, 104, 120, 130, 160] {
        let width = fmt::width_for(cols);
        app.chronicle_w = if cols >= 130 {
            46
        } else if cols >= 104 {
            34
        } else {
            0
        };
        for screen in screens.clone() {
            app.screen = screen.clone();
            let rendered = app.render_at(width);
            for line in rendered.lines() {
                let len = fmt::visible_len(line);
                assert!(
                    len <= width,
                    "{}: строка {len} шире кадра {width} (окно {cols}): {line:?}",
                    screen_name(&screen)
                );
            }
        }
    }
    fmt::set_color(true);
}

fn screen_name(screen: &Screen) -> String {
    format!("{screen:?}")
}

#[test]
fn every_stage_art_renders() {
    for element in Element::ALL {
        let idx = petworld::data::SPECIES
            .iter()
            .position(|s| s.element == element)
            .unwrap();
        for stage in 2..=5 {
            let mut pet = Pet::new(1, idx, [0; 4], 0);
            pet.stage = stage;
            let art = art::sprite(&pet);
            assert!(
                !art.is_empty(),
                "нет арта для {} стадии {}",
                element.name(),
                stage_name(stage)
            );
        }
    }
}

#[test]
fn artifacts_boost_stats_and_are_unique() {
    let mut gs = fresh_game();
    let id = add_pet(&mut gs, Element::Metal, 12, 3);
    let before = gs.pet(id).unwrap().stats();
    assert!(
        gs.equip_artifact(id, "fang").is_err(),
        "нельзя надеть не найденную реликвию"
    );
    gs.player.inventory.add_artifact("fang");
    gs.equip_artifact(id, "fang").unwrap();
    let after = gs.pet(id).unwrap().stats();
    assert!(after.atk > before.atk);
    assert!(after.spd > before.spd);
    assert!(gs.pet(id).unwrap().crit_bonus() >= 0.0);

    // ту же реликвию нельзя надеть на второго питомца
    let second = add_pet(&mut gs, Element::Fire, 12, 3);
    assert!(gs.equip_artifact(second, "fang").is_err());
    // снимаем — и теперь можно
    gs.unequip_artifact(id).unwrap();
    gs.equip_artifact(second, "fang").unwrap();
}

#[test]
fn artifact_survives_save_load() {
    let mut gs = fresh_game();
    let id = add_pet(&mut gs, Element::Light, 15, 3);
    gs.player.inventory.add_artifact("light_tear");
    gs.equip_artifact(id, "light_tear").unwrap();
    let back = from_save(&to_save(&gs)).unwrap();
    assert!(back.player.inventory.has_artifact("light_tear"));
    assert_eq!(back.pets[0].artifact, Some("light_tear"));
    assert!(back.pets[0].stats().hp > 0);
}

#[test]
fn rare_expeditions_can_find_artifacts() {
    let mut gs = fresh_game();
    let mut found = 0;
    for i in 0..200u64 {
        let id = gs.new_id();
        let mut pet = Pet::new(id, 0, [5, 5, 5, 5], gs.last_tick);
        pet.level = 20;
        pet.stage = 4;
        pet.refresh_abilities();
        gs.pets.push(pet);
        let now = gs.last_tick + i * 10;
        gs.start_expedition(5, 2, vec![id], now).unwrap();
        let exp_id = gs.expeditions.last().unwrap().id;
        let report = gs.claim_expedition(exp_id, now + 4 * 3600 + 1).unwrap();
        if report.contains("реликвия") {
            found += 1;
        }
        gs.pets.retain(|p| p.id != id);
        gs.squad_remove(id).ok();
    }
    assert!(found > 0, "реликвии должны иногда находиться в руинах");
    assert!(
        found < 150,
        "реликвии не должны падать слишком часто: {}",
        found
    );
}

#[test]
fn failed_training_does_not_spend_resources() {
    let mut gs = fresh_game();
    let id = add_pet(&mut gs, Element::Fire, 5, 2);
    gs.pets[0].asleep = true;
    let food = gs.player.inventory.count(Resource::Food);
    let water = gs.player.inventory.count(Resource::Water);
    let coins = gs.player.inventory.coins;
    assert!(gs.train(id).is_err());
    assert_eq!(gs.player.inventory.count(Resource::Food), food);
    assert_eq!(gs.player.inventory.count(Resource::Water), water);
    assert_eq!(gs.player.inventory.coins, coins);
}

#[test]
fn expedition_members_are_deduplicated() {
    let mut gs = fresh_game();
    let id = add_pet(&mut gs, Element::Water, 8, 3);
    gs.start_expedition(0, 0, vec![id, id, id], gs.last_tick)
        .unwrap();
    assert_eq!(gs.expeditions[0].members.len(), 1);
}

#[test]
fn pet_in_expedition_cannot_fight() {
    let mut gs = fresh_game();
    let id = add_pet(&mut gs, Element::Earth, 8, 3);
    gs.squad_add(id).unwrap();
    gs.start_expedition(0, 0, vec![id], gs.last_tick).unwrap();
    let err = gs
        .start_battle(0, petworld::battle::BattleKind::Mobs, gs.last_tick)
        .unwrap_err();
    assert!(err.contains("поход"), "сообщение: {}", err);
}

fn add_species(gs: &mut GameState, id: &str, level: u32, stage: u8) -> u64 {
    let idx = petworld::data::species_index(id).expect("вид существует");
    let pid = gs.new_id();
    let mut pet = Pet::new(pid, idx, [6, 6, 6, 6], gs.last_tick);
    pet.stage = stage;
    pet.level = level;
    pet.refresh_abilities();
    gs.pets.push(pet);
    pid
}

#[test]
fn altar_breeds_an_egg_and_costs_resources() {
    let mut gs = fresh_game();
    let a = add_pet(&mut gs, Element::Fire, 20, 4);
    let b = add_pet(&mut gs, Element::Water, 20, 4);
    gs.player.inventory.add(Resource::Crystal, 20);
    gs.player.inventory.add(Resource::Essence, 20);
    let now = gs.last_tick;
    let crystals = gs.player.inventory.count(Resource::Crystal);
    let msg = gs.breed(a, b, now).unwrap();
    assert!(msg.contains("Алтарь"));
    assert_eq!(gs.eggs.len(), 1);
    assert_eq!(gs.player.inventory.count(Resource::Crystal), crystals - 8);
    // повторный ритуал — на перерыве
    let crystals2 = gs.player.inventory.count(Resource::Crystal);
    assert!(gs.breed(a, b, now + 60).is_err());
    assert_eq!(gs.player.inventory.count(Resource::Crystal), crystals2);
    // а через три часа можно снова
    assert!(gs
        .breed(a, b, now + petworld::game::BREED_COOLDOWN + 1)
        .is_ok());
}

#[test]
fn altar_requires_adult_pets() {
    let mut gs = fresh_game();
    let a = add_pet(&mut gs, Element::Fire, 20, 4);
    let b = add_pet(&mut gs, Element::Water, 20, 3);
    gs.player.inventory.add(Resource::Crystal, 20);
    gs.player.inventory.add(Resource::Essence, 20);
    let err = gs.breed(a, b, gs.last_tick).unwrap_err();
    assert!(err.contains("юн"), "сообщение: {}", err);
}

#[test]
fn ritual_starts_an_event_for_a_chosen_element() {
    let mut gs = fresh_game();
    gs.player.inventory.add(Resource::Crystal, 20);
    gs.player.inventory.add(Resource::Essence, 20);
    gs.player.inventory.add_coins(1_000);
    let now = gs.last_tick;
    gs.summon_event(Element::Ice, now).unwrap();
    let ev = gs.event.expect("событие активно");
    assert!(ev.is_active(now));
    assert!(ev.boosts(Element::Ice));
    assert!(gs.event_bonus().active);
    // повторный ритуал во время события запрещён
    assert!(gs.summon_event(Element::Fire, now + 60).is_err());
    assert!(ev.remaining(now) > 0);
}

#[test]
fn legendary_pet_chooses_light_branch() {
    let mut gs = fresh_game();
    let id = add_species(&mut gs, "light_sun", 20, 4);
    gs.player.inventory.add(Resource::Crystal, 20);
    gs.player.inventory.add(Resource::Essence, 20);
    gs.player.inventory.add(Resource::Core, 30);
    gs.pets[0].battles_won = 20;
    gs.pets[0].born_at = gs.last_tick.saturating_sub(40 * 3600);
    assert!(gs.evolution_needs_choice(id));
    assert!(gs.evolve_pet(id).is_err(), "нужен выбор ветки");
    let options = gs.branch_options(id);
    assert!(options.contains(&Element::Love));
    gs.evolve_pet_with(id, Some(Element::Love)).unwrap();
    let pet = gs.pet(id).unwrap();
    assert_eq!(pet.stage, 5);
    assert_eq!(pet.element(), Element::Love);
    assert_eq!(pet.base_element(), Element::Light);
    // после смены стихии набор пересобран из приёмов новой стихии
    assert!(!pet.abilities.is_empty());
    assert!(
        pet.abilities.iter().all(|a| a.def().element == Element::Love
            || a.def().species == Some(pet.species)),
        "приёмы новой стихии"
    );
    assert!(!pet.knows("light_ray"), "старые приёмы ушли");
    // сохранение сохраняет ветку
    let back = from_save(&to_save(&gs)).unwrap();
    assert_eq!(back.pets[0].variant, Some(Element::Love));
    assert_eq!(back.pets[0].element(), Element::Love);
}

#[test]
fn rare_boss_is_harder_and_gives_egg_more_often() {
    let mut gs = fresh_game();
    let a = add_pet(&mut gs, Element::Light, 30, 5);
    let b = add_pet(&mut gs, Element::Fire, 30, 5);
    let c = add_pet(&mut gs, Element::Water, 30, 5);
    gs.squads[0].members = vec![a, b, c];
    gs.start_battle(7, petworld::battle::BattleKind::RareBoss, gs.last_tick)
        .unwrap();
    let battle = gs.battle.as_ref().unwrap();
    assert!(battle.rare_boss);
    assert_eq!(battle.kind, petworld::battle::BattleKind::RareBoss);
    assert!(battle.egg_chance >= 5.0, "у редкого босса шанс яйца выше");
}

#[test]
fn events_survive_save_and_restore() {
    let mut gs = fresh_game();
    gs.player.inventory.add(Resource::Crystal, 20);
    gs.player.inventory.add(Resource::Essence, 20);
    gs.player.inventory.add_coins(1_000);
    gs.summon_event(Element::Sound, gs.last_tick).unwrap();
    let back = from_save(&to_save(&gs)).unwrap();
    assert!(back.event.is_some());
    assert!(back.event.unwrap().boosts(Element::Sound));
}

#[test]
fn new_elements_have_species_and_abilities() {
    for element in [Element::Sound, Element::Blood, Element::Ice] {
        let sp = petworld::data::species_by_element(element);
        assert!(!sp.is_empty(), "нет вида для {}", element.name());
        let abilities = petworld::data::species_abilities(element);
        assert_eq!(abilities.len(), 4, "у {} не 4 приёма", element.name());
        assert!(petworld::data::hate_ability_for(element).is_some());
    }
}

#[test]
fn ui_renders_altar_branch_and_all_new_screens() {
    fmt::set_color(false);
    let mut gs = fresh_game();
    let a = add_species(&mut gs, "light_sun", 20, 4);
    let b = add_pet(&mut gs, Element::Fire, 20, 4);
    gs.player.inventory.add(Resource::Crystal, 9);
    gs.player.inventory.add(Resource::Essence, 9);
    let egg_id = gs.new_id();
    let laid = gs.last_tick;
    gs.eggs.push(petworld::egg::Egg {
        id: egg_id,
        rarity: petworld::data::Rarity::Epic,
        species: 3,
        ivs: [4, 4, 4, 4],
        shiny: false,
        laid_at: laid,
        ready_at: laid + 3600,
        sex: petworld::pet::Sex::Female,
        lineage: 0.0,
        parents: None,
        parent_names: None,
        fav_category: petworld::data::FoodCategory::Meat,
        fav_item: 0,
        barren: false,
    });
    gs.event = Some(petworld::events::WorldEvent {
        kind: 0,
        started: gs.last_tick,
        ends: gs.last_tick + 900,
    });
    let mut app = App::new(gs.clone(), "test.save".into());
    app.autosave = false;
    app.clear_screen = false;
    let width = fmt::width();
    for screen in [
        Screen::Main,
        Screen::Pets,
        Screen::PetDetail(a),
        Screen::Squad,
        Screen::Zones,
        Screen::Expeditions,
        Screen::Shop,
        Screen::Incubator,
        Screen::Storage,
        Screen::Feed(a),
        Screen::Altar,
        Screen::Branch(a),
        Screen::Help,
    ] {
        app.screen = screen;
        let rendered = app.render();
        for line in rendered.lines() {
            assert!(
                fmt::visible_len(line) <= width,
                "строка длиннее экрана ({} > {}): {:?}",
                fmt::visible_len(line),
                width,
                line
            );
        }
    }
    assert!(app.gs.event.is_some());
    let _ = b;
    fmt::set_color(true);
}

fn adult(gs: &mut GameState, element: Element, sex: petworld::pet::Sex) -> u64 {
    let id = add_pet(gs, element, 20, 4);
    let born = gs.last_tick.saturating_sub(40 * 3600);
    if let Some(p) = gs.pet_mut(id) {
        p.sex = sex;
        p.born_at = born;
    }
    id
}

#[test]
fn altar_needs_opposite_sexes() {
    let mut gs = fresh_game();
    let a = adult(&mut gs, Element::Fire, petworld::pet::Sex::Male);
    let b = adult(&mut gs, Element::Water, petworld::pet::Sex::Male);
    gs.player.inventory.add(Resource::Crystal, 20);
    gs.player.inventory.add(Resource::Essence, 20);
    let err = gs.breed(a, b, gs.last_tick).unwrap_err();
    assert!(err.contains("разнопол"), "{}", err);
}

#[test]
fn altar_forbids_parents_siblings_and_third_child() {
    let mut gs = fresh_game();
    gs.player.inventory.add(Resource::Crystal, 200);
    gs.player.inventory.add(Resource::Essence, 200);
    let father = adult(&mut gs, Element::Fire, petworld::pet::Sex::Male);
    let mother = adult(&mut gs, Element::Water, petworld::pet::Sex::Female);
    let now = gs.last_tick;

    // родитель и ребёнок
    let child = adult(&mut gs, Element::Earth, petworld::pet::Sex::Female);
    if let Some(p) = gs.pet_mut(child) {
        p.parents = Some((father, mother));
    }
    let err = gs.breed(father, child, now).unwrap_err();
    assert!(err.contains("родитель"), "{}", err);

    // брат и сестра
    let sibling = adult(&mut gs, Element::Air, petworld::pet::Sex::Male);
    if let Some(p) = gs.pet_mut(sibling) {
        p.parents = Some((father, mother));
    }
    let err = gs.breed(sibling, child, now).unwrap_err();
    assert!(err.contains("брат"), "{}", err);

    // двое детей на пару — и всё
    gs.eggs.clear();
    gs.breed(father, mother, now).unwrap();
    let after_first = gs.breeding_ready_at;
    gs.breed(father, mother, after_first).unwrap();
    let err = gs
        .breed(
            father,
            mother,
            after_first + petworld::game::BREED_COOLDOWN + 1,
        )
        .unwrap_err();
    assert!(err.contains("двух детей"), "{}", err);
}

#[test]
fn barren_egg_hatches_into_nothing() {
    let mut gs = fresh_game();
    let egg_id = gs.new_id();
    gs.eggs.push(petworld::egg::Egg {
        id: egg_id,
        rarity: petworld::data::Rarity::Rare,
        species: 3,
        ivs: [3, 3, 3, 3],
        shiny: false,
        laid_at: gs.last_tick,
        ready_at: gs.last_tick,
        sex: petworld::pet::Sex::Female,
        lineage: 0.0,
        parents: None,
        parent_names: None,
        fav_category: petworld::data::FoodCategory::Meat,
        fav_item: 0,
        barren: true,
    });
    let id = gs.eggs[0].id;
    let msg = gs.hatch_egg(id, gs.last_tick).unwrap();
    assert!(msg.contains("пустым"), "{}", msg);
    assert!(gs.pets.is_empty());
}

#[test]
fn children_inherit_lineage() {
    let mut gs = fresh_game();
    gs.player.inventory.add(Resource::Crystal, 50);
    gs.player.inventory.add(Resource::Essence, 50);
    let a = adult(&mut gs, Element::Light, petworld::pet::Sex::Male);
    let b = adult(&mut gs, Element::Love, petworld::pet::Sex::Female);
    if let Some(p) = gs.pet_mut(a) {
        p.lineage = 0.1;
    }
    if let Some(p) = gs.pet_mut(b) {
        p.lineage = 0.2;
    }
    gs.breed(a, b, gs.last_tick).unwrap();
    let egg = gs.eggs.last().unwrap();
    assert!(
        (egg.lineage - 0.19).abs() < 0.001,
        "lineage {}",
        egg.lineage
    );
    assert!(egg.parents.is_some());
    assert!(egg.parent_names.is_some());
}

#[test]
fn favorite_food_gives_more_joy() {
    let mut gs = fresh_game();
    let id = add_pet(&mut gs, Element::Fire, 5, 2);
    if let Some(p) = gs.pet_mut(id) {
        p.fav_category = petworld::data::FoodCategory::Sweets;
        p.fav_item = 44; // пирожное
    }
    let fav = 44usize;
    let other = 45usize; // конфета: та же категория, но не любимая
    gs.player.inventory.add_food(fav, 1);
    gs.player.inventory.add_food(other, 1);
    if let Some(p) = gs.pet_mut(id) {
        p.care.joy = 10.0;
    }
    let joy0 = gs.pet(id).unwrap().care.joy;
    gs.feed_food(id, other).unwrap();
    let joy_other = gs.pet(id).unwrap().care.joy - joy0;
    let joy1 = gs.pet(id).unwrap().care.joy;
    gs.feed_food(id, fav).unwrap();
    let joy_fav = gs.pet(id).unwrap().care.joy - joy1;
    assert!(
        joy_fav > joy_other,
        "любимое должно радовать сильнее: {} vs {}",
        joy_fav,
        joy_other
    );
}

#[test]
fn kitchen_cooks_dishes() {
    let mut gs = fresh_game();
    // рецепт «Сытное рагу» — говядина, картофель и морковь
    for id in ["beef", "potato", "carrot"] {
        let idx = petworld::data::food_index(id).unwrap();
        gs.player.inventory.add_food(idx, 1);
    }
    gs.cook(0).unwrap();
    assert_eq!(gs.player.inventory.dish_count(0), 1);
    let id = add_pet(&mut gs, Element::Fire, 5, 2);
    let joy = gs.pet(id).unwrap().care.joy;
    gs.feed_dish(id, 0).unwrap();
    assert!(gs.pet(id).unwrap().care.joy > joy);
}

#[test]
fn expedition_brings_food_for_the_kitchen() {
    let mut gs = fresh_game();
    let id = add_pet(&mut gs, Element::Nature, 20, 3);
    let now = gs.last_tick;
    gs.start_expedition(0, 1, vec![id], now).unwrap();
    let exp_id = gs.expeditions[0].id;
    let finish = now + EXPEDITION_DURATIONS[1].0 + 5;
    gs.last_tick = finish;
    gs.expeditions[0].started = now;
    gs.claim_expedition(exp_id, finish).unwrap();
    let foods: u32 = (0..petworld::data::FOODS.len())
        .map(|i| gs.player.inventory.food_count(i))
        .sum();
    assert!(foods >= 3, "поход должен принести продукты, а принёс {}", foods);
}

#[test]
fn favourite_dish_gives_more_joy_than_plain_food() {
    let mut gs = fresh_game();
    let id = add_pet(&mut gs, Element::Fire, 10, 2);
    let dish = gs.pet(id).unwrap().fav_dish as usize;
    gs.player.inventory.add_dish(dish, 1);
    let before = gs.pet(id).unwrap().care.joy;
    gs.feed_dish(id, dish).unwrap();
    let with_dish = gs.pet(id).unwrap().care.joy - before;
    assert!(with_dish >= 14.0, "любимое блюдо должно радовать сильнее, +{}", with_dish);
}

#[test]
fn hated_food_raises_hate_meter() {
    let mut gs = fresh_game();
    let id = add_pet(&mut gs, Element::Dark, 10, 2);
    let hated = gs.pet(id).unwrap().hate_item as usize;
    gs.player.inventory.add_food(hated, 1);
    let before = gs.pet(id).unwrap().hate_meter;
    gs.feed_food(id, hated).unwrap();
    let after = gs.pet(id).unwrap().hate_meter;
    assert!(after > before, "ненавистная еда должна растить ненависть");
}

#[test]
fn own_abilities_are_unique_per_species() {
    use petworld::data::own_abilities;
    use std::collections::HashSet;
    let mut seen = HashSet::new();
    for idx in 0..petworld::data::SPECIES.len() {
        let own = own_abilities(idx);
        assert_eq!(own.len(), 3, "у вида {} должно быть три личных приёма", idx);
        for a in own {
            assert!(seen.insert(a.id), "приём {} встречается у двух видов", a.id);
        }
    }
}

#[test]
fn cooking_eats_food_and_gives_a_dish() {
    let mut gs = fresh_game();
    for id in ["beef", "potato", "carrot"] {
        let idx = petworld::data::food_index(id).unwrap();
        gs.player.inventory.add_food(idx, 1);
    }
    let count_foods = |gs: &GameState| -> u32 {
        (0..petworld::data::FOODS.len())
            .map(|i| gs.player.inventory.food_count(i))
            .sum()
    };
    let foods_before = count_foods(&gs);
    let dishes_before = gs.player.inventory.dish_count(0);
    gs.cook(0).unwrap();
    assert_eq!(
        count_foods(&gs),
        foods_before - 3,
        "рецепт съедает ровно свои ингредиенты"
    );
    assert_eq!(gs.player.inventory.dish_count(0), dishes_before + 1);
}

/// Новичок проходит первый поход одними клавишами: 1 → 2 → Enter → 1.
#[test]
fn newbie_sends_first_expedition_with_keys_only() {
    let mut gs = GameState::new("Новичок");
    let a = add_pet(&mut gs, Element::Fire, 10, 3);
    gs.squads[0].members = vec![a];
    let mut app = App::new(gs, "test.save".into());
    app.autosave = false;
    app.tui = true;
    app.screen = Screen::Expeditions;

    // шаг 1: маршрут «Луговые тропы» цифрой
    app.handle("1");
    assert_eq!(app.trip_step, petworld::ui::app::TripStep::Duration);
    assert_eq!(app.trip_route, 0);

    // шаг 2: длительность «средняя» цифрой
    app.handle("2");
    assert_eq!(app.trip_step, petworld::ui::app::TripStep::Pets);
    assert_eq!(app.trip_dur, 1);

    // шаг 3: отметить первого питомца и отправить
    app.handle("1");
    assert_eq!(app.trip_members.len(), 1);
    app.handle("");
    assert_eq!(app.gs.expeditions.len(), 1);
    // форма сбросилась для следующего похода
    assert_eq!(app.trip_step, petworld::ui::app::TripStep::Route);
    assert!(app.trip_members.is_empty());
}

/// Нажатие `n` на экране походов открывает ввод, а не падает с ошибкой.
#[test]
fn pressing_n_opens_input_mode() {
    let mut gs = fresh_game();
    let a = add_pet(&mut gs, Element::Water, 8, 3);
    gs.squads[0].members = vec![a];
    let mut app = App::new(gs, "test.save".into());
    app.autosave = false;
    app.tui = true;
    app.screen = Screen::Expeditions;

    app.on_event_for_test(petworld::ui::tui::Event::Key(
        petworld::ui::tui::Key::Char('n'),
    ));
    assert!(app.input_mode, "n должна открыть строку ввода");
    assert!(app.input.starts_with('n'));
}

/// Esc откатывает шаги похода, а с первого шага уводит с экрана.
#[test]
fn escape_steps_back_through_trip_wizard() {
    let mut gs = fresh_game();
    add_pet(&mut gs, Element::Air, 9, 3);
    let mut app = App::new(gs, "test.save".into());
    app.autosave = false;
    app.tui = true;
    app.screen = Screen::Expeditions;

    app.handle("2");
    assert_eq!(app.trip_step, petworld::ui::app::TripStep::Duration);
    app.back();
    assert_eq!(app.trip_step, petworld::ui::app::TripStep::Route);
    app.back();
    assert_eq!(app.screen, Screen::World);
}

/// Стрелки ← → всегда листают подвкладки, даже на карте мира.
#[test]
fn arrows_switch_subtabs_everywhere() {
    let gs = fresh_game();
    let mut app = App::new(gs, "test.save".into());
    app.autosave = false;
    app.tui = true;
    app.screen = Screen::World;
    let zone_before = app.zone_cursor;
    app.on_event_for_test(petworld::ui::tui::Event::Key(
        petworld::ui::tui::Key::Right,
    ));
    assert_eq!(app.zone_cursor, zone_before, "карта не должна съезжать");
    assert_eq!(app.screen, Screen::Zones, "вкладка должна смениться");
}

/// Далёкий поход: этапы идут по одному, развилки генерируются заново,
/// а весь путь заканчивается добычей.
#[test]
fn trek_walks_all_stages_to_the_end() {
    use petworld::trek::{GearKind, ROUTES};
    let mut gs = fresh_game();
    let pid = add_pet(&mut gs, Element::Fire, 20, 3);
    gs.squads[0].members = vec![pid];
    let mut kit = petworld::trek::Gear::starting();
    for g in GearKind::ALL {
        kit.add(g, 5);
    }
    gs.kit = kit;
    let now = gs.last_tick;
    let route = ROUTES
        .iter()
        .position(|r| r.min_level <= 20)
        .expect("должен быть маршрут для уровня 20");
    gs.start_trek(route, now).expect("поход начинается");
    let id = gs.treks[0].id;
    let total = gs.treks[0].total;
    assert!(!gs.treks[0].options.is_empty(), "на старте есть развилка");
    for _ in 0..total {
        gs.trek_step(id, 0, now).expect("этап проходится");
    }
    assert!(gs.treks.is_empty(), "по завершении поход убирается");
}

/// Снаряжение в сумке и на тропе: путь с требованием закрыт без вещи.
#[test]
fn trek_gate_needs_gear_in_kit() {
    use petworld::trek::Gear;
    let mut kit = Gear::default();
    kit.add(petworld::trek::GearKind::Rope, 2);
    assert!(kit.has(petworld::trek::GearKind::Rope));
    assert!(kit.take(petworld::trek::GearKind::Rope));
    assert!(kit.take(petworld::trek::GearKind::Rope));
    assert!(!kit.take(petworld::trek::GearKind::Rope));
    assert!(!kit.has(petworld::trek::GearKind::Rope));
    let line = kit.save_line();
    let mut back = Gear::default();
    back.load_line(&line);
    assert_eq!(back.count(petworld::trek::GearKind::Rope), 0);
}

/// Хроника пишет не чаще раза в 30 секунд и хранит не больше 20 строк.
#[test]
fn chronicle_respects_rate_limit_and_capacity() {
    use petworld::chronicle::{Chronicle, Kind, MAX_LINES, MIN_GAP};
    use petworld::pet::Mood;
    let mut cr = Chronicle::new();
    let now = 10_000u64;
    assert!(cr.say(now, Some("Тест"), "первая", Kind::Care, Mood::Happy, None));
    assert!(
        !cr.say(now + MIN_GAP - 1, Some("Тест"), "слишком рано", Kind::Care, Mood::Happy, None),
        "быстрее MIN_GAP писать нельзя"
    );
    assert!(cr.say(now + MIN_GAP, Some("Тест"), "вторая", Kind::Care, Mood::Happy, None));
    for i in 0..60 {
        cr.say_now(now + 1000 + i, Some("Тест"), "строка", Kind::World, Mood::Content, None);
    }
    assert!(cr.recent(MAX_LINES).len() <= MAX_LINES);
}

/// Письма не приходят сверх двух непрочитанных.
#[test]
fn mail_waits_when_two_letters_unread() {
    use petworld::letters::{unread_count, MAX_UNREAD};
    let mut gs = fresh_game();
    add_pet(&mut gs, Element::Water, 10, 3);
    let mut now = gs.last_tick;
    gs.last_letter_at = 0;
    for _ in 0..20 {
        now += 2 * petworld::time::HOUR;
        gs.deliver_letters(now);
    }
    assert!(
        unread_count(&gs.mail) <= MAX_UNREAD,
        "почта не должна пухнуть: {} писем",
        unread_count(&gs.mail)
    );
}

/// Далёкий поход восстанавливается из сохранения вместе с текущим этапом.
#[test]
fn trek_survives_save_and_load() {
    use petworld::trek::GearKind;
    let mut gs = fresh_game();
    let pid = add_pet(&mut gs, Element::Earth, 30, 4);
    gs.squads[0].members = vec![pid];
    let mut kit = petworld::trek::Gear::starting();
    for g in GearKind::ALL {
        kit.add(g, 3);
    }
    gs.kit = kit;
    let now = gs.last_tick;
    let route = petworld::trek::ROUTES
        .iter()
        .position(|r| r.min_level <= 30)
        .unwrap();
    gs.start_trek(route, now).unwrap();
    let id = gs.treks[0].id;
    gs.trek_step(id, 0, now).unwrap();
    let stage = gs.treks[0].stage;
    let text = to_save(&gs);
    let mut back = from_save(&text).expect("сохранение читается");
    assert_eq!(back.treks.len(), 1, "поход должен пережить перезагрузку");
    assert_eq!(back.treks[0].stage, stage);
    assert_eq!(back.treks[0].seed, gs.treks[0].seed);
    back.trek_step(id, 0, now).expect("поход продолжается после загрузки");
}
