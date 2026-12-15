use base_api::{
    components::{FLAMMABLE, FUEL},
    items::COAL,
    tabs::{FUNCTIONAL, INGREDIENTS, NATURAL},
};
use slow_start_api::PRIMITIVE_CRAFTING as PRIMITIVE_CRAFTING_RECIPES;
use weft_sdk::*;

use crate::items::{RAW_COPPER_CHUNK, RAW_COPPER_NUGGET, RAW_IRON_CHUNK, RAW_IRON_NUGGET, SLATE_SHARD_ITEM};

pub static STONE_PEBBLE: Item = Item::named("beauty_of_nature:stone_pebble");
pub static PLANT_FIBRE: Item = Item::named("plant_fibre");
pub static TALL_GRASS: Block = Block::named("base:tall_grass");
pub static SLATE: Block = Block::named("beauty_of_nature:slate");

pub static CAMPFIRE_BASE: Block = Block::named("campfire_base");
pub static CAMPFIRE: Block = Block::named("campfire_complete");
pub static RAW_CLAY_SINGLE_BRICK: Block = Block::named("raw_clay_single_brick");
pub static SINGLE_BRICK: Block = Block::named("single_brick");

pub static MOULD_SHAPE_INGOT: Tag = Tag::named("mould_ingot_shape");
pub static ROCK_TAG: Tag = Tag::named("rock");
pub static ORES_TAG: Tag = Tag::named("ores");
pub static COPPER_ORE_TAG: Tag = Tag::named("ores/copper");
pub static COAL_ORE_TAG: Tag = Tag::named("ores/coal");
pub static IRON_ORE_TAG: Tag = Tag::named("ores/iron");
pub static CRACKED_STONE_TAG: Tag = Tag::named("cracked_stone");
pub static MACHINE_PICKAXE_TAG: Tag = Tag::named("machine");
pub static KNIVES: Tag = Tag::named("tools/knife");
pub static PICKAXES: Tag = Tag::named("tools/pickaxe");

pub static PRIMITIVE_CRAFTING: Menu = Menu::named("primitive_crafting_table");

pub static BROKEN_FIST: DamageCause = DamageCause::named("slow_start:broken_fist");

//pub static IRON_ORE: Block = Block::named("base:iron_ore");

pub fn register(r: &mut Registry) {
    r.damage_cause(&BROKEN_FIST)
        .not_lethal()
        .bypasses_blocking()
        .bypasses_armor()
        .ignores_cooldown()
        .no_knockback()
        .death_message("death.slow_start.broken_fist");

    r.tag("mould_ingot_shape", &["#ingots/*"]);

    r.shapes_of("cracked_stone", "#rock", "_cracked")
        .layer("cracked_stone")
        .tag("cracked_stone")
        .tag("stone")
        .tab(&NATURAL)
        .drops_nothing();

    r.edit_pattern::<kind::Block>("#rock")
        .mined_by("pickaxe", tool_tier::IRON);
    r.edit_pattern::<kind::Block>("#ores/iron")
        .mined_by("pickaxe", tool_tier::IRON);
    r.edit_pattern::<kind::Block>("#ores/coal")
        .mined_by("pickaxe", tool_tier::IRON);

    r.on_event(&actions::BREAK_BLOCK, |b: &EventBatch<BlockChange>| {
        let w = b.world();
        for e in b.iter() {
            break_stone(&w, e);
        }
    });

    r.edit(&TALL_GRASS).on_break(break_grass);

    r.menu(&PRIMITIVE_CRAFTING)
        .group("grid", Slots::grid(3, 3).crafting())
        .group("result", Slots::single().output().large())
        .player_inventory()
        .recipes(&PRIMITIVE_CRAFTING_RECIPES)
        .screen(|ui| {
            ui.panel("panel", S::column().pad(7.0).gap(4.0).stretch(), |ui| {
                ui.title();
                ui.row(S::row().gap(8.0), |ui| {
                    ui.spacer();
                    ui.group("grid");
                    ui.recipe_arrow();
                    ui.group("result");
                    ui.spacer();
                });
                ui.player_inventory(true);
            });
        });
    r.shapes_of("primitive_crafting_table", "#logs", "_primitive_crafting_table")
        .sound_group("base:block.wood")
        .tag("primitive_crafting_table")
        .tag("crafter")
        .top("base:log_oak_top")
        .layer_on(Facings::HORIZONTAL, "primitive_crafting_table_side")
        .layer_on(Facings::only(&[Dir::Up]), "primitive_crafting_table_top")
        .hardness(2.5)
        .mined_by("axe", tool_tier::HAND)
        .set(&FUEL, 300)
        .opens(&PRIMITIVE_CRAFTING)
        .tab(&FUNCTIONAL);

    r.block(&CAMPFIRE_BASE)
        .tag("non_full_block")
        .model_file("campfire_base")
        .sound_group("base:block.wood")
        .hardness(2.0)
        .mined_by("axe", tool_tier::HAND)
        .set(&FLAMMABLE, 5)
        .set(&FUEL, 300)
        .facing(Facings::HORIZONTAL, Toward::Player)
        .shares_cell_with("#water")
        .texture("base:log_oak")
        .on_use(upgrade_campfire_base)
        .outline([0.0, 0.0, 0.0], [16.0, 3.0, 16.0])
        .hitbox([0.0, 0.0, 0.0], [16.0, 3.0, 16.0])
        .tab(&FUNCTIONAL);

    for mould_type in ["", "ingot_"] {
        r.block(&Block::generated(format!("raw_clay_{mould_type}mould")))
            .tag("non_full_block")
            .shares_cell_with("#water")
            .texture("base:clay")
            .grid_placement()
            .grows(480.0, 0)
            .on_grow(move |b| mould_drying_functionality(b, &format!("brick_{mould_type}")))
            .on_use(|b| mould_shaping_functionality(b, "raw_clay"))
            .inventory(1)
            .sound_group("base:block.gravel")
            .hardness(0.25)
            .model_file(&format!("{mould_type}mould"))
            .hitbox([0.0, 0.0, 0.0], [16.0, 4.0, 16.0])
            .drops("base:clay", 2)
            .tab(&FUNCTIONAL);

        r.block(&Block::generated(format!("brick_{mould_type}mould")))
            .tag("non_full_block")
            .shares_cell_with("#water")
            .texture("single_brick")
            .sound_group("base:block.stone")
            .hardness(0.5)
            .model_file(&format!("{mould_type}mould"))
            .hitbox([0.0, 0.0, 0.0], [16.0, 4.0, 16.0])
            .tab(&FUNCTIONAL);
    }

    do_brick_behaviour(
        r.block(&RAW_CLAY_SINGLE_BRICK)
            .shares_cell_with("#water")
            .texture("base:clay")
            .grows(480.0, 0)
            .item_texture("raw_clay_brick")
            .on_grow(|b| on_brick_grown(b, &RAW_CLAY_SINGLE_BRICK, &SINGLE_BRICK))
            .sound_group("base:block.gravel")
            .hardness(0.01),
    );

    do_brick_behaviour(
        r.block(&SINGLE_BRICK)
            .shares_cell_with("#water")
            .texture("single_brick")
            .tag("mould_ingot_shape")
            .sound_group("base:block.stone")
            .item_texture("brick")
            .hardness(0.01),
    );
}

fn upgrade_campfire_base(u: &mut Use) -> bool {
    let (w, pos, player) = (u.world(), u.pos(), u.player());
    let slot = w.selected_slot(player);
    let held = w.inventory(player).get(slot);

    let places = item_info(held.item).and_then(|i| i.block);
    if Some(block_of(w.block(pos))) == places {
        let facing = w.prop(pos, "facing").unwrap();
        w.set_block(pos, CAMPFIRE.id());
        w.prop_set(pos, "facing", facing);

        w.play_sound(&Sound::named("base:block.wood.place"), pos.center(), 1.0);

        if !w.outside_survival(player) {
            w.inventory(player).set(slot, consume_one(held));
        }
        return true;
    }
    false
}

fn do_brick_behaviour(block: BlockBuilder) {
    block
        .tab(&INGREDIENTS)
        .tag("non_full_block")
        .cull_same()
        .density(0.1)
        .model_box([0.0, 0.0, 0.0], [4.0, 4.0, 6.0])
        .facing(Facings::HORIZONTAL, Toward::Player)
        .placement_mode(abi::PlacementMode::Hit);
}

fn mould_shaping_functionality(u: &mut Use, kind: &str) -> bool {
    let (w, pos, _state, player) = (u.world(), u.pos(), u.state(), u.player());
    let (inv, selected) = (w.inventory(player), w.selected_slot(player));
    let held = inv.get(selected);

    if MOULD_SHAPE_INGOT.on_item(held.item) {
        let block_inventory = w.inventory(pos);
        if block_inventory.get(0).item == 0 {
            let new_block_type = Block::generated(format!("{}_ingot_mould", kind.to_string()));
            w.set_block(pos, new_block_type.id());

            let block_inventory = w.inventory(pos);
            block_inventory.set(0, held.shrink(held.count - 1));
            inv.set(selected, held.shrink(1));
            return true;
        }
    }

    false
}

fn mould_drying_functionality(b: &mut BlockEvent, to_kind: &str) {
    let (w, pos, _state) = (b.world(), b.pos(), b.state());

    // Turn block into dried version
    if w.weather() != weathers::CLEAR.id() && w.sky_light(pos) == 15 {
        w.spawn_particles(&Particle::named("core:poof"), Vec3::new(pos.x as f64 + 0.5, pos.y as f64 + 0.5, pos.z as f64 + 0.5))
            .count(5)
            .outward()
            .velocity([0.0 as f32, 0. - 3.0 as f32, 0.0 as f32])
            .spread(0.1)
            .speed(2.0)
            .color(8029081);

        w.set_block(pos, 0);
        return;
    }
    let block = Block::generated(format!("{}mould", to_kind.to_string()));
    w.set_block(pos, block.id());
}

fn on_brick_grown(b: &mut BlockEvent, from_block: &Block, to_block: &Block) {
    let (w, pos, state) = (b.world(), b.pos(), b.state());
    let parts = w.parts(pos);

    if w.weather() != weathers::CLEAR.id() && w.sky_light(pos) == 15 {
        w.spawn_particles(&Particle::named("core:poof"), Vec3::new(pos.x as f64 + 0.5, pos.y as f64 + 0.5, pos.z as f64 + 0.5))
            .count(5)
            .outward()
            .velocity([0.0 as f32, 0. - 3.0 as f32, 0.0 as f32])
            .spread(0.1)
            .speed(2.0)
            .color(8029081);
        parts.iter().for_each(|&s| {
            if from_block.is(s) && s == state {
                w.part_replace(pos, s, 0);
            }
        });
        return;
    }

    let part_offset = state - from_block.id();

    for s in parts {
        if from_block.is(s) {
            w.part_replace(pos, s, to_block.id() + part_offset);
            break;
        }
    }
}

fn break_stone(w: &World, b: &BlockChange) {
    if MACHINE_PICKAXE_TAG.on_item(b.item) {
        return; // Drills should break block normally
    }

    if !ROCK_TAG.on_block(b.state) && !ORES_TAG.on_block(b.state) && !CRACKED_STONE_TAG.on_block(b.state) {
        return;
    }
    let (pos, player) = (b.pos, b.player);
    if w.outside_survival(player) {
        return;
    }

    if !w.ask(
        &slow_start_api::STONE_BLOCK_MINED_QUESTION,
        &slow_start_api::StoneBlockMinedQuestion { pos: pos.to_array(), player: player, item: b.item, state: b.state }.query(),
    ) {
        return;
    }

    let (inv, held_slot) = (w.inventory(player), w.selected_slot(player));
    let held = inv.get(held_slot);

    let tool_level = TOOL_LEVEL.on_stack_item(&held);

    let mut block_to_place = format!(
        "{}_cracked",
        block_name(b.state)
            .replace("iron_", "")
            .replace("coal_", "")
            .replace("copper_", "")
            .replace("_ore", "")
            .replace("ore", "stone")
            .replace("_cracked_cracked", "_cracked")
    );
    if block_to_place == "base:stone_cracked" {
        block_to_place = "base:limestone_cracked".to_string();
    }

    if tool_level.is_none() || tool_level.unwrap() < tool_tier::IRON {
        if CRACKED_STONE_TAG.on_block(b.state) || !PICKAXES.on_item(held.item) {
            if !PICKAXES.on_item(held.item) {
                w.damage(player, Damage::new(2.0, &BROKEN_FIST));
            }
            w.set_block(pos, b.state);

            w.emit(
                &slow_start_api::STONE_BLOCK_DESTROYED,
                slow_start_api::StoneBlockDestroyed {
                    dropped_item: 0,
                    pos: b.pos.to_array(),
                    face: 0,
                    destroyed_state: b.state,
                    player: b.player,
                },
            );

            return;
        }

        // Turn stone into a "cracked stone", and spawn a pebble (or an ore clump)
        let drop = if ORES_TAG.on_block(b.state) {
            if COAL_ORE_TAG.on_block(b.state) {
                COAL.id()
            } else if COPPER_ORE_TAG.on_block(b.state) {
                if tool_level.unwrap() < tool_tier::STONE { RAW_COPPER_NUGGET.id() } else { RAW_COPPER_CHUNK.id() }
            } else if IRON_ORE_TAG.on_block(b.state) {
                if tool_level.unwrap() < tool_tier::STONE { RAW_IRON_NUGGET.id() } else { RAW_IRON_CHUNK.id() }
            } else {
                0
            }
        } else if ROCK_TAG.on_block(b.state) {
            if SLATE.is(b.state) { SLATE_SHARD_ITEM.id() } else { STONE_PEBBLE.id() }
        } else {
            return;
        };

        // TODO: OPTIMIZE THIS! Don't use Block::generated!
        w.set_block(pos, Block::generated(block_to_place).id());

        let ray_hit = w.looked_at(player, 6.0, Ray::blocks());
        if !ray_hit.is_none() {
            let looking_data: abi::RayHit = ray_hit.unwrap();
            let offset = Dir::from_face(looking_data.face).offset();

            let dropped_item = ItemStack::new(drop, 1);
            let spawn_pos = pos.offset(offset.x, offset.y, offset.z).center();
            let how = Spawn::new()
                .stack(dropped_item)
                .velocity(offset.center().offset(0.0, -1.1, 0.0) * 2.0);

            let item_id = w.spawn_with(&ITEM, spawn_pos, &how);

            w.emit(
                &slow_start_api::STONE_BLOCK_DESTROYED,
                slow_start_api::StoneBlockDestroyed {
                    dropped_item: item_id,
                    pos: b.pos.to_array(),
                    face: looking_data.face,
                    destroyed_state: b.state,
                    player: b.player,
                },
            );
        }
    } else {
        w.set_block(pos, Block::generated(block_to_place).id());
        w.emit(
            &slow_start_api::STONE_BLOCK_DESTROYED,
            slow_start_api::StoneBlockDestroyed {
                dropped_item: 0,
                pos: b.pos.to_array(),
                face: 0,
                destroyed_state: b.state,
                player: b.player,
            },
        );
    }
}

fn break_grass(w: &World, b: &BlockChange) {
    let (pos, player) = (b.pos, b.player);
    let (inv, held_slot) = (w.inventory(player), w.selected_slot(player));
    let held = inv.get(held_slot);

    if KNIVES.on_item(held.item) {
        let left = DURABILITY
            .on_stack(&held)
            .unwrap_or(0)
            .saturating_sub(held.wear());
        let extra = left.min(1); // Lose 1 durability
        let next = held.add_wear(extra);
        inv.set(held_slot, next);

        w.spawn_item(Vec3::new(pos.x as f64, pos.y as f64, pos.z as f64), ItemStack { item: PLANT_FIBRE.id(), count: 1, data: 0 });
    }
}
