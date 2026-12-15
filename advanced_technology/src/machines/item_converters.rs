use advanced_technology_api::*;
use weft_sdk::*;

use crate::blocks::BATTERY_FAIL;

pub static CRUSHER: Block = Block::named("crusher");
pub static CRUSHER_BROKEN: Block = Block::named("crusher_broken");
pub static CRUSHER_MENU: Menu = Menu::named("crusher");

pub static LATHE: Block = Block::named("lathe");
pub static LATHE_BROKEN: Block = Block::named("lathe_broken");
pub static LATHE_MENU: Menu = Menu::named("lathe");

pub static WASHER: Block = Block::named("washer");
pub static WASHER_BROKEN: Block = Block::named("washer_broken");
pub static WASHER_MENU: Menu = Menu::named("washer");

static CRUSHER_SLAM: Sound = Sound::named("machine.crusher_slam");

pub fn register(r: &mut Registry) {
    ////////////////////////////////////////////
    // Sounds
    r.sound(&CRUSHER_SLAM)
        .files(&["machines/crusher_slam"])
        .category(&MACHINES)
        .pitch(0.45, 0.5)
        .volume(0.7);

    ///////////////////////////////////////////////
    // Crusher
    r.instance_component(
        &CRUSHER_COMPONENT,
        CrusherComponent { progress: 0, progress_max: 0, speed: 1.0, consumes: 16, active: false },
        component_flags::SAVE | component_flags::SYNC_MENU,
    );
    r.system(&CRUSHER_COMPONENT, tick_crusher);

    r.block(&CRUSHER)
        .sound_group("metal")
        .tag("machine")
        .texture("machine_level_1")
        .sides("crusher")
        .tag("conductor")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .attach_with(&CRUSHER_COMPONENT, CrusherComponent { progress: 0, progress_max: 0, speed: 1.0, consumes: 32, active: false })
        .attach_with(&ENERGY, Energy { stored: 0, capacity: TIER_1_MAX_ENERGY_CAPACITY_MACHINE, max_in: 32, max_out: 0 })
        .tag("heat_conductive")
        .attach_with(&HEAT_STORAGE, weft_sdk::resource::Storage { stored: 0, capacity: 500, max_in: 50, max_out: 50 })
        .attach_with(&ENVIRONMENT_TEMP, i64::MAX)
        .inventory(2)
        .prop("active", ["false", "true"])
        .states(|p, s: State| {
            let active = p.is("active", "true");
            s.sides(if active { "crusher_active" } else { "crusher" })
        })
        .opens(&CRUSHER_MENU);
    create_crusher_menu(r.menu(&CRUSHER_MENU));

    r.block(&CRUSHER_BROKEN)
        .tag("heat_conductive")
        .sound_group("metal")
        .tag("machine")
        .texture("machine_level_1_broken")
        .sides("crusher_broken")
        .hardness(3.0)
        .mined_by("pickaxe", 0);

    ///////////////////////////////////////////////
    // Lathe
    r.instance_component(
        &LATHE_COMPONENT,
        LatheComponent { progress: 0, progress_max: 0, speed: 1.0, consumes: 16, active: false },
        component_flags::SAVE | component_flags::SYNC_MENU,
    );
    r.system(&LATHE_COMPONENT, tick_lathe);

    r.block(&LATHE)
        .sound_group("metal")
        .tag("machine")
        .model_file("lathe")
        .tag("conductor")
        .cutout() // This makes it less laggy to render models with fully transparent pixels.
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .attach_with(&LATHE_COMPONENT, LatheComponent { progress: 0, progress_max: 0, speed: 1.0, consumes: 32, active: false })
        .attach_with(&ENERGY, Energy { stored: 0, capacity: TIER_1_MAX_ENERGY_CAPACITY_MACHINE, max_in: 32, max_out: 0 })
        .tag("heat_conductive")
        .attach_with(&HEAT_STORAGE, weft_sdk::resource::Storage { stored: 0, capacity: 500, max_in: 50, max_out: 50 })
        .attach_with(&ENVIRONMENT_TEMP, i64::MAX)
        .inventory(2)
        .opens(&LATHE_MENU)
        .facing(Facings::HORIZONTAL, Toward::Player)
        .prop("active", ["false", "true"])
        .states(|p, s: State| {
            let active = p.is("active", "true");
            s.model_texture("4", if active { "sawblade_spinning" } else { "sawblade" })
        })
        .hitbox([0.0, 0.0, 0.0], [16.0, 16.0, 16.0]);
    create_lathe_menu(r.menu(&LATHE_MENU));

    r.block(&LATHE_BROKEN)
        .tag("heat_conductive")
        .sound_group("metal")
        .tag("machine")
        .model_file("lathe")
        .facing(Facings::HORIZONTAL, Toward::Player)
        .model_texture("1", "machine_level_1_broken")
        .model_texture("2", "machine_level_1_broken")
        .hardness(3.0)
        .mined_by("pickaxe", 0);

    ///////////////////////////////////////////////
    // Washer
    r.instance_component(
        &WASHER_COMPONENT,
        WasherComponent { progress: 0, progress_max: 0, speed: 1.0, consumes: 16, active: false },
        component_flags::SAVE | component_flags::SYNC_MENU,
    );
    r.system(&WASHER_COMPONENT, tick_washer);

    r.block(&WASHER)
        .sound_group("metal")
        .tag("machine")
        .tag("conductor")
        .texture("machine_level_1")
        .sides("washer")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .attach_with(&WASHER_COMPONENT, WasherComponent { progress: 0, progress_max: 0, speed: 1.0, consumes: 16, active: false })
        .attach_with(&ENERGY, Energy { stored: 0, capacity: TIER_1_MAX_ENERGY_CAPACITY_MACHINE, max_in: 16, max_out: 0 })
        .tag("heat_conductive")
        .attach_with(&HEAT_STORAGE, weft_sdk::resource::Storage { stored: 0, capacity: 150, max_in: 50, max_out: 50 })
        .attach_with(&ENVIRONMENT_TEMP, i64::MAX)
        .inventory(7)
        .prop("active", ["false", "true"])
        .states(|p, s: State| {
            let active = p.is("active", "true");
            s.sides(if active { "washer_active" } else { "washer" })
        })
        .opens(&WASHER_MENU)
        .hitbox([0.0, 0.0, 0.0], [16.0, 16.0, 16.0]);
    create_washer_menu(r.menu(&WASHER_MENU));

    r.block(&WASHER_BROKEN)
        .tag("heat_conductive")
        .sound_group("metal")
        .tag("machine")
        .texture("machine_level_1_broken")
        .sides("washer_broken")
        .hardness(3.0)
        .mined_by("pickaxe", 0);
}

////////////////////////////////////////////
// Functions
fn tick_crusher(b: &mut SystemBatch<CrusherComponent>) {
    let w = b.world();
    let time = w.game_time();

    for (owner, s, _ticks) in b.iter_mut() {
        let active;
        (s.progress, s.progress_max, active) =
            lion_lib_api::machines::process_electric_converter(w, owner, s.progress, s.speed, s.consumes, &CRUSHER_RECIPES);
        let pos = w.block_location(owner.entity).unwrap();

        if s.active != active {
            s.active = active;
            w.prop_set(pos, "active", if active { "true" } else { "false" });
        }

        if active && time % 22 == 5 {
            w.play_sound(&CRUSHER_SLAM, pos.center(), 1.0);
        }

        process_heat_no_cooling(w, owner, &BATTERY_FAIL, CRUSHER_BROKEN.id());
    }
}

fn tick_washer(b: &mut SystemBatch<WasherComponent>) {
    let w = b.world();
    for (owner, s, _ticks) in b.iter_mut() {
        let active;
        (s.progress, s.progress_max, active) =
            lion_lib_api::machines::process_electric_converter_multi_output(w, owner, s.progress, s.speed, s.consumes, &WASHER_RECIPES);
        let pos = w.block_location(owner.entity).unwrap();

        if s.active != active {
            s.active = active;
            w.prop_set(pos, "active", if active { "true" } else { "false" });
        }

        process_heat_no_cooling(w, owner, &BATTERY_FAIL, WASHER_BROKEN.id());
    }
}

fn tick_lathe(b: &mut SystemBatch<LatheComponent>) {
    let w = b.world();

    for (owner, s, _ticks) in b.iter_mut() {
        let active;
        (s.progress, s.progress_max, active) =
            lion_lib_api::machines::process_electric_converter(w, owner, s.progress, s.speed, s.consumes, &LATHE_RECIPES);
        let pos = w.block_location(owner.entity).unwrap();

        if s.active != active {
            s.active = active;
            w.prop_set(pos, "active", if active { "true" } else { "false" });
        }

        process_heat_no_cooling(w, owner, &BATTERY_FAIL, LATHE_BROKEN.id());
    }
}
