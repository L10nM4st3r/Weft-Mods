use keytips_api::KeytipsTooltip;
use weft_sdk::*;

pub fn register(r: &mut Registry) {
    KeytipsTooltip::edit("advanced_technology:coal_generator_broken").register(r);

    KeytipsTooltip::edit("advanced_technology:item_hopper").register(r);

    KeytipsTooltip::edit("advanced_technology:item_transporter")
        .add_stat("transport_rate:8:5")
        .register(r);

    KeytipsTooltip::edit("advanced_technology:chute")
        .add_stat("transport_rate:16:5")
        .register(r);

    KeytipsTooltip::edit("advanced_technology:item_elevator")
        .add_stat("transport_rate:16:5")
        .register(r);

    KeytipsTooltip::edit("advanced_technology:drill")
        .add_stat("block_mining:{#d3d3d3}Iron:25%")
        .add_stat("consumes_energy:16")
        .register(r);

    KeytipsTooltip::edit("advanced_technology:solar_panel")
        .add_stat("generates_energy:Peak 16")
        .register(r);

    KeytipsTooltip::edit("advanced_technology:coal_generator")
        .add_stat("generates_energy:64")
        .add_stat("stores_energy:128")
        .register(r);

    KeytipsTooltip::edit("advanced_technology:smelter")
        .add_stat("consumes_energy:16")
        .add_stat("smelting_speed:80")
        .add_keyword("crafter")
        .register(r);

    KeytipsTooltip::edit("advanced_technology:alloy_smelter")
        .add_stat("consumes_energy:32")
        .add_stat("smelting_speed:50")
        .add_keyword("crafter")
        .register(r);

    KeytipsTooltip::edit("advanced_technology:research_node_1")
        .add_stat("consumes_energy:16")
        .register(r);

    KeytipsTooltip::edit("advanced_technology:machine_builder")
        .add_keyword("crafter")
        .register(r);

    KeytipsTooltip::edit("advanced_technology:battery_1")
        .add_stat("stores_energy:100,000")
        .register(r);

    KeytipsTooltip::edit("advanced_technology:crusher")
        .add_stat("stores_energy:128")
        .add_stat("consumes_energy:32")
        .add_keyword("crafter")
        .register(r);

    KeytipsTooltip::edit("advanced_technology:lathe")
        .add_stat("stores_energy:128")
        .add_stat("consumes_energy:32")
        .add_keyword("crafter")
        .register(r);

    KeytipsTooltip::edit("advanced_technology:air_cooler")
        .add_stat("stores_energy:128")
        .add_stat("consumes_energy:8")
        .add_stat("cooling:250")
        .register(r);

    ////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
    // ITEMS
    //keytips_api::set_keytips_tooltip(r, "advanced_technology:hammer", KeytipsTooltip::new().set_flavor_text("'THIS IS NOT A DRILL!'"));

    // keytips_api::set_keytips_tooltip(
    //     r,
    //     "item",
    //     "advanced_technology:hammer",
    //     KeytipsTooltip::new()
    //         .set_flavor_text("'THIS IS NOT A DRILL!'"),
    // );
}
