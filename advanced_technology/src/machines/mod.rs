use weft_sdk::*;

mod coolers;
mod drills;
//mod fluid_tanks;
mod generators;
mod item_converters;
mod item_movers;
mod research;
mod smelters;
mod solar_panels;

pub fn register(r: &mut Registry) {
    drills::register(r);
    generators::register(r);
    item_converters::register(r);
    item_movers::register(r);
    research::register(r);
    smelters::register(r);
    solar_panels::register(r);
    coolers::register(r);
    //fluid_tanks::register(r);
}
