use advanced_technology_api::*;
use base_api::components::FUEL;
use weft_sdk::*;

pub static COAL_GENERATOR: Block = Block::named("coal_generator");
pub static COAL_GENERATOR_BROKEN: Block = Block::named("coal_generator_broken");
pub static COAL_GENERATOR_MENU: Menu = Menu::named("coal_generator");

pub static MACHINE_HUM: Sound = Sound::named("machine.hum");
pub static GENERATOR_BREAK_DOWN: Sound = Sound::named("machine.generator_break_down");

pub fn register(r: &mut Registry) {
    ////////////////////////////////////////////
    // Sounds
    r.sound(&GENERATOR_BREAK_DOWN)
        .files(&["machines/generator_fail"])
        .category(&MACHINES)
        .pitch(0.45, 0.5);
    r.sound(&MACHINE_HUM)
        .files(&["machines/generator_hum"])
        .category(&MACHINES)
        .pitch(0.45, 0.5);

    ////////////////////////////////////////////
    // Coal generator
    r.instance_component(
        &COAL_GENERATOR_COMPONENT,
        CoalGenerator { burn: 0, burn_max: 0 },
        component_flags::SAVE | component_flags::SYNC_MENU,
    );
    r.system(&COAL_GENERATOR_COMPONENT, tick_coal_generator);

    r.system(&COAL_GENERATOR_COMPONENT, tick_coal_generator);

    r.block(&COAL_GENERATOR)
        .sound_group("metal")
        .tag("machine")
        .tag("conductor")
        .texture("machine_level_1_conductive")
        .sides("combustion_generator_unlit")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .prop("lit", ["false", "true"])
        .states(|p, s| {
            let lit = p.is("lit", "true");
            let s = s.sides(if lit { "combustion_generator_lit" } else { "combustion_generator_unlit" });
            if lit { s.light_rgb(13, 11, 8) } else { s }
        })
        .attach(&COAL_GENERATOR_COMPONENT)
        .attach_with(&ENERGY, Energy { stored: 0, capacity: TIER_1_MAX_ENERGY_CAPACITY_MACHINE, max_in: 0, max_out: 64 })
        .tag("heat_conductive")
        .attach_with(&HEAT_STORAGE, weft_sdk::resource::Storage { stored: 0, capacity: 1000, max_in: 50, max_out: 50 })
        .attach_with(&ENVIRONMENT_TEMP, i64::MAX)
        .inventory(1)
        .opens(&COAL_GENERATOR_MENU);
    r.block(&COAL_GENERATOR_BROKEN)
        .tag("machine")
        .tag("conductor")
        .tag("heat_conductive")
        .texture("machine_level_1_broken")
        .sides("combustion_generator_broken")
        .hardness(3.0)
        .mined_by("pickaxe", 0);
    create_consumer_generator_menu(r.menu(&COAL_GENERATOR_MENU));
}

////////////////////////////////////////////
// Functions
fn tick_coal_generator(b: &mut SystemBatch<CoalGenerator>) {
    let w = b.world();
    for (owner, s, _ticks) in b.iter_mut() {
        let pos = w.block_location(owner.entity).unwrap();
        let inv = w.inventory(owner);
        let fuel_slot = inv.group("fuel");
        let fuel = fuel_slot.get(0);

        let was_lit = s.burn > 0;
        if s.burn == 0 {
            if let Some(ticks) = FUEL.on_stack_item(&fuel) {
                s.burn = ticks;
                s.burn_max = ticks;
                fuel_slot.set(0, consume_one(fuel));
            }
        }

        let keep_lit; // This here stops the generator unlighting for a single tick, which looks very odd
        if s.burn > 0 {
            s.burn -= 1;
            add_heat(w, owner, 1);
            add_power(w, owner, 32);
            play_sound_interval(w, pos, 40, &MACHINE_HUM);
            keep_lit = true;
        } else {
            keep_lit = false
        }

        let lit = s.burn > 0 || keep_lit;
        if lit != was_lit && COAL_GENERATOR.is(w.block(pos)) {
            w.prop_set(pos, "lit", if lit { "true" } else { "false" });
        }
        process_heat_no_cooling(w, owner, &GENERATOR_BREAK_DOWN, COAL_GENERATOR_BROKEN.id());
    }
}
