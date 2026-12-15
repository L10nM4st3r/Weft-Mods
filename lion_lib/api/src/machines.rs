use weft_sdk::*;

/// Converts one item into a different item.
/// Returns the new `progress`, `progress_max`, and whether or not it is active.
pub fn process_electric_converter(
    w: World,
    owner: Holder,
    mut progress: u32,
    speed: f32,
    consumes: i64,
    recipes: &RecipeKind,
) -> (u32, u32, bool) {
    let inv = w.inventory(owner);
    let (input_slot, output_slot) = (inv.group("input"), inv.group("output"));
    let (input, output) = (input_slot.get(0), output_slot.get(0));

    let recipe = (!input.is_empty())
        .then(|| recipe_process(recipes, input.item))
        .flatten();
    let fits = recipe.is_some_and(|(out, _)| output.room_for(out) > 0);

    let Some(e) = w.component_mut(owner.entity, &ENERGY) else { return (0, 1, false) };
    if !fits || e.stored < consumes {
        return (0, 1, false);
    }

    let (out, time) = recipe.unwrap();
    let progress_max = ((time as f32 * speed) as u32).max(1);

    e.stored = e.stored - consumes;

    progress += 1;
    if progress >= progress_max {
        progress = 0;
        input_slot.set(0, input.shrink(1));
        output_slot.set(0, output.merged(out, 1));
    }
    (progress, progress_max, true)
}

/// Converts one item into two different items.
/// Returns the new `progress`, `progress_max`, and whether or not it is active.
pub fn process_electric_converter_multi_output(
    w: World,
    owner: Holder,
    mut progress: u32,
    speed: f32,
    consumes: i64,
    recipes: &RecipeKind,
) -> (u32, u32, bool) {
    let inv = w.inventory(owner);
    let (input_slot, output_slot) = (inv.group("input"), inv.group("output"));
    let input = input_slot.get(0);
    let mut empty_output_slots = 0;

    for slot in 0..output_slot.len() {
        if output_slot.get(slot).item == 0 {
            empty_output_slots += 1;
        }
    }

    let Some(recipe) = recipe_grid(recipes, &[input], 1, 1) else {
        return (0, 1, false);
    };
    let recipe: RecipeView = recipe;

    if empty_output_slots < recipe.outputs().len() {
        return (0, 1, false);
    }

    let Some(e) = w.component_mut(owner.entity, &ENERGY) else { return (0, 1, false) };

    if e.stored < consumes {
        return (0, 1, false);
    }

    let progress_max = ((recipe.time() as f32 * speed) as u32).max(1);
    e.stored = e.stored - consumes;

    progress += 1;
    if progress >= progress_max {
        progress = 0;
        input_slot.set(0, input.shrink(1));

        for stack in recipe.roll(&w) {
            crate::inventory::try_put_into_inventory(&output_slot, stack, u32::MAX).count;
        }
    }
    (progress, progress_max, true)
}
