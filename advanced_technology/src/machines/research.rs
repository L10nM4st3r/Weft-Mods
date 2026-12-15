use advanced_technology_api::*;
use weft_sdk::*;

pub static RESEARCH_NODE_1: Block = Block::named("research_node_1");
pub static RESEARCH_NODE_1_BROKEN: Block = Block::named("research_node_1_broken");
pub static RESEARCH_NODE_1_MENU: Menu = Menu::named("research_node_1");

pub static MACHINE_BUILDER: Block = Block::named("machine_builder");
pub static MACHINE_BUILDER_MENU: Menu = Menu::named("machine_builder");

static GENERATOR_BREAK_DOWN: Sound = Sound::named("machine.generator_break_down");

pub fn register(r: &mut Registry) {
    ////////////////////////////////////////////
    // Machine Builder
    r.instance_component(
        &MACHINE_BUILDER_COMPONENT,
        MachineBuilder { accumulated_research: 0, next_stage: 8, current_stage: 0, had_output: false },
        component_flags::SAVE | component_flags::SYNC_MENU | component_flags::CARRIED,
    );
    r.system(&MACHINE_BUILDER_COMPONENT, tick_machine_builder);
    r.block(&MACHINE_BUILDER)
        .sound_group("metal")
        .texture("machine_level_1")
        .sides("machine_builder")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .attach(&MACHINE_BUILDER_COMPONENT)
        .inventory(11)
        .opens(&MACHINE_BUILDER_MENU);

    r.menu(&MACHINE_BUILDER_MENU)
        .group(
            "input",
            Slots::single()
                .priority(2, "#research_chip")
                .accepts("#research_chip")
                .input()
                .holder(),
        )
        .group("crafting", Slots::grid(3, 3).holder())
        .group("output", Slots::single().output().holder())
        .player_inventory()
        .recipes(&MACHINE_BUILDER_RECIPES)
        .screen(|ui| {
            ui.panel("tier_1_machine_panel", S::column().pad(7.0).gap(4.0), |ui| {
                ui.title();
                ui.row(S::row().gap(8.0), |ui| {
                    ui.column(S::column().gap(2.0), |ui| {
                        ui.text_bind(|_c, out| {
                            out.set("advanced_technology.research", &[]);
                        });
                        ui.progress_bind("energy", S::default().size(80.0, 8.0), |c| {
                            c.menu_component(&MACHINE_BUILDER_COMPONENT)
                                .map_or(0.0, |e| ratio_u64(e.accumulated_research, e.next_stage))
                        });
                        ui.text_bind(|c, out| {
                            let e = c.menu_component(&MACHINE_BUILDER_COMPONENT).unwrap();
                            out.set("advanced_technology.research_stage", &[Arg::Int(e.current_stage as i64)]);
                        });
                    });
                    ui.spacer();
                    ui.row(S::row().gap(6.0), |ui| {
                        ui.column(S::row().gap(2.0).center(), |ui: &mut Ui| {
                            ui.group("input");
                            ui.spacer();
                            ui.group("crafting");
                            ui.recipe_arrow();
                            ui.group("output");
                        });
                    });
                });
                ui.player_inventory(true);
            })
        });

    ////////////////////////////////////////////
    // Research Node 1
    r.instance_component(
        &RESEARCH_COMPONENT,
        Research { power_consumption: 16, generated: 1, generation_speed: 20, timer: 0, is_active: false },
        component_flags::SAVE | component_flags::SYNC_MENU,
    );
    r.system(&RESEARCH_COMPONENT, tick_research_generator);
    r.block(&RESEARCH_NODE_1)
        .sound_group("metal")
        .tag("machine")
        .tag("conductor")
        .tag("heat_producer")
        .texture("machine_level_1_conductive")
        .sides("research_node_1")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .prop("active", ["false", "true"])
        .states(|p, s: State| s.sides(if p.is("active", "true") { "research_node_1_active" } else { "research_node_1" }))
        .attach_with(&ENERGY, Energy { stored: 0, capacity: TIER_1_MAX_ENERGY_CAPACITY_MACHINE, max_in: 16, max_out: 0 })
        .attach_with(
            &RESEARCH_COMPONENT,
            Research { power_consumption: 16, generated: 1, generation_speed: 20 * 60, timer: 0, is_active: false },
        )
        .tag("heat_conductive")
        .attach_with(&HEAT_STORAGE, weft_sdk::resource::Storage { stored: 0, capacity: 100, max_in: 50, max_out: 50 })
        .attach_with(&ENVIRONMENT_TEMP, i64::MAX)
        .inventory(1)
        .opens(&RESEARCH_NODE_1_MENU);
    create_research_generator_menu(r.menu(&RESEARCH_NODE_1_MENU));

    r.block(&RESEARCH_NODE_1_BROKEN)
        .tag("heat_conductive")
        .sound_group("metal")
        .tag("machine")
        .texture("machine_level_1_broken")
        .sides("research_node_1_broken")
        .hardness(3.0)
        .mined_by("pickaxe", 0);
}

fn tick_research_generator(b: &mut SystemBatch<Research>) {
    let w = b.world();

    for (owner, research, _ticks) in b.iter_mut() {
        let output_slot = w.inventory(owner).group("output");
        let output = output_slot.get(0);

        let is_active;
        if let Some(mut e) = w.component(owner, &ENERGY) {
            if e.stored > research.power_consumption && output.count < 64 {
                e.stored -= research.power_consumption;
                w.set_component(owner, &ENERGY, e);

                add_heat(w, owner, 1);

                research.timer += 1;
                is_active = true;
            } else if research.timer > 0 {
                research.timer -= 1;
                is_active = false;
            } else {
                is_active = false;
            }

            if research.timer >= research.generation_speed {
                research.timer = 0;
                output_slot.set(
                    0,
                    output.merged(
                        ItemStack::new(Item::generated(format!("advanced_technology:research_chip_{}", research.generated)).id(), 1),
                        1,
                    ),
                );
            }

            process_heat(w, owner, &GENERATOR_BREAK_DOWN, crate::blocks::MACHINE_CASING.id());
        } else {
            is_active = false;
        }

        if is_active != research.is_active {
            let pos = w.block_location(owner.entity).unwrap();
            w.prop_set(pos, "active", if is_active { "true" } else { "false" });
            research.is_active = is_active;
        }
    }
}

fn tick_machine_builder(b: &mut SystemBatch<MachineBuilder>) {
    let w = b.world();

    for (owner, s, _ticks) in b.iter_mut() {
        let inv = w.inventory(owner);
        let (input_slot, crafting_slot, output_slot) = (inv.group("input"), inv.group("crafting"), inv.group("output"));
        let (input, output) = (input_slot.get(0), output_slot.get(0));

        // Check output slot was not taken from
        if s.had_output && output.count == 0 {
            // Consume every ingredient
            for slot in 0..crafting_slot.len() {
                crafting_slot.set(slot, crafting_slot.get(slot).shrink(1));
            }
            s.had_output = false;
        }

        let crafting_slot_arr: Vec<ItemStack> = (0..crafting_slot.len())
            .map(|i| crafting_slot.get(i))
            .collect();

        let recipe_data = recipe_grid(&MACHINE_BUILDER_RECIPES, &crafting_slot_arr, 3, 3);

        if (!recipe_data.is_none())
            && let Some(research_requirement) = recipe_data.unwrap().value(&RESEARCH_REQUIREMENT)
        {
            if s.current_stage as u32 >= research_requirement {
                let expected_output = recipe_grid_output(&MACHINE_BUILDER_RECIPES, &crafting_slot_arr, 3, 3);

                s.had_output = expected_output.count > 0;
                output_slot.set(0, expected_output);
            }
        }

        if let Some(e) = RESEARCH_CHIP.on_stack(&input) {
            s.accumulated_research += e.stored as u64 * input.count as u64;
            input_slot.set(0, ItemStack::new(0, 0));

            while s.accumulated_research >= s.next_stage {
                s.accumulated_research -= s.next_stage;
                s.current_stage += 1;
                s.next_stage = (s.current_stage * s.current_stage) + 8;
            }
        }
    }
}
