use base_api::tabs::TOOLS;
use weft_sdk::*;

pub static DENSE_ROCK: Block = Block::named("dense_rock");
pub static SUPER_DENSE_ROCK: Block = Block::named("super_dense_rock");
pub static ULTRA_DENSE_ROCK: Block = Block::named("ultra_dense_rock");

pub static UPPER_MANTLE_ROCK: Block = Block::named("upper_mantle_rock");
pub static LOWER_MANTLE_ROCK: Block = Block::named("lower_mantle_rock");

pub static UPPER_CORE_LIQUID: Block = Block::named("upper_core_liquid");
pub static CORE_ALLOY: Block = Block::named("core_alloy");

pub fn register(r: &mut Registry) {
    lion_lib_api::registry::stone_blockset(r, "slate", 1.5, 1.5, true, true, false);
    lion_lib_api::registry::stone_blockset(r, "dense_rock", 3.0, 3.0, true, true, true);
    lion_lib_api::registry::stone_blockset(r, "super_dense_rock", 25.0, 6.0, true, true, true);
    lion_lib_api::registry::stone_blockset(r, "ultra_dense_rock", 50.0, 12.0, true, false, false);
    lion_lib_api::registry::stone_blockset(r, "upper_mantle_rock", 125.0, 32.0, false, false, false);
    lion_lib_api::registry::stone_blockset(r, "lower_mantle_rock", 250.0, 64.0, false, false, false);
    lion_lib_api::registry::stone_blockset(r, "core_alloy", 500.0, 128.0, false, false, false);

    lion_lib_api::register_vanilla_ores_for_stone(r, "dense_rock", "dense_rock", 3.0, 3.0);
    lion_lib_api::register_vanilla_ores_for_stone(r, "super_dense_rock", "super_dense_rock", 25.0, 6.0);
    lion_lib_api::register_vanilla_ores_for_stone(r, "ultra_dense_rock", "ultra_dense_rock", 50.0, 12.0);

    r.liquid(&UPPER_CORE_LIQUID)
        .block(|b| {
            b.light(15)
                .drag(0.8)
                .set_text(&DRIP, abi::particle::DRIP)
                //.set_text(&SPLASH, abi::particle::SPLASH)
                //.set_text(&BUBBLE, abi::particle::BUBBLE)
                .immovable()
                .tag("core_liquid")
                .texture("upper_core_liquid")
                .set(
                    &tetanus_api::TETANUS_BLOCK_LIQUID,
                    tetanus_api::TetanusBlockLiquid {
                        temperature: 3000.0,
                        max_temperature: 3700.0,
                        min_temperature: 3000.0,
                        temperature_limits_forced: false,
                    },
                )
        })
        .fog(0x991A00, 1.0, 5.0)
        .flow_delay(120)
        .drop_off(2)
        .slope_find(2)
        .heat(3850)
        .overlay("upper_core_liquid", 1.0)
        .bucket(Item::generated("core_liquid_bucket".into()), Item::generated("base:bucket".into()), &TOOLS);
    r.liquid_reaction("#core_liquid", "#water")
        .source_turns_into("core_alloy")
        .flowing_turns_into("base:obsidian")
        .below_turns_into("upper_core_liquid");
}
