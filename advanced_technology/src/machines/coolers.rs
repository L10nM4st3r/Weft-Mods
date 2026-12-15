use advanced_technology_api::*;
use base_api::tree_kind::AIR_LIKE;
use weft_sdk::*;

use crate::blocks::BATTERY_FAIL;

pub static AIR_COOLER_BROKEN: Block = Block::named("air_cooler_broken");
pub static AIR_COOLER: Block = Block::named("air_cooler");
pub static AIR_COOLER_MENU: Menu = Menu::named("air_cooler");

pub fn register(r: &mut Registry) {
    ////////////////////////////////////////////
    // Solar panel
    r.instance_component(&AIR_COOLER_COMPONENT, Cooler { active: false }, component_flags::SAVE);
    r.system(&AIR_COOLER_COMPONENT, tick_air_cooler);

    r.block(&AIR_COOLER)
        .sound_group("metal")
        .tag("machine")
        .tag("conductor")
        .tag("heat_conductive")
        .attach_with(&HEAT_STORAGE, weft_sdk::resource::Storage { stored: 0, capacity: 5000, max_in: 500, max_out: 0 })
        .attach_with(&ENVIRONMENT_TEMP, i64::MAX)
        .texture("machine_level_1_conductive")
        .ends("machine_air_cooler")
        .axis_toward(Toward::Player)
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .prop("active", ["false", "true"])
        .states(|p, s: State| s.ends(if p.is("active", "true") { "machine_air_cooler_spinning" } else { "machine_air_cooler" }))
        .attach(&AIR_COOLER_COMPONENT)
        .attach_with(&ENERGY, Energy { stored: 0, capacity: TIER_1_MAX_ENERGY_CAPACITY_MACHINE, max_in: 8, max_out: 0 })
        .opens(&AIR_COOLER_MENU);
    r.block(&AIR_COOLER_BROKEN)
        .tag("heat_conductive")
        .tag("conductor")
        .sound_group("metal")
        .tag("machine")
        .texture("machine_level_1_broken")
        .ends("machine_air_cooler_broken")
        .axis_toward(Toward::Player)
        .hardness(3.0)
        .mined_by("pickaxe", 0);
    create_solar_panel_menu(r.menu(&AIR_COOLER_MENU));
}

fn tick_air_cooler(b: &mut SystemBatch<Cooler>) {
    let w = b.world();
    if w.game_time() % 5 > 0 {
        return;
    }

    for (owner, s, _ticks) in b.iter_mut() {
        let Some(e) = w.component_mut(owner.entity, &ENERGY) else {
            continue;
        };
        let Some(h) = w.component_mut(owner.entity, &HEAT_STORAGE) else {
            continue;
        };

        let pos = w.block_location(owner.entity).unwrap();
        let (above, below) = match w.prop(pos, "axis").unwrap() {
            "x" => (pos.offset(1, 0, 0), pos.offset(-1, 0, 0)),
            "z" => (pos.offset(0, 0, -1), pos.offset(0, 0, 1)),
            _ => (pos.above(), pos.below()),
        };

        let weather = w.weather_at(pos);
        let mut is_active = true;
        if e.stored < e.max_in || weather == weathers::RAIN.id() || weather == weathers::THUNDER.id() {
            is_active = false;
        }

        if process_heat_no_cooling(w, owner, &BATTERY_FAIL, AIR_COOLER_BROKEN.id()) {
            continue;
        }

        let block_below = w.block(below);
        let block_above = w.block(above);
        if is_active && (AIR_LIKE.on_block(block_below) || block_below == 0) && (AIR_LIKE.on_block(block_above) || block_above == 0) {
            let has_sky_access = w.sky_light(above) > 0 || w.sky_light(below) > 0;
            add_power(w, owner, -e.max_in);
            add_heat(w, owner, if has_sky_access { -h.max_in / 2 } else { -h.max_in / 4 });
        }

        if is_active != s.active {
            s.active = is_active;
            w.prop_set(pos, "active", if is_active { "true" } else { "false" });
        }
    }
}
