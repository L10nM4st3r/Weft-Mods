use base_api::{
    components::{FLAMMABLE, FOOD as FOOD_VALUE, Food},
    tabs::{FOOD, NATURAL},
};
use tetanus_api::{DRINK, Drink, drink_item};
use weft_sdk::*;

/// Each crop: a wild plant found in the world, the crop it is planted as on farmland, and the
/// food both give.
const CROPS: [(&str, u32); 3] = [("carrot", 1), ("potato", 2), ("onion", 2)];
const CROPS_HITBOX_HEIGHT: [f32; 10] = [2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0];

pub fn register(r: &mut Registry) {
    let tetanus = r.has_mod("tetanus");

    for (name, thirst) in CROPS {
        let (wild, crop) = (Block::generated(format!("wild_{name}")), Block::generated(format!("{name}_crop")));
        r.block(wild)
            .sound_group("base:block.grass")
            .plant()
            .hitbox([3.0, 0.0, 3.0], [13.0, 10.0, 13.0])
            .needs_below("#plant_soil")
            .set(&FLAMMABLE, 15)
            .tag("plant")
            .shares_cell_with("#water")
            .tag("wild_crop")
            .tab(&NATURAL);
        r.loot(wild)
            .pool(Pool::new().entry(Entry::item(name).count(1, 3)));

        r.block(crop)
            .sound_group("base:block.grass")
            .prop("age", 0..=6)
            .states(move |p: &Props, s: State| {
                let age = p.get("age");
                let height = age
                    .parse::<usize>()
                    .ok()
                    .and_then(|index| CROPS_HITBOX_HEIGHT.get(index));
                s.texture(&format!("{name}_stage_{}", age))
                    .hitbox([3.0, 0.0, 3.0], [13.0, *height.unwrap_or(&4.0), 13.0])
            })
            .plant()
            .shares_cell_with("#water")
            .needs_below("#crop_soil")
            .grows(205.0, 9)
            .set(&FLAMMABLE, 15)
            .no_item();
        // Unripe it gives back what planted it, ripe up to three more.
        r.loot(crop)
            .pool(Pool::new().entry(Entry::item(name)))
            .pool(
                Pool::new()
                    .when(Cond::state("age=6"))
                    .entry(Entry::item(name).count(1, 3)),
            );

        let item = r
            .item(Item::generated(name.into()))
            .use_ticks(32)
            .set(&FOOD_VALUE, Food { hunger: 3, saturation: 2.0 })
            //.tag("can_always_eat")
            .places(crop)
            .tag(&format!("crops/{name}"))
            .set(&DRINK, Drink { thirst, wet_throat: thirst as f32 * 0.75 })
            .tab(&FOOD);

        if tetanus {
            item.on_use(drink_item);
        } else {
            item.on_use(base_api::components::eat);
        }
    }
}
