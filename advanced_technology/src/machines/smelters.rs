use advanced_technology_api::*;
use base_api::recipes::SMELTING;
use weft_sdk::*;

use crate::machines::generators::GENERATOR_BREAK_DOWN;

pub static SMELTER: Block = Block::named("smelter");
pub static SMELTER_MENU: Menu = Menu::named("smelter");

pub static ALLOY_SMELTER: Block = Block::named("alloy_smelter");
pub static ALLOY_SMELTER_MENU: Menu = Menu::named("alloy_smelter");

pub static SMELTER_BROKEN: Block = Block::named("smelter_broken");
pub static ALLOY_SMELTER_BROKEN: Block = Block::named("alloy_smelter_broken");

pub fn register(r: &mut Registry) {
    r.instance_component(
        &SMELTER_COMPONENT,
        SmelterComponent { cook: 0, cook_max: 0, cook_speed: 1.0, consumes: 16, lit: false },
        component_flags::SAVE | component_flags::SYNC_MENU,
    );
    r.system(&SMELTER_COMPONENT, tick_smelter);

    r.instance_component(
        &ALLOY_SMELTER_COMPONENT,
        AlloySmelterComponent { cook: 0, cook_max: 0, cook_speed: 1.0, consumes: 16, lit: false },
        component_flags::SAVE | component_flags::SYNC_MENU,
    );
    r.system(&ALLOY_SMELTER_COMPONENT, tick_alloy_smelter);

    r.block(&SMELTER)
        .sound_group("metal")
        .tag("machine")
        .tag("conductor")
        .tag("heat_producer")
        .texture("machine_level_1_conductive")
        .sides("machine_smelter_side")
        .front("machine_smelter")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .facing(Facings::HORIZONTAL, Toward::Player)
        .prop("lit", ["false", "true"])
        .states(|p, s: State| {
            let lit = p.is("lit", "true");

            let s = s.front(if lit { "machine_smelter_lit" } else { "machine_smelter" });
            if lit { s.light_rgb(13, 11, 8) } else { s }
        })
        .attach_with(&SMELTER_COMPONENT, SmelterComponent { cook: 0, cook_max: 0, cook_speed: 1.2, consumes: 16, lit: false })
        .attach_with(&ENERGY, Energy { stored: 0, capacity: TIER_1_MAX_ENERGY_CAPACITY_MACHINE, max_in: 32, max_out: 0 })
        .tag("heat_conductive")
        .attach_with(&HEAT_STORAGE, weft_sdk::resource::Storage { stored: 0, capacity: 1000, max_in: 50, max_out: 50 })
        .attach_with(&ENVIRONMENT_TEMP, i64::MAX)
        .inventory(2)
        .opens(&SMELTER_MENU);
    create_smelter_menu(r.menu(&SMELTER_MENU));

    r.block(&SMELTER_BROKEN)
        .tag("heat_conductive")
        .sound_group("metal")
        .tag("machine")
        .texture("machine_level_1_broken")
        .sides("machine_smelter_side_broken")
        .front("machine_smelter_broken")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .facing(Facings::HORIZONTAL, Toward::Player);

    r.block(&ALLOY_SMELTER)
        .sound_group("metal")
        .tag("machine")
        .tag("conductor")
        .texture("machine_level_1_conductive")
        .sides("machine_smelter_side")
        .front("alloy_smelter")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .facing(Facings::HORIZONTAL, Toward::Player)
        .prop("lit", ["false", "true"])
        .states(|p, s: State| {
            let lit = p.is("lit", "true");

            let s = s.front(if lit { "alloy_smelter_lit" } else { "alloy_smelter" });
            if lit { s.light_rgb(13, 11, 8) } else { s }
        })
        .attach_with(&ALLOY_SMELTER_COMPONENT, AlloySmelterComponent { cook: 0, cook_max: 0, cook_speed: 1.5, consumes: 32, lit: false })
        .attach_with(&ENERGY, Energy { stored: 0, capacity: TIER_1_MAX_ENERGY_CAPACITY_MACHINE, max_in: 32, max_out: 0 })
        .tag("heat_conductive")
        .attach_with(&HEAT_STORAGE, weft_sdk::resource::Storage { stored: 0, capacity: 1000, max_in: 50, max_out: 50 })
        .attach_with(&ENVIRONMENT_TEMP, i64::MAX)
        .inventory(3)
        .opens(&ALLOY_SMELTER_MENU);

    r.block(&ALLOY_SMELTER_BROKEN)
        .tag("heat_conductive")
        .sound_group("metal")
        .tag("machine")
        .texture("machine_level_1_broken")
        .sides("machine_smelter_side_broken")
        .front("alloy_smelter_broken")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .facing(Facings::HORIZONTAL, Toward::Player);
    create_alloy_smelter_menu(r.menu(&ALLOY_SMELTER_MENU));
}

////////////////////////////////////////////
// Functions
fn tick_smelter(b: &mut SystemBatch<SmelterComponent>) {
    let w = b.world();
    for (owner, s, _ticks) in b.iter_mut() {
        let Some(e) = w.component(owner, &ENERGY) else { continue };
        let inv = w.inventory(owner);
        let (input_slot, output_slot) = (inv.group("input"), inv.group("output"));
        let (input, output) = (input_slot.get(0), output_slot.get(0));

        let was_lit = s.cook > 0;

        let recipe = (!input.is_empty())
            .then(|| recipe_process(&SMELTING, input.item))
            .flatten();

        let fits = recipe.is_some_and(|(out, _)| output.room_for(out) > 0);

        if !fits || e.stored < s.consumes || recipe.is_none() {
            if was_lit {
                let pos = w.block_location(owner.entity).unwrap();
                w.prop_set(pos, "lit", "false");
            }
            s.cook = 0;
            continue;
        }

        let (out, time) = recipe.unwrap();

        add_power(w, owner, -s.consumes);
        s.cook_max = ((time as f32 * s.cook_speed) as u32).max(1);
        s.cook += 1;

        let stay_lit;
        if s.cook >= s.cook_max {
            stay_lit = input.count > 1;
            s.cook = 0;
            input_slot.set(0, input.shrink(1));
            output_slot.set(0, output.merged(out, 1));
        } else {
            stay_lit = false;
        }

        let lit = s.cook > 0 || stay_lit;
        if lit != was_lit {
            let pos = w.block_location(owner.entity).unwrap();
            w.prop_set(pos, "lit", if lit { "true" } else { "false" });
        }

        if lit {
            add_heat(w, owner, 4);
        }
        process_heat(w, owner, &GENERATOR_BREAK_DOWN, SMELTER_BROKEN.id());
    }
}

fn tick_alloy_smelter(b: &mut SystemBatch<AlloySmelterComponent>) {
    let w = b.world();
    for (owner, s, _ticks) in b.iter_mut() {
        let Some(e) = w.component(owner, &ENERGY) else { continue };
        let inv = w.inventory(owner);
        let (input_slot, output_slot) = (inv.group("input"), inv.group("output"));
        let output = output_slot.get(0);
        let input: Vec<ItemStack> = (0..input_slot.len()).map(|i| input_slot.get(i)).collect();

        let was_lit = s.cook > 0;

        let out = recipe_grid_output(&ALLOY_SMELTER_RECIPES, &input, 1, 2);
        let fits = output.room_for(out) > 0;

        if !fits || e.stored < s.consumes || out.item == 0 {
            if was_lit {
                let pos = w.block_location(owner.entity).unwrap();
                w.prop_set(pos, "lit", "false");
            }
            s.cook = 0;
            continue;
        }

        add_power(w, owner, -s.consumes);
        s.cook_max = ((500.0 * s.cook_speed) as u32).max(1);
        s.cook += 1;

        let mut stay_lit;
        if s.cook >= s.cook_max {
            s.cook = 0;
            stay_lit = true;
            for slot in 0..input_slot.len() {
                let slot_item = input_slot.get(slot);
                stay_lit = slot_item.count > 1 || !stay_lit;
                input_slot.set(slot, slot_item.shrink(1));
            }
            output_slot.set(0, output.merged(out, 1));
        } else {
            stay_lit = false;
        }

        let lit = s.cook > 0 || stay_lit;
        if lit != was_lit {
            let pos = w.block_location(owner.entity).unwrap();
            w.prop_set(pos, "lit", if lit { "true" } else { "false" });
        }

        if lit {
            add_heat(w, owner, 4);
        }
        process_heat(w, owner, &GENERATOR_BREAK_DOWN, ALLOY_SMELTER_BROKEN.id());
    }
}
