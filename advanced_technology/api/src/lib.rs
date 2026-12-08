use base_api::recipes::SMELTING;
use weft_sdk::*;

pub const TIER_1_MAX_ENERGY_CAPACITY_MACHINE: i64 = 128;
/// 500 more energy than is needed to last 10 minutes with a constant energy defecit of 8E/t
pub const TIER_1_MAX_ENERGY_CAPACITY_BATTERY: i64 = 100_000;
pub static MACHINES: SoundCategory = SoundCategory::named("machines");

value! {
    #[derive(Default)]
    /// Generates power by consuming items.
    pub struct Machine {
        /// The current heat of the machine.
        pub heat: i32,
        /// The machine's heat tolerance.
        pub heat_tolerance: i32,
        pub environment_temp: i32
    }
}
pub static MACHINE_COMPONENT: Component<Machine> = Component::named("advanced_technology:machine");

/////////////////////////////////////////////////////////////////////////////////
///////  MACHINE BUILDER
/////////////////////////////////////////////////////////////////////////////////

value! {
    /// Generates power by consuming items.
    pub struct MachineBuilder {
        pub accumulated_research: u64,
        pub next_stage: u64,
        pub current_stage: u64,
        pub had_output : bool,
    }
}
pub static MACHINE_BUILDER_COMPONENT: Component<MachineBuilder> = Component::named("advanced_technology:machine_builder");
pub static MACHINE_BUILDER_RECIPES: RecipeKind = RecipeKind::named("advanced_technology:machine_builder_recipes");

/////////////////////////////////////////////////////////////////////////////////
///////  GENERATORS
/////////////////////////////////////////////////////////////////////////////////

pub static SOLAR_PANEL_COMPONENT: Component<i64> = Component::named("advanced_technology:solar_panel");

value! {
    /// Generates power by consuming items.
    pub struct DrillComponent {
        pub consumed: i64,
        pub mining_speed: f32,
        pub mining_time: f32,
        pub mining_level: u32,
        pub active: bool
    }
}
pub static DRILL_COMPONENT: Component<DrillComponent> = Component::named("advanced_technology:drill");

value! {
    /// Generates power by consuming items.
    pub struct CoalGenerator {
        /// How many ticks of fuel remain.
        pub burn: u32,
        pub burn_max: u32
    }
}
pub static COAL_GENERATOR_COMPONENT: Component<CoalGenerator> = Component::named("advanced_technology:coal_generator_generator");

value! {
    /// Uses power to smelt items.
    pub struct SmelterComponent {
        pub cook: u32,
        pub cook_max: u32,
        pub cook_speed: f32,
        pub consumes: i64,
        pub lit: bool
    }
}
pub static SMELTER_COMPONENT: Component<SmelterComponent> = Component::named("advanced_technology:smelter");
value! {
    /// Uses power to smelt items.
    pub struct AlloySmelterComponent {
        pub cook: u32,
        pub cook_max: u32,
        pub cook_speed: f32,
        pub consumes: i64,
        pub lit: bool
    }
}
pub static ALLOY_SMELTER_COMPONENT: Component<AlloySmelterComponent> = Component::named("advanced_technology:alloy_smelter");
pub static ALLOY_SMELTER_RECIPES: RecipeKind = RecipeKind::named("advanced_technology:alloy_smelter_recipes");

value! {
    /// Uses power to crush items.
    pub struct CrusherComponent {
        pub progress: u32,
        pub progress_max: u32,
        pub speed: f32,
        pub consumes: i64
    }
}
pub static CRUSHER_COMPONENT: Component<CrusherComponent> = Component::named("advanced_technology:crusher");
pub static CRUSHER_RECIPES: RecipeKind = RecipeKind::named("advanced_technology:crusher_recipes");

value! {
    /// Uses power to slice items.
    pub struct LatheComponent {
        pub progress: u32,
        pub progress_max: u32,
        pub speed: f32,
        pub consumes: i64
    }
}
pub static LATHE_COMPONENT: Component<LatheComponent> = Component::named("advanced_technology:lathe");
pub static LATHE_RECIPES: RecipeKind = RecipeKind::named("advanced_technology:lathe_recipes");

/////////////////////////////////////////////////////////////////////////////////
///////  RESEARCH
/////////////////////////////////////////////////////////////////////////////////

value! {
    /// Generates research by consuming power.
    pub struct Research {pub generated:i32, pub generation_speed:u32, pub timer:u32, pub power_consumption:i64, pub is_active:bool}
}
pub static RESEARCH_COMPONENT: Component<Research> = Component::named("advanced_technology:research_component");

value! {
    /// Generates research by consuming power.
    pub struct ResearchChip {pub stored:i64}
}
pub static RESEARCH_CHIP: Component<ResearchChip> = Component::named("advanced_technology:research_chip_item");

pub static RESEARCH_REQUIREMENT: Component<u32> = Component::named("advanced_technology:machine_builder_recipe");

/////////////////////////////////////////////////////////////////////////////////
///////  OTHER
/////////////////////////////////////////////////////////////////////////////////

pub fn create_consumer_generator_menu(menu: MenuBuilder) -> MenuBuilder {
    menu.group(
        "fuel",
        Slots::single()
            .accepts("#fuel")
            .input()
            .background("base:slot_fuel")
            .tooltip("block.advanced_technology.fuel_slot")
            .holder(),
    )
    .player_inventory()
    .screen(|ui| {
        machine_screen(ui, true, |ui| {
            ui.column(S::column().gap(2.0).center(), |ui| {
                ui.group("fuel");
                ui.progress_bind_dir("flame", S::default().size(14.0, 14.0), abi::ui_dir::UP, |c| {
                    c.menu_component(&COAL_GENERATOR_COMPONENT)
                        .map_or(0.0, |m| ratio(m.burn, m.burn_max))
                });
            });
        })
    })
}

pub fn create_crusher_menu(menu: MenuBuilder) -> MenuBuilder {
    menu.group("input", Slots::single().holder())
        .group("output", Slots::single().output().holder())
        .player_inventory()
        .recipes(&CRUSHER_RECIPES)
        .screen(|ui| {
            machine_screen(ui, false, |ui| {
                ui.row(S::row().gap(2.0).center(), |ui| {
                    ui.group("input");
                    ui.recipe_arrow_bind(|c| {
                        c.menu_component(&CRUSHER_COMPONENT)
                            .map_or(0.0, |m| ratio(m.progress, m.progress_max))
                    });
                    ui.group("output");
                });
            })
        })
}

pub fn create_lathe_menu(menu: MenuBuilder) -> MenuBuilder {
    menu.group("input", Slots::single().holder())
        .group("output", Slots::single().output().holder())
        .player_inventory()
        .recipes(&LATHE_RECIPES)
        .screen(|ui| {
            machine_screen(ui, false, |ui| {
                ui.row(S::row().gap(2.0).center(), |ui| {
                    ui.group("input");
                    ui.recipe_arrow_bind(|c| {
                        c.menu_component(&LATHE_COMPONENT)
                            .map_or(0.0, |m| ratio(m.progress, m.progress_max))
                    });
                    ui.group("output");
                });
            })
        })
}

pub fn create_smelter_menu(menu: MenuBuilder) -> MenuBuilder {
    menu.group("input", Slots::single().holder())
        .group("output", Slots::single().output().holder())
        .player_inventory()
        .recipes(&SMELTING)
        .screen(|ui| {
            machine_screen(ui, false, |ui| {
                ui.row(S::row().gap(2.0).center(), |ui| {
                    ui.group("input");
                    ui.recipe_arrow_bind(|c| {
                        c.menu_component(&SMELTER_COMPONENT)
                            .map_or(0.0, |m| ratio(m.cook, m.cook_max))
                    });
                    ui.group("output");
                });
            })
        })
}

pub fn create_alloy_smelter_menu(menu: MenuBuilder) -> MenuBuilder {
    menu.group("input", Slots::grid(1, 2).holder())
        .group("output", Slots::single().output().holder())
        .player_inventory()
        .recipes(&ALLOY_SMELTER_RECIPES)
        .screen(|ui| {
            machine_screen(ui, false, |ui| {
                ui.row(S::row().gap(2.0).center(), |ui| {
                    ui.group("input");
                    ui.recipe_arrow_bind(|c| {
                        c.menu_component(&ALLOY_SMELTER_COMPONENT)
                            .map_or(0.0, |m| ratio(m.cook, m.cook_max))
                    });
                    ui.group("output");
                });
            })
        })
}

pub fn create_research_generator_menu(menu: MenuBuilder) -> MenuBuilder {
    menu.group("output", Slots::single().accepts("#output").output().holder())
        .player_inventory()
        .screen(|ui| {
            machine_screen(ui, true, |ui| {
                ui.column(S::row().gap(2.0).center(), |ui| {
                    ui.recipe_arrow_bind(|c| {
                        c.menu_component(&RESEARCH_COMPONENT)
                            .map_or(0.0, |m| ratio(m.timer, m.generation_speed))
                    });
                    ui.group("output");
                });
            })
        })
}

pub fn create_battery_menu(menu: MenuBuilder) -> MenuBuilder {
    menu.player_inventory().screen(|ui| {
        machine_screen(ui, false, |ui| {
            ui.column(S::column().gap(2.0).center(), |_ui| {});
        })
    })
}

fn machine_screen(ui: &mut Ui, show_heat: bool, slots: impl FnOnce(&mut Ui)) {
    ui.panel("tier_1_machine_panel", S::column().pad(7.0).gap(4.0), |ui| {
        ui.title();
        ui.row(S::row().gap(8.0), |ui| {
            ui.column(S::column().gap(2.0), |ui| {
                ui.text_bind(|c, out| {
                    let e = c.menu_component(&ENERGY).unwrap_or_default();
                    out.set("advanced_technology.energy", &[Arg::Int(e.stored), Arg::Int(e.capacity)]);
                });
                ui.progress_bind("energy", S::default().size(80.0, 8.0), |c| {
                    c.menu_component(&ENERGY)
                        .map_or(0.0, |e| ratio(e.stored as u32, e.capacity as u32))
                });
                if show_heat {
                    ui.text_bind(|c, out| {
                        let e = c.menu_component(&MACHINE_COMPONENT).unwrap_or_default();
                        out.set("advanced_technology.heat", &[Arg::Int(e.heat.into()), Arg::Int(e.heat_tolerance.into())]);
                    });
                    ui.progress_bind("heat", S::default().size(80.0, 8.0), |c| {
                        c.menu_component(&MACHINE_COMPONENT)
                            .map_or(0.0, |e| ratio(e.heat as u32, e.heat_tolerance as u32))
                    });
                }
            });
            ui.spacer();
            ui.row(S::row().gap(6.0), slots);
        });
        ui.player_inventory(true);
    });
}

pub fn add_heat(w: World, owner: Holder, heat: i32) {
    if let Some(mut e) = w.component(owner, &MACHINE_COMPONENT) {
        e.heat = e.heat + heat;
        w.set_component(owner, &MACHINE_COMPONENT, e);
    }
}

pub fn add_power(w: World, owner: Holder, power: i64) {
    if let Some(mut e) = w.component(owner, &ENERGY) {
        e.stored = (e.stored + power).min(e.capacity);
        w.set_component(owner, &ENERGY, e);
    }
}

pub fn play_sound_interval(w: World, pos: BlockPos, ticks: u64, sound: &Sound) {
    if w.game_time() % ticks == 0 {
        w.play_sound(sound, pos.center(), 0.4);
    }
}

pub fn process_heat(w: World, owner: Holder, break_sound: &Sound, on_overheat: u32) {
    if let Some(mut e) = w.component(owner, &MACHINE_COMPONENT) {
        let pos = w.block_location(owner.entity).unwrap();
        if e.environment_temp == i32::MAX {
            let temperature = tetanus_api::get_constant_block_temperature(&w, pos) as i32;
            e.environment_temp = temperature * 4;
        }
        if e.environment_temp < e.heat {
            e.heat -= (e.heat - e.environment_temp) / 5;
            e.heat = e.heat.max(0);
            w.set_component(owner, &MACHINE_COMPONENT, e);
        }

        if e.heat >= e.heat_tolerance {
            //let direction = w.prop(pos, "facing").unwrap();

            w.set_block(pos, on_overheat);
            //w.prop_set(pos, "facing", direction);
            w.play_sound(break_sound, pos.center(), 0.4);
        }
    }
}

pub fn ratio_u64(a: u64, b: u64) -> f32 {
    if b == 0 { 0.0 as f32 } else { (a as f64 / b as f64) as f32 }
}
