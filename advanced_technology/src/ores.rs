use base_api::{
    recipes::CRAFTING,
    tabs::{BUILDING, INGREDIENTS, TOOLS},
};
use weft_sdk::*;

pub static LITHIUM_BLOCK: Block = Block::named("lithium_block");
pub static NICKEL_BLOCK: Block = Block::named("nickel_block");
pub fn register(r: &mut Registry) {
    lion_lib_api::register_ore_type(r, lion_lib_api::OreDefinition::new("lithium", "lithium_ore"));
    lion_lib_api::register_ore_type(r, lion_lib_api::OreDefinition::new("nickel", "nickel_ore"));

    r.block(&LITHIUM_BLOCK)
        .sound_group("base:block.stone")
        .hardness(3.0)
        .mined_by("pickaxe", tool_tier::IRON)
        .tag("ore_blocks/lithium")
        .tab(&BUILDING);

    r.block(&NICKEL_BLOCK)
        .sound_group("metal")
        .hardness(3.0)
        .mined_by("pickaxe", tool_tier::IRON)
        .tag("ore_blocks/nickel")
        .tab(&BUILDING);

    for (item, material, tag) in [
        ("silicon", "silicon", "sliceable/silicon"),
        ("silicon_wafer", "silicon_wafer", "sliced/silicon"),
        ("lithium_ingot", "lithium", "ingots/lithium"),
        ("nickel_ingot", "nickel", "ingots/nickel"),
        ("raw_lithium", "raw_lithium", "raw_ores/lithium"),
        ("raw_nickel", "raw_nickel", "raw_ores/nickel"),
        ("copper_wire", "copper_wire", "wires/copper"),
        ("copper_plate", "copper_plate", "plates/copper"),
        ("iron_plate", "iron_plate", "plates/iron"),
        ("gold_plate", "gold_plate", "plates/gold"),
        ("nickel_plate", "nickel_plate", "plates/nickel"),
    ] {
        let i = r.item(Item::generated(item.into())).tab(&INGREDIENTS);
        let i = if material.is_empty() { i } else { i.tag(&format!("materials/{material}")) };
        let _ = if tag.is_empty() { i } else { i.tag(tag) };
    }

    r.item(Item::generated("iron_wire_cutters".into()))
        .durability(128)
        .tool("wire_cutter", tool_tier::IRON)
        .tab(&TOOLS);

    r.item(Item::generated("iron_hammer".into()))
        .durability(128)
        .tool("hammer", tool_tier::IRON)
        .tab(&TOOLS);

    r.shaped(&CRAFTING, "#ore_block_plate/{m}", 16, &[" # ", "# #", " # "], &[('#', "#ore_blocks/{m}")]);
    r.shaped(&CRAFTING, "#ore_block_tiles/{m}", 4, &["##", "##"], &[('#', "#ore_block_plate/{m}")]);
    r.shaped(&CRAFTING, "#ore_block_small_tiles/{m}", 4, &["##", "##"], &[('#', "#ore_block_tiles/{m}")]);
    r.shaped(&CRAFTING, "#ore_block_pillar/{m}", 4, &["#", "#", "#"], &[('#', "#ore_block_plate/{m}")]);
    r.shaped(&CRAFTING, "#ore_block_chiseled/{m}", 4, &["##", "##"], &[('#', "#ore_block_pillar/{m}")]);

    for m in ["iron", "gold", "lithium", "nickel", "copper"] {
        r.item(Item::generated(format!("crushed_{m}")))
            .tag(&format!("crushed_raw_ores/{m}"))
            .tab(&INGREDIENTS);
    }
    for m in ["coal", "diamond"] {
        r.item(Item::generated(format!("crushed_{m}")))
            .tag(&format!("crushed_gems/{m}"))
            .tab(&INGREDIENTS);
    }
}
