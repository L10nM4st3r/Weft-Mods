use advanced_technology_api::{GUNS, HEAT_STORAGE, MACHINES, RESEARCH_CHIP, ResearchChip};
use weft_sdk::*;

mod blocks;
mod decoration_blocks;
//mod guns;
mod keytips;
mod machines;
mod ores;
mod recipes;
mod wrench;

declare_mod!(deps: ["base"], init: init);

pub static MAIN_TAB: CreativeTab = CreativeTab::named("advanced_technology:main");
pub static LIMESTONE: Item = Item::named("base:limestone");
pub static HEAT_CHANNEL: Record = Record::named("advanced_technology:heat");
pub static HEAT_CONDUCTOR: Tag = Tag::named("heat_conductive");
pub static HEAT_PRODUCER: Tag = Tag::named("heat_producer");

fn init(r: &mut Registry) {
    r.sound_category(&MACHINES);
    r.sound_category(&GUNS);
    r.creative_tab(&MAIN_TAB, &LIMESTONE);

    weft_sdk::resource::register_directed(r, &HEAT_CHANNEL, &HEAT_CONDUCTOR, &HEAT_STORAGE, "heat", &HEAT_PRODUCER);

    ores::register(r);
    blocks::register(r);
    machines::register(r);
    //guns::register(r);
    decoration_blocks::register(r);
    wrench::register(r);
    recipes::register(r);
    keytips::register(r);

    for i in 1..17 {
        r.item(Item::generated(format!("research_chip_{i}")))
            .tag("research_chip")
            .set(&RESEARCH_CHIP, ResearchChip { stored: i as i64 });
    }

    for i in [tool_tier::WOOD, tool_tier::STONE, tool_tier::IRON, tool_tier::DIAMOND] {
        r.item(Item::generated(format!("drill_tool_{i}")))
            .no_tab()
            .tool("pickaxe", i)
            .tag("machine");
    }

    // Create sound effects
    for g in ["metal"] {
        let files = |kind: &str| {
            (1..=3)
                .filter_map(|i| {
                    let name = format!("{kind}/{g}{i}");
                    (asset_exists(&name, "sounds", "ogg") || asset_exists(&name, "sounds", "wav")).then_some(name)
                })
                .collect::<Vec<_>>()
        };

        let (dig, step, land) = (files("dig"), files("step"), files("land"));

        let dig: Vec<&str> = dig.iter().map(String::as_str).collect();
        let step: Vec<&str> = step.iter().map(String::as_str).collect();
        let land: Vec<&str> = land.iter().map(String::as_str).collect();

        let glass_breaks = files("random");
        let glass_breaks: Vec<&str> = glass_breaks.iter().map(String::as_str).collect();

        let breaks = if g == "glass" && !glass_breaks.is_empty() { &glass_breaks } else { &dig };

        let land_files = if land.is_empty() { &step } else { &land };

        r.sound(Sound::generated(format!("block.{g}.break")))
            .files(breaks)
            .pitch(0.75, 0.85);

        r.sound(Sound::generated(format!("block.{g}.place")))
            .files(&dig)
            .pitch(0.75, 0.85);

        r.sound(Sound::generated(format!("block.{g}.step")))
            .files(&step)
            .pitch(0.9, 1.1);

        r.sound(Sound::generated(format!("block.{g}.land")))
            .files(land_files)
            .volume(0.6)
            .pitch(0.9, 1.1);

        r.sound(Sound::generated(format!("block.{g}.hit")))
            .files(&step)
            .volume(0.6)
            .pitch(0.5, 0.55);
    }
}
