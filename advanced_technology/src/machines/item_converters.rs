use advanced_technology_api::*;
use weft_sdk::*;

pub static CRUSHER: Block = Block::named("crusher");
pub static CRUSHER_MENU: Menu = Menu::named("crusher");

pub static LATHE: Block = Block::named("lathe");
pub static LATHE_MENU: Menu = Menu::named("lathe");

pub fn register(r: &mut Registry) {
    ///////////////////////////////////////////////
    // Crusher
    r.instance_component(
        &CRUSHER_COMPONENT,
        CrusherComponent { progress: 0, progress_max: 0, speed: 1.0, consumes: 16 },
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
        .attach_with(&CRUSHER_COMPONENT, CrusherComponent { progress: 0, progress_max: 0, speed: 1.0, consumes: 32 })
        .attach_with(&ENERGY, Energy { stored: 0, capacity: TIER_1_MAX_ENERGY_CAPACITY_MACHINE, max_in: 32, max_out: 0 })
        .inventory(2)
        .opens(&CRUSHER_MENU);
    create_crusher_menu(r.menu(&CRUSHER_MENU));

    ///////////////////////////////////////////////
    // Lathe
    r.instance_component(
        &LATHE_COMPONENT,
        LatheComponent { progress: 0, progress_max: 0, speed: 1.0, consumes: 16 },
        component_flags::SAVE | component_flags::SYNC_MENU,
    );
    r.system(&LATHE_COMPONENT, tick_lathe);

    r.block(&LATHE)
        .sound_group("metal")
        .tag("machine")
        .model_file("lathe")
        .tag("conductor")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .attach_with(&LATHE_COMPONENT, LatheComponent { progress: 0, progress_max: 0, speed: 1.0, consumes: 32 })
        .attach_with(&ENERGY, Energy { stored: 0, capacity: TIER_1_MAX_ENERGY_CAPACITY_MACHINE, max_in: 32, max_out: 0 })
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
}

////////////////////////////////////////////
// Functions
fn tick_crusher(b: &mut SystemBatch<CrusherComponent>) {
    let w = b.world();
    for (owner, s, _ticks) in b.iter_mut() {
        (s.progress, s.progress_max, _) =
            lion_lib_api::machines::process_electric_converter(w, owner, s.progress, s.speed, s.consumes, &CRUSHER_RECIPES);
    }
}

fn tick_lathe(b: &mut SystemBatch<LatheComponent>) {
    let w = b.world();
    for (owner, s, _ticks) in b.iter_mut() {
        let active;
        (s.progress, s.progress_max, active) =
            lion_lib_api::machines::process_electric_converter(w, owner, s.progress, s.speed, s.consumes, &LATHE_RECIPES);
        //w.prop(owner.pos);
        let pos = w.block_location(owner.entity).unwrap();
        w.prop_set(pos, "active", if active { "true" } else { "false" });
    }
}
