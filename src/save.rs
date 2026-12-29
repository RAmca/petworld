//! Сохранение и загрузка прогресса.
//!
//! Формат — простой построчный текст с разделителем `|`. Он читаемый, легко
//! диффится в git и не требует никаких зависимостей. Сохранение пишется
//! атомарно: сначала во временный файл, потом переименование.

use std::fs;
use std::path::{Path, PathBuf};

use crate::data::abilities;
use crate::data::food::FoodCategory;
use crate::data::items::{Potion, Resource};
use crate::data::species::Rarity;
use crate::egg::Egg;
use crate::expedition::Expedition;
use crate::game::{GameState, Player, Squad, Stats};
use crate::inventory::Inventory;
use crate::pet::{AbilityInstance, Care, Pet, Role, Sex};
use crate::rng::Rng;
use crate::shop::Shop;
use crate::trek::{Gear, Trek};

pub const SAVE_VERSION: u32 = 7;

/// Путь к сохранению по умолчанию: `./save/petworld.save`
/// (можно переопределить переменной окружения `PETWORLD_SAVE`).
pub fn default_save_path() -> PathBuf {
    if let Ok(path) = std::env::var("PETWORLD_SAVE") {
        if !path.trim().is_empty() {
            return PathBuf::from(path);
        }
    }
    PathBuf::from("save").join("petworld.save")
}

pub fn save_exists(path: &Path) -> bool {
    path.is_file()
}

pub fn save_game(gs: &GameState, path: &Path) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() {
            fs::create_dir_all(dir).map_err(|e| format!("Не создать папку сохранений: {}", e))?;
        }
    }
    let text = to_save(gs);
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text).map_err(|e| format!("Не записать сохранение: {}", e))?;
    fs::rename(&tmp, path).map_err(|e| format!("Не переименовать сохранение: {}", e))?;
    Ok(())
}

pub fn load_game(path: &Path) -> Result<GameState, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("Не прочитать сохранение: {}", e))?;
    from_save(&text)
}

fn clean(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c == '|' || c == '\n' || c == '\r' {
                ' '
            } else {
                c
            }
        })
        .collect()
}

fn join_f32(values: &[f32]) -> String {
    values
        .iter()
        .map(|v| format!("{:.2}", v))
        .collect::<Vec<_>>()
        .join(",")
}

fn join_u8(values: &[u8]) -> String {
    values
        .iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

fn join_u64(values: &[u64]) -> String {
    values
        .iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

pub fn to_save(gs: &GameState) -> String {
    let mut out = String::new();
    out.push_str(&format!("petworld|{}\n", SAVE_VERSION));
    out.push_str(&format!(
        "player|{}|{}\n",
        clean(&gs.player.name),
        gs.player.inventory.coins
    ));
    let res: Vec<String> = Resource::ALL
        .iter()
        .map(|r| gs.player.inventory.count(*r).to_string())
        .collect();
    out.push_str(&format!("res|{}\n", res.join("|")));
    let potions: Vec<String> = Potion::ALL
        .iter()
        .map(|p| gs.player.inventory.potion_count(*p).to_string())
        .collect();
    out.push_str(&format!("potions|{}\n", potions.join("|")));
    out.push_str(&format!("toys|{}\n", gs.player.inventory.toys.join(",")));
    out.push_str(&format!(
        "artifacts|{}\n",
        gs.player.inventory.artifacts.join(",")
    ));
    let foods: Vec<String> = (0..crate::data::FOODS.len())
        .map(|i| gs.player.inventory.food_count(i).to_string())
        .collect();
    out.push_str(&format!("foods|{}\n", foods.join(",")));
    let dishes: Vec<String> = (0..crate::data::DISHES.len())
        .map(|i| gs.player.inventory.dish_count(i).to_string())
        .collect();
    out.push_str(&format!("dishes|{}\n", dishes.join(",")));
    out.push_str(&format!(
        "meta|{}|{}|{}|{}\n",
        gs.last_tick, gs.created_at, gs.next_id, gs.active_squad
    ));

    for squad in &gs.squads {
        out.push_str(&format!(
            "squad|{}|{}\n",
            clean(&squad.name),
            join_u64(&squad.members)
        ));
    }

    for pet in &gs.pets {
        out.push_str(&format!(
            "pet|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}\n",
            pet.id,
            pet.species,
            clean(&pet.nickname),
            pet.stage,
            if pet.hate { 1 } else { 0 },
            if pet.shiny { 1 } else { 0 },
            pet.level,
            pet.exp,
            join_u8(&pet.ivs),
            pet.bond,
            pet.hate_meter,
            join_f32(&[
                pet.care.satiety,
                pet.care.hydration,
                pet.care.joy,
                pet.care.hygiene,
                pet.care.vigor,
                pet.care.health,
            ]),
            if pet.sick { 1 } else { 0 },
            if pet.asleep { 1 } else { 0 },
            pet.born_at,
            pet.battles_won,
            pet.expeditions_done,
            pet.play_sessions,
            pet.eggs_hatched,
            pet.total_exp,
            pet.artifact.unwrap_or("-"),
            pet.variant.map(|e| e.key()).unwrap_or("-"),
            pet.sex.key(),
            pet.lineage,
            pet.parents
                .map(|(a, b)| format!("{},{}", a, b))
                .unwrap_or_else(|| "-".to_string()),
            pet.parent_names
                .as_ref()
                .map(|(a, b)| {
                    format!(
                        "{};{}",
                        a.replace(['|', ';'], " "),
                        b.replace(['|', ';'], " ")
                    )
                })
                .unwrap_or_else(|| "-".to_string()),
            pet.expedition_secs,
            pet.neglect_secs,
            pet.hate_trigger_secs,
            pet.fav_category.key(),
            pet.fav_item,
            pet.role.map(|r| r.key()).unwrap_or("-"),
            pet.juvenile_battles,
            pet.juvenile_expedition_secs,
            pet.fav_dish,
            pet.hate_item,
            pet.kit_level,
        ));
        if !pet.abilities.is_empty() {
            let abil: Vec<String> = pet
                .abilities
                .iter()
                .map(|a| format!("{}:{}", a.id, a.level))
                .collect();
            out.push_str(&format!("abil|{}|{}\n", pet.id, abil.join(",")));
        }
    }

    for egg in &gs.eggs {
        out.push_str(&format!(
            "egg|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}\n",
            egg.id,
            egg.rarity.key(),
            egg.species,
            join_u8(&egg.ivs),
            if egg.shiny { 1 } else { 0 },
            egg.laid_at,
            egg.ready_at,
            egg.sex.key(),
            egg.lineage,
            if egg.barren { 1 } else { 0 },
            egg.parents
                .map(|(a, b)| format!("{},{}", a, b))
                .unwrap_or_else(|| "-".to_string()),
            egg.parent_names
                .as_ref()
                .map(|(a, b)| format!("{};{}", a, b))
                .unwrap_or_else(|| "-".to_string()),
            egg.fav_category.key(),
            egg.fav_item
        ));
    }

    for exp in &gs.expeditions {
        out.push_str(&format!(
            "expedition|{}|{}|{}|{}|{}|{}\n",
            exp.id,
            exp.kind,
            exp.dur_idx,
            join_u64(&exp.members),
            exp.started,
            exp.seed
        ));
    }

    out.push_str(&format!(
        "stats|{}|{}|{}|{}|{}|{}\n",
        gs.stats.battles_won,
        gs.stats.battles_lost,
        gs.stats.eggs_hatched,
        gs.stats.evolutions,
        gs.stats.expeditions,
        gs.stats.coins_earned
    ));
    let pairs: Vec<String> = gs
        .bred_pairs
        .iter()
        .map(|p| format!("{}:{}:{}", p.a, p.b, p.children))
        .collect();
    out.push_str(&format!("pairs|{}\n", pairs.join(",")));
    let bosses: Vec<String> = gs
        .stats
        .bosses_beaten
        .iter()
        .map(|b| b.to_string())
        .collect();
    out.push_str(&format!("bosses|{}\n", bosses.join(",")));
    let rare: Vec<String> = gs
        .stats
        .rare_bosses_beaten
        .iter()
        .map(|b| b.to_string())
        .collect();
    out.push_str(&format!("rare_bosses|{}\n", rare.join(",")));
    out.push_str(&format!(
        "event|{}|{}|{}|{}|{}|{}|{}\n",
        gs.event.map(|e| e.kind as i64).unwrap_or(-1),
        gs.event.map(|e| e.started).unwrap_or(0),
        gs.event.map(|e| e.ends).unwrap_or(0),
        gs.next_event_roll,
        gs.last_event_kind.map(|k| k as i64).unwrap_or(-1),
        gs.breeding_ready_at,
        gs.ritual_ready_at
    ));
    out.push_str(&format!(
        "shop|{}|{}\n",
        gs.shop.hour_bucket, gs.shop.day_bucket
    ));
    for offer in gs.shop.hourly.iter().chain(gs.shop.daily.iter()) {
        out.push_str(&format!("stock|{}|{}\n", offer.id, offer.stock));
    }
    out.push_str(&format!("kit|{}\n", gs.kit.save_line()));
    out.push_str(&format!(
        "letters|{}|{}|{}|{}\n",
        gs.next_letter_at, gs.letter_seed, gs.letter_day, gs.letters_today
    ));
    for l in &gs.mail {
        out.push_str(&format!(
            "letter|{}|{}|{}|{}|{}|{}|{}\n",
            l.id,
            l.kind.name(),
            l.seed,
            l.power,
            l.created,
            l.read as u8,
            l.answered.map(|a| a as i64).unwrap_or(-1)
        ));
    }
    for (due, res, n) in &gs.debts {
        out.push_str(&format!("debt|{}|{}|{}\n", due, res.key(), n));
    }
    for line in gs.chronicle.save_lines() {
        out.push_str(&line);
        out.push('\n');
    }
    for t in &gs.treks {
        let members: Vec<String> = t.members.iter().map(|m| m.to_string()).collect();
        let picks: Vec<String> = t.picks.iter().map(|p| p.to_string()).collect();
        out.push_str(&format!(
            "trek|{}|{}|{}|{}|{}|{}|{}|{}|{}\n",
            t.id,
            t.route,
            t.seed,
            t.started,
            t.stage,
            members.join(","),
            t.coins,
            t.exp,
            picks.join(",")
        ));
    }
    out
}

fn parse_f32_list(s: &str, len: usize, default: f32) -> Vec<f32> {
    let mut out: Vec<f32> = s
        .split(',')
        .map(|x| x.trim().parse::<f32>().unwrap_or(default))
        .collect();
    out.resize(len, default);
    out.truncate(len);
    out
}

fn parse_u8_list(s: &str, len: usize) -> Vec<u8> {
    let mut out: Vec<u8> = s
        .split(',')
        .map(|x| x.trim().parse::<u8>().unwrap_or(0))
        .collect();
    out.resize(len, 0);
    out.truncate(len);
    out
}

fn parse_u64_list(s: &str) -> Vec<u64> {
    s.split(',')
        .filter(|x| !x.trim().is_empty())
        .filter_map(|x| x.trim().parse::<u64>().ok())
        .collect()
}

pub fn from_save(text: &str) -> Result<GameState, String> {
    let now = crate::time::now_secs();
    let mut gs = GameState {
        player: Player {
            name: "Игрок".to_string(),
            inventory: Inventory::default(),
        },
        pets: Vec::new(),
        eggs: Vec::new(),
        squads: Vec::new(),
        active_squad: 0,
        expeditions: Vec::new(),
        shop: Shop::empty(),
        battle: None,
        battle_rewards_applied: false,
        last_tick: now,
        created_at: now,
        next_id: 1,
        log: Vec::new(),
        stats: Stats::default(),
        rng: Rng::from_time(),
        event: None,
        next_event_roll: now + crate::time::HOUR,
        last_event_kind: None,
        breeding_ready_at: 0,
        ritual_ready_at: 0,
        bred_pairs: Vec::new(),
        offline_report: Vec::new(),
        chronicle: crate::chronicle::Chronicle::new(),
        kit: Gear::starting(),
        mail: Vec::new(),
        last_letter_at: now,
        letter_seed: 0x2545_F491_4F6C_DD1D,
        treks: Vec::new(),
        next_letter_at: now,
        debts: Vec::new(),
        letter_day: 0,
        letters_today: 0,
    };

    let mut version = 0u32;
    let mut stocks: Vec<(String, u32)> = Vec::new();
    let mut pending_abilities: Vec<(u64, Vec<(String, u8)>)> = Vec::new();

    for (lineno, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split('|').collect();
        let tag = parts[0];
        if tag == "chronicle" {
            gs.chronicle
                .load_line(&parts[1..].join("|"));
            continue;
        }
        let err = |msg: &str| format!("Ошибка в строке {}: {} ({})", lineno + 1, msg, line);
        match tag {
            "petworld" => {
                version = parts
                    .get(1)
                    .and_then(|v| v.parse().ok())
                    .ok_or_else(|| err("нет версии файла"))?;
                if version > SAVE_VERSION {
                    return Err(format!(
                        "Сохранение из более новой версии игры ({}), обновите игру",
                        version
                    ));
                }
            }
            "player" => {
                gs.player.name = parts.get(1).map(|s| s.to_string()).unwrap_or_default();
                gs.player.inventory.coins = parts.get(2).and_then(|v| v.parse().ok()).unwrap_or(0);
            }
            "res" => {
                for (i, r) in Resource::ALL.iter().enumerate() {
                    let n = parts
                        .get(i + 1)
                        .and_then(|v| v.parse::<u32>().ok())
                        .unwrap_or(0);
                    gs.player.inventory.add(*r, n);
                }
            }
            "potions" => {
                for (i, p) in Potion::ALL.iter().enumerate() {
                    let n = parts
                        .get(i + 1)
                        .and_then(|v| v.parse::<u32>().ok())
                        .unwrap_or(0);
                    gs.player.inventory.add_potion(*p, n);
                }
            }
            "toys" => {
                if let Some(list) = parts.get(1) {
                    for id in list.split(',') {
                        if !id.trim().is_empty() {
                            gs.player.inventory.add_toy(id.trim());
                        }
                    }
                }
            }
            "foods" => {
                if let Some(list) = parts.get(1) {
                    for (i, n) in list.split(',').enumerate() {
                        if let Ok(n) = n.parse::<u32>() {
                            gs.player.inventory.add_food(i, n);
                        }
                    }
                }
            }
            "dishes" => {
                if let Some(list) = parts.get(1) {
                    for (i, n) in list.split(',').enumerate() {
                        if let Ok(n) = n.parse::<u32>() {
                            gs.player.inventory.add_dish(i, n);
                        }
                    }
                }
            }
            "artifacts" => {
                if let Some(list) = parts.get(1) {
                    for id in list.split(',') {
                        if !id.trim().is_empty() {
                            gs.player.inventory.add_artifact(id.trim());
                        }
                    }
                }
            }
            // старые сохранения хранили строку "gacha|…": просто пропускаем
            "gacha" => {}
            "meta" => {
                gs.last_tick = parts.get(1).and_then(|v| v.parse().ok()).unwrap_or(now);
                gs.created_at = parts.get(2).and_then(|v| v.parse().ok()).unwrap_or(now);
                gs.next_id = parts.get(3).and_then(|v| v.parse().ok()).unwrap_or(1);
                gs.active_squad = parts.get(4).and_then(|v| v.parse().ok()).unwrap_or(0);
            }
            "squad" => {
                let name = parts.get(1).map(|s| s.to_string()).unwrap_or_default();
                let members = parts.get(2).map(|s| parse_u64_list(s)).unwrap_or_default();
                gs.squads.push(Squad { name, members });
            }
            "pet" => {
                if parts.len() < 21 {
                    return Err(err("слишком мало полей у питомца"));
                }
                let id: u64 = parts[1].parse().map_err(|_| err("плохой id"))?;
                let species: usize = parts[2].parse().map_err(|_| err("плохой вид"))?;
                if species >= crate::data::SPECIES.len() {
                    return Err(err("неизвестный вид питомца"));
                }
                let nickname = parts[3].to_string();
                let stage: u8 = parts[4].parse().unwrap_or(2).clamp(2, 5);
                let hate = parts[5] == "1";
                let shiny = parts[6] == "1";
                let level: u32 = parts[7]
                    .parse()
                    .unwrap_or(1)
                    .clamp(1, crate::pet::MAX_LEVEL);
                let exp: u32 = parts[8].parse().unwrap_or(0);
                let ivs_v = parse_u8_list(parts[9], 4);
                let bond: f32 = parts[10].parse().unwrap_or(20.0);
                let hate_meter: f32 = parts[11].parse().unwrap_or(0.0);
                let care_v = parse_f32_list(parts[12], 6, 70.0);
                let sick = parts[13] == "1";
                let asleep = parts[14] == "1";
                let born_at: u64 = parts[15].parse().unwrap_or(now);
                let mut pet = Pet::new(
                    id,
                    species,
                    [ivs_v[0], ivs_v[1], ivs_v[2], ivs_v[3]],
                    born_at,
                );
                pet.stage = stage;
                pet.hate = hate;
                pet.shiny = shiny;
                pet.level = level;
                pet.exp = exp;
                pet.bond = bond;
                pet.hate_meter = hate_meter;
                pet.care = Care {
                    satiety: care_v[0],
                    hydration: care_v[1],
                    joy: care_v[2],
                    hygiene: care_v[3],
                    vigor: care_v[4],
                    health: care_v[5],
                };
                pet.care.clamp();
                pet.sick = sick;
                pet.asleep = asleep;
                pet.battles_won = parts.get(16).and_then(|v| v.parse().ok()).unwrap_or(0);
                pet.expeditions_done = parts.get(17).and_then(|v| v.parse().ok()).unwrap_or(0);
                pet.play_sessions = parts.get(18).and_then(|v| v.parse().ok()).unwrap_or(0);
                pet.eggs_hatched = parts.get(19).and_then(|v| v.parse().ok()).unwrap_or(0);
                pet.total_exp = parts.get(20).and_then(|v| v.parse().ok()).unwrap_or(0);
                if let Some(id) = parts.get(21) {
                    if *id != "-" {
                        pet.artifact = crate::data::artifact(id).map(|a| a.id);
                    }
                }
                let variant_key = *parts.get(22).unwrap_or(&"-");
                if variant_key != "-" {
                    pet.variant = crate::element::Element::parse(variant_key);
                }
                pet.sex = Sex::parse(parts.get(23).unwrap_or(&"m"));
                let lineage: f32 = parts.get(24).and_then(|v| v.parse().ok()).unwrap_or(0.0);
                pet.lineage = lineage.clamp(0.0, 0.3);
                if let Some(raw) = parts.get(25) {
                    if *raw != "-" {
                        let mut it = raw.split(',');
                        if let (Some(a), Some(b)) = (it.next(), it.next()) {
                            if let (Ok(a), Ok(b)) = (a.parse::<u64>(), b.parse::<u64>()) {
                                pet.parents = Some((a, b));
                            }
                        }
                    }
                }
                if let Some(raw) = parts.get(26) {
                    if *raw != "-" {
                        let mut it = raw.split(';');
                        if let (Some(a), Some(b)) = (it.next(), it.next()) {
                            pet.parent_names = Some((a.to_string(), b.to_string()));
                        }
                    }
                }
                pet.expedition_secs = parts.get(27).and_then(|v| v.parse().ok()).unwrap_or(0);
                pet.neglect_secs = parts.get(28).and_then(|v| v.parse().ok()).unwrap_or(0.0);
                pet.hate_trigger_secs = parts
                    .get(29)
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(72 * crate::time::HOUR);
                pet.fav_category = parts
                    .get(30)
                    .and_then(|v| FoodCategory::parse(v))
                    .unwrap_or(FoodCategory::Meat);
                pet.fav_item = parts.get(31).and_then(|v| v.parse().ok()).unwrap_or(0);
                pet.role = parts.get(32).and_then(|v| Role::parse(v));
                pet.juvenile_battles = parts.get(33).and_then(|v| v.parse().ok()).unwrap_or(0);
                pet.juvenile_expedition_secs =
                    parts.get(34).and_then(|v| v.parse().ok()).unwrap_or(0);
                pet.fav_dish = parts
                    .get(35)
                    .and_then(|v| v.parse::<u8>().ok())
                    .map(|v| v % crate::data::DISHES.len().max(1) as u8)
                    .unwrap_or(pet.fav_dish);
                pet.hate_item = parts
                    .get(36)
                    .and_then(|v| v.parse::<u8>().ok())
                    .map(|v| v % crate::data::FOODS.len().max(1) as u8)
                    .unwrap_or(pet.hate_item);
                pet.kit_level = parts.get(37).and_then(|v| v.parse().ok()).unwrap_or(0);
                pet.nickname = nickname.clone();
                pet.abilities.clear();
                gs.pets.push(pet);
            }
            "abil" => {
                let pet_id: u64 = parts.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
                let mut list = Vec::new();
                if let Some(rest) = parts.get(2) {
                    for entry in rest.split(',') {
                        let mut it = entry.split(':');
                        let id = it.next().unwrap_or("").trim();
                        if id.is_empty() {
                            continue;
                        }
                        let level: u8 = it.next().and_then(|v| v.parse().ok()).unwrap_or(1);
                        list.push((id.to_string(), level.clamp(1, 5)));
                    }
                }
                pending_abilities.push((pet_id, list));
            }
            "egg" => {
                if parts.len() < 8 {
                    return Err(err("мало полей у яйца"));
                }
                let rarity = Rarity::parse(parts[2]).ok_or_else(|| err("неизвестная редкость"))?;
                let species: usize = parts[3].parse().unwrap_or(0);
                if species >= crate::data::SPECIES.len() {
                    return Err(err("неизвестный вид яйца"));
                }
                let ivs = parse_u8_list(parts[4], 4);
                let mut egg = Egg {
                    id: parts[1].parse().unwrap_or(0),
                    rarity,
                    species,
                    ivs: [ivs[0], ivs[1], ivs[2], ivs[3]],
                    shiny: parts[5] == "1",
                    laid_at: parts[6].parse().unwrap_or(now),
                    ready_at: parts[7].parse().unwrap_or(now),
                    sex: Sex::parse(parts.get(8).unwrap_or(&"m")),
                    lineage: parts.get(9).and_then(|v| v.parse().ok()).unwrap_or(0.0),
                    barren: parts.get(10) == Some(&"1"),
                    parents: None,
                    parent_names: None,
                    fav_category: parts
                        .get(13)
                        .and_then(|v| FoodCategory::parse(v))
                        .unwrap_or(FoodCategory::Meat),
                    fav_item: parts.get(14).and_then(|v| v.parse().ok()).unwrap_or(0),
                };
                if let Some(raw) = parts.get(11) {
                    if *raw != "-" {
                        let mut it = raw.split(',');
                        if let (Some(a), Some(b)) = (it.next(), it.next()) {
                            if let (Ok(a), Ok(b)) = (a.parse::<u64>(), b.parse::<u64>()) {
                                egg.parents = Some((a, b));
                            }
                        }
                    }
                }
                if let Some(raw) = parts.get(12) {
                    if *raw != "-" {
                        let mut it = raw.split(';');
                        if let (Some(a), Some(b)) = (it.next(), it.next()) {
                            egg.parent_names = Some((a.to_string(), b.to_string()));
                        }
                    }
                }
                gs.eggs.push(egg);
            }
            "expedition" => {
                if parts.len() < 7 {
                    return Err(err("мало полей у похода"));
                }
                let exp = Expedition {
                    id: parts[1].parse().unwrap_or(0),
                    kind: parts[2].parse().unwrap_or(0),
                    dur_idx: parts[3].parse().unwrap_or(0),
                    members: parse_u64_list(parts[4]),
                    started: parts[5].parse().unwrap_or(now),
                    seed: parts[6].parse().unwrap_or(1),
                };
                if exp.kind < crate::data::EXPEDITIONS.len() {
                    gs.expeditions.push(exp);
                }
            }
            "stats" => {
                gs.stats.battles_won = parts.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
                gs.stats.battles_lost = parts.get(2).and_then(|v| v.parse().ok()).unwrap_or(0);
                gs.stats.eggs_hatched = parts.get(3).and_then(|v| v.parse().ok()).unwrap_or(0);
                gs.stats.evolutions = parts.get(4).and_then(|v| v.parse().ok()).unwrap_or(0);
                gs.stats.expeditions = parts.get(5).and_then(|v| v.parse().ok()).unwrap_or(0);
                gs.stats.coins_earned = parts.get(6).and_then(|v| v.parse().ok()).unwrap_or(0);
            }
            "pairs" => {
                if let Some(list) = parts.get(1) {
                    for entry in list.split(',') {
                        let mut it = entry.split(':');
                        let (Some(a), Some(b), Some(c)) = (it.next(), it.next(), it.next()) else {
                            continue;
                        };
                        if let (Ok(a), Ok(b), Ok(c)) =
                            (a.parse::<u64>(), b.parse::<u64>(), c.parse::<u8>())
                        {
                            gs.bred_pairs.push(crate::game::PairRecord {
                                a,
                                b,
                                children: c.min(2),
                            });
                        }
                    }
                }
            }
            "rare_bosses" => {
                if let Some(list) = parts.get(1) {
                    gs.stats.rare_bosses_beaten = parse_u64_list(list)
                        .into_iter()
                        .map(|v| v as usize)
                        .collect();
                }
            }
            "event" => {
                let kind: i64 = parts.get(1).and_then(|v| v.parse().ok()).unwrap_or(-1);
                if kind >= 0 && (kind as usize) < crate::events::EVENTS.len() {
                    let started: u64 = parts.get(2).and_then(|v| v.parse().ok()).unwrap_or(0);
                    let ends: u64 = parts.get(3).and_then(|v| v.parse().ok()).unwrap_or(0);
                    if ends > now {
                        gs.event = Some(crate::events::WorldEvent {
                            kind: kind as usize,
                            started,
                            ends,
                        });
                    }
                }
                gs.next_event_roll = parts.get(4).and_then(|v| v.parse().ok()).unwrap_or(now);
                let last: i64 = parts.get(5).and_then(|v| v.parse().ok()).unwrap_or(-1);
                gs.last_event_kind = if last >= 0 { Some(last as usize) } else { None };
                gs.breeding_ready_at = parts.get(6).and_then(|v| v.parse().ok()).unwrap_or(0);
                gs.ritual_ready_at = parts.get(7).and_then(|v| v.parse().ok()).unwrap_or(0);
            }
            "bosses" => {
                if let Some(list) = parts.get(1) {
                    gs.stats.bosses_beaten = parse_u64_list(list)
                        .into_iter()
                        .map(|v| v as usize)
                        .collect();
                }
            }
            "shop" => {
                gs.shop.hour_bucket = parts.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
                gs.shop.day_bucket = parts.get(2).and_then(|v| v.parse().ok()).unwrap_or(0);
            }
            "stock" => {
                let id = parts.get(1).unwrap_or(&"").to_string();
                let stock: u32 = parts.get(2).and_then(|v| v.parse().ok()).unwrap_or(0);
                stocks.push((id, stock));
            }

            "kit" => {
                gs.kit = Gear::default();
                gs.kit.load_line(parts.get(1).copied().unwrap_or(""));
            }
            "letters" => {
                gs.next_letter_at = parts.get(1).and_then(|v| v.parse().ok()).unwrap_or(now);
                gs.letter_seed = parts.get(2).and_then(|v| v.parse().ok()).unwrap_or(0);
                gs.letter_day = parts.get(3).and_then(|v| v.parse().ok()).unwrap_or(0);
                gs.letters_today = parts.get(4).and_then(|v| v.parse().ok()).unwrap_or(0);
            }
            "letter" => {
                let kind = match parts.get(2).copied().unwrap_or("") {
                    "загадка" => crate::letters::Kind::Riddle,
                    "выбор" => crate::letters::Kind::Choice,
                    "заём" => crate::letters::Kind::Loan,
                    "гостинец" => crate::letters::Kind::Gift,
                    _ => crate::letters::Kind::News,
                };
                let answered = parts
                    .get(7)
                    .and_then(|v| v.parse::<i64>().ok())
                    .filter(|v| *v >= 0)
                    .map(|v| v as usize);
                gs.mail.push(crate::letters::Letter {
                    id: parts.get(1).and_then(|v| v.parse().ok()).unwrap_or(0),
                    kind,
                    seed: parts.get(3).and_then(|v| v.parse().ok()).unwrap_or(0),
                    power: parts.get(4).and_then(|v| v.parse().ok()).unwrap_or(1),
                    created: parts.get(5).and_then(|v| v.parse().ok()).unwrap_or(now),
                    read: parts.get(6).map(|v| *v == "1").unwrap_or(false),
                    answered,
                });
            }
            "debt" => {
                let due = parts.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
                let res = parts
                    .get(2)
                    .and_then(|v| Resource::parse(v))
                    .unwrap_or(Resource::Water);
                let n = parts.get(3).and_then(|v| v.parse().ok()).unwrap_or(0);
                gs.debts.push((due, res, n));
            }
            "trek" => {
                let id = parts.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
                let route = parts.get(2).and_then(|v| v.parse().ok()).unwrap_or(0);
                let seed = parts.get(3).and_then(|v| v.parse().ok()).unwrap_or(0);
                let started = parts.get(4).and_then(|v| v.parse().ok()).unwrap_or(now);
                let stage = parts.get(5).and_then(|v| v.parse().ok()).unwrap_or(0);
                let members = parse_u64_list(parts.get(6).copied().unwrap_or(""));
                let power = gs.squad_avg_level().max(1.0) as u32;
                let picks: Vec<usize> = parse_u64_list(parts.get(9).copied().unwrap_or(""))
                    .into_iter()
                    .map(|v| v as usize)
                    .collect();
                if route < crate::trek::ROUTES.len() {
                    let mut t = Trek::new(id, route, seed, members, started);
                    // Путь восстанавливается тем же seed и теми же выборами —
                    // получается ровно то же состояние, что было до выхода.
                    for pick in picks.into_iter().take(stage as usize) {
                        if t.finished {
                            break;
                        }
                        if pick < t.options.len() {
                            t.advance(pick, power);
                        }
                    }
                    gs.treks.push(t);
                }
            }
            _ => {}
        }
    }

    if version == 0 {
        return Err("Это не файл сохранения PetWorld".to_string());
    }

    // привязываем способности
    for (pet_id, list) in pending_abilities {
        if let Some(pet) = gs.pets.iter_mut().find(|p| p.id == pet_id) {
            for (id, level) in list {
                if let Some(def) = abilities::ability(&id) {
                    pet.abilities.push(AbilityInstance { id: def.id, level });
                }
            }
        }
    }
    // у питомцев без сохранённых способностей — восстановить по уровню
    for pet in gs.pets.iter_mut() {
        if pet.abilities.is_empty() {
            pet.refresh_abilities();
        }
    }

    // миграция старых сохранений: изменился порядок видов и добавились зоны
    if version < 2 {
        const OLD_SPECIES_MAP: [usize; 12] = [0, 4, 8, 12, 16, 20, 23, 26, 29, 32, 35, 38];
        for pet in gs.pets.iter_mut() {
            if pet.species < OLD_SPECIES_MAP.len() {
                pet.species = OLD_SPECIES_MAP[pet.species];
            }
        }
        for egg in gs.eggs.iter_mut() {
            if egg.species < OLD_SPECIES_MAP.len() {
                egg.species = OLD_SPECIES_MAP[egg.species];
            }
        }
        for zone in gs.stats.bosses_beaten.iter_mut() {
            if *zone == 9 {
                *zone = 14; // старый «Разлом Бездны» переехал в конец списка
            }
        }
    }

    if version < 4 {
        // старые «порции еды» превращаются в случайные продукты
        let legacy = gs.player.inventory.count(crate::data::Resource::Food);
        if legacy > 0 {
            gs.player
                .inventory
                .take(crate::data::Resource::Food, legacy);
            for _ in 0..legacy {
                let idx = gs.rng.range(0, crate::data::FOODS.len() as i64 - 1) as usize;
                gs.player.inventory.add_food(idx, 1);
            }
        }
        for pet in gs.pets.iter_mut() {
            if pet.stage >= 3 && pet.role.is_none() {
                pet.juvenile_battles = pet.battles_won;
                pet.juvenile_expedition_secs = pet.expedition_secs;
            }
        }
        let mut rng = gs.rng.clone();
        for pet in gs.pets.iter_mut() {
            if pet.stage >= 3 && pet.role.is_none() {
                pet.choose_role(&mut rng);
            }
        }
        gs.rng = rng;
    }

    if gs.squads.is_empty() {
        gs.squads.push(Squad {
            name: "Основной".to_string(),
            members: Vec::new(),
        });
    }
    if gs.active_squad >= gs.squads.len() {
        gs.active_squad = 0;
    }
    // чистим отряды от пропавших питомцев
    let ids: Vec<u64> = gs.pets.iter().map(|p| p.id).collect();
    for squad in gs.squads.iter_mut() {
        squad.members.retain(|m| ids.contains(m));
    }

    gs.next_id = gs
        .next_id
        .max(gs.pets.iter().map(|p| p.id).max().unwrap_or(0) + 1)
        .max(gs.eggs.iter().map(|e| e.id).max().unwrap_or(0) + 1)
        .max(gs.expeditions.iter().map(|e| e.id).max().unwrap_or(0) + 1);

    gs.shop.ensure_fresh(now);
    for (id, stock) in stocks {
        gs.shop.apply_stock(&id, stock);
    }

    Ok(gs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::species::SPECIES;

    fn sample_game() -> GameState {
        let mut gs = GameState::new("Сохранённый");
        gs.eggs.clear();
        for i in 0..3 {
            let mut p = Pet::new(50 + i, i as usize, [1, 2, 3, 4], gs.last_tick);
            p.stage = 3;
            p.level = 7;
            p.refresh_abilities();
            p.care.satiety = 42.0;
            p.hate = i == 1;
            p.hate_meter = if i == 1 { 66.0 } else { 3.0 };
            p.nickname = format!("Питомец{}", i);
            gs.pets.push(p);
        }
        gs.squads[0].members = vec![50, 51];
        gs.pets[2].stage = 4;
        gs.player.inventory.add(Resource::Crystal, 5);
        gs.player.inventory.add_toy("ball");
        gs.eggs.push(Egg {
            id: 90,
            rarity: Rarity::Epic,
            species: 5,
            ivs: [4, 4, 4, 4],
            shiny: true,
            laid_at: 1000,
            ready_at: 2000,
            sex: Sex::Female,
            lineage: 0.08,
            parents: Some((50, 51)),
            parent_names: Some(("Мама".to_string(), "Папа".to_string())),
            fav_category: crate::data::FoodCategory::Meat,
            fav_item: 0,
            barren: false,
        });
        gs.expeditions.push(Expedition {
            id: 91,
            kind: 1,
            dur_idx: 2,
            members: vec![50],
            started: 500,
            seed: 777,
        });
        gs.stats.battles_won = 4;
        gs.stats.bosses_beaten = vec![0, 1];
        gs
    }

    #[test]
    fn roundtrip_preserves_everything() {
        let gs = sample_game();
        let text = to_save(&gs);
        let back = from_save(&text).unwrap();
        assert_eq!(back.player.name, gs.player.name);
        assert_eq!(back.pets.len(), gs.pets.len());
        for (a, b) in back.pets.iter().zip(gs.pets.iter()) {
            assert_eq!(a.id, b.id);
            assert_eq!(a.nickname, b.nickname);
            assert_eq!(a.species, b.species);
            assert_eq!(a.stage, b.stage);
            assert_eq!(a.level, b.level);
            assert_eq!(a.hate, b.hate);
            assert_eq!(a.hate_meter, b.hate_meter);
            assert_eq!(a.care.satiety, b.care.satiety);
            assert_eq!(a.abilities.len(), b.abilities.len());
        }
        assert_eq!(back.eggs.len(), 1);
        assert_eq!(back.eggs[0].rarity, Rarity::Epic);
        assert!(back.eggs[0].shiny);
        assert_eq!(back.expeditions.len(), 1);
        assert_eq!(back.expeditions[0].seed, 777);
        assert_eq!(back.stats.bosses_beaten, vec![0, 1]);
        assert_eq!(back.player.inventory.count(Resource::Crystal), 5);
        assert!(back.player.inventory.has_toy("ball"));
        assert_eq!(back.squads[0].members, vec![50, 51]);
    }

    #[test]
    fn version_is_checked() {
        let gs = sample_game();
        let text = to_save(&gs).replace(
            &format!("petworld|{}", SAVE_VERSION),
            &format!("petworld|{}", SAVE_VERSION + 1),
        );
        assert!(from_save(&text).is_err());
    }

    #[test]
    fn garbage_is_rejected_gracefully() {
        assert!(from_save("").is_err());
        assert!(from_save("привет|мир").is_err());
        let gs = sample_game();
        let text = to_save(&gs)
            .lines()
            .filter(|l| !l.starts_with("pet|"))
            .collect::<Vec<_>>()
            .join("\n");
        let back = from_save(&text).unwrap();
        assert!(back.pets.is_empty());
        assert!(back.squads[0].members.is_empty());
    }

    #[test]
    fn summary_survives_odd_names() {
        let mut gs = sample_game();
        gs.pets[0].nickname = "Злой|Питомец\nс переносом".to_string();
        let text = to_save(&gs);
        let back = from_save(&text).unwrap();
        assert!(back.pets[0].nickname.contains("Злой"));
        assert_eq!(back.pets[0].nickname.lines().count(), 1);
    }

    #[test]
    fn missing_abilities_are_restored_from_level() {
        let gs = sample_game();
        let text = to_save(&gs)
            .lines()
            .filter(|l| !l.starts_with("abil|"))
            .collect::<Vec<_>>()
            .join("\n");
        let back = from_save(&text).unwrap();
        for p in &back.pets {
            assert!(!p.abilities.is_empty(), "способности должны восстановиться");
        }
    }

    #[test]
    fn species_from_future_version_error_message() {
        let text = "petworld|99\nplayer|Игрок|10\n";
        let err = from_save(text).unwrap_err();
        assert!(err.contains("более новой"), "неожиданная ошибка: {}", err);
    }

    #[test]
    fn v3_keeps_sex_lineage_eggs_and_pairs() {
        let mut gs = sample_game();
        gs.pets[0].sex = Sex::Female;
        gs.pets[0].lineage = 0.12;
        gs.pets[0].parents = Some((1, 2));
        gs.pets[0].parent_names = Some(("Мама".to_string(), "Папа".to_string()));
        gs.pets[0].expedition_secs = 7200;
        gs.pets[0].neglect_secs = 1234.5;
        gs.pets[0].hate_trigger_secs = 80 * 3600;
        if let Some(egg) = gs.eggs.first_mut() {
            egg.sex = Sex::Male;
            egg.lineage = 0.2;
            egg.barren = true;
            egg.parents = Some((1, 2));
            egg.parent_names = Some(("Мама".to_string(), "Папа".to_string()));
        }
        gs.player.inventory.add_food(0, 3);
        gs.player.inventory.add_food(12, 2);
        gs.player.inventory.add_dish(1, 1);
        gs.pets[0].fav_category = crate::data::FoodCategory::Sweets;
        gs.pets[0].fav_item = 40;
        gs.pets[0].role = Some(Role::Hunter);
        gs.pets[0].juvenile_battles = 7;
        gs.bred_pairs.push(crate::game::PairRecord {
            a: 1,
            b: 2,
            children: 2,
        });
        let back = from_save(&to_save(&gs)).unwrap();
        assert_eq!(back.pets[0].sex, Sex::Female);
        assert!((back.pets[0].lineage - 0.12).abs() < 0.001);
        assert_eq!(back.pets[0].parents, Some((1, 2)));
        assert_eq!(back.pets[0].expedition_secs, 7200);
        assert!((back.pets[0].neglect_secs - 1234.5).abs() < 0.01);
        assert_eq!(back.eggs[0].sex, Sex::Male);
        assert!(back.eggs[0].barren);
        assert_eq!(back.eggs[0].parents, Some((1, 2)));
        assert_eq!(back.player.inventory.food_count(0), 5);
        assert_eq!(back.player.inventory.food_count(12), 2);
        assert_eq!(back.player.inventory.dish_count(1), 1);
        assert_eq!(back.pets[0].fav_category, crate::data::FoodCategory::Sweets);
        assert_eq!(back.pets[0].role, Some(Role::Hunter));
        assert_eq!(back.pets[0].juvenile_battles, 7);
        assert_eq!(back.bred_pairs.len(), 1);
        assert_eq!(back.bred_pairs[0].children, 2);
    }

    #[test]
    fn v1_saves_migrate_species_order() {
        let mut gs = sample_game();
        let light = crate::data::species_index("light_lamp").unwrap();
        gs.pets[0].species = light;
        gs.pets[0].abilities.clear();
        gs.pets[0].refresh_abilities();
        let text = to_save(&gs);
        let mut lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
        for line in lines.iter_mut() {
            if line.starts_with("petworld|") {
                *line = "petworld|1".to_string();
            }
            if line.starts_with("pet|") {
                let mut parts: Vec<String> = line.split('|').map(|p| p.to_string()).collect();
                parts[2] = "5".to_string(); // старый индекс «Свет»
                *line = parts.join("|");
            }
        }
        let back = from_save(&lines.join("\n")).unwrap();
        assert_eq!(
            back.pets[0].species,
            crate::data::species_index("light_lamp").unwrap()
        );
        assert_eq!(back.pets[0].element(), crate::element::Element::Light);
    }

    #[test]
    fn all_species_ids_are_serializable() {
        for (i, _) in SPECIES.iter().enumerate() {
            let pet = Pet::new(i as u64 + 1, i, [0, 0, 0, 0], 0);
            let mut gs = GameState::new("x");
            gs.pets.push(pet);
            let back = from_save(&to_save(&gs)).unwrap();
            assert_eq!(back.pets.len(), 1);
        }
    }
}
