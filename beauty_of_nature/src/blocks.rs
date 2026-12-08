use base_api::{
    blocks::DIRT,
    components::{FLAMMABLE, FUEL},
    items::WHEAT_SEEDS,
    tabs::NATURAL,
};
use weft_sdk::*;

pub static BRANCH: Block = Block::named("branch");
pub static STONE_PEBBLE: Block = Block::named("stone_pebble");
pub static IRON_PEBBLE: Block = Block::named("iron_pebble");
pub static COPPER_PEBBLE: Block = Block::named("copper_pebble");

pub static BLUE_ORCHID: Block = Block::named("blue_orchid");
pub static PURPLE_MUSHROOM: Block = Block::named("purple_mushroom");
pub static CACTUS_FLOWER: Block = Block::named("cactus_flower");
pub static DEAD_BUSH: Block = Block::named("dead_bush");
pub static DRY_GRASS: Block = Block::named("dry_grass");
pub static OVERGROWN_GRASS: Block = Block::named("overgrown_grass");
pub static LARGE_CLOVER: Block = Block::named("large_clover");

pub static WET_DIRT: Block = Block::named("wet_dirt");

pub static BROWN_MUSHROOM_CAP: Block = Block::named("brown_mushroom_cap");
pub static RED_MUSHROOM_CAP: Block = Block::named("red_mushroom_cap");
pub static PURPLE_MUSHROOM_CAP: Block = Block::named("purple_mushroom_cap");
pub static MUSHROOM_STEM: Block = Block::named("mushroom_stem");
pub static MUSHROOM_BLOCK_INNER: Block = Block::named("mushroom_block_inner");

static CACTUS: Block = Block::named("base:cactus");

static LARGE_MUSHROOM_BLOCK_TAG: Tag = Tag::named("large_mushroom_block");

/// Small, like a flower or a mushroom.
const SMALL: ([f32; 3], [f32; 3]) = ([5.0, 0.0, 5.0], [11.0, 10.0, 11.0]);
/// Bushy, like a dead bush.
const BUSHY: ([f32; 3], [f32; 3]) = ([2.0, 0.0, 2.0], [14.0, 12.0, 14.0]);

static GRASS_COVER: Condition = Condition::named("base:grass_cover");

/// A plant on what `soil` takes (a block matcher; empty: anything solid).
fn plant<'a>(r: &'a mut Registry, handle: &'static Block, soil: &str, (min, max): ([f32; 3], [f32; 3])) -> BlockBuilder<'a> {
    r.block(handle)
        .sound_group("base:block.grass")
        .tag("plant")
        .tag("non_full_block")
        .density(0.01)
        .plant()
        .shares_cell_with("#water")
        .hitbox(min, max)
        .needs_below(soil)
        .random_offset(0.125)
        .random_height_scale(0.9, 1.1)
        .random_yaw(0.0, 90.0)
        .tab(&NATURAL);

    r.loot(handle).pool(
        Pool::new()
            .when(Cond::tool("#tools/shears"))
            .item(handle.name()),
    );
    return r.edit(handle);
}

pub fn register(r: &mut Registry) {
    // Lying on the ground, turned the way it was placed. Picked up as itself; burns and crafts
    // like a stick.
    r.block(&BRANCH)
        .sound_group("base:block.wood")
        .texture("fallen_branch")
        .on_sides(Facings::only(&[Dir::Down]))
        .facing(Facings::HORIZONTAL, Toward::Face)
        .hardness(0.0)
        .density(0.01)
        .not_solid()
        .replaceable()
        .shares_cell_with("#water")
        .model_file("flat_block")
        .set(&FLAMMABLE, 15)
        .set(&FUEL, 100)
        .tag("branch")
        .tag("stick")
        .tag("non_full_block")
        .item_texture("fallen_branch")
        .tab(&NATURAL);

    r.block(&STONE_PEBBLE)
        .sound_group("base:block.stone")
        .texture("base:limestone")
        .item_texture("stone_pebble")
        .model_file("pebble")
        .hardness(0.1)
        .density(0.05)
        .mined_by("pickaxe", tool_tier::WOOD)
        .not_solid()
        .replaceable()
        .shares_cell_with("#water")
        .on_sides(Facings::only(&[Dir::Down]))
        .facing(Facings::HORIZONTAL, Toward::Face)
        .tag("stone_pebble")
        .tag("pebble")
        .tag("non_full_block")
        .tab(&NATURAL);

    r.block(&COPPER_PEBBLE)
        .sound_group("base:block.stone")
        .texture("copper_pebble")
        .item_texture("copper_pebble")
        .model_file("pebble")
        .hardness(0.1)
        .density(0.05)
        .mined_by("pickaxe", tool_tier::WOOD)
        .not_solid()
        .replaceable()
        .shares_cell_with("#water")
        .on_sides(Facings::only(&[Dir::Down]))
        .facing(Facings::HORIZONTAL, Toward::Face)
        .tag("pebble/copper")
        .tag("pebble")
        .tag("non_full_block")
        .tab(&NATURAL);

    r.block(&IRON_PEBBLE)
        .sound_group("base:block.stone")
        .texture("iron_pebble")
        .item_texture("iron_pebble")
        .model_file("pebble")
        .hardness(0.1)
        .density(0.1)
        .mined_by("pickaxe", tool_tier::WOOD)
        .not_solid()
        .replaceable()
        .shares_cell_with("#water")
        .on_sides(Facings::only(&[Dir::Down]))
        .facing(Facings::HORIZONTAL, Toward::Face)
        .tag("pebble/iron")
        .tag("pebble")
        .tag("non_full_block")
        .tab(&NATURAL);

    plant(r, &BLUE_ORCHID, "#plant_soil", SMALL).texture("flower_blue_orchid");
    plant(r, &PURPLE_MUSHROOM, "", SMALL)
        .texture("purple_mushroom")
        .hardness(0.1);

    plant(r, &CACTUS_FLOWER, "", BUSHY);
    r.block(&DEAD_BUSH)
        .sound_group("base:block.grass")
        .tag("plant")
        .tag("non_full_block")
        .plant()
        .density(0.01)
        .shares_cell_with("#water")
        .hitbox([2.0, 0.0, 2.0], [14.0, 12.0, 14.0])
        .needs_below("#desert_plant_soil")
        .random_offset(0.125)
        .random_height_scale(0.9, 1.1)
        .random_yaw(0.0, 90.0)
        .tab(&NATURAL);
    r.loot(&DEAD_BUSH)
        .pool(Pool::new().entry(Entry::item("base:stick").count(0, 2)));
    plant(r, &DRY_GRASS, "#desert_plant_soil", BUSHY).drops_nothing();

    // Cactus grows a flower once it is three tall.
    r.edit(&CACTUS)
        .shares_cell_with("#water")
        .on_grow(|e| grow_column(e, &CACTUS, 3, &CACTUS_FLOWER));

    r.edit(&DIRT).tag("grassable_dirt");

    r.block(&WET_DIRT)
        .sound_group("base:block.gravel")
        .density(0.5)
        .tag("dirt")
        .tab(&NATURAL)
        .mined_by("shovel", tool_tier::HAND)
        .tag("dirt")
        .tag("grassable_dirt")
        .tag("modded_grassable_dirt")
        .tag("plant_soil")
        .spread_result("grass_grow", "base:grass")
        .tag("grass_spreads_to");

    r.shapes_of("grass", "#modded_grassable_dirt", "_grass")
        .sound_group("base:block.grass")
        .untag("grassable_dirt")
        .untag("modded_grassable_dirt")
        .untag("grass_spreads_to")
        .tag("grassed_dirt")
        .tag("plant_soil")
        .texture("{source.mod}:block/{source.name}")
        .top("base:grass_top")
        .tint_kind(&tints::GRASS)
        .sides("{source.mod}:block/{source.name}")
        .layer("base:grass_side_overlay")
        .tint_kind(&tints::GRASS)
        .spreads("#grass_spreads_to", 765.0, 9)
        .spread_kind(&format!("grass_grow"))
        .spread_when(Cond::new("light(9.., up)") & Cond::from(&GRASS_COVER))
        .smothered_into("{source.mod}:{source.name}", 68.0)
        .tab(&NATURAL);

    // Generates all the dirt, grass, and mycelium types

    for (kind, color, glowing, glow) in [
        ("purple", 0x903e98, false, [0, 0, 0]),
        ("blue", 0x506bca, false, [0, 0, 0]),
        ("dark_purple", 0x682a6e, false, [0, 0, 0]),
        ("orange", 0xcc8b5e, false, [0, 0, 0]),
        ("pink", 0xdb6bd3, false, [0, 0, 0]),
        ("white", 0x94b0ca, false, [0, 0, 0]),
        ("glowing_blue", 0xaebdef, true, [11, 11, 15]),
    ] {
        let b = r
            .shapes_of(&format!("{kind}_mycelium"), "#grassable_dirt", &format!("_{kind}_mycelium"))
            .sound_group("base:block.grass")
            .untag("grassable_dirt")
            .untag("modded_grassable_dirt")
            .untag("grass_spreads_to")
            .tag("grassed_dirt")
            .tag("plant_soil")
            .texture("{source.mod}:block/{source.name}")
            .top("mycelium_top")
            .tint(color)
            .sides("{source.mod}:block/{source.name}")
            .layer("mycelium_side_overlay")
            .tint(color)
            .spreads("#grass_spreads_to", 765.0, 9)
            .spread_kind(&format!("{kind}_mycelium_grow"))
            .spread_when(Cond::new("light(9.., up)") & Cond::from(&GRASS_COVER))
            .smothered_into("{source.mod}:{source.name}", 68.0)
            .tab(&NATURAL);

        if glowing {
            b.light_rgb(glow[0], glow[1], glow[2]);
        } else {
            drop(b);
        }

        r.edit_pattern::<kind::Block>("#grassable_dirt")
            .spread_result(&format!("{kind}_mycelium_grow"), &format!("{{source.mod}}:{{source.name}}_{kind}_mycelium"));
    }

    r.block(&OVERGROWN_GRASS)
        .sound_group("base:block.grass")
        .density(0.0)
        .hardness(0.0)
        .texture("overgrown_grass_bottom")
        .tag("plant_overgrown_grass")
        .tag("non_full_block")
        .needs_below("#plant_overgrown_grass")
        .tab(&NATURAL)
        .hitbox([2.0, 0.0, 2.0], [14.0, 16.0, 14.0])
        .plant()
        .prop("top", ["yes", "no"])
        .on_neighbor(|change: &mut BlockEvent| {
            let above = change.pos().above();
            let block_above = change.world().block(above);

            change
                .world()
                .prop_set(change.pos(), "top", if OVERGROWN_GRASS.is(block_above) { "no" } else { "yes" });
        })
        .state_where("top=yes", |s| s.texture("overgrown_grass_top").tint_kind(&tints::GRASS))
        .tint_kind(&tints::GRASS);

    r.block(&LARGE_CLOVER)
        .sound_group("base:block.grass")
        .density(0.0)
        .hardness(0.0)
        .texture("large_clover_top")
        .sides("large_clover_side")
        .model_file("3_faced_cube_plant")
        .tag("plant_overgrown_grass")
        .tag("non_full_block")
        .needs_below("#plant_soil")
        .tab(&NATURAL)
        .target_outline()
        .shares_cell_with("#water")
        .facing(Facings::HORIZONTAL, Toward::Face)
        .cutout()
        .hitbox([0.0, 0.0, 13.0], [3.0, 15.0, 16.0])
        .hitbox([0.0, 15.0, 0.0], [16.0, 16.0, 16.0])
        .outline([0.0, 0.0, 0.0], [16.0, 16.0, 16.0]);

    mushroom_axis_block(
        r.block(&MUSHROOM_STEM)
            .sound_group("base:block.wood")
            .density(0.3)
            .hardness(0.5)
            .axis()
            .texture("mushroom_stem")
            .tab(&NATURAL),
    );

    mushroom_block(
        r.block(&PURPLE_MUSHROOM_CAP)
            .sound_group("base:block.wood")
            .density(0.3)
            .hardness(0.5)
            .texture("purple_mushroom_block")
            .tab(&NATURAL),
    );

    mushroom_block(
        r.block(&RED_MUSHROOM_CAP)
            .sound_group("base:block.wood")
            .density(0.3)
            .hardness(0.5)
            .texture("red_mushroom_block")
            .tab(&NATURAL),
    );

    mushroom_block(
        r.block(&BROWN_MUSHROOM_CAP)
            .sound_group("base:block.wood")
            .density(0.3)
            .hardness(0.5)
            .texture("brown_mushroom_block")
            .tab(&NATURAL),
    );

    r.block(&MUSHROOM_BLOCK_INNER)
        .sound_group("base:block.wood")
        .density(0.3)
        .hardness(0.5)
        .mined_by("axe", tool_tier::HAND)
        .texture("mushroom_block_inner")
        .tag("large_mushroom_block")
        .tab(&NATURAL);

    r.tag("desert_plant_soil", &["#plant_soil", "#cactus_soil"]);
    r.tag("plant_overgrown_grass", &["#plant_soil"]);

    let shears = Cond::tool("#tools/shears");
    let pickaxe = Cond::tool("#tools/pickaxe");

    for (grass, chance) in [(&OVERGROWN_GRASS, 0.05), (&LARGE_CLOVER, 0.0)] {
        let loot = r
            .loot(grass)
            .pool(Pool::new().when(shears.clone()).item(grass.name()));

        if chance > 0.0 {
            loot.pool(
                Pool::new()
                    .when(!shears.clone())
                    .when(Cond::chance(chance))
                    .item(WHEAT_SEEDS.name()),
            );
        }
    }
    for pebble in [&STONE_PEBBLE, &IRON_PEBBLE] {
        r.loot(pebble)
            .pool(Pool::new().when(pickaxe.clone()).item(pebble.name()));
    }
}

fn mushroom_axis_block(b: BlockBuilder) {
    b.tag("large_mushroom_block")
        .mined_by("axe", tool_tier::HAND)
        .prop("up", ["yes", "no"])
        .prop("down", ["yes", "no"])
        .prop("n", ["yes", "no"])
        .prop("s", ["yes", "no"])
        .prop("e", ["yes", "no"])
        .prop("w", ["yes", "no"])
        .on_neighbor(|change: &mut BlockEvent| {
            let (w, pos) = (change.world(), change.pos());
            let axis = w.prop(pos, "axis").unwrap();

            let positions = match axis {
                "x" => [
                    ("w", pos.above()),
                    ("e", pos.below()),
                    ("n", pos.offset(0, 0, -1)),
                    ("s", pos.offset(0, 0, 1)),
                    ("down", pos.offset(-1, 0, 0)),
                    ("up", pos.offset(1, 0, 0)),
                ],
                "z" => [
                    ("s", pos.above()),
                    ("n", pos.below()),
                    ("down", pos.offset(0, 0, -1)),
                    ("up", pos.offset(0, 0, 1)),
                    ("w", pos.offset(-1, 0, 0)),
                    ("e", pos.offset(1, 0, 0)),
                ],
                _ => [
                    ("up", pos.above()),
                    ("down", pos.below()),
                    ("n", pos.offset(0, 0, -1)),
                    ("s", pos.offset(0, 0, 1)),
                    ("w", pos.offset(-1, 0, 0)),
                    ("e", pos.offset(1, 0, 0)),
                ],
            };

            for (dir, position) in positions {
                let block_at = w.block(position);
                let is_inner = w.prop(pos, dir).unwrap_or("yes") == "no" || LARGE_MUSHROOM_BLOCK_TAG.on_block(block_at);

                w.prop_set(pos, dir, if is_inner { "no" } else { "yes" });
            }
        })
        .states(|p: &Props, s: State| {
            let s = if p.is("up", "no") { s.top("mushroom_block_inner") } else { s };
            let s = if p.is("down", "no") { s.bottom("mushroom_block_inner") } else { s };
            let s = if p.is("w", "no") { s.west("mushroom_block_inner") } else { s };
            let s = if p.is("e", "no") { s.east("mushroom_block_inner") } else { s };
            let s = if p.is("n", "no") { s.north("mushroom_block_inner") } else { s };
            let s = if p.is("s", "no") { s.south("mushroom_block_inner") } else { s };
            s
        });
}

fn mushroom_block(b: BlockBuilder) {
    b.tag("large_mushroom_block")
        .mined_by("axe", tool_tier::HAND)
        .prop("up", ["yes", "no"])
        .prop("down", ["yes", "no"])
        .prop("n", ["yes", "no"])
        .prop("s", ["yes", "no"])
        .prop("e", ["yes", "no"])
        .prop("w", ["yes", "no"])
        .on_neighbor(|change: &mut BlockEvent| {
            let (w, pos) = (change.world(), change.pos());
            for (dir, position) in [
                ("up", pos.above()),
                ("down", pos.below()),
                ("n", pos.offset(0, 0, -1)),
                ("s", pos.offset(0, 0, 1)),
                ("w", pos.offset(-1, 0, 0)),
                ("e", pos.offset(1, 0, 0)),
            ] {
                let block_at = w.block(position);
                let is_inner = w.prop(pos, dir).unwrap_or("yes") == "no" || LARGE_MUSHROOM_BLOCK_TAG.on_block(block_at);

                w.prop_set(pos, dir, if is_inner { "no" } else { "yes" });
            }
        })
        .states(|p: &Props, s: State| {
            let s = if p.is("up", "no") { s.top("mushroom_block_inner") } else { s };
            let s = if p.is("down", "no") { s.bottom("mushroom_block_inner") } else { s };
            let s = if p.is("w", "no") { s.west("mushroom_block_inner") } else { s };
            let s = if p.is("e", "no") { s.east("mushroom_block_inner") } else { s };
            let s = if p.is("n", "no") { s.north("mushroom_block_inner") } else { s };
            let s = if p.is("s", "no") { s.south("mushroom_block_inner") } else { s };
            s
        });
}

/// One more of `me` on top, `flower` instead once the column is `max` tall.
fn grow_column(e: &mut BlockEvent, me: &'static Block, max: i32, flower: &'static Block) {
    let (w, p) = (e.world(), e.pos());
    let above = [p.x, p.y + 1, p.z];
    if w.block(above) != 0 {
        return;
    }
    let mut height = 1;
    while height < max && me.is(w.block([p.x, p.y - height, p.z])) {
        height += 1;
    }
    w.set_block(above, if height < max { me.id() } else { flower.id() });
}
