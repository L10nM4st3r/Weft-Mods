mod blocks;
mod blocks_crops;
mod blocks_rocks;
mod recipes;
//mod tree_physics;
mod mobs;
mod worldgen;

use weft_sdk::*;

// Allow beauty of nature to overwrite tough as rust's underground temperatures.
declare_mod!(deps: ["base"], after: ["tetanus"], before: [], init: init);

fn init(r: &mut Registry) {
    blocks::register(r);
    blocks_crops::register(r);
    blocks_rocks::register(r);
    recipes::register(r);
    mobs::register(r);
    worldgen::register(r);
    //tree_physics::register(r);
    // if r.has_mod("keytips") {
    //
    //
    //         KeytipsTooltip::edit("beauty_of_nature:lower_mantle_rock")
    //             .set_description("This super hot rock could possibly be refined to extract its valuable metals.")
    //             .register(r);
    //         KeytipsTooltip::edit("beauty_of_nature:upper_mantle_rock")
    //             .set_description("This super hot rock could possibly be refined to extract its valuable metals.")
    //             .register(r);
    //         KeytipsTooltip::edit("beauty_of_nature:core_alloy")
    //             .set_description("Extremely dense metal alloy found in the center of planets. If you were to somehow refine it, you could get a fortune of iron and nickel.")
    //             .register(r);
    //
    // }
}
