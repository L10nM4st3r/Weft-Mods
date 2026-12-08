use base_api::components::FUEL;
use weft_sdk::*;

pub static CHUTE_COMPONENT: Component<u32> = Component::named("advanced_technology:chute");
pub static CHUTE: Block = Block::named("chute");
pub static CHUTE_MENU: Menu = Menu::named("chute");

pub static ELEVATOR_COMPONENT: Component<u32> = Component::named("advanced_technology:item_elevator");
pub static ELEVATOR: Block = Block::named("item_elevator");
pub static ELEVATOR_MENU: Menu = Menu::named("item_elevator");

pub static TRANSPORTER_COMPONENT: Component<u32> = Component::named("advanced_technology:item_transporter");
pub static TRANSPORTER: Block = Block::named("item_transporter");
pub static TRANSPORTER_MENU: Menu = Menu::named("item_transporter");

pub static HOPPER_COMPONENT: Component<u32> = Component::named("advanced_technology:item_hopper");
pub static HOPPER: Block = Block::named("item_hopper");
pub static HOPPER_MENU: Menu = Menu::named("item_hopper");

pub fn register(r: &mut Registry) {
    ////////////////////////////////////////////
    // Item Hopper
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
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .attach_with(&HOPPER_COMPONENT, 16)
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
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .attach_with(&CHUTE_COMPONENT, 16)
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
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .attach_with(&ELEVATOR_COMPONENT, 16)
        .inventory(5)
        .opens(&ELEVATOR_MENU);
    create_item_mover_menu(r.menu(&ELEVATOR_MENU), 5);

    ////////////////////////////////////////////
    // Item Transporter
    r.instance_component(&TRANSPORTER_COMPONENT, 64, 0);
    r.system(&TRANSPORTER_COMPONENT, tick_transporter);

    r.block(&TRANSPORTER)
        .sound_group("metal")
        .grid_placement()
        .texture("item_transporter")
        .sides("item_transporter_side")
        .tag("item_transporter")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .model_file("item_transporter")
        .hitbox([0.0, 0.0, 0.0], [16.0, 16.0, 16.0])
        .outline([0.0, 0.0, 0.0], [16.0, 16.0, 16.0])
        .facing(Facings::only(&Dir::ALL), Toward::Face)
        .attach_with(&TRANSPORTER_COMPONENT, 8)
        .inventory(1)
        .opens(&TRANSPORTER_MENU);
    create_item_mover_menu(r.menu(&TRANSPORTER_MENU), 1);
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
    let pickup_box_max = Vec3::new(pos.x as f64 + 1.0, pos.y as f64 + 1.6, pos.z as f64 + 1.0);

    let entities = w.entities_in(&Shape::cuboid(pickup_box_min, pickup_box_max), EntityFilter::kind(&ITEM).touching());

    for id in entities {
        let entity = w.entity(id).unwrap();
        if entity.on_ground > 0 {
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

fn tick_transporter(b: &mut SystemBatch<u32>) {
    let w = b.world();
    if w.game_time() % 5 > 0 {
        return;
    }

    for (owner, movable_items, _ticks) in b.iter_mut() {
        let inv = w.inventory(owner);
        let pos: BlockPos = w.block_location(owner.entity).unwrap();
        let signal = w.signal(pos);

        // When powered do not tick
        if signal > 0 {
            continue;
        }

        let take_from_pos: BlockPos;
        let destination_pos: BlockPos;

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
        let can_push_to_chests = !pull_from_block(w, inv, *movable_items, take_from_pos);
        if can_push_to_chests {
            // Find if block in front can be pushed into
            let inv2 = w.inventory(destination_pos);
            if inv2.len() > 0 {
                pull_from_block(w, inv2, *movable_items, pos);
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
