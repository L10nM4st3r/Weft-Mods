use base_api::components::FUEL;
use weft_sdk::*;

use crate::wrench::{WRENCHABLE_BLOCK_CONVERT, WRENCHABLE_BLOCK_COPY_FACING};

pub static CHUTE_COMPONENT: Component<u32> = Component::named("advanced_technology:chute");
pub static CHUTE: Block = Block::named("chute");
pub static CHUTE_MENU: Menu = Menu::named("chute");

pub static ELEVATOR_COMPONENT: Component<u32> = Component::named("advanced_technology:item_elevator");
pub static ELEVATOR: Block = Block::named("item_elevator");
pub static ELEVATOR_MENU: Menu = Menu::named("item_elevator");

pub static HOPPER_PULL_TICK_LOCKED: Component<u64> = Component::named("advanced_technology:hopper_pull_tick_locked");
pub static HOPPER_PUSH_TICK_LOCKED: Component<u64> = Component::named("advanced_technology:hopper_push_tick_locked");

pub static TRANSPORTER_COMPONENT: Component<u32> = Component::named("advanced_technology:item_transporter");
pub static TRANSPORTER_JUNCTION_COMPONENT: Component<u32> = Component::named("advanced_technology:item_transporter_junction");
pub static TRANSPORTER_JUNCTION_COMPONENT_UP: Component<u32> = Component::named("advanced_technology:item_transporter_junction_up");
pub static TRANSPORTER_JUNCTION_COMPONENT_ALT: Component<u32> = Component::named("advanced_technology:item_transporter_junction_alt");
pub static TRANSPORTER_JUNCTION_COMPONENT_UP_ALT: Component<u32> = Component::named("advanced_technology:item_transporter_junction_up_alt");

pub static TRANSPORTER: Block = Block::named("item_transporter");
pub static TRANSPORTER_MENU: Menu = Menu::named("item_transporter");
pub static TRANSPORTER_JUNCTION: Block = Block::named("item_transporter_junction");
pub static TRANSPORTER_JUNCTION_UP: Block = Block::named("item_transporter_junction_up");
pub static TRANSPORTER_JUNCTION_ALT: Block = Block::named("item_transporter_junction_alt");
pub static TRANSPORTER_JUNCTION_UP_ALT: Block = Block::named("item_transporter_junction_up_alt");

pub static HOPPER_COMPONENT: Component<u32> = Component::named("advanced_technology:item_hopper");
pub static HOPPER: Block = Block::named("item_hopper");
pub static HOPPER_MENU: Menu = Menu::named("item_hopper");

pub static ITEM_PIPES_EXTEND_TO: Tag = Tag::named("item_pipes_extend_to");
pub static ITEM_PIPES_EXTENDS: Tag = Tag::named("item_pipes_extends");
pub static TRANSPORTER_TAG: Tag = Tag::named("adv_tech:item_transporter_block");
pub static WRENCH_TAG: Tag = Tag::named("tools/wrench");

pub fn register(r: &mut Registry) {
    ////////////////////////////////////////////
    // Item Hopper
    r.instance_component(&HOPPER_PULL_TICK_LOCKED, 0, component_flags::SAVE);
    r.instance_component(&HOPPER_PUSH_TICK_LOCKED, 0, component_flags::SAVE);
    r.instance_component(&HOPPER_COMPONENT, 64, 0);
    r.system(&HOPPER_COMPONENT, tick_hopper);

    r.block(&HOPPER)
        .sound_group("metal")
        .model_file("hopper")
        .hitbox([0.0, 0.0, 0.0], [16.0, 3.0, 16.0])
        .hitbox([0.0, 3.0, 0.0], [3.0, 16.0, 16.0])
        .hitbox([3.0, 3.0, 0.0], [13.0, 16.0, 3.0])
        .hitbox([13.0, 3.0, 0.0], [16.0, 16.0, 16.0])
        .hitbox([3.0, 3.0, 13.0], [13.0, 16.0, 16.0])
        .outline([0.0, 0.0, 0.0], [16.0, 16.0, 16.0])
        .tag("item_transporter")
        .tag("heat_conductive")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .attach_with(&HOPPER_COMPONENT, 16)
        .attach(&HOPPER_PULL_TICK_LOCKED)
        .attach(&HOPPER_PUSH_TICK_LOCKED)
        .inventory(5)
        .opens(&HOPPER_MENU)
        .facing(Facings::HORIZONTAL, Toward::Player);
    create_item_mover_menu(r.menu(&HOPPER_MENU), 5);

    ////////////////////////////////////////////
    // Item Chute
    r.instance_component(&CHUTE_COMPONENT, 64, 0);
    r.system(&CHUTE_COMPONENT, tick_chute);

    r.block(&CHUTE)
        .sound_group("metal")
        .model_file("chute")
        .hitbox([0.0, 0.0, 0.0], [16.0, 16.0, 16.0])
        .outline([0.0, 0.0, 0.0], [16.0, 16.0, 16.0])
        .texture("machine_level_1_base")
        .ends("chute_top")
        .tag("item_transporter")
        .tag("heat_conductive")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .attach_with(&CHUTE_COMPONENT, 16)
        .attach(&HOPPER_PULL_TICK_LOCKED)
        .attach(&HOPPER_PUSH_TICK_LOCKED)
        .inventory(5)
        .opens(&CHUTE_MENU);
    create_item_mover_menu(r.menu(&CHUTE_MENU), 5);

    ////////////////////////////////////////////
    // Item Elevator
    r.instance_component(&ELEVATOR_COMPONENT, 64, 0);
    r.system(&ELEVATOR_COMPONENT, tick_elevator);

    r.block(&ELEVATOR)
        .sound_group("metal")
        .model_file("chute")
        .hitbox([0.0, 0.0, 0.0], [16.0, 16.0, 16.0])
        .outline([0.0, 0.0, 0.0], [16.0, 16.0, 16.0])
        .texture("item_elevator_side")
        .ends("chute_top")
        .tag("item_transporter")
        .tag("heat_conductive")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .attach_with(&ELEVATOR_COMPONENT, 16)
        .attach(&HOPPER_PULL_TICK_LOCKED)
        .attach(&HOPPER_PUSH_TICK_LOCKED)
        .inventory(5)
        .opens(&ELEVATOR_MENU);
    create_item_mover_menu(r.menu(&ELEVATOR_MENU), 5);

    ////////////////////////////////////////////
    // Item Transporter
    r.instance_component(&TRANSPORTER_COMPONENT, 64, 0);
    r.system(&TRANSPORTER_COMPONENT, |b| tick_transporter(b, 0));

    r.instance_component(&TRANSPORTER_JUNCTION_COMPONENT, 64, 0);
    r.system(&TRANSPORTER_JUNCTION_COMPONENT, |b| tick_transporter(b, 1));

    r.instance_component(&TRANSPORTER_JUNCTION_COMPONENT_UP, 64, 0);
    r.system(&TRANSPORTER_JUNCTION_COMPONENT_UP, |b| tick_transporter(b, 2));

    r.instance_component(&TRANSPORTER_JUNCTION_COMPONENT_ALT, 64, 0);
    r.system(&TRANSPORTER_JUNCTION_COMPONENT_ALT, |b| tick_transporter(b, 3));

    r.instance_component(&TRANSPORTER_JUNCTION_COMPONENT_UP_ALT, 64, 0);
    r.system(&TRANSPORTER_JUNCTION_COMPONENT_UP_ALT, |b| tick_transporter(b, 4));

    fn define_transporter(
        b: BlockBuilder,
        model: &str,
        texture: &str,
        component: &Component<u32>,
        move_amount: u32,
        facing: Facings,
        drops: &str,
        sprite: &str,
    ) {
        let model_prefix = model.to_string();
        b.sound_group("metal")
            .grid_placement()
            .tag("item_transporter")
            .tag("adv_tech:item_transporter_block")
            .tag("transporter_block")
            .tag("heat_conductive")
            .hardness(3.0)
            .mined_by("pickaxe", 0)
            .model_file(&model)
            .texture(texture)
            .item_texture(sprite)
            .drops(drops, 1)
            .tag("non_full_block")
            .tag("item_pipes_extend_to")
            .tag("item_pipes_extends")
            .prop("extension", ["e", "n", "s", "ns", "nCn", "sCs", "nsCn", "nsCs", "nsCns"])
            .states(move |p, s: State| {
                let extension = p.get("extension");
                let down_extension_box = if extension.starts_with("s") || extension.starts_with("ns") {
                    if extension.ends_with("Cs") || extension.ends_with("Cns") { 12.0 } else { 6.0 }
                } else {
                    0.0
                };
                let up_extension_box = if extension.starts_with("n") {
                    if extension.ends_with("Cn") || extension.ends_with("Cns") { 12.0 } else { 6.0 }
                } else {
                    0.0
                };
                s.model_file(&format!("{model_prefix}_extend_{extension}"))
                    .hitbox([6.0, 6.0, 6.0 - up_extension_box], [10.0, 10.0, 10.0 + down_extension_box])
                    .outline([6.0, 6.0, 6.0 - up_extension_box], [10.0, 10.0, 10.0 + down_extension_box])
            })
            .on_neighbor(|change: &mut BlockEvent| process_item_pipe_state(&change.world(), change.pos(), true))
            .on_place(|w: &World, change: &BlockChange| process_item_pipe_state(w, change.pos, true))
            .on_break(|w: &World, change: &BlockChange| process_near_item_pipe_state(w, change.pos))
            .facing(facing, Toward::Player)
            .attach_with(&component, move_amount)
            .attach(&HOPPER_PULL_TICK_LOCKED)
            .attach(&HOPPER_PUSH_TICK_LOCKED)
            .inventory(1)
            //             .on_use(|u: &mut Use| {
            //                 let (w, player) = (u.world(), u.player());
            //                 let inv = w.inventory(player);
            //                 let held = inv.get(w.selected_slot(player));
            //
            //                 if WRENCH_TAG.on_item(held.item) {
            //                     info!("USE");
            //                 }
            //                 //
            //                 true
            //             })
            .opens(&TRANSPORTER_MENU);
    }

    define_transporter(
        r.block(&TRANSPORTER),
        "item_transporter",
        "item_transporter",
        &TRANSPORTER_COMPONENT,
        8,
        Facings::ALL,
        TRANSPORTER.name(),
        "item_pipe",
    );
    define_transporter(
        r.block(&TRANSPORTER_JUNCTION),
        "item_transporter_junction_down",
        "item_transporter",
        &TRANSPORTER_JUNCTION_COMPONENT,
        8,
        Facings::HORIZONTAL,
        TRANSPORTER.name(),
        "item_pipe",
    );
    define_transporter(
        r.block(&TRANSPORTER_JUNCTION_UP),
        "item_transporter_junction_up",
        "item_transporter_alt",
        &TRANSPORTER_JUNCTION_COMPONENT_UP,
        8,
        Facings::HORIZONTAL,
        TRANSPORTER.name(),
        "item_pipe",
    );

    define_transporter(
        r.block(&TRANSPORTER_JUNCTION_ALT),
        "item_transporter_junction_down",
        "item_transporter_alt_inverted",
        &TRANSPORTER_JUNCTION_COMPONENT_ALT,
        8,
        Facings::HORIZONTAL,
        TRANSPORTER.name(),
        "item_pipe",
    );
    define_transporter(
        r.block(&TRANSPORTER_JUNCTION_UP_ALT),
        "item_transporter_junction_up",
        "item_transporter_inverted",
        &TRANSPORTER_JUNCTION_COMPONENT_UP_ALT,
        8,
        Facings::HORIZONTAL,
        TRANSPORTER.name(),
        "item_pipe",
    );

    //r.on_event(event, f);

    r.edit(&TRANSPORTER)
        .set_text(&WRENCHABLE_BLOCK_CONVERT, TRANSPORTER_JUNCTION.name())
        .set(&WRENCHABLE_BLOCK_COPY_FACING, 2);
    r.edit(&TRANSPORTER_JUNCTION)
        .set_text(&WRENCHABLE_BLOCK_CONVERT, TRANSPORTER_JUNCTION_ALT.name())
        .set(&WRENCHABLE_BLOCK_COPY_FACING, 2);
    r.edit(&TRANSPORTER_JUNCTION_ALT)
        .set_text(&WRENCHABLE_BLOCK_CONVERT, TRANSPORTER_JUNCTION_UP.name())
        .set(&WRENCHABLE_BLOCK_COPY_FACING, 2);
    r.edit(&TRANSPORTER_JUNCTION_UP)
        .set_text(&WRENCHABLE_BLOCK_CONVERT, TRANSPORTER_JUNCTION_UP_ALT.name())
        .set(&WRENCHABLE_BLOCK_COPY_FACING, 2);
    r.edit::<kind::Block>(&TRANSPORTER_JUNCTION_UP_ALT)
        .set_text(&WRENCHABLE_BLOCK_CONVERT, TRANSPORTER.name())
        .set(&WRENCHABLE_BLOCK_COPY_FACING, 2);

    create_item_mover_menu(r.menu(&TRANSPORTER_MENU), 1);
}

pub fn process_near_item_pipe_state(w: &World, pos: BlockPos) {
    for dx in -1..1 {
        for dy in -1..1 {
            for dz in -1..1 {
                let offset = pos.offset(dx, dy, dz);
                if ITEM_PIPES_EXTENDS.on_block(w.block(offset)) {
                    process_item_pipe_state(w, offset, false);
                }
            }
        }
    }
}

pub fn process_item_pipe_state(w: &World, pos: BlockPos, recursive: bool) {
    let down: BlockPos;
    let up: BlockPos;

    let facing = w.prop(pos, "facing").unwrap();
    let opposite_facing = Dir::from_name(facing).unwrap().opposite().name();
    match facing {
        "north" => {
            up = pos.offset(0, 0, 1);
            down = pos.offset(0, 0, -1);
        }
        "south" => {
            up = pos.offset(0, 0, -1);
            down = pos.offset(0, 0, 1);
        }
        "east" => {
            up = pos.offset(-1, 0, 0);
            down = pos.offset(1, 0, 0);
        }
        "west" => {
            up = pos.offset(1, 0, 0);
            down = pos.offset(-1, 0, 0);
        }
        "up" => {
            up = pos.below();
            down = pos.above();
        }
        _ => {
            up = pos.above();
            down = pos.below();
        }
    };

    let down_facing = w.prop(down, "facing").unwrap_or("none");
    let up_facing = w.prop(up, "facing").unwrap_or("none");
    let e_down = ITEM_PIPES_EXTEND_TO.on_block(w.block(down)) && !(facing == down_facing || opposite_facing == down_facing);
    let e_up = ITEM_PIPES_EXTEND_TO.on_block(w.block(up)) && !(facing == up_facing || opposite_facing == up_facing);

    let extension = if e_up && !e_down {
        "Cs"
    } else if !e_up && e_down {
        "Cn"
    } else if e_up && e_down {
        "Cns"
    } else {
        ""
    };

    let c_up = e_up || w.inventory(up).len() > 0;
    let c_down = e_down || w.inventory(down).len() > 0;

    let connection = if c_up && !c_down {
        "s"
    } else if !c_up && c_down {
        "n"
    } else if c_up && c_down {
        "ns"
    } else {
        "e"
    };

    w.prop_set(pos, "extension", &format!("{connection}{extension}"));

    if recursive {
        for n_pos in [pos.above(), pos.below(), pos.offset(1, 0, 0), pos.offset(-1, 0, 0), pos.offset(0, 0, 1), pos.offset(0, 0, -1)] {
            if ITEM_PIPES_EXTENDS.on_block(w.block(n_pos)) {
                process_item_pipe_state(w, n_pos, false);
            }
        }
    }
}

pub fn create_item_mover_menu(menu: MenuBuilder, slot_width: u32) -> MenuBuilder {
    menu.player_inventory()
        .group("chest", Slots::grid(slot_width, 1).holder())
        .screen(|ui| {
            machine_item_holder_screen(ui, |ui| {
                ui.column(S::column().gap(2.0).center(), |ui| {
                    ui.group("chest");
                });
            })
        })
}

fn machine_item_holder_screen(ui: &mut Ui, slots: impl FnOnce(&mut Ui)) {
    ui.panel("tier_1_machine_panel", S::column().pad(7.0).gap(4.0), |ui| {
        ui.title();
        ui.row(S::row().gap(6.0), slots);
        ui.player_inventory(true);
    });
}

fn get_pullable_item_from<'a>(w: &'a World, pos: BlockPos) -> (ItemStack, &'a str, u32) {
    let inv = w.inventory(pos);

    if let Some(group) = inv.find_group("output") {
        for slot in 0..group.len() {
            if group.get(slot).item != 0 {
                return (group.get(slot), "output", slot);
            }
        }
    }

    if let Some(group) = inv.find_group("chest") {
        for slot in 0..group.len() {
            if group.get(slot).item != 0 {
                return (group.get(slot), "chest", slot);
            }
        }
    }
    (ItemStack::new(0, 0), "", 0)
}

fn get_pullable_items_from(w: &World, pos: BlockPos) -> Vec<(ItemStack, String, u32)> {
    let inv = w.inventory(pos);
    let mut output: Vec<(ItemStack, String, u32)> = Vec::new();

    if let Some(group) = inv.find_group("output") {
        for slot in 0..group.len() {
            if group.get(slot).item != 0 {
                output.push((group.get(slot), "output".to_string(), slot));
            }
        }
    }

    if let Some(group) = inv.find_group("chest") {
        for slot in 0..group.len() {
            if group.get(slot).item != 0 {
                output.push((group.get(slot), "chest".to_string(), slot));
            }
        }
    }
    output
}

fn get_pullable_dropped_item_from<'a>(w: &'a World, pos: BlockPos) -> (ItemStack, u64) {
    let pickup_box_min = Vec3::new(pos.x as f64, pos.y as f64, pos.z as f64);
    let pickup_box_max = Vec3::new(pos.x as f64 + 1.0, pos.y as f64 + 1.5, pos.z as f64 + 1.0);

    let entities = w.entities_in(&Shape::cuboid(pickup_box_min, pickup_box_max), EntityFilter::kind(&ITEM).touching());
    //w.draw_box(None, pickup_box_min, pickup_box_max, 0xaebdef);

    for id in entities {
        let entity = w.entity(id).unwrap();
        if entity.on_ground > 0 || entity.age < 5 {
            return (w.inventory(id).get(0), id);
        }
    }
    (ItemStack::new(0, 0), 0)
}

/// Pulls items from `stack`, puts the remainder back into `inv`, and returns what was taken. Does not pick up more than `amount`.
fn pull_from_stack(inv: &SlotGroup, slot: u32, stack: ItemStack, amount: u32) -> ItemStack {
    let mut output = stack.shrink(0);
    output.count = stack.count.min(amount);

    let mut remainder_stack = stack.shrink(0);
    if stack.count as i64 - amount as i64 > 0 {
        remainder_stack.count -= amount;
    } else {
        remainder_stack = ItemStack::new(0, 0);
    }

    inv.set(slot, remainder_stack);
    output
}

fn pull_from_block(w: World, inv: Inventory, movable_items: u32, pos: BlockPos) -> bool {
    for (pullable_item, pullable_group_name, pullable_slot) in get_pullable_items_from(&w, pos) {
        let mut fuel_check = true; // This way because it's probably slightly faster than comparing strings

        for slot_category in ["fuel", "input", "chest"] {
            let Some(group) = inv.find_group(slot_category) else {
                fuel_check = false;
                continue;
            };

            if fuel_check {
                fuel_check = false;
                if FUEL.on_stack(&pullable_item).is_none() {
                    continue;
                }
            }

            let pull_item_check = pullable_item.shrink(pullable_item.count - 1);
            for slot in 0..group.len() {
                let item = group.get(slot);
                let room = item.room_for(pull_item_check);

                if room > 0 {
                    let max_count = movable_items.min(pullable_item.count).min(room);

                    let pullable_group = w.inventory(pos).group(&pullable_group_name);
                    let input_stack = pull_from_stack(&pullable_group, pullable_slot, pullable_item, max_count);
                    group.set(slot, item.merged(input_stack, 1));
                    return true;
                }
            }
        }
    }
    false
}

fn tick_chute(b: &mut SystemBatch<u32>) {
    let w = b.world();
    if w.game_time() % 5 > 0 {
        return;
    }

    for (owner, movable_items, _ticks) in b.iter_mut() {
        let inv = w.inventory(owner);
        let pos = w.block_location(owner.entity).unwrap();
        let signal = w.signal(pos);

        // When powered do not tick
        if signal > 0 {
            continue;
        }

        let can_push_to_chests = !pull_from_block(w, inv, *movable_items, pos.above());

        if can_push_to_chests {
            // Find if block below can hold items
            let inv2 = w.inventory(pos.below());
            if inv2.len() > 0 {
                pull_from_block(w, inv2, *movable_items, pos);
            }
            // Check if block below is empty, drop items on the ground
            else {
                let is_empty = w
                    .raycast(pos.center().offset(0.0, -0.6, 0.0), Vec3::new(0.0, -1.0, 0.0), 0.4, Ray::blocks().solid())
                    .is_none();

                if is_empty {
                    let (pullable_item, pullable_group_name, pullable_slot) = get_pullable_item_from(&w, pos);
                    if pullable_item.item > 0 {
                        w.spawn_item(
                            [pos.x as f32 + 0.5, pos.y as f32 - 0.4, pos.z as f32 + 0.5],
                            pull_from_stack(&inv.group(pullable_group_name), pullable_slot, pullable_item, *movable_items),
                        );
                    }
                }
            }
        }
    }
}

fn tick_elevator(b: &mut SystemBatch<u32>) {
    let w = b.world();
    if w.game_time() % 5 > 0 {
        return;
    }

    for (owner, movable_items, _ticks) in b.iter_mut() {
        let inv = w.inventory(owner);
        let pos = w.block_location(owner.entity).unwrap();
        let signal = w.signal(pos);

        // When powered do not tick
        if signal > 0 {
            continue;
        }

        let can_push_to_chests = !pull_from_block(w, inv, *movable_items, pos.below());
        if can_push_to_chests {
            // Find if block above can hold items
            let inv2 = w.inventory(pos.above());
            if inv2.len() > 0 {
                pull_from_block(w, inv2, *movable_items, pos);
            }
            // Check if block below is air, drop items on the ground
            else {
                let is_empty = w
                    .raycast(pos.center().offset(0.0, 0.6, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.4, Ray::blocks().solid())
                    .is_none();

                if is_empty {
                    let (pullable_item, pullable_group_name, pullable_slot) = get_pullable_item_from(&w, pos);
                    if pullable_item.item > 0 {
                        w.spawn_item(
                            [pos.x as f32 + 0.5, pos.y as f32 + 1.0, pos.z as f32 + 0.5],
                            pull_from_stack(&inv.group(pullable_group_name), pullable_slot, pullable_item, *movable_items),
                        );
                    }
                }
            }
        }
    }
}

fn tick_transporter(b: &mut SystemBatch<u32>, mode: u8) {
    let w = b.world();
    if w.game_time() % 5 > 0 {
        return;
    }

    fn is_pull_locked(w: &World, pos: BlockPos) -> bool {
        w.component(pos, &HOPPER_PULL_TICK_LOCKED).unwrap_or(0) == w.game_time()
    }
    fn is_push_locked(w: &World, pos: BlockPos) -> bool {
        w.component(pos, &HOPPER_PUSH_TICK_LOCKED).unwrap_or(0) == w.game_time()
    }

    for (owner, movable_items, _ticks) in b.iter_mut() {
        let inv = w.inventory(owner);
        let pos: BlockPos = w.block_location(owner.entity).unwrap();
        let signal = w.signal(pos);

        // When powered do not tick
        if signal > 0 {
            continue;
        }

        let hopper_push_tick_locked = is_push_locked(&w, pos);
        let hopper_pull_tick_locked = is_pull_locked(&w, pos);

        let mut take_from_pos: BlockPos;
        let mut destination_pos: BlockPos;

        let (alternate_output, alternate_input, alternate_output_pos, alternate_input_pos) = if mode == 1 {
            (true, false, pos.below(), pos)
        } else if mode == 2 {
            (true, false, pos.above(), pos)
        } else if mode == 3 {
            (false, true, pos, pos.below())
        } else if mode == 4 {
            (false, true, pos, pos.above())
        } else {
            (false, false, pos, pos)
        };

        match w.prop(pos, "facing").unwrap() {
            "north" => {
                take_from_pos = pos.offset(0, 0, 1);
                destination_pos = pos.offset(0, 0, -1);
            }
            "south" => {
                take_from_pos = pos.offset(0, 0, -1);
                destination_pos = pos.offset(0, 0, 1);
            }
            "east" => {
                take_from_pos = pos.offset(-1, 0, 0);
                destination_pos = pos.offset(1, 0, 0);
            }
            "west" => {
                take_from_pos = pos.offset(1, 0, 0);
                destination_pos = pos.offset(-1, 0, 0);
            }
            "up" => {
                take_from_pos = pos.below();
                destination_pos = pos.above();
            }
            _ => {
                take_from_pos = pos.above();
                destination_pos = pos.below();
            }
        };

        // Pull items from block behind

        let is_empty = lion_lib_api::inventory::is_inventory_empty(&inv);
        let old_from_pos = take_from_pos.clone();
        if alternate_input {
            take_from_pos = alternate_input_pos;
        }

        let mut has_taken_from_block = if hopper_pull_tick_locked
            || is_push_locked(&w, take_from_pos)
            || (TRANSPORTER_TAG.on_block(w.block(take_from_pos))
                && w.prop(take_from_pos, "facing").unwrap_or("none") == w.prop(pos, "facing").unwrap_or("none"))
        {
            false
        } else {
            pull_from_block(w, inv, *movable_items, take_from_pos)
        };

        if alternate_input && !has_taken_from_block {
            take_from_pos = old_from_pos;
            has_taken_from_block = if hopper_pull_tick_locked || is_push_locked(&w, take_from_pos) {
                false
            } else {
                pull_from_block(w, inv, *movable_items, take_from_pos)
            };
        }

        if has_taken_from_block {
            take_from_pos = pos.below();
            w.set_component(take_from_pos, &HOPPER_PUSH_TICK_LOCKED, w.game_time());
            w.set_component(pos, &HOPPER_PULL_TICK_LOCKED, w.game_time());
            if is_empty {
                w.set_component(pos, &HOPPER_PUSH_TICK_LOCKED, w.game_time());
                continue;
            }
        }

        let can_push_into_next = !(hopper_push_tick_locked || is_pull_locked(&w, destination_pos));
        let mut has_pushed = false;
        let mut is_empty = true;
        if can_push_into_next {
            // Find if block in front can be pushed into
            let old_dest_pos = destination_pos;
            if alternate_output {
                destination_pos = alternate_output_pos;
            }

            let inv2 = w.inventory(destination_pos);
            if inv2.len() > 0 {
                is_empty = lion_lib_api::inventory::is_inventory_empty(&inv2);
                has_pushed = pull_from_block(w, inv2, *movable_items, pos);
            }

            if has_pushed {
            } else if alternate_output {
                destination_pos = old_dest_pos;
                let inv2 = w.inventory(destination_pos);
                if inv2.len() > 0 {
                    is_empty = lion_lib_api::inventory::is_inventory_empty(&inv2);
                    has_pushed = pull_from_block(w, inv2, *movable_items, pos);
                }
            } else {
                is_empty = true;
            }
        } else {
            w.set_component(pos, &HOPPER_PUSH_TICK_LOCKED, w.game_time());
        }

        if has_pushed {
            w.set_component(destination_pos, &HOPPER_PULL_TICK_LOCKED, w.game_time());
            if is_empty {
                w.set_component(destination_pos, &HOPPER_PUSH_TICK_LOCKED, w.game_time());
            }
        }
    }
}

fn tick_hopper(b: &mut SystemBatch<u32>) {
    let w = b.world();
    if w.game_time() % 5 > 0 {
        return;
    }

    for (owner, movable_items, _ticks) in b.iter_mut() {
        //let inv = w.inventory(owner);
        let pos: BlockPos = w.block_location(owner.entity).unwrap();
        let signal = w.signal(pos);

        // When powered do not tick
        if signal > 0 {
            continue;
        }

        // Get item entities above
        let (pullable_item, item_id) = get_pullable_dropped_item_from(&w, pos);

        if pullable_item.item > 0 {
            let inv = w.inventory(owner);
            let chest_group = inv.group("chest");

            // Put item into inventory
            let new_stack = lion_lib_api::inventory::try_put_into_inventory(&chest_group, pullable_item, *movable_items);

            if new_stack.count < pullable_item.count {
                if new_stack.count == 0 {
                    w.despawn(item_id);
                } else {
                    w.inventory(item_id).set(0, new_stack);
                }
            }
        }
    }
}
