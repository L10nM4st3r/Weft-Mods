use base_api::recipes::{CRAFTING, SMELTING};
use weft_sdk::*;

pub fn register(r: &mut Registry) {
    r.shaped(&CRAFTING, "base:obsidian", 1, &["##", "##"], &[('#', "#pebble/obsidian")]);
    r.shaped(&CRAFTING, "#cobblestone/{m}", 1, &["##", "##"], &[('#', "#pebble/{m}")])
        .named("beauty_of_nature:pebble_to_rock");
    r.shaped(&CRAFTING, "#raw_ores/{m}", 1, &["##", "##"], &[('#', "#pebble/{m}")])
        .named("beauty_of_nature:pebble_to_ore");
    r.shapeless(&CRAFTING, "base:stick", 1, &["#branch"], 0);
    //r.shapeless(&SMELTING, "dense_rock", 1, &["#cobbled_dense_rock"], 200);
}
