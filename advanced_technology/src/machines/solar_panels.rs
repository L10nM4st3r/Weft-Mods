use advanced_technology_api::*;
use weft_sdk::*;

pub static SOLAR_PANEL: Block = Block::named("solar_panel");

pub fn register(r: &mut Registry) {
    ////////////////////////////////////////////
    // Solar panel
    r.instance_component(&SOLAR_PANEL_COMPONENT, 0, 0);
    r.system(&SOLAR_PANEL_COMPONENT, tick_solar_panel);

    r.block(&SOLAR_PANEL)
        .sound_group("metal")
        .tag("machine")
        .tag("conductor")
        .texture("machine_level_1_conductive")
        .top("solar_panel_1_top")
        .sides("solar_panel_1_side")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .attach_with(&SOLAR_PANEL_COMPONENT, 16)
        .attach_with(&ENERGY, Energy { stored: 0, capacity: 16, max_in: 0, max_out: 16 });
}

fn tick_solar_panel(b: &mut SystemBatch<i64>) {
    let w = b.world();
    let daylight = w.daylight() as f64;
    let solar_panel_tick_rate = 16 - (daylight * 15.0) as u64;

    if daylight == 0.0 || w.game_time() % solar_panel_tick_rate > 0 {
        return;
    }

    for (owner, s, _ticks) in b.iter_mut() {
        let pos = w.block_location(owner.entity).unwrap().above();
        let power_percentage = (daylight / 15.0) * w.sky_light(pos) as f64;
        let weather = w.weather_at(pos);
        let mut daylight = w.daylight() as f64;

        if weather == weathers::RAIN.id() {
            daylight *= 0.8;
        } else if weather == weathers::THUNDER.id() {
            daylight *= 0.3;
        }

        let solar_panel_tick_rate = 16 - (daylight * 15.0) as u64;
        if w.game_time() % solar_panel_tick_rate > 0 {
            continue;
        }

        let generated_power = (s.clone() as f64 * power_percentage).ceil() as i64;
        if generated_power > 0 {
            add_power(w, owner, generated_power);
        }
    }
}
