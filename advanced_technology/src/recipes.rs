use advanced_technology_api::{
    ALLOY_SMELTER_RECIPES, CRUSHER_RECIPES, LATHE_RECIPES, MACHINE_BUILDER_RECIPES, RESEARCH_REQUIREMENT, WASHER_RECIPES,
};
use base_api::recipes::{CRAFTING, SMELTING};
use weft_sdk::*;

pub fn register(r: &mut Registry) {
    // Crafting table
    r.recipe_kind(&MACHINE_BUILDER_RECIPES)
        .inputs(3, 3)
        .info_line("advanced_technology.required_research_stage", &[&"advanced_technology:machine_builder_recipe"]);
    r.recipe_kind(&ALLOY_SMELTER_RECIPES).inputs(1, 2);
    r.recipe_kind(&CRUSHER_RECIPES).inputs(1, 1);
    r.recipe_kind(&LATHE_RECIPES).inputs(1, 1);
    r.recipe_kind(&WASHER_RECIPES).inputs(1, 1).outputs(2, 3);

    r.shaped(&CRAFTING, "machine_casing", 12, &["##", "##"], &[('#', "#ore_blocks/nickel")]);
    r.shaped(&CRAFTING, "cable", 8, &["###"], &[('#', "machine_casing")]);
    r.shaped(&CRAFTING, "machine_builder", 1, &["##", "ww"], &[('#', "machine_casing"), ('w', "#planks")]);
    r.shaped(&CRAFTING, "iron_wire_cutters", 1, &["i i", " n "], &[('i', "#materials/iron"), ('n', "#materials/nickel")]);
    r.shaped(
        &CRAFTING,
        "iron_hammer",
        1,
        &["ini", " s ", " s "],
        &[('s', "base:stick"), ('i', "#materials/iron"), ('n', "base:iron_block")],
    );
    r.shaped(&CRAFTING, "iron_wrench", 1, &[" p ", " ip", "i  "], &[('s', "base:stick"), ('i', "#materials/iron"), ('p', "#plates/iron")]);
    r.shapeless(&CRAFTING, "#plates/{m}", 1, &["#tools/hammer", "#ingots/{m}"], 0)
        .wear(0, 1);
    r.shapeless(&CRAFTING, "#wires/{m}", 2, &["#tools/wire_cutter", "#plates/{m}"], 0)
        .wear(0, 1)
        .output_chance("#wires/{m}", 1, 0.25)
        .output_chance("#wires/{m}", 1, 0.25)
        .output_chance("#wires/{m}", 1, 0.25)
        .output_chance("#wires/{m}", 1, 0.25);

    //r.shaped(&CRAFTING, "item_transporter_junction", 3, &["##", " #"], &[('#', "item_transporter")]);

    // Alloy smelting
    r.shapeless(&ALLOY_SMELTER_RECIPES, "silicon", 1, &["base:sand", "#logs"], 0);
    r.shapeless(&ALLOY_SMELTER_RECIPES, "silicon", 1, &["base:flint", "base:flint"], 0);

    // Lathe
    r.shapeless(&LATHE_RECIPES, "#sliced/{m}", 1, &["#sliceable/{m}"], 50);
    r.shapeless(&LATHE_RECIPES, "#wires/{m}", 4, &["#plates/{m}"], 50);

    // Washer
    r.shapeless(&WASHER_RECIPES, "base:flint", 1, &["base:gravel"], 50)
        .output_chance("base:clay_ball", 1, 0.25)
        .output_chance("iron_nugget", 1, 0.1);

    r.shapeless(&WASHER_RECIPES, "base:clay_ball", 1, &["base:sand"], 50)
        .output_chance("gold_nugget", 1, 0.01);

    // Crushing
    r.shapeless(&CRUSHER_RECIPES, "base:cobbled_limestone", 1, &["base:limestone"], 300);
    r.shapeless(&CRUSHER_RECIPES, "base:cobbled_marble", 1, &["base:marble"], 300);
    r.shapeless(&CRUSHER_RECIPES, "base:cobbled_granite", 1, &["base:granite"], 300);
    r.shapeless(&CRUSHER_RECIPES, "base:cobbled_basalt", 1, &["base:basalt"], 300);
    r.shapeless(&CRUSHER_RECIPES, "base:cobbled_sandstone", 1, &["base:sandstone"], 300);
    if r.has_mod("beauty_of_nature") {
        r.shapeless(&CRUSHER_RECIPES, "beauty_of_nature:cobbled_dense_rock", 1, &["beauty_of_nature:dense_rock"], 300);
        r.shapeless(&CRUSHER_RECIPES, "beauty_of_nature:cobbled_super_dense_rock", 1, &["beauty_of_nature:super_dense_rock"], 300);
        r.shapeless(&CRUSHER_RECIPES, "beauty_of_nature:cobbled_ultra_dense_rock", 1, &["beauty_of_nature:ultra_dense_rock"], 300);
        r.shapeless(&CRUSHER_RECIPES, "beauty_of_nature:cobbled_slate", 1, &["beauty_of_nature:slate"], 300);
    }

    r.shapeless(&CRUSHER_RECIPES, "base:gravel", 1, &["base:cobbled_limestone"], 300);
    r.shapeless(&CRUSHER_RECIPES, "base:sand", 1, &["base:gravel"], 300);
    r.shapeless(&CRUSHER_RECIPES, "base:dirt", 1, &["base:coarse_dirt"], 150);
    r.shapeless(&CRUSHER_RECIPES, "#raw_ores/{m}", 2, &["#ores/{m}"], 300);
    //r.shapeless(&CRUSHER_RECIPES, "#raw_ores/{m}", 9, &["#raw_ore_blocks/{m}"], 150);
    r.shapeless(&CRUSHER_RECIPES, "#ingots/{m}", 9, &["#ore_blocks/{m}"], 150);
    r.shapeless(&CRUSHER_RECIPES, "#gems/{m}", 9, &["#ore_blocks/{m}"], 150);
    r.shapeless(&CRUSHER_RECIPES, "#crushed_raw_ores/{m}", 2, &["#raw_ores/{m}"], 300);
    r.shapeless(&CRUSHER_RECIPES, "#crushed_gems/{m}", 2, &["#gems/{m}"], 300);
    r.shapeless(&SMELTING, "#ingots/{m}", 1, &["#crushed_raw_ores/{m}"], 200);

    // Machine builder - stage 0
    //
    // Machine casing variants
    r.shaped(&MACHINE_BUILDER_RECIPES, "machine_casing", 16, &[" # ", "# #", " # "], &[('#', "#ore_blocks/nickel")])
        .set(&RESEARCH_REQUIREMENT, 0);
    r.shapeless(&MACHINE_BUILDER_RECIPES, "machine_casing", 4, &["#ore_blocks/nickel"], 0)
        .set(&RESEARCH_REQUIREMENT, 0);

    for (prefix, add_sticky, add_conductive) in [
        ("", "sticky_", "conductive_"),
        ("sticky_", "", "sticky_conductive_"),
        ("conductive_", "sticky_conductive_", ""),
        ("sticky_conductive_", "", ""),
    ] {
        for (suffix, swap_suffix) in [("machine_casing", "machine_casing_base"), ("machine_casing_base", "machine_casing")] {
            let block_id = format!("{prefix}{suffix}");

            if !add_conductive.is_empty() {
                let block_id_created = format!("{add_conductive}{suffix}");

                r.shapeless(&MACHINE_BUILDER_RECIPES, &block_id_created, 1, &[&block_id, "#wires/copper"], 0)
                    .set(&RESEARCH_REQUIREMENT, 0);
                r.shapeless(&CRAFTING, &block_id_created, 1, &[&block_id, "#wires/copper"], 0);
            }

            if !add_sticky.is_empty() {
                let block_id_created = format!("{add_sticky}{suffix}");

                r.shapeless(&MACHINE_BUILDER_RECIPES, &block_id_created, 1, &[&block_id, "base:slime_block"], 0)
                    .set(&RESEARCH_REQUIREMENT, 0);
                r.shapeless(&CRAFTING, &block_id_created, 1, &[&block_id, "base:slime_block"], 0);
            }

            if !swap_suffix.is_empty() {
                let block_id_created = format!("{prefix}{swap_suffix}");

                r.shapeless(&MACHINE_BUILDER_RECIPES, &block_id_created, 1, &[&block_id], 0)
                    .set(&RESEARCH_REQUIREMENT, 0);
                r.shapeless(&CRAFTING, &block_id_created, 1, &[&block_id], 0);
            }
        }
    }

    // OTHER
    r.shaped(&MACHINE_BUILDER_RECIPES, "cable", 8, &["###"], &[('#', "machine_casing")])
        .set(&RESEARCH_REQUIREMENT, 0);
    r.shaped(&MACHINE_BUILDER_RECIPES, "research_node_1", 1, &[" r ", "r#r", " r "], &[('#', "machine_casing"), ('r', "#wires/copper")])
        .set(&RESEARCH_REQUIREMENT, 0);
    r.shaped(
        &MACHINE_BUILDER_RECIPES,
        "coal_generator",
        1,
        &[" r ", "r#r", " f "],
        &[('#', "machine_casing"), ('r', "#wires/copper"), ('f', "base:furnace")],
    )
    .set(&RESEARCH_REQUIREMENT, 0);
    r.shaped(
        &MACHINE_BUILDER_RECIPES,
        "smelter",
        1,
        &[" r ", "n#n", " f "],
        &[('#', "machine_casing"), ('r', "#wires/copper"), ('f', "base:furnace"), ('n', "#materials/nickel")],
    )
    .set(&RESEARCH_REQUIREMENT, 0);

    // Machine builder - stage 1
    r.shaped(
        &MACHINE_BUILDER_RECIPES,
        "alloy_smelter",
        1,
        &["rfr", "n#n", "rfr"],
        &[('#', "machine_casing"), ('r', "#wires/copper"), ('f', "base:furnace"), ('n', "#materials/nickel")],
    )
    .set(&RESEARCH_REQUIREMENT, 1);
    r.shaped(
        &MACHINE_BUILDER_RECIPES,
        "lathe",
        1,
        &["iii", "n#n", "rrr"],
        &[('#', "machine_casing"), ('r', "#wires/copper"), ('i', "#materials/iron"), ('n', "#materials/nickel")],
    )
    .set(&RESEARCH_REQUIREMENT, 1);
    r.shaped(
        &MACHINE_BUILDER_RECIPES,
        "solar_panel",
        1,
        &["nbn", "c#c", "iii"],
        &[('#', "machine_casing"), ('c', "#wires/copper"), ('i', "#materials/iron"), ('b', "#glass"), ('n', "silicon_wafer")],
    )
    .set(&RESEARCH_REQUIREMENT, 1);

    // Machine builder - stage 2
    r.shaped(
        &MACHINE_BUILDER_RECIPES,
        "battery_1",
        1,
        &[" i ", "r#r", " i "],
        &[('#', "machine_casing"), ('r', "#wires/copper"), ('i', "#materials/lithium")],
    )
    .set(&RESEARCH_REQUIREMENT, 2);
    r.shaped(
        &MACHINE_BUILDER_RECIPES,
        "air_cooler",
        1,
        &["rir", "i#i", "rir"],
        &[('#', "machine_casing"), ('r', "#wires/copper"), ('i', "#plates/iron")],
    )
    .set(&RESEARCH_REQUIREMENT, 2);
    r.shaped(
        &MACHINE_BUILDER_RECIPES,
        "drill",
        1,
        &[" i ", "iii", "r#r"],
        &[('#', "machine_casing"), ('r', "#wires/copper"), ('i', "#materials/iron")],
    )
    .set(&RESEARCH_REQUIREMENT, 2);
    r.shaped(&MACHINE_BUILDER_RECIPES, "chute", 6, &["i i", "i i", "i i"], &[('i', "#materials/iron")])
        .set(&RESEARCH_REQUIREMENT, 2);
    r.shaped(&MACHINE_BUILDER_RECIPES, "item_transporter", 1, &["rcr"], &[('c', "chute"), ('r', "#wires/copper")])
        .set(&RESEARCH_REQUIREMENT, 2);

    // Machine builder - stage 3
    r.shaped(
        &MACHINE_BUILDER_RECIPES,
        "crusher",
        1,
        &["rbr", "b#b", "sbs"],
        &[('#', "machine_casing"), ('b', "base:iron_block"), ('r', "#wires/copper"), ('s', "silicon")],
    )
    .set(&RESEARCH_REQUIREMENT, 3);
    r.shaped(
        &MACHINE_BUILDER_RECIPES,
        "item_elevator",
        6,
        &["iri", "iri", "ipi"],
        &[('i', "#materials/iron"), ('r', "base:redstone"), ('p', "base:piston")],
    )
    .set(&RESEARCH_REQUIREMENT, 3);
    r.shaped(&MACHINE_BUILDER_RECIPES, "item_hopper", 1, &["i i", "ici", "   "], &[('i', "#materials/iron"), ('c', "base:chest")])
        .set(&RESEARCH_REQUIREMENT, 3);
    r.shapeless(&MACHINE_BUILDER_RECIPES, "item_elevator", 1, &["base:redstone", "base:redstone", "base:piston", "chute"], 0)
        .set(&RESEARCH_REQUIREMENT, 3);

    // Machine builder - stage 4

    // Machine builder - stage 5
    r.shaped(
        &MACHINE_BUILDER_RECIPES,
        "washer",
        1,
        &["rbr", "i#i", "sis"],
        &[('#', "machine_casing"), ('b', "base:water_bucket"), ('r', "#wires/copper"), ('i', "#materials/iron"), ('s', "silicon")],
    )
    .set(&RESEARCH_REQUIREMENT, 5);
}
