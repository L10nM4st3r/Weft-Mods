//! What the overworld has more of: flowers, branches, pebbles and wild crops on the surface
//! (scatters, by biome), and dense rock deep down with ores of its own.
use base_api::blocks::MOSS;
use base_api::tree_kind::TREE_KINDS;
use base_api::util::gentle;
use base_api::{dimensions::OVERWORLD, tree_kind::FLOWER_COVER};
use weft_sdk::noise::Rng;
use weft_sdk::{
    noise::{hash, unit},
    terrain::BiomeRule,
    *,
};

use std::collections::{BTreeMap, BTreeSet};

pub static TREES: Component<f32> = Component::named("trees");
pub static GRASS_COVER: Component<f32> = Component::named("grass");
pub static TALL_GRASS_COVER: Component<f32> = Component::named("tall_grass");
pub static BOULDER_COVER: Component<f32> = Component::named("boulder");
pub static OVERGROWN_GRASS_COVER: Component<f32> = Component::named("beauty_of_nature:overgrown_grass_cover");
pub static LARGE_CLOVER_COVER: Component<f32> = Component::named("beauty_of_nature:large_clover");
pub static FLOWERS: Component<BlockList> = Component::named("flowers");

use crate::blocks::{BRANCH, LARGE_CLOVER, OVERGROWN_GRASS};
use crate::blocks_rocks::{
    CORE_ALLOY, DENSE_ROCK, LOWER_MANTLE_ROCK, SUPER_DENSE_ROCK, ULTRA_DENSE_ROCK, UPPER_CORE_LIQUID, UPPER_MANTLE_ROCK,
};

/// Base's flowers by biome, which its decoration plants.
static PEBBLE_LIST: Component<BlockList> = Component::named("pebbles");

/// Shares of the ground covered, by biome.
static BRANCH_COVER: Component<f32> = Component::named("branch_cover");
static PEBBLE_COVER: Component<f32> = Component::named("pebble_cover");
static CROP_COVER: Component<f32> = Component::named("crop_cover");
static SLATE_BOULDER_COVER: Component<f32> = Component::named("slate_boulder_cover");

/// What grows wild where `CROP_COVER` says, by biome.
static CROPS: Component<BlockList> = Component::named("crops");
static STONE: Tag = Tag::named("stone_ore_replaceables");

static BRANCHES_SCATTER: Feature = Feature::named("beauty_of_nature:branches");
static PEBBLES_SCATTER: Feature = Feature::named("beauty_of_nature:pebbles");
static WILD_CROPS_SCATTER: Feature = Feature::named("beauty_of_nature:wild_crops");
static ROCK_LAYER_FEATURE: Feature = Feature::named("beauty_of_nature:rock_layers");
static OVERGROWN_GRASS_FEATURE: Feature = Feature::named("beauty_of_nature:overgrown_grass");
static LARGE_CLOVER_FEATURE: Feature = Feature::named("beauty_of_nature:large_clover");
static MUSHROOM_DARK_PURPLE_MYCELIUM_BLOBS: Feature = Feature::named("beauty_of_nature:mushroom_dark_purple_mycelium_blobs");
static MUSHROOM_PINK_MYCELIUM_BLOBS: Feature = Feature::named("beauty_of_nature:mushroom_pink_mycelium_blobs");
static SLATE_BLOBS: Feature = Feature::named("beauty_of_nature:slate_blobs");
//static GLOWING_MUSHROOM_CAVES_GENERATOR: Feature = Feature::named("beauty_of_nature:glowing_mushroom_caves_generator");

static LARGE_MUSHROOM_PURPLE: Feature = Feature::named("beauty_of_nature:large_mushroom_purple");

static WETLANDS: Biome = Biome::named("wetlands");
static MUSHROOM_FIELDS: Biome = Biome::named("mushroom_fields");
//static GLOWING_MUSHROOM_CAVES: Biome = Biome::named("glowing_mushroom_caves");
static SLATE_CLIFFS: Biome = Biome::named("slate_cliffs");

static SLATE_BOULDER: Feature = Feature::named("slate_boulders");

// static ABANDONED_HOUSE_1_TEMPLATE: Template = Template::named("abandoned_house_1");
// static ABANDONED_HOUSE_1_FEATURE: Feature = Feature::named("abandoned_house_1");

static GRAVEL: Block = Block::named("base:gravel");
static SLATE: Block = Block::named("slate");
static COBBLED_SLATE: Block = Block::named("cobbled_slate");
static MOSSY_COBBLED_SLATE: Block = Block::named("mossy_cobbled_slate");
static PLANT_SOIL: Tag = Tag::named("plant_soil");

/// Where the crust ends and the mantle begins.
const CRUST_BOTTOM: i32 = -45000;
const SUPER_DENSE_ROCK_LAYER: i32 = -10000;
const ULTRA_DENSE_ROCK_LAYER: i32 = -40000;
const LOWER_MANTLE_START: i32 = -1_885_000;
const MANTLE_BOTTOM: i32 = -2_885_000;
const UPPER_CORE_BOTTOM: i32 = -5_155_000;

const WILD_CROPS: &str = "wild_carrot:1 wild_potato:1 wild_onion:1";
const DESERT_CROPS: &str = "dead_bush:1 dry_grass:2";

const DEFAULT_PEBBLES: &str = "beauty_of_nature:limestone_pebble:20 beauty_of_nature:obsidian_pebble:5 beauty_of_nature:granite_pebble:5 beauty_of_nature:marble_pebble:5 beauty_of_nature:sandstone_pebble:5 beauty_of_nature:iron_pebble:1 beauty_of_nature:copper_pebble:1";
const MOUNTAIN_PEBBLES: &str = "beauty_of_nature:limestone_pebble:20 beauty_of_nature:obsidian_pebble:5 beauty_of_nature:granite_pebble:5 beauty_of_nature:marble_pebble:5 beauty_of_nature:sandstone_pebble:5 beauty_of_nature:iron_pebble:2 beauty_of_nature:copper_pebble:2";

const DIRECTIONS: [&str; 4] = ["north", "east", "south", "west"];

pub fn register(r: &mut Registry) {
    ////////////////////////////////////////////////////////
    // Biomes
    // (biome, branches, pebbles, crops and how many)
    for (biome, branches, pebble_cover, (crops, cover), pebbles, slate_boulder) in [
        ("plains", 0.01, 0.02, (WILD_CROPS, 0.05), DEFAULT_PEBBLES, 0.01),
        ("lavender_fields", 0.01, 0.02, (WILD_CROPS, 0.05), DEFAULT_PEBBLES, 0.0),
        ("tallgrass_meadow", 0.01, 0.02, (WILD_CROPS, 0.05), DEFAULT_PEBBLES, 0.0),
        ("clover_meadow", 0.01, 0.02, (WILD_CROPS, 0.05), DEFAULT_PEBBLES, 0.0),
        ("hills", 0.01, 0.02, (WILD_CROPS, 0.05), DEFAULT_PEBBLES, 0.01),
        ("forest", 1.0, 0.04, (WILD_CROPS, 0.02), DEFAULT_PEBBLES, 0.01),
        ("birch_forest", 1.0, 0.02, (WILD_CROPS, 0.02), DEFAULT_PEBBLES, 0.0),
        ("taiga", 1.0, 0.04, (WILD_CROPS, 0.02), DEFAULT_PEBBLES, 0.01),
        ("mountains", 0.0, 0.1, (WILD_CROPS, 0.0), MOUNTAIN_PEBBLES, 0.0),
        ("desert", 0.0, 0.0, (DESERT_CROPS, 0.5), DEFAULT_PEBBLES, 0.0),
    ] {
        r.edit(Biome::generated(format!("base:{biome}")))
            .set(&BRANCH_COVER, branches * 5.0)
            .set(&PEBBLE_COVER, pebble_cover * 5.0)
            .set(&CROP_COVER, cover)
            .set_text(&PEBBLE_LIST, pebbles)
            .set_text(&CROPS, crops)
            .set(&SLATE_BOULDER_COVER, slate_boulder);
    }

    ////////////////////////////////////////////////////////
    // Decor

    let crop = |site: &Plan| {
        CROPS
            .on_biome(site.biome())
            .and_then(|l| l.pick(site.random()))
    };
    let pebble = |site: &Plan| {
        PEBBLE_LIST
            .on_biome(site.biome())
            .and_then(|l| l.pick(site.random()))
    };
    let scatters: [(&'static Feature, &'static Component<f32>, &str, fn(&Plan) -> Option<u32>); 3] = [
        (&BRANCHES_SCATTER, &BRANCH_COVER, "", |_| Some(BRANCH.id())),
        (&PEBBLES_SCATTER, &PEBBLE_COVER, "", pebble),
        (&WILD_CROPS_SCATTER, &CROP_COVER, "#desert_plant_soil", crop),
    ];

    r.scatter(&LARGE_CLOVER_FEATURE)
        .impostor()
        .density(&LARGE_CLOVER_COVER)
        .spacing(2)
        .turns()
        .ground("#plant_soil")
        .stage(abi::stage::VEGETATION)
        .reach(1)
        .plan(move |p: &mut Plan| {
            let pos: BlockPos = p.pos();

            let positions = [
                &[(pos, 3), (pos.offset(1, 0, 0), 0), (pos.offset(0, 0, 1), 2), (pos.offset(1, 0, 1), 1)][..],
                &[(pos, 3), (pos.offset(1, 0, 0), 0), (pos.offset(1, 0, 1), 1)][..],
                &[(pos, 3), (pos.offset(0, 0, 1), 2), (pos.offset(1, 0, 1), 1)][..],
                &[(pos.offset(1, 0, 0), 0), (pos.offset(0, 0, 1), 2), (pos.offset(1, 0, 1), 1)][..],
                &[(pos, 3), (pos.offset(1, 0, 0), 0)][..],
                &[(pos, 3), (pos.offset(0, 0, 1), 2)][..],
                &[(pos, 3), (pos.offset(1, 0, 0), 0), (pos.offset(0, 0, 1), 2)][..],
                &[(pos, 0)][..],
                &[(pos, 1)][..],
                &[(pos, 2)][..],
                &[(pos, 3)][..],
            ];
            let index = (p.random() as usize) % positions.len();
            let spawn_data = positions[index];

            let mut can_spawn = true;

            for (i, _) in spawn_data {
                if p.read(*i) != 0 || !PLANT_SOIL.on_block(p.read(i.below())) {
                    can_spawn = false;
                    break;
                }
            }

            if can_spawn {
                // Make 4-sided clover
                for (position, direction) in spawn_data {
                    p.put(*position, LARGE_CLOVER.with(&[("facing", DIRECTIONS[*direction])]));
                }
                return;
            }
        });

    r.scatter(&OVERGROWN_GRASS_FEATURE)
        //.impostor()
        .density(&OVERGROWN_GRASS_COVER)
        .spacing(1)
        .biome("#overgrown_grass")
        .ground("#plant_soil")
        .stage(abi::stage::POST_PROCESS)
        .plan(move |p: &mut Plan| {
            let mut pick = (p.random() as u32 % 3) + 2;

            if p.random() % 25 == 0 {
                pick += p.random() as u32 % 5;
            }

            let mut check = p.pos();
            for _ in 0..=pick {
                if p.read(check) != 0 {
                    return;
                }
                check = check.above();
            }

            let mut pos = p.pos();
            for _ in 0..pick {
                p.put(pos, OVERGROWN_GRASS.with(&[("top", "no")]));
                pos = pos.above();
            }
            p.put(pos, OVERGROWN_GRASS.id());
        });

    r.scatter(&LARGE_MUSHROOM_PURPLE)
        .impostor()
        .spacing(16)
        .biome("#large_purple_mushrooms")
        .ground("#plant_soil")
        .stage(abi::stage::VEGETATION)
        .reach(10)
        .reach_y(32, 4)
        .plan(move |p: &mut Plan| {
            spawn_mushroom(p, true, "purple_mushroom_cap", "mushroom_stem");
        });

    r.scatter(&MUSHROOM_DARK_PURPLE_MYCELIUM_BLOBS)
        .biome("#mycelium_blobs_dark_purple")
        .spacing(8)
        .vein(Vein::disk(3.0, 3.0))
        .ground("#grassed_dirt")
        .over_water()
        .replaces("#grassed_dirt")
        .block(Block::generated("base:dirt_dark_purple_mycelium".to_string()));

    r.scatter(&MUSHROOM_PINK_MYCELIUM_BLOBS)
        .biome("#mycelium_blobs_pink")
        .spacing(8)
        .vein(Vein::disk(3.0, 3.0))
        .ground("#grassed_dirt")
        .over_water()
        .replaces("#grassed_dirt")
        .block(Block::generated("base:dirt_pink_mycelium".to_string()));

    r.scatter(&SLATE_BLOBS)
        .biome("#slate_blobs")
        .spacing(16)
        .vein(Vein::sphere(6.9))
        .over_water()
        .replaces("#stone")
        .block(Block::generated("slate".to_string()));

    r.scatter(&SLATE_BOULDER)
        .impostor()
        .spacing(16)
        .reach(3)
        .density(&SLATE_BOULDER_COVER)
        .plan(|s: &mut Plan| {
            let BlockPos { x, y, z } = s.pos();
            if y < 70 || !gentle(s, 2, 2) {
                return;
            }
            let mut rng = Rng(s.random());
            let mut cells = Vec::new();
            place_boulder(s, &mut rng, x, y, z, &mut cells);
            if rng.float() < 0.5 {
                let dx = x + (rng.float() * 2.0) as i32;
                let dy = y + (rng.float() * 2.0 - 0.5) as i32;
                let dz = z + (rng.float() * 2.0) as i32;
                place_boulder(s, &mut rng, dx, dy, dz, &mut cells);
            }
            let blocks: BTreeSet<[i32; 3]> = cells.into_iter().collect();
            let mut carpets: BTreeMap<[i32; 3], u8> = BTreeMap::new();
            for b in &blocks {
                for &d in &Dir::ALL {
                    if d == Dir::Down {
                        continue;
                    }
                    let o = d.offset();
                    let n = [b[0] + o.x, b[1] + o.y, b[2] + o.z];
                    if blocks.contains(&n) {
                        continue;
                    }
                    let face = d.opposite().face() as u8;
                    *carpets.entry(n).or_insert(0) |= 1u8 << face;
                }
            }
            for (p, mask) in carpets {
                if rng.float() > 0.2 {
                    continue;
                }
                let props: Vec<(&str, &str)> = Dir::ALL
                    .iter()
                    .map(|&d| {
                        let on = mask & (1u8 << d.face() as u8) != 0;
                        (d.name(), if on { "true" } else { "false" })
                    })
                    .collect();
                let state = MOSS.with(&props);
                if state != u32::MAX {
                    s.put(p, state);
                }
            }
        });

    for (scatter, cover, ground, pick) in scatters {
        let s = r
            .scatter(scatter)
            .density(cover)
            .spacing(5)
            .turns()
            .dimension(&OVERWORLD)
            .stage(abi::stage::VEGETATION)
            .plan(move |site| {
                if let Some(what) = pick(site) {
                    site.put(site.pos(), what);
                }
            });

        if !ground.is_empty() {
            s.ground(ground);
        };
    }

    r.ore(&GRAVEL)
        .chance(0.2)
        .spacing(8)
        .vein(Vein::disk(4.0, 3.0))
        .ground("base:sand")
        .over_water()
        .replaces("base:sand")
        .biome("!#hot");

    r.biome(&SLATE_CLIFFS)
        .humidity(0.1..)
        .temperature(-0.1..0.05)
        .surface("slate", "slate", 1)
        .tag("slate_blobs")
        .tint(&tints::GRASS, 0x8ab689)
        .tint(&tints::FOLIAGE, 0x6da36b)
        .tag("mountain")
        .tag("animals")
        .set(&TREES, 0.06)
        .set(&GRASS_COVER, 0.05)
        .set(&PEBBLE_COVER, 0.5)
        .set_text(&PEBBLE_LIST, MOUNTAIN_PEBBLES)
        .set(&TREE_KINDS, "base:spruce".to_string());

    r.biome(&MUSHROOM_FIELDS)
        .humidity(0.1..)
        .temperature(-0.1..0.05)
        .surface("base:dirt_purple_mycelium", "base:dirt", 4)
        .tint(&tints::GRASS, 0x19962b)
        .tint(&tints::FOLIAGE, 0x12731f)
        .tag("wet")
        .tag("mushroom_animals")
        .tag("mycelium_blobs_dark_purple")
        .tag("mycelium_blobs_pink")
        .tag("large_purple_mushrooms")
        .set(&TREES, 0.0)
        // .set(&TREE_KINDS, "base:oak".to_string())
        .set(&GRASS_COVER, 0.0)
        .set(&TALL_GRASS_COVER, 0.0)
        .set(&BOULDER_COVER, 0.002)
        .set(&FLOWER_COVER, 0.05)
        .set_text(&FLOWERS, "beauty_of_nature:purple_mushroom");

    //     r.biome(&GLOWING_MUSHROOM_CAVES).tag("cave").tag("dark");
    //
    //     r.feature(&GLOWING_MUSHROOM_CAVES_GENERATOR)
    //         .dimension(&OVERWORLD)
    //         .generate(|g| {
    //             let cave_id = GLOWING_MUSHROOM_CAVES.id() as u16;
    //             let biomes = *g.biomes();
    //
    //             let is_cave = |x: i32, z: i32| (0..16).contains(&x) && (0..16).contains(&z) && biomes[z as usize * 16 + x as usize] == cave_id;
    //
    //             for z in 0..16i32 {
    //                 for x in 0..16i32 {
    //                     for y in 0..16 {
    //                         if is_cave(x, z) {
    //                             g.set(x as usize, y, z as usize, 0); // air
    //                         } else if [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)]
    //                             .into_iter()
    //                             .any(|(nx, nz)| is_cave(nx, nz))
    //                         {
    //                             g.set(x as usize, y, z as usize, WET_DIRT.id());
    //                         }
    //                     }
    //                 }
    //             }
    //         });

    r.biome(&WETLANDS)
        .humidity(0.15..)
        .temperature(0.15..)
        .surface("wet_dirt_grass", "wet_dirt", 6)
        .tint(&tints::GRASS, 0x19962b)
        .tint(&tints::FOLIAGE, 0x12731f)
        .tag("wet")
        .tag("warm")
        .tag("animals")
        .tag("spawn_biome")
        .tag("overgrown_grass")
        .set(&TREES, 0.025)
        .set(&TREE_KINDS, "base:oak".to_string())
        .set(&GRASS_COVER, 0.0)
        .set(&TALL_GRASS_COVER, 0.0)
        .set(&BOULDER_COVER, 0.02)
        .set(&OVERGROWN_GRASS_COVER, 0.45)
        .set(&LARGE_CLOVER_COVER, 0.05)
        .set_text(&FLOWERS, "");

    r.edit::<kind::Terrain>(OVERWORLD.terrain())
        //.landform(preset::continents(-50.0).mask(Expr::continent().not()))
        .rule_before(
            "base:forest",
            BiomeRule::new("wetlands")
                .field("base:surface_temperature", 0.13..)
                .field("base:surface_humidity", 0.13..),
        )
        .rule_before(
            "base:forest",
            BiomeRule::new("mushroom_fields")
                .field("base:surface_mountains", ..0.3)
                .field("base:surface_temperature", -0.1..0.05)
                .field("base:surface_humidity", 0.3..)
                .field("base:weirdness", 0.85..),
        )
        .rule_before(
            "base:mountains",
            BiomeRule::new("slate_cliffs")
                .field("base:surface_mountains", 0.45..)
                .field("base:surface_temperature", 0.0..)
                .field("base:weirdness", 0.05..),
        );
    // .insert_before(
    //     &comps::terrain::CAVE_BIOMES,
    //     "base:deep_caves",
    //     abi::CaveBiome { name: GLOWING_MUSHROOM_CAVES.name().into(), depth: -32, size: 64.0, threshold: 0.4 },
    // );

    if r.has_mod("tetanus") {
        r.edit::<kind::Dimension>(&OVERWORLD).set(
            &tetanus_api::TETANUS_DIMENSION,
            tetanus_api::TetanusDimension {
                temperature: [15.0, 10.0],
                underground_temperature: 2450.0,
                underground_height: [40.0, -2_000_000.0],
                deep_underground_temperature: 5450.0,
                deep_underground_height: [-2_000_000.0, -6_000_000.0],
                elevated_temperature: -10.0,
                elevated_height: [300.0, 512.0],
            },
        );
    }

    r.feature(&ROCK_LAYER_FEATURE)
        .generate(rock_layers)
        .stage(abi::stage::UNDERGROUND)
        .dimension(&OVERWORLD);

    // Structure features

    // r.feature(&ABANDONED_HOUSE_1_FEATURE)
    //     .foundation(&DIRT)
    //     .chance(0.01)
    //     .clear_above()
    //     .spacing(200)
    //     .height(Height::uniform(65, 180))
    //     .biome("base:plains")
    //     .turns()
    //     .priority(2)
    //     .stage(abi::stage::STRUCTURES)
    //     .template(&ABANDONED_HOUSE_1_TEMPLATE);

    // The last: share left out where it would touch a cave, vanilla's.
}
/// Create multiple layers of different rocks.
fn rock_layers(g: &mut Gen) {
    //cave_biomes(g);

    let (seed, o) = (g.seed(), g.origin());
    if o.y > 10 {
        return;
    }

    for z in 0..16 {
        for x in 0..16 {
            for y in 0..16 {
                let wy = o.y + y as i32;

                if wy < UPPER_CORE_BOTTOM {
                    g.set(x, y, z, CORE_ALLOY.id());
                } else if wy < MANTLE_BOTTOM {
                    g.set(x, y, z, UPPER_CORE_LIQUID.id());
                } else if STONE.on_block(g.get(x, y, z)) {
                    let (wx, wz) = (o.x + x as i32, o.z + z as i32);
                    let line = || (unit(hash(seed ^ 0xF10, wx as i64, wy as i64, wz as i64)) * 10.0).round() as i32;
                    let this_line = line();

                    if wy < LOWER_MANTLE_START || wy < this_line + LOWER_MANTLE_START {
                        g.set(x, y, z, LOWER_MANTLE_ROCK.id());
                    } else if wy < CRUST_BOTTOM || wy < this_line + CRUST_BOTTOM {
                        g.set(x, y, z, UPPER_MANTLE_ROCK.id());
                    } else if wy < ULTRA_DENSE_ROCK_LAYER || wy < this_line + ULTRA_DENSE_ROCK_LAYER {
                        g.set(x, y, z, ULTRA_DENSE_ROCK.id());
                    } else if wy < SUPER_DENSE_ROCK_LAYER || wy < this_line + SUPER_DENSE_ROCK_LAYER {
                        g.set(x, y, z, SUPER_DENSE_ROCK.id());
                    } else if wy < 0 || wy < this_line {
                        g.set(x, y, z, DENSE_ROCK.id());
                    }
                }
            }
        }
    }
}

//use weft_sdk::noise::fixed::{perlin3, q4, q12, seed32};

// ID, depth, noise size, threshold, salt.
//static CAVE_BIOMES: &[(u32, i32, f64, f64, u64)] = &[(1, 64, 96.0, 0.25, 0xC0A1)];

// fn cave_biomes(g: &mut Gen) {
//     let (seed, o) = (g.seed(), g.origin());
//     if o.y > 64 {
//         return;
//     }
//
//     // One cave-biome sample per x/z column, at the cube's vertical midpoint.
//     for z in 0..16 {
//         for x in 0..16 {
//             let (wx, wz) = (o.x + x, o.z + z);
//             let surface = g.column(wx, wz).height;
//             if surface == i32::MIN {
//                 continue;
//             }
//             let mut block_biome = 0;
//
//             // Keep the whole cube at least `depth` blocks below the surface.
//             for &(biome, depth, size, threshold, salt) in CAVE_BIOMES {
//                 if o.y + 15 >= surface - depth {
//                     continue;
//                 }
//
//                 let wx = o.x + x;
//                 let wy = o.y + 8;
//                 let wz = o.z + z;
//
//                 let noise = perlin3(
//                     seed32(seed, salt),
//                     wx.checked_mul(16).unwrap_or(i32::MAX),
//                     wy.checked_mul(16).unwrap_or(i32::MAX),
//                     wz.checked_mul(16).unwrap_or(i32::MAX),
//                     q4(size),
//                     q4(size),
//                     q4(size),
//                 );
//
//                 if noise > q12(threshold) {
//                     block_biome = biome;
//                     break;
//                 }
//             }
//
//             if block_biome == 0 {
//                 continue;
//             }
//         }
//     }
// }

pub fn spawn_mushroom(p: &mut Plan, natural: bool, cap: &str, stem: &str) {
    fn set_mushroom(p: &mut Plan, placed: &mut Vec<BlockPos>, pos: BlockPos, state: u32) {
        if p.set(pos, state) {
            placed.push(pos);
        }
    }

    fn fill_mushroom(p: &mut Plan, placed: &mut Vec<BlockPos>, from: BlockPos, to: BlockPos, state: u32) {
        for y in from.y.min(to.y)..=from.y.max(to.y) {
            for z in from.z.min(to.z)..=from.z.max(to.z) {
                for x in from.x.min(to.x)..=from.x.max(to.x) {
                    let pos = from.offset(x - from.x, y - from.y, z - from.z);
                    set_mushroom(p, placed, pos, state);
                }
            }
        }
    }

    let stem_block = Block::generated(stem.to_string());
    let cap_block = Block::generated(cap.to_string());
    let mut placed = Vec::new();
    let mut pos = p.pos();

    let cap_size = p.random_n(1) as i32 % 1 + 1;
    let cap_height = p.random_n(1) as i32 % 1;
    let lower_stem_size = p.random_n(2) as i32 % 4 + 4;
    let upper_stem_size = p.random_n(3) as i32 % 3 + 3;

    // How far the upper stem goes outwards
    let stem_slope = p.random_n(4) as i32 % 2 + 1;
    let upper_stem_direction = p.random_n(5) as i32 % 4;

    // Dig into the ground
    if natural {
        pos = pos.offset(0, -2, 0);
    }

    for _ in 0..(if natural { 4 } else { 2 }) {
        set_mushroom(p, &mut placed, pos, stem_block.id());
        set_mushroom(p, &mut placed, pos.offset(1, 0, 0), stem_block.id());
        set_mushroom(p, &mut placed, pos.offset(-1, 0, 0), stem_block.id());
        set_mushroom(p, &mut placed, pos.offset(0, 0, 1), stem_block.id());
        set_mushroom(p, &mut placed, pos.offset(0, 0, -1), stem_block.id());
        pos = pos.above();
    }

    for _ in 0..lower_stem_size {
        set_mushroom(p, &mut placed, pos, stem_block.id());
        pos = pos.above();
    }

    for i in 0..upper_stem_size {
        if stem_slope > i {
            match upper_stem_direction {
                0 => pos = pos.offset(1, 0, 0),
                1 => pos = pos.offset(-1, 0, 0),
                2 => pos = pos.offset(0, 0, -1),
                _ => pos = pos.offset(0, 0, 1),
            }
        }
        set_mushroom(p, &mut placed, pos, stem_block.id());
        pos = pos.above();
    }

    // Mushroom cap
    fill_mushroom(
        p,
        &mut placed,
        pos.offset(cap_size, 0, cap_size),
        pos.offset(-cap_size, 0, -cap_size),
        cap_block.with(&[("down", "no")]),
    );

    for ((x, x2), (z, z2), state) in [
        ((cap_size, -cap_size), (cap_size + 1, cap_size + 1), "n"),
        ((cap_size, -cap_size), (-cap_size - 1, -cap_size - 1), "s"),
        ((cap_size + 1, cap_size + 1), (cap_size, -cap_size), "w"),
        ((-cap_size - 1, -cap_size - 1), (cap_size, -cap_size), "e"),
    ] {
        fill_mushroom(
            p,
            &mut placed,
            pos.offset(x, -1, z),
            pos.offset(x2, -1 - cap_height, z2),
            cap_block.with(&[("down", "no"), (state, "no")]),
        );
    }

    for pos in placed {
        let mut state = p.read(pos);

        for dir in Dir::ALL {
            let property = match dir {
                Dir::Up => "up",
                Dir::Down => "down",
                Dir::North => "n",
                Dir::South => "s",
                Dir::East => "e",
                Dir::West => "w",
            };
            let neighbor = pos.offset(dir.offset().x, dir.offset().y, dir.offset().z);
            let adjacent = stem_block.is(p.read(neighbor)) || cap_block.is(p.read(neighbor));

            if adjacent && state_prop(state, property) != Some("no") {
                if let Some(updated) = state_with(state, property, "no") {
                    state = updated;
                }
            }
        }

        p.set(pos, state);
    }
}

pub fn place_boulder(s: &mut Plan, rng: &mut Rng, ox: i32, oy: i32, oz: i32, cells: &mut Vec<[i32; 3]>) {
    let rock = SLATE.id();
    let (plain, mossy) = cobble(rock);
    for (dx, dy, dz) in base_api::util::sphere(1.5) {
        let pos = [ox + dx, oy + dy, oz + dz];
        let block = if rng.float() < 0.75 { rock } else { if rng.float() < 0.5 { mossy } else { plain } };
        s.put(pos, block);
        cells.push(pos);
    }
}

fn cobble(rock: u32) -> (u32, u32) {
    let pairs = [(SLATE.id(), COBBLED_SLATE.id(), MOSSY_COBBLED_SLATE.id())];
    pairs
        .into_iter()
        .find(|row| row.0 == rock)
        .map(|row| (row.1, row.2))
        .unwrap()
}
