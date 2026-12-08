mod blocks;
mod brick_stove;
mod campfire;
mod crafting;
mod drying_rack;
mod items;
//mod quests;

use weft_sdk::*;

declare_mod!(deps: ["base", "beauty_of_nature"], init: init);
static COW: EntityKind = EntityKind::named("base:cow");

fn init(r: &mut Registry) {
    blocks::register(r);
    crafting::register(r);
    drying_rack::register(r);
    campfire::register(r);
    items::register(r);
    brick_stove::register(r);
    //quests::register(r);

    r.edit(&COW.loot())
        .clear()
        .pool(
            Pool::new().entry(
                Entry::item("base:beef")
                    .count(1, 3)
                    .smelted(&base_api::recipes::SMELTING),
            ),
        )
        .pool(Pool::new().items("animal_hide", 0, 2));

    keytips_api::KeytipsTooltip::edit("slow_start:drying_rack")
        .add_keyword("crafter")
        .register(r);
    keytips_api::KeytipsTooltip::edit("slow_start:brick_stove")
        .add_keyword("crafter")
        .register(r);
    keytips_api::KeytipsTooltip::edit("slow_start:campfire_base")
        .add_keyword("crafter")
        .register(r);

    // keytips_api::set_keytips_tooltip(
    //     r,
    //     "slow_start:animal_hide",
    //     keytips_api::KeytipsTooltip::new().set_description("Dry on a drying rack to turn into leather."),
    // );
    // keytips_api::set_keytips_tooltip(
    //     r,
    //     "slow_start:drying_rack",
    //     keytips_api::KeytipsTooltip::new()
    //         .set_description("Dries items such as meat or animal hides.")
    //         .add_keyword("crafter"),
    // );
    // keytips_api::set_keytips_tooltip(
    //     r,
    //     "slow_start:brick_stove",
    //     keytips_api::KeytipsTooltip::new()
    //         .set_description("Smelts ores by burning fuel.")
    //         .add_keyword("crafter"),
    // );
    // keytips_api::set_keytips_tooltip(
    //     r,
    //     "slow_start:campfire_base",
    //     keytips_api::KeytipsTooltip::new()
    //         .set_description("Place two campfire bases on top of one another to create a campfire.")
    //         .append_description(
    //             "Allows you to cook food very slowly. Put flint in fuel slot to start a fire, and keep it going with fuel.",
    //         ),
    // );
    // keytips_api::set_keytips_tooltip(
    //     r,
    //     "slow_start:campfire_complete",
    //     keytips_api::KeytipsTooltip::new().set_description(
    //         "Allows you to cook food very slowly. Put flint in fuel slot to start a fire, and keep it going with fuel.",
    //     ),
    // );
    // keytips_api::set_keytips_tooltip(
    //     r,
    //     "slow_start:raw_clay_single_brick",
    //     keytips_api::KeytipsTooltip::new().set_description("Takes about 2 minutes to dry when placed. Protect from the rain."),
    // );
}
