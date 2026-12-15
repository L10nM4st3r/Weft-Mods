use base_api::recipes::SMELTING;
use weft_sdk::*;

pub const TIER_1_MAX_ENERGY_CAPACITY_MACHINE: i64 = 128;
/// 500 more energy than is needed to last 10 minutes with a constant energy defecit of 8E/t
pub const TIER_1_MAX_ENERGY_CAPACITY_BATTERY: i64 = 100_000;
pub static MACHINES: SoundCategory = SoundCategory::named("machines");
pub static GUNS: SoundCategory = SoundCategory::named("guns");

pub static ENVIRONMENT_TEMP: Component<i64> = Component::named("advanced_technology:environment_temperature");
pub static HEAT_STORAGE: Component<weft_sdk::resource::Storage> = Component::named("advanced_technology:heat_storage");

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
    pub struct CoalGenerator {
        pub burn: u32,
        pub burn_max: u32
    }
}
pub static COAL_GENERATOR_COMPONENT: Component<CoalGenerator> = Component::named("advanced_technology:coal_generator_generator");

pub static FLUID_TYPE_RECORD_COMP: Component<String> = Component::named("advanced-technology:fluid_type_record");
pub static FLUID_BLOCKRECORD_COMP: Component<u32> = Component::named("advanced-technology:fluid_block_record");
value! {
    pub struct FluidTank {
        pub kind: u32,
        pub fill_stage: u8,
        pub quantity: u64
    }
}
pub static FLUID_TANK_COMPONENT: Component<FluidTank> = Component::named("advanced_technology:fluid_tank");

value! {
    pub struct FluidPipe {
        pub kind: u32,
        pub fill_stage: u8,
        pub quantity: u64,
        pub pump_direction: u8, // Direction that the pipe is being pumped towards
        pub pump_strength: u8
    }
}
pub static FLUID_PIPE_COMPONENT: Component<FluidPipe> = Component::named("advanced_technology:fluid_pipe");

value! {
    pub struct FluidPump {
        pub pump_strength: u8,
        pub powered: bool
    }
}
pub static FLUID_PUMP_COMPONENT: Component<FluidPump> = Component::named("advanced_technology:fluid_pump");

value! {
    /// Generates power by consuming items.
    pub struct Cooler {
        pub active : bool
    }
}
pub static AIR_COOLER_COMPONENT: Component<Cooler> = Component::named("advanced_technology:air_cooler");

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
        pub consumes: i64,
        pub active: bool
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
        pub consumes: i64,
        pub active: bool
    }
}
pub static LATHE_COMPONENT: Component<LatheComponent> = Component::named("advanced_technology:lathe");
pub static LATHE_RECIPES: RecipeKind = RecipeKind::named("advanced_technology:lathe_recipes");

value! {
    /// Uses power to slice items.
    pub struct WasherComponent {
        pub progress: u32,
        pub progress_max: u32,
        pub speed: f32,
        pub consumes: i64,
        pub active: bool
    }
}
pub static WASHER_COMPONENT: Component<WasherComponent> = Component::named("advanced_technology:washer");
pub static WASHER_RECIPES: RecipeKind = RecipeKind::named("advanced_technology:washer_recipes");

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

pub fn create_solar_panel_menu(menu: MenuBuilder) -> MenuBuilder {
    menu.player_inventory()
        .screen(|ui| machine_screen(ui, true, |_| {}))
}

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
            machine_screen(ui, true, |ui| {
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
            machine_screen(ui, true, |ui| {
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

pub fn create_washer_menu(menu: MenuBuilder) -> MenuBuilder {
    menu.group("input", Slots::single().holder())
        .group("output", Slots::grid(2, 3).output().holder())
        .player_inventory()
        .recipes(&WASHER_RECIPES)
        .screen(|ui| {
            machine_screen(ui, true, |ui| {
                ui.row(S::row().gap(2.0).center(), |ui| {
                    ui.group("input");
                    ui.recipe_arrow_bind(|c| {
                        c.menu_component(&WASHER_COMPONENT)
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
            machine_screen(ui, true, |ui| {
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
            machine_screen(ui, true, |ui| {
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
        machine_screen(ui, true, |ui| {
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
                        let e = c.menu_component(&HEAT_STORAGE).unwrap_or_default();
                        out.set("advanced_technology.heat", &[Arg::Int(e.stored), Arg::Int(e.capacity)]);
                    });
                    ui.progress_bind("heat", S::default().size(80.0, 8.0), |c| {
                        c.menu_component(&HEAT_STORAGE)
                            .map_or(0.0, |e| ratio_i64(e.stored, e.capacity))
                    });
                }
            });
            ui.spacer();
            ui.row(S::row().gap(6.0), slots);
        });
        ui.player_inventory(true);
    });
}

pub fn add_heat(w: World, owner: Holder, heat: i64) {
    if let Some(e) = w.component_mut(owner.entity, &HEAT_STORAGE) {
        e.stored = (e.stored + heat).max(0);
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

pub fn process_heat_no_cooling(w: World, owner: Holder, break_sound: &Sound, on_overheat: u32) -> bool {
    if let Some(e) = w.component_mut(owner.entity, &HEAT_STORAGE) {
        if e.stored >= e.capacity {
            let pos = w.block_location(owner.entity).unwrap();
            let direction = w.prop(pos, "facing");

            w.set_block(pos, on_overheat);
            if !direction.is_none() {
                w.prop_set(pos, "facing", direction.unwrap());
            }
            w.play_sound(break_sound, pos.center(), 0.4);

            return true;
        }
    }
    false
}
pub fn process_heat(w: World, owner: Holder, break_sound: &Sound, on_overheat: u32) {
    if let Some(e) = w.component_mut(owner.entity, &HEAT_STORAGE) {
        let pos = w.block_location(owner.entity).unwrap();
        let environment_temp = w.component(pos, &ENVIRONMENT_TEMP).unwrap_or(0);

        if environment_temp == i64::MAX || w.game_time() % 600 == 0 {
            let temperature = (tetanus_api::get_constant_block_temperature(&w, pos) * 4.0) as i64;
            w.set_component(pos, &ENVIRONMENT_TEMP, temperature);
        }
        if environment_temp < e.stored && w.game_time() % 10 == 0 {
            e.stored -= (e.stored - environment_temp) / 10;
            e.stored = e.stored.max(0);
        }

        if e.stored >= e.capacity {
            let direction = w.prop(pos, "facing");

            w.set_block(pos, on_overheat);
            if !direction.is_none() {
                w.prop_set(pos, "facing", direction.unwrap());
            }
            w.play_sound(break_sound, pos.center(), 0.4);
        }
    }
}

pub fn ratio_u64(a: u64, b: u64) -> f32 {
    if b == 0 { 0.0 as f32 } else { (a as f64 / b as f64) as f32 }
}

pub fn ratio_i64(a: i64, b: i64) -> f32 {
    if b == 0 { 0.0 as f32 } else { (a as f64 / b as f64) as f32 }
}
