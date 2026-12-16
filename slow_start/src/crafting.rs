pub use base_api::recipes::{CRAFTING, SMELTING, WOODCUTTING};
use slow_start_api::PRIMITIVE_CRAFTING;
pub use slow_start_api::{AIR_DRYING, BRICK_STOVE_RECIPE, CAMPFIRE_RECIPE, WHETSTONE_SHARPENING};
use weft_sdk::*;

pub static WHETSTONE_SHARPENING_MENU: Menu = Menu::named("whetstone_sharpening");

pub fn register(r: &mut Registry) {
    r.menu(&WHETSTONE_SHARPENING_MENU)
        .recipes(&WHETSTONE_SHARPENING);
    r.block(Block::generated("whetstone_sharpening_jei_icon".to_string()))
        .no_tab()
        .item_texture("slate_shard")
        .opens(&WHETSTONE_SHARPENING_MENU);

    r.recipe_kind(&WHETSTONE_SHARPENING)
        .inputs(1, 1)
        .outputs(1, 1);
    r.recipe_kind(&PRIMITIVE_CRAFTING)
        .inputs(3, 3)
        .outputs(1, 1);
    r.recipe_kind(&AIR_DRYING).inputs(1, 1).outputs(1, 1);
    r.recipe_kind(&CAMPFIRE_RECIPE).inputs(1, 1).outputs(1, 1);
    r.recipe_kind(&BRICK_STOVE_RECIPE)
        .inputs(1, 1)
        .outputs(1, 1);

    r.shapeless(&WHETSTONE_SHARPENING, "#carved_tool_rock/{m}", 1, &["#pebble/{m}"], 600);
    r.shapeless(&WHETSTONE_SHARPENING, "#blunt_tool_rock/{m}", 1, &["#carved_tool_rock/{m}"], 600);
    r.shapeless(&WHETSTONE_SHARPENING, "#sharp_tool_rock/{m}", 1, &["#blunt_tool_rock/{m}"], 600);
    r.shapeless(&WHETSTONE_SHARPENING, "#pointy_tool_rock/{m}", 1, &["#sharp_tool_rock/{m}"], 600);

    // Disable vanilla logs -> planks and crafting table recipes
    r.remove(&Recipe::named("base:crafting/crafting_table"));
    r.remove(&Recipe::named("base:crafting/#planks/{m}"));
    r.remove(&Recipe::named("base:crafting/#axes/{m}"));
    r.remove(&Recipe::named("base:crafting/#shovels/{m}"));
    r.remove(&Recipe::named("base:crafting/#swords/{m}"));
    r.remove(&Recipe::named("base:crafting/#shearss/{m}"));
    r.remove(&Recipe::named("base:crafting/#hoes/{m}"));
    r.remove(&Recipe::named("base:crafting/#planks/{m}"));
    r.remove(&Recipe::named("beauty_of_nature:pebble_to_ore"));
    r.remove(&Recipe::named("beauty_of_nature:pebble_to_rock"));

    for crafting_tier in [&PRIMITIVE_CRAFTING] {
        if r.has_mod("tetanus") {
            r.shaped(crafting_tier, "tetanus:empty_leather_canteen", 1, &[" # ", "# #", " # "], &[('#', "#materials/leather")]);
        }
        if r.has_mod("beauty_of_nature") {
            r.shapeless(crafting_tier, "base:stick", 1, &["#branch"], 0);
        }

        r.shaped(crafting_tier, "base:stick", 4, &["#", "#"], &[('#', "#planks")]);
        // Shapes and back, by eighths of a block with nothing lost: stairs 6, slabs 4, beams 2.
        r.shaped(crafting_tier, "#stairs/{m}", 4, &["# ", "##"], &[('#', "#stairs_of/{m}")]);
        r.shapeless(crafting_tier, "#stairs_of/{m}", 3, &["#stairs/{m}"; 4], 0);
        r.shaped(crafting_tier, "#slab/{m}", 6, &["###"], &[('#', "#slab_of/{m}")]);
        r.shaped(crafting_tier, "#slab_of/{m}", 1, &["#", "#"], &[('#', "#slab/{m}")]);
        r.shapeless(crafting_tier, "#vertical_slab/{m}", 1, &["#slab/{m}"], 0);
        r.shapeless(crafting_tier, "#slab/{m}", 1, &["#vertical_slab/{m}"], 0);
        r.shaped(crafting_tier, "#beam/{m}", 1, &["##"], &[('#', "#eighth/{m}")]);
        r.shaped(crafting_tier, "#slab/{m}", 1, &["##"], &[('#', "#beam/{m}")]);
        r.shaped(crafting_tier, "#vertical_slab/{m}", 1, &["#", "#"], &[('#', "#beam/{m}")]);
        r.shaped(crafting_tier, "#stairs/{m}", 1, &["# ", "##"], &[('#', "#beam/{m}")]);
        r.shaped(crafting_tier, "#eighth_of/{m}", 1, &["###", "# #", "###"], &[('#', "#eighth/{m}")]);
        r.shaped(crafting_tier, "base:chest", 1, &["###", "# #", "###"], &[('#', "#planks")]);
        r.shaped(crafting_tier, "base:torch", 4, &["c", "s"], &[('c', "#gems/coal"), ('s', "#stick")]);
        r.shaped(crafting_tier, "base:ladder", 3, &["s s", "sss", "s s"], &[('s', "#stick")]);
        r.shaped(crafting_tier, "base:limestone_bricks", 4, &["##", "##"], &[('#', "#smooth_stone")]);
        //r.shaped(crafting_tier, "base:wool", 1, &["ss", "ss"], &[('s', "#string")]);
        r.shaped(crafting_tier, "base:clay", 1, &["##", "##"], &[('#', "base:clay_ball")]);
        r.shaped(crafting_tier, "#logs/{m}", 4, &["##", "##"], &[('#', "#wood/{m}")]);
        r.shaped(crafting_tier, "#wood/{m}", 4, &["##", "##"], &[('#', "#logs/{m}")]);

        r.shaped(crafting_tier, "#hollow_log/{m}", 4, &[" # ", "# #", " # "], &[('#', "#hollow_log_of/{m}")]);

        r.shapeless(crafting_tier, "base:mossy_cobbled_limestone", 1, &["base:cobbled_limestone", "base:moss"], 0);
        r.shaped(&CRAFTING, "#cobblestone/{m}", 1, &["##", "##"], &[('#', "#pebble/{m}")]);
    }

    for crafting_tier in [&CRAFTING, &PRIMITIVE_CRAFTING] {
        // Add new recipes
        r.shaped(crafting_tier, "base:bricks", 1, &["##", "##"], &[('#', "single_brick")]);
        r.shaped(crafting_tier, "raw_clay_mould", 1, &["##"], &[('#', "base:clay")]);

        r.shaped(
            crafting_tier,
            "#primitive_crafting_table/{m}",
            1,
            &["ll", "i#"],
            &[('#', "#primitive_crafting_table_of/{m}"), ('i', "#materials/iron"), ('l', "#materials/leather")],
        );
        r.shapeless(crafting_tier, "raw_clay_single_brick", 2, &["base:clay_ball", "base:clay_ball", "base:clay_ball"], 0);
        r.shaped(crafting_tier, "campfire_base", 1, &["ss", "ss"], &[('s', "#stick")]);
        r.shaped(crafting_tier, "brick_stove", 1, &["ss", "cs"], &[('s', "base:bricks"), ('c', "campfire_base")]);

        // Flint tools
        r.shaped(crafting_tier, "flint_knife", 1, &["s", "#"], &[('#', "#stick"), ('s', "#knapped_flint")]);
        r.shaped(crafting_tier, "flint_axe", 1, &["s#", "sp"], &[('#', "#stick"), ('s', "#knapped_flint"), ('p', "#plant_string")]);
        r.shaped(crafting_tier, "flint_axe", 1, &["sp", "s#"], &[('#', "#stick"), ('s', "#knapped_flint"), ('p', "#plant_string")])
            .hidden();
        r.shaped(crafting_tier, "flint_pickaxe", 1, &["ss", "#p"], &[('#', "#stick"), ('s', "#knapped_flint"), ('p', "#plant_string")]);
        r.shaped(crafting_tier, "flint_pickaxe", 1, &["ss", "p#"], &[('#', "#stick"), ('s', "#knapped_flint"), ('p', "#plant_string")])
            .hidden();

        // Stone tools
        r.shaped(
            crafting_tier,
            "#pickaxes/stone/{m}",
            1,
            &["s ", "p#"],
            &[('#', "#stick"), ('s', "#blunt_tool_rock/{m}"), ('p', "#plant_string")],
        )
        .hidden();
        r.shaped(
            crafting_tier,
            "#axes/stone/{m}",
            1,
            &["s ", "p#"],
            &[('#', "#stick"), ('s', "#sharp_tool_rock/{m}"), ('p', "#plant_string")],
        )
        .hidden();
        r.shaped(
            crafting_tier,
            "#pickaxes/stone/{m}",
            1,
            &["s ", "#p"],
            &[('#', "#stick"), ('s', "#pointy_tool_rock/{m}"), ('p', "#plant_string")],
        )
        .hidden();
        r.shaped(
            crafting_tier,
            "#clubs/stone/{m}",
            1,
            &["s ", "#p"],
            &[('#', "#stick"), ('s', "#blunt_tool_rock/{m}"), ('p', "#plant_string")],
        );
        r.shaped(
            crafting_tier,
            "#axes/stone/{m}",
            1,
            &["s ", "#p"],
            &[('#', "#stick"), ('s', "#sharp_tool_rock/{m}"), ('p', "#plant_string")],
        );
        r.shaped(
            crafting_tier,
            "#pickaxes/stone/{m}",
            1,
            &["s ", "#p"],
            &[('#', "#stick"), ('s', "#pointy_tool_rock/{m}"), ('p', "#plant_string")],
        );

        // Other crafting
        r.shaped(crafting_tier, "drying_rack", 1, &["ss", "##"], &[('#', "#logs"), ('s', "#stick")]);
        r.shaped(crafting_tier, "beauty_of_nature:cobbled_slate", 1, &["##", "##"], &[('#', "#slate_pebble")]);
        r.shapeless(crafting_tier, "plant_string", 1, &["#plant_fibre", "#plant_fibre", "#plant_fibre"], 0);
        r.shapeless(crafting_tier, "base:flint", 1, &["base:gravel", "base:gravel", "base:gravel"], 0);

        r.shapeless(crafting_tier, "#raw_chunk/{m}", 1, &["#raw_nugget/{m}", "#raw_nugget/{m}", "#raw_nugget/{m}"], 0);
        r.shapeless(crafting_tier, "#raw_chunk/{m}", 1, &["#pebble/{m}", "#pebble/{m}", "#pebble/{m}"], 0);
        r.shapeless(crafting_tier, "#raw_ores/{m}", 1, &["#raw_chunk/{m}", "#raw_chunk/{m}"], 0);
    }

    r.shapeless(&AIR_DRYING, "jerky", 1, &["base:porkchop"], 1000);
    r.shapeless(&AIR_DRYING, "jerky", 1, &["base:chicken"], 1000);
    r.shapeless(&AIR_DRYING, "jerky", 1, &["base:beef"], 1000);
    r.shapeless(&AIR_DRYING, "jerky", 1, &["base:mutton"], 1000);
    r.shapeless(&AIR_DRYING, "animal_hide", 1, &["base:rotten_flesh"], 1000);
    r.shapeless(&AIR_DRYING, "base:leather", 1, &["animal_hide"], 2000);

    //r.shapeless(&CAMPFIRE_RECIPE, "single_brick", 1, &["raw_clay_single_brick"], 600);
    r.shapeless(&CAMPFIRE_RECIPE, "#cooked_meat/{m}", 1, &["#raw_meat/{m}"], 600);
    r.shapeless(&CAMPFIRE_RECIPE, "base:cooked_dryads_saddle", 1, &["base:dryads_saddle"], 1000);
    r.shapeless(&SMELTING, "single_brick", 1, &["raw_clay_single_brick"], 200);

    // r.shapeless(&BRICK_STOVE_RECIPE, "base:iron_ingot", 1, &["base:raw_iron"], 1200);
    // r.shapeless(&BRICK_STOVE_RECIPE, "base:gold_ingot", 1, &["base:raw_gold"], 1200);
    r.shapeless(&BRICK_STOVE_RECIPE, "single_brick", 1, &["raw_clay_single_brick"], 500);

    r.shapeless(&WOODCUTTING, "#planks/{m}", 4, &["#logs/{m}"], 0);
}
