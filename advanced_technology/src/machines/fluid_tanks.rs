use advanced_technology_api::*;
use weft_sdk::*;

pub static FLUID_TANK: Block = Block::named("empty_fluid_tank");

const UP: u8 = 1;
const DOWN: u8 = 2;
const EAST: u8 = 4;
const WEST: u8 = 8;
const NORTH: u8 = 16;
const SOUTH: u8 = 32;

pub fn register(r: &mut Registry) {
    // r.instance_component(&FLUID_TANK_COMPONENT, FluidTank { kind: 0, fill_stage: 0, quantity: 0 }, component_flags::SAVE);
    // r.instance_component(
    //     &FLUID_PIPE_COMPONENT,
    //     FluidPipe { kind: 0, fill_stage: 0, quantity: 0, pump_direction: 0, pump_strength: 0 },
    //     component_flags::SAVE,
    // );
    // r.instance_component(&FLUID_PUMP_COMPONENT, FluidPump { powered: false, pump_strength: 0 }, component_flags::SAVE);

    r.block(&FLUID_TANK)
        .sound_group("metal")
        .tag("advanced_technology:liquid_conduit")
        .model_file("fluid_tank_0")
        .model_texture("1", "nickel_liquid_tank_top")
        .model_texture("2", "nickel_liquid_tank")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .hitbox([0.0, 0.0, 0.0], [16.0, 16.0, 16.0])
        .outline([0.0, 0.0, 0.0], [16.0, 16.0, 16.0])
        .cutout()
        .light_opacity(0);

    // NOTE TO MODDERS: If you want compatability with future updates when adding
    // custom liquid tanks, please avoid using numbers smaller than 1 million.
    let mut liquid_id = 0;
    for (fluid, texture, enabled, cutout, (light_r, light_g, light_b)) in
        [("water", "water_liquid", true, true, (0, 0, 0)), ("lava", "base:lava_still", true, true, (14, 12, 8))]
    {
        liquid_id += 1;
        if !enabled {
            continue;
        }

        let block = &Block::generated(format!("{fluid}_fluid_tank"));
        let mut b = r
            .block(block)
            .sound_group("metal")
            .tag("advanced_technology:liquid_conduit")
            .model_file("fluid_tank_8")
            .model_texture("1", "nickel_liquid_tank_top")
            .model_texture("2", "nickel_liquid_tank")
            .model_texture("4", texture)
            .hardness(3.0)
            .mined_by("pickaxe", 0)
            .hitbox([0.0, 0.0, 0.0], [16.0, 16.0, 16.0])
            .outline([0.0, 0.0, 0.0], [16.0, 16.0, 16.0]);

        if light_r > 0 || light_g > 0 || light_b > 0 {
            b = b.light_rgb(light_r, light_g, light_b)
        }
        if cutout {
            b = b.cutout();
        }
        drop(b);

        r.record(Record::generated(format!("advanced_technology:fluid_block_to_type/{liquid_id}")))
            .set(&FLUID_TYPE_RECORD_COMP, format!("{fluid}_fluid_tank"));
        r.record(Record::generated(format!("advanced_technology:fluid_type_to_block/{fluid}")))
            .set(&FLUID_BLOCKRECORD_COMP, liquid_id);
    }
}
