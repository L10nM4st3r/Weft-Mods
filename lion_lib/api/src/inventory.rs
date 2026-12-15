use weft_sdk::*;

/// Pulls items from `stack` into `inv`, and returns what's left over. Does not pick up more than `amount`.
pub fn try_put_into_inventory(inv: &SlotGroup, mut stack: ItemStack, mut max_amount: u32) -> ItemStack {
    for slot in 0..inv.len() {
        // Does item match?
        let mut slot_stack = inv.get(slot);
        let room = slot_stack.room_for(ItemStack::new(stack.item, 1));

        if room > 0 {
            // Can merge slots
            let mergable = stack.count.min(max_amount).min(room);

            if slot_stack.item == 0 {
                inv.set(slot, stack.shrink(stack.count - mergable));
            } else {
                slot_stack.count += mergable;
                inv.set(slot, slot_stack);
            }
            stack.count -= mergable;
            max_amount -= mergable;

            if max_amount == 0 || stack.count == 0 {
                break;
            }
        }
    }

    stack
}

/// Pulls items from `stack` into `inv`, only adding to matching slots. Does not pick up more than `amount`.
pub fn try_put_into_inventory_matching(inv: &SlotGroup, mut stack: ItemStack, mut max_amount: u32) -> ItemStack {
    for slot in 0..inv.len() {
        let mut slot_stack = inv.get(slot);
        if slot_stack.item == 0 {
            continue;
        }

        let room = slot_stack.room_for(ItemStack::new(stack.item, 1));
        if room > 0 {
            let mergable = stack.count.min(max_amount).min(room);

            if slot_stack.item == 0 {
                inv.set(slot, stack.shrink(stack.count - mergable));
            } else {
                slot_stack.count += mergable;
                inv.set(slot, slot_stack);
            }
            stack.count -= mergable;
            max_amount -= mergable;

            if max_amount == 0 || stack.count == 0 {
                break;
            }
        }
    }

    stack
}

/// Attempts to put an item into a player's inventory. Will search through the player's hotbar,
/// then inventory, attempting to merge with existing slots.
/// Anything that does not fit is then added to an empty slot.
/// Returns what could not be added to the inventory.
pub fn try_put_stack_in_inventory(inv: &Inventory, stack: ItemStack, mut max_amount: u32) -> ItemStack {
    let old_amount = stack.count;
    let mut leftovers = try_put_into_inventory_matching(&inv.group("hotbar"), stack, max_amount);
    max_amount -= stack.count - old_amount;

    if leftovers.count > 0 && max_amount > 0 {
        let old_amount = stack.count;
        leftovers = try_put_into_inventory_matching(&inv.group("main"), leftovers, max_amount);
        max_amount -= stack.count - old_amount;

        if leftovers.count > 0 && max_amount > 0 {
            let old_amount = stack.count;
            leftovers = try_put_into_inventory(&inv.group("hotbar"), leftovers, max_amount);
            max_amount -= stack.count - old_amount;

            if leftovers.count > 0 && max_amount > 0 {
                leftovers = try_put_into_inventory(&inv.group("main"), leftovers, max_amount);
            }
        }
    }
    leftovers
}

/// Attempts to make a player pick up an item. Returns the item id of the dropped item, or `0` if none were dropped.
pub fn try_to_pick_up(w: &World, entity: u64, stack: ItemStack) -> u64 {
    let inv = w.inventory(entity);

    let leftovers = try_put_stack_in_inventory(&inv, stack, u32::MAX);
    if leftovers.count > 0 {
        return w.spawn_item(w.entity(entity).unwrap().pos, leftovers);
    }
    0
}

/// Attempts to put an item in a specific player's inventory slot. If not possible, will try to put it anywhere.
/// Returns the item id of the dropped item, or `0` if none were dropped.
pub fn try_to_put_in_slot(w: &World, entity: u64, stack: ItemStack, group: &SlotGroup, slot: u32, consume: u32) -> u64 {
    if stack.item <= 0 || stack.count <= 0 {
        return 0;
    }

    let to_slot = group.get(slot);

    if to_slot.count <= consume {
        group.set(slot, stack);
    } else {
        group.set(slot, to_slot.shrink(consume));
        return try_to_pick_up(&w, entity, stack);
    }
    0
}

///
pub fn block_has_inventory_space(w: &World, pos: BlockPos) -> bool {
    let inv = w.inventory(pos);
    inv.len() > 0 && is_inventory_empty(&inv)
}

/// Returns `true` if the inventory is empty (all slots have no items).
pub fn is_inventory_empty(inv: &Inventory) -> bool {
    for i in 0..inv.len() {
        if inv.get(i).item > 0 {
            return false;
        }
    }
    true
}
