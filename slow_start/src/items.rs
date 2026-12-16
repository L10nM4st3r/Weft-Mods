use base_api::{
    components::{FOOD as FOOD_VALUE, Food},
    tabs::{FOOD, INGREDIENTS},
};
use slow_start_api::{FIRE_STARTER, WHETSTONE_SHARPENING};
use weft_sdk::{abi::OFF_HAND_SLOT, *};

pub static WOODEN_SWORD: Item = Item::named("base:wood_sword");

pub static SLATE_SHARD_ITEM: Item = Item::named("slate_shard_item");
pub static SLATE_SHARD: Block = Block::named("slate_shard");
pub static RAW_IRON_CHUNK: Item = Item::named("raw_iron_chunk");
pub static RAW_IRON_NUGGET: Item = Item::named("raw_iron_nugget");
pub static RAW_COPPER_CHUNK: Item = Item::named("raw_copper_chunk");
pub static RAW_COPPER_NUGGET: Item = Item::named("raw_copper_nugget");
pub static ANIMAL_HIDE: Item = Item::named("animal_hide");
pub static PLANT_FIBRE: Item = Item::named("plant_fibre");
pub static PLANT_STRING: Item = Item::named("plant_string");
pub static JERKY: Item = Item::named("jerky");

pub static FLINT: Item = Item::named("base:flint");
pub static KNAPPED_FLINT: Item = Item::named("knapped_flint");

pub static STONE_TAG: Tag = Tag::named("rock");

pub fn register(r: &mut Registry) {
    r.remove(&Item::named("base:wood_pickaxe"));
    r.remove(&Item::named("base:wood_axe"));
    r.remove(&Item::named("base:wood_hoe"));
    r.remove(&Item::named("base:wood_shovel"));

    r.remove(&Item::named("base:stone_hoe"));
    r.remove(&Item::named("base:stone_shovel"));
    r.remove(&Item::named("base:stone_axe"));
    r.remove(&Item::named("base:stone_pickaxe"));
    r.remove(&Item::named("base:stone_sword"));

    r.item(&SLATE_SHARD_ITEM)
        .on_use(|u: &mut ItemUse| {
            let (w, player) = (u.world(), u.entity());

            let inv = w.inventory(player);
            if let Some(offhand) = inv.find_group(OFF_HAND_SLOT) {
                let offhand_slot = offhand.get(0);

                let recipe = recipe_process(&WHETSTONE_SHARPENING, offhand_slot.item);
                let output = if let Some((output, _)) = recipe { output } else { ItemStack::new(0, 0) };
                lion_lib_api::inventory::try_to_put_in_slot(&w, player, output, &offhand, 0, 1);
            }

            true
        })
        .use_ticks(20 * 30)
        .places(&SLATE_SHARD)
        .tag("pebble/slate")
        .tag("pebble")
        .texture("slate_shard")
        .tab(&INGREDIENTS);

    r.block(&SLATE_SHARD)
        .sound_group("base:block.stone")
        .model_file("beauty_of_nature:pebble")
        .texture("beauty_of_nature:slate")
        .hardness(0.1)
        .density(0.05)
        .mined_by("pickaxe", tool_tier::WOOD)
        .not_solid()
        .replaceable()
        .shares_cell_with("#water")
        .on_sides(Facings::only(&[Dir::Down]))
        .facing(Facings::HORIZONTAL, Toward::Face)
        .tag("pebble")
        .drops(SLATE_SHARD_ITEM.name(), 1)
        .no_item();

    for (material, mining_speed, durability) in [
        ("limestone", 4.0, 145),
        ("granite", 4.1, 140),
        ("sandstone", 4.2, 125),
        ("marble", 4.1, 135),
        ("basalt", 3.9, 150),
        ("slate", 3.9, 155),
        ("obsidian", 4.5, 90),
        ("copper", 3.8, 165),
        ("iron", 3.7, 175),
    ] {
        r.item(Item::generated(format!("{material}_carved_rock")))
            .texture(&format!("stone/{material}_carved_rock"))
            .tag(&format!("carved_tool_rock/{material}"))
            .tab(&INGREDIENTS);
        r.item(Item::generated(format!("{material}_blunt_rock")))
            .texture(&format!("stone/{material}_blunt_rock"))
            .tag(&format!("blunt_tool_rock/{material}"))
            .tab(&INGREDIENTS);
        r.item(Item::generated(format!("{material}_sharp_rock")))
            .texture(&format!("stone/{material}_sharp_rock"))
            .tag(&format!("sharp_tool_rock/{material}"))
            .tab(&INGREDIENTS);
        r.item(Item::generated(format!("{material}_pointy_rock")))
            .texture(&format!("stone/{material}_pointy_rock"))
            .tag(&format!("pointy_tool_rock/{material}"))
            .tab(&INGREDIENTS);

        lion_lib_api::registry::create_tool_material(&format!("stone/{material}"), tool_tier::STONE, 1.0, mining_speed, durability)
            .add_axe(5.0, 0.91)
            .add_pickaxe()
            .add_club()
            .register(r);
    }

    r.item(&RAW_IRON_CHUNK)
        .tag("raw_chunk/iron")
        .tab(&INGREDIENTS);
    r.item(&RAW_IRON_NUGGET)
        .tag("raw_nugget/iron")
        .tab(&INGREDIENTS);

    r.item(&RAW_COPPER_CHUNK)
        .tag("raw_chunk/copper")
        .tab(&INGREDIENTS);
    r.item(&RAW_COPPER_NUGGET)
        .tag("raw_nugget/copper")
        .tab(&INGREDIENTS);

    r.item(&ANIMAL_HIDE).tag("animal_hide").tab(&INGREDIENTS);
    r.item(&PLANT_FIBRE).tag("plant_fibre").tab(&INGREDIENTS);
    r.item(&PLANT_STRING).tag("plant_string").tab(&INGREDIENTS);
    r.item(&KNAPPED_FLINT)
        .tag("knapped_flint")
        .tab(&INGREDIENTS);

    r.edit(&WOODEN_SWORD).attack_damage(1.5);

    r.edit(&FLINT)
        .on_use(knap_flint)
        .set(&FIRE_STARTER, 6000)
        .tag("campfire_starter");

    r.item(&JERKY)
        .tag("dried_meat")
        .tab(&FOOD)
        .set(&FOOD_VALUE, Food { hunger: 4, saturation: 6.0 })
        .use_ticks(32)
        .on_use(base_api::components::eat);

    lion_lib_api::registry::create_tool_material(&"flint", tool_tier::WOOD, 0.0, 1.1, 32)
        .add_axe(2.5, 0.8)
        .add_pickaxe()
        .add_knife()
        .register(r);
}

fn knap_flint(u: &mut ItemUse) -> bool {
    let w = u.world();
    let Some((pos, face)) = u.target_block() else { return false };

    if !STONE_TAG.on_block(w.block(pos)) {
        return false;
    }

    if !w.creative(u.entity()) {
        if w.random_below(5) > 0 {
            return true;
        }

        u.set_stack(u.stack().shrink(1));
        let offset = Dir::from_face(face).offset();
        w.spawn_item(pos.offset(offset.x, offset.y, offset.z).center(), ItemStack::new(KNAPPED_FLINT.id(), w.random_below(2) + 1));
        return true;
    }
    false
}
