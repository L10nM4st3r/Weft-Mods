use advanced_technology_api::*;
use weft_sdk::*;

pub static CONDUCTIVE_MACHINE_CASING_BASE: Block = Block::named("conductive_machine_casing_base");
pub static MACHINE_CASING_BASE: Block = Block::named("machine_casing_base");
pub static STICKY_CONDUCTIVE_MACHINE_CASING_BASE: Block = Block::named("sticky_conductive_machine_casing_base");
pub static STICKY_MACHINE_CASING_BASE: Block = Block::named("sticky_machine_casing_base");

pub static CONDUCTIVE_MACHINE_CASING: Block = Block::named("conductive_machine_casing");
pub static MACHINE_CASING: Block = Block::named("machine_casing");
pub static STICKY_CONDUCTIVE_MACHINE_CASING: Block = Block::named("sticky_conductive_machine_casing");
pub static STICKY_MACHINE_CASING: Block = Block::named("sticky_machine_casing");

pub static CONDUCTIVE_MACHINE_CABLE: Block = Block::named("cable");

pub static BATTERY_1: Block = Block::named("battery_1");
pub static BATTERY_1_FRIED: Block = Block::named("battery_1_fried");
pub static BATTERY_1_MENU: Menu = Menu::named("battery_1");

pub static BATTERY_FAIL: Sound = Sound::named("machine.battery_fail");

value! {
    /// Uses power to smelt items.
    pub struct BatteryComponent {
        pub stored: i64,
        pub stage: i64,
    }
}
pub static BATTERY_COMPONENT: Component<BatteryComponent> = Component::named("advanced_technology:battery");

pub fn register(r: &mut Registry) {
    r.instance_component(&ENVIRONMENT_TEMP, 0, component_flags::SAVE);

    ////////////////////////////////////////////
    // Sounds
    r.sound(&BATTERY_FAIL)
        .files(&["machines/battery_fail"])
        .category(&MACHINES)
        .pitch(0.9, 1.1);

    ////////////////////////////////////////////
    // Machine Base Casing Blocks
    r.block(&MACHINE_CASING_BASE)
        .sound_group("metal")
        .texture("machine_level_1_base")
        .hardness(3.0)
        .mined_by("pickaxe", 0);
    r.block(&CONDUCTIVE_MACHINE_CASING_BASE)
        .sound_group("metal")
        .tag("conductor")
        .tag("cables")
        .tag("heat_conductive")
        .texture("machine_level_1_base_conductive")
        .hardness(3.0)
        .mined_by("pickaxe", 0);

    r.block(&STICKY_MACHINE_CASING_BASE)
        .sound_group("metal")
        .sticky()
        .texture("machine_level_1_base_sticky")
        .hardness(3.0)
        .mined_by("pickaxe", 0);
    r.block(&STICKY_CONDUCTIVE_MACHINE_CASING_BASE)
        .sound_group("metal")
        .sticky()
        .tag("conductor")
        .tag("cables")
        .tag("heat_conductive")
        .texture("machine_level_1_base_sticky_conductive")
        .hardness(3.0)
        .mined_by("pickaxe", 0);

    ////////////////////////////////////////////
    // Machine Casing Blocks
    r.block(&MACHINE_CASING)
        .sound_group("metal")
        .texture("machine_level_1")
        .hardness(3.0)
        .mined_by("pickaxe", 0);
    r.block(&CONDUCTIVE_MACHINE_CASING)
        .sound_group("metal")
        .tag("conductor")
        .tag("cables")
        .tag("heat_conductive")
        .texture("machine_level_1_conductive")
        .hardness(3.0)
        .mined_by("pickaxe", 0);

    r.block(&STICKY_MACHINE_CASING)
        .sound_group("metal")
        .sticky()
        .texture("machine_level_1_sticky")
        .hardness(3.0)
        .mined_by("pickaxe", 0);
    r.block(&STICKY_CONDUCTIVE_MACHINE_CASING)
        .sound_group("metal")
        .sticky()
        .tag("conductor")
        .tag("cables")
        .tag("heat_conductive")
        .texture("machine_level_1_sticky_conductive")
        .hardness(3.0)
        .mined_by("pickaxe", 0);

    r.block(&CONDUCTIVE_MACHINE_CABLE)
        .sound_group("metal")
        .grid_placement()
        .tag("conductor")
        .tag("cables")
        .tag("heat_conductive")
        .texture("machine_level_1")
        .hardness(1.0)
        .mined_by("pickaxe", 0)
        .joins(Facings::ALL, "#cables #machine")
        .states(|p, s| {
            let mut s = s
                .texture("machine_level_1")
                .model_box([5.0, 5.0, 5.0], [11.0, 11.0, 11.0]);
            for d in Dir::ALL.into_iter().filter(|d| p.is(d.name(), "true")) {
                let o = d.offset().to_array().map(|v| v as f32);
                let lo = [0, 1, 2].map(|a| {
                    if o[a] < 0.0 {
                        0.0
                    } else if o[a] > 0.0 {
                        11.0
                    } else {
                        5.0
                    }
                });
                let hi = [0, 1, 2].map(|a| {
                    if o[a] < 0.0 {
                        5.0
                    } else if o[a] > 0.0 {
                        16.0
                    } else {
                        11.0
                    }
                });
                s = s.model_box(lo, hi);
            }
            s
        });

    ////////////////////////////////////////////
    // Battery Level 1
    r.instance_component(&BATTERY_COMPONENT, BatteryComponent { stored: 0, stage: 0 }, component_flags::SAVE | component_flags::CARRIED);
    r.system(&BATTERY_COMPONENT, tick_battery);

    r.block(&BATTERY_1)
        .sound_group("metal")
        .tag("machine")
        .tag("conductor")
        .tag("heat_conductive")
        .texture("machine_level_1_conductive")
        .sides("battery_level_1_filled_0")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .prop("level", 0..=14)
        .attach(&BATTERY_COMPONENT)
        .tag("heat_conductive")
        .attach_with(&HEAT_STORAGE, weft_sdk::resource::Storage { stored: 0, capacity: 1000, max_in: 50, max_out: 50 })
        .on_place(|w: &World, change: &BlockChange| {
            let Some(e) = w.component(change.pos, &ENERGY) else { return };
            let Some(b) = w.component(change.pos, &BATTERY_COMPONENT) else { return };
            let mut e = e;

            e.stored = b.stored;
            w.set_component(change.pos, &ENERGY, e);
        })
        .states(|p, s: State| {
            let level = p.get("level");
            let level_number = level.parse::<u8>().unwrap();

            let s = s.sides(&format!("battery_level_1_filled_{level}"));
            if level_number > 0 { s.light_rgb(level_number + 1, level_number + 1, level_number) } else { s }
        })
        .attach_with(&ENERGY, Energy { stored: 0, capacity: TIER_1_MAX_ENERGY_CAPACITY_BATTERY, max_in: 128, max_out: 128 })
        .opens(&BATTERY_1_MENU);
    create_battery_menu(r.menu(&BATTERY_1_MENU));
    r.block(&BATTERY_1_FRIED)
        .tag("heat_conductive")
        .sound_group("metal")
        .tag("machine")
        .texture("machine_level_1")
        .sides("battery_fried")
        .hardness(3.0)
        .mined_by("pickaxe", 0);
}

fn tick_battery(b: &mut SystemBatch<BatteryComponent>) {
    let w = b.world();
    if w.game_time() % 5 > 0 {
        return;
    }

    for (owner, s, _ticks) in b.iter_mut() {
        let Some(e) = w.component(owner, &ENERGY) else { continue };
        let amount_per_stage = e.capacity / 14;
        let mut stage = (e.stored as f64 / amount_per_stage as f64) as i64;

        if e.stored > 0 && stage == 0 {
            stage = 1;
        }

        if s.stage != stage {
            let pos = w.block_location(owner.entity).unwrap();
            w.prop_set(pos, "level", stage.to_string().as_str());
        }

        s.stored = e.stored;
        process_heat_no_cooling(w, owner, &BATTERY_FAIL, BATTERY_1_FRIED.id());
    }
}
