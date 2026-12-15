use base_api::{
    blocks::{COPPER_BLOCK, GOLD_BLOCK, IRON_BLOCK},
    recipes::CRAFTING,
    tabs::{BUILDING, COLORED, FUNCTIONAL},
};
use weft_sdk::{abi::block_flags, *};

pub static CATWALK_PLACEABLE_TAG: Tag = Tag::named("catwalk_placeable");
pub static CATWALK_STAIR_PLACEABLE_TAG: Tag = Tag::named("catwalk_stair_placeable");
pub static CATWALK_STAIR_TAG: Tag = Tag::named("catwalk_stair");
pub static CATWALK_UNSUPPORTED_TAG: Tag = Tag::named("catwalk_unsupported");
pub static CATWALK_SCAFFOLDING_TAG: Tag = Tag::named("catwalk_scaffolding");
pub static STACKABLE_LADDER_TAG: Tag = Tag::named("stackable_ladder");
pub static BARS_TAG: Tag = Tag::named("bars_connect");

pub fn register(r: &mut Registry) {
    // Add "bars" like iron/copper bars. Handrails use bars in the lower row.
    // Add cage lights crafting recipe
    r.shaped(&CRAFTING, "#grate/{m}", 8, &[" # ", "# #", " # "], &[('#', "#ore_block_plate/{m}")]);
    r.shaped(&CRAFTING, "#catwalk/{m}", 6, &["###"], &[('#', "#grate/{m}")]);
    r.shaped(&CRAFTING, "#supported_catwalk/{m}", 3, &["###", " m "], &[('#', "#catwalk/{m}"), ('m', "#materials/{m}")]);
    r.shaped(&CRAFTING, "#scaffolding/{m}", 6, &["# #", "# #", "# #"], &[('#', "#grate/{m}")]);
    r.shaped(&CRAFTING, "#scaffolding_catwalk/{m}", 1, &["c", "#"], &[('#', "#scaffolding/{m}"), ('c', "#catwalk/{m}")]);
    r.shaped(&CRAFTING, "#catwalk_stairs/{m}", 6, &["#  ", " # ", "  #"], &[('#', "#grate/{m}")]);
    r.shaped(&CRAFTING, "#handrailing/{m}", 8, &["mmm", "bbb"], &[('m', "#materials/{m}"), ('b', "#bars/{m}")]);
    r.shaped(&CRAFTING, "#handrailing_gate_flat/{m}", 1, &["hh"], &[('h', "#handrailing/{m}")]);
    r.shaped(&CRAFTING, "#ladders/{m}", 14, &["m m", "mmm", "m m"], &[('m', "#materials/{m}")]);
    r.shaped(&CRAFTING, "#bars/{m}", 16, &["mmm", "mmm"], &[('m', "#materials/{m}")]);

    r.edit(&IRON_BLOCK)
        .texture("iron_block")
        .sound_group("metal");
    r.edit(&COPPER_BLOCK)
        .texture("copper_block")
        .sound_group("metal");
    r.edit(&GOLD_BLOCK).sound_group("metal");

    r.edit_pattern::<kind::Block>("#glass").tag("bars_connect");
    r.edit_pattern::<kind::Block>("#stained_glass/*")
        .tag("bars_connect");

    for (kind, density) in [("nickel", 4.0), ("copper", 3.0), ("iron", 4.0), ("gold", 6.0), ("diamond", 2.5)] {
        r.block(&Block::generated(format!("{kind}_plate_block")))
            .sound_group("metal")
            .hardness(3.0)
            .density(density)
            .mined_by("pickaxe", tool_tier::WOOD)
            .tag(&format!("ore_block_plate/{kind}"))
            .tag("has_shapes")
            .tab(&BUILDING);

        r.block(&Block::generated(format!("{kind}_plate_tiles")))
            .sound_group("metal")
            .hardness(3.0)
            .density(density)
            .mined_by("pickaxe", tool_tier::WOOD)
            .tag(&format!("ore_block_tiles/{kind}"))
            .tag("has_shapes")
            .tab(&BUILDING);

        r.block(&Block::generated(format!("{kind}_plate_small_tiles")))
            .sound_group("metal")
            .hardness(3.0)
            .density(density)
            .mined_by("pickaxe", tool_tier::WOOD)
            .tag(&format!("ore_block_small_tiles/{kind}"))
            .tag("has_shapes")
            .tab(&BUILDING);

        r.block(&Block::generated(format!("{kind}_plate_pillar")))
            .sound_group("metal")
            .hardness(3.0)
            .density(density)
            .mined_by("pickaxe", tool_tier::WOOD)
            .tag(&format!("ore_block_pillar/{kind}"))
            //.tag("has_shapes")
            .texture(&format!("{kind}_plate_pillar_side"))
            .ends(&format!("{kind}_plate_pillar"))
            .axis()
            .tab(&BUILDING);

        r.block(&Block::generated(format!("{kind}_plate_chiseled")))
            .sound_group("metal")
            .hardness(3.0)
            .density(density)
            .mined_by("pickaxe", tool_tier::WOOD)
            .tag(&format!("ore_block_chiseled/{kind}"))
            .tag("has_shapes")
            .texture(&format!("{kind}_plate_pillar"))
            .tab(&BUILDING);

        r.block(&Block::generated(format!("{kind}_grate")))
            .sound_group("metal")
            .tag("has_shapes")
            .hardness(3.0)
            .density(density)
            .mined_by("pickaxe", tool_tier::WOOD)
            .tag(&format!("grate/{kind}"))
            .tab(&BUILDING)
            .texture(&format!("{kind}_catwalk"))
            .cutout()
            .cull_same()
            .signal_blocker()
            .camera_through();

        lion_lib_api::registry::connected_pane_block(
            r.block(&Block::generated(format!("{kind}_bars")))
                .tag(&format!("bars/{kind}"))
                .texture(&format!("{kind}_bars"))
                .hardness(1.5)
                .density(density)
                .mined_by("pickaxe", 0)
                .tab(&BUILDING)
                .item_sprite(Dir::North)
                .camera_through(),
            &BARS_TAG,
            1.0,
        );

        define_catwalk(
            r.block(&Block::generated(format!("{kind}_supported_catwalk")))
                .hardness(3.0)
                .density(density)
                .mined_by("pickaxe", tool_tier::WOOD)
                .tag(&format!("supported_catwalk/{kind}"))
                .texture(&format!("{kind}_catwalk"))
                .model_texture("0", &format!("{kind}_block"))
                .camera_through(),
            true,
        );

        define_catwalk(
            r.block(&Block::generated(format!("{kind}_catwalk")))
                .hardness(3.0)
                .density(density)
                .mined_by("pickaxe", tool_tier::WOOD)
                .tag(&format!("catwalk/{kind}"))
                .texture(&format!("{kind}_catwalk"))
                .sides(&format!("{kind}_block"))
                .camera_through(),
            false,
        );

        define_catwalk_placement(
            r.block(&Block::generated(format!("{kind}_scaffolding_catwalk")))
                .hardness(3.0)
                .density(density / 10.0)
                .mined_by("pickaxe", tool_tier::WOOD)
                .tag(&format!("scaffolding_catwalk/{kind}"))
                .tag("catwalk_scaffolding_topped")
                .tag("non_full_block")
                .tab(&BUILDING)
                .texture(&format!("{kind}_mesh_supports"))
                .model_texture("0", &format!("{kind}_block"))
                .model_texture("1", &format!("{kind}_catwalk"))
                .model_file("catwalk_scaffhold")
                .hitbox([0.0, 0.0, 0.0], [16.0, 16.0, 16.0])
                .camera_through(),
            true,
        );

        r.block(&Block::generated(format!("{kind}_scaffolding")))
            .sound_group("metal")
            .hardness(3.0)
            .density(density / 10.0)
            .mined_by("pickaxe", tool_tier::WOOD)
            .tag(&format!("scaffolding/{kind}"))
            .tag("catwalk_scaffolding")
            .tag("non_full_block")
            .tab(&BUILDING)
            .texture(&format!("{kind}_mesh_supports"))
            .model_texture("0", &format!("{kind}_block"))
            .model_file("scaffhold")
            .hitbox([0.0, 0.0, 0.0], [16.0, 16.0, 16.0])
            .signal_blocker()
            .camera_through();

        define_catwalk_stair(
            r.block(&Block::generated(format!("{kind}_catwalk_stairs")))
                .hardness(3.0)
                .density(density / 10.0)
                .mined_by("pickaxe", tool_tier::WOOD)
                .tag("catwalk_stairs/nickel")
                .density(0.1)
                .texture(&format!("{kind}_catwalk"))
                .sides(&format!("{kind}_block"))
                .model_texture("1", &format!("{kind}_block"))
                .camera_through(),
        );

        define_handrailing(
            r.block(&Block::generated(format!("{kind}_handrailing")))
                .item_texture(&format!("{kind}_handrail"))
                .hardness(3.0)
                .density(density / 10.0)
                .mined_by("pickaxe", tool_tier::WOOD)
                .tag(&format!("handrailing/{kind}"))
                .density(0.2)
                .texture(&format!("{kind}_block"))
                .model_texture("0", &format!("{kind}_handrailing"))
                .camera_through(),
        );

        define_handrailing_gate(
            r.block(&Block::generated(format!("{kind}_handrailing_gate")))
                .item_texture(&format!("{kind}_handrail_gate"))
                .hardness(3.0)
                .density(density / 10.0)
                .mined_by("pickaxe", tool_tier::WOOD)
                .tag(&format!("handrailing_gate_flat/{kind}"))
                .tag(&format!("handrailing_gate/{kind}"))
                .density(0.2)
                .texture(&format!("{kind}_block"))
                .model_texture("0", &format!("{kind}_handrailing"))
                .camera_through(),
        );

        define_ladder(
            r.block(&Block::generated(format!("{kind}_ladder")))
                .hardness(0.4)
                .density(density / 10.0)
                .tag(&format!("ladders/{kind}"))
                .texture(&format!("{kind}_ladder"))
                .item_sprite(Dir::North)
                .camera_through(),
        );

        define_cage_lamp(r, kind, density);
    }
}

pub fn define_cage_lamp(r: &mut Registry, kind: &str, density: f32) {
    for (color, light) in [
        ("red", [15, 10, 10]),
        ("green", [10, 15, 10]),
        ("blue", [10, 10, 15]),
        ("yellow", [14, 13, 12]),
        ("orange", [15, 8, 7]),
        ("light_blue", [13, 13, 15]),
        ("pink", [15, 8, 10]),
        ("purple", [9, 5, 15]),
        ("magenta", [13, 5, 10]),
        ("white", [15, 15, 15]),
    ] {
        for (variant, is_trigger) in [("", false), ("_trigger", true)] {
            let block = &Block::generated(format!("{color}_cage{variant}_lamp_{kind}"));

            let mut i: ItemBuilder = r
                .item(&Item::generated(format!("{color}_cage{variant}_lamp_{kind}")))
                .texture(&format!("{kind}_cage_lamp"))
                .layer(&format!("cage_lamp_overlay_{color}"))
                .places(&block)
                .tab(&COLORED);

            if is_trigger {
                i = i.layer("cage_lamp_overlay_trigger");
            }

            drop(i);

            let mut b: BlockBuilder = r
                .block(&block)
                .shares_cell_with("#water")
                .tag("emits_light")
                .tag("non_full_block")
                .no_item()
                .sound_group("metal")
                .hardness(3.0)
                .density(density)
                .mined_by("pickaxe", tool_tier::WOOD)
                .tag(&format!("cage_lamp/{kind}"))
                .model_file("cage_lamp")
                .cutout()
                .signal_blocker()
                .tab(&COLORED)
                .prop("lit", ["off", "on"]);

            if is_trigger {
                b = b.signal_manual();
            } else {
                b = b.signal_sink().on_signal(|s: &SignalEvent| {
                    let (w, pos, level, old_level) = (s.world(), s.pos(), s.level(), s.level_before());

                    if (level > 0 && old_level == 0) || old_level > 0 && level == 0 {
                        w.prop_cycle(pos, "lit");
                    }
                });
            }

            b.model_texture("0", &format!("{kind}_plate_block"))
                .model_texture("1", &format!("{kind}_catwalk"))
                .facing(Facings::ALL, Toward::Hit)
                .needs(Dir::South, "")
                .hitbox([5.0, 5.0, 7.0], [11.0, 11.0, 14.0])
                .hitbox([4.0, 4.0, 14.0], [12.0, 12.0, 16.0])
                .on_use(move |u: &mut Use| -> bool {
                    let (w, pos) = (u.world(), u.pos());
                    w.prop_cycle(pos, "lit");

                    if is_trigger {
                        if w.prop(pos, "lit").unwrap() == "on" {
                            w.set_signal(pos, 15);
                        } else {
                            w.set_signal(pos, 0);
                        }
                    }
                    true
                })
                .states(move |p, s: State| {
                    let lit = p.get("lit");
                    if lit == "on" {
                        s.texture(&format!("cage_lamp_light_{color}"))
                            .light_rgb(light[0], light[1], light[2])
                    } else {
                        s.texture(&format!("cage_lamp_light_unlit"))
                    }
                });
        }
    }
}

pub fn define_ladder(b: BlockBuilder) {
    b.sound_group("metal")
        .climbable()
        .shares_cell_with("#water")
        .not_solid()
        .tab(&FUNCTIONAL)
        .tag("stackable_ladder")
        .tag("ladder")
        .tag("non_full_block")
        .model_file("ladder_top")
        .hitbox([1.0, 0.0, 15.0], [15.0, 16.0, 16.0])
        .prop("state", ["normal", "top"])
        .states(|p, s: State| {
            let state = p.get("state");
            if state == "top" { s.model_file("ladder_top") } else { s.model_file("ladder") }
        })
        .on_neighbor(|change: &mut BlockEvent| {
            let above = change.pos().above();
            let block_above = change.world().block(above);

            if STACKABLE_LADDER_TAG.on_block(block_above) {
                change.world().prop_set(change.pos(), "state", "normal");
            } else {
                change.world().prop_set(change.pos(), "state", "top");
            }
        })
        .facing(Facings::HORIZONTAL, Toward::Hit)
        .needs(Dir::South, "");
}

pub fn define_handrailing_gate(b: BlockBuilder) {
    b.tab(&BUILDING)
        .sound_group("metal")
        .shares_cell_with("#water")
        .model_file("handrailing")
        .tag("non_full_block")
        .signal_blocker()
        .target_outline()
        .outline([0.0, 0.0, 0.0], [16.0, 16.0, 1.0])
        .facing(Facings::HORIZONTAL, Toward::Away)
        .prop("state", ["closed", "open_in", "open_out"])
        .on_use(|u: &mut Use| -> bool {
            let (w, player, pos) = (u.world(), u.player(), u.pos());
            let gate_state = w.prop(pos, "state").unwrap();

            if gate_state == "closed" {
                let player_entity: EntityState = w.entity(player).unwrap();
                let [dir_x, dir_y] = yaw_dir(player_entity.yaw);
                let gate_facing = w.prop(pos, "facing").unwrap();
                let mode: &str;

                match gate_facing {
                    "east" => {
                        if dir_x < 0.0 {
                            mode = "open_in"
                        } else {
                            mode = "open_out"
                        }
                    }
                    "south" => {
                        if dir_y < 0.0 {
                            mode = "open_in"
                        } else {
                            mode = "open_out"
                        }
                    }
                    "west" => {
                        if dir_x > 0.0 {
                            mode = "open_in"
                        } else {
                            mode = "open_out"
                        }
                    }
                    _ => {
                        if dir_y > 0.0 {
                            mode = "open_in"
                        } else {
                            mode = "open_out"
                        }
                    }
                }
                w.prop_set(pos, "state", mode);
            } else {
                w.prop_set(pos, "state", "closed");
            }

            true
        })
        .states(|p, s: State| {
            let state = p.get("state");
            if state == "closed" {
                s.model_file("handrailing_fence_flat_closed")
                    .hitbox([1.0, 0.0, 0.0], [15.0, 16.0, 1.0])
            } else if state == "open_in" {
                s.model_file("handrailing_fence_flat_open_in")
                    .hitbox([1.0, 0.0, 0.0], [15.0, 16.0, 1.0])
                    .not_solid()
            } else {
                s.model_file("handrailing_fence_flat_open_out")
                    .hitbox([1.0, 0.0, 0.0], [15.0, 16.0, 1.0])
                    .not_solid()
            }
        });
}

pub fn define_handrailing(b: BlockBuilder) {
    b.tab(&BUILDING)
        .sound_group("metal")
        .shares_cell_with("#water")
        .model_file("handrailing")
        .hitbox([1.0, 0.0, 0.0], [15.0, 16.0, 1.0])
        .outline([0.0, 0.0, 0.0], [16.0, 16.0, 1.0])
        .target_outline()
        .signal_blocker()
        .tag("non_full_block")
        .facing(Facings::HORIZONTAL, Toward::Away)
        .prop("shape", ["flat", "on_stair", "on_stair_flipped"])
        .on_neighbor(|change: &mut BlockEvent| {
            let below = change.pos().below();
            let block_below = change.world().block(below);

            if CATWALK_STAIR_TAG.on_block(block_below) {
                let block_below_facing = change.world().prop(below, "facing").unwrap();
                let block_below_facing_dir: Dir = Dir::from_name(block_below_facing).unwrap();

                let this_facing = change.world().prop(change.pos(), "facing").unwrap();
                let this_facing_dir: Dir = Dir::from_name(this_facing).unwrap();

                if block_below_facing_dir.clockwise() == this_facing_dir {
                    change.world().prop_set(change.pos(), "shape", "on_stair");
                } else if block_below_facing_dir.counter_clockwise() == this_facing_dir {
                    change
                        .world()
                        .prop_set(change.pos(), "shape", "on_stair_flipped");
                } else {
                    change.world().prop_set(change.pos(), "shape", "flat");
                }
            } else {
                change.world().prop_set(change.pos(), "shape", "flat");
            }
        })
        .states(|p, s: State| {
            let shape = p.get("shape");
            if shape == "flat" {
                s.model_file("handrailing")
            } else if shape == "on_stair" {
                s.model_file("handrailing_stair_side")
            } else {
                // if shape == "on_stair_flipped" {
                s.model_file("handrailing_stair_side_flipped")
            }
        });
}

pub fn define_catwalk_placement(b: BlockBuilder, is_supported: bool) {
    let b = b
        .sound_group("metal")
        .shares_cell_with("#water")
        .tag("catwalk_placeable")
        .signal_blocker()
        .target_outline()
        .outline([0.0, 10.0, 0.0], [16.0, 16.0, 16.0])
        .tab(&BUILDING)
        .cull_same()
        .cutout()
        .preview_placement(|_state: u32, stack: ItemStack, face: u8, sneaking: bool| {
            sneaking
                || face != Dir::Up.face() as u8
                || !(CATWALK_PLACEABLE_TAG.on_item(stack.item) || CATWALK_STAIR_PLACEABLE_TAG.on_item(stack.item))
        })
        .on_use(|u: &mut Use| -> bool {
            if u.face() == Dir::Up {
                // Check if the player is holding the same block as this type is
                let w = u.world();
                let player = u.player();

                let (inv, held_slot) = (w.inventory(player), w.selected_slot(player));
                let held = inv.get(held_slot);

                let places = item_info(held.item).and_then(|i| i.block).unwrap_or(0);

                //w.set_signal(pos, level);

                if places == 0 {
                    return false;
                }

                let places_facing_away;
                let can_place;

                if CATWALK_PLACEABLE_TAG.on_block(places) {
                    places_facing_away = false;
                    can_place = true;
                } else if CATWALK_STAIR_PLACEABLE_TAG.on_block(places) {
                    places_facing_away = true;
                    can_place = true;
                } else {
                    places_facing_away = false;
                    can_place = false;
                }

                if can_place {
                    // Player is holding the stair block. Now what direction are they facing?
                    let player_entity: EntityState = w.entity(player).unwrap();
                    let direction = lion_lib_api::math::get_direction_string_from_yaw(player_entity.yaw).to_string();

                    // Place a new stair
                    let facing: Dir = Dir::from_name(&direction).unwrap();
                    let facing_offset = facing.offset();

                    let consume;
                    if places_facing_away {
                        consume = extend_catwalk_rotated(&w, u.pos().offset(facing_offset.x, 0, facing_offset.z), places, &direction);
                    } else {
                        consume = extend_catwalk(&w, u.pos().offset(facing_offset.x, 0, facing_offset.z), places);
                    }

                    if consume {
                        w.play_sound(&Sound::named("block.metal.place"), u.pos().center(), 1.0);
                    }
                    if consume && !w.outside_survival(player) {
                        w.inventory(player).set(held_slot, consume_one(held));
                    }
                    return consume;
                }
            }
            false
        });

    if is_supported {
        b.tag("catwalk_supported");
    } else {
        b.tag("catwalk_unsupported");
    }
}

pub fn define_catwalk(b: BlockBuilder, is_supported: bool) {
    let mut b = b
        .shares_cell_with("#water")
        .tag("non_full_block")
        .target_outline()
        .outline([0.0, 10.0, 0.0], [16.0, 16.0, 16.0]);

    if is_supported {
        b = b
            .model_file("catwalk_supported")
            .hitbox([0.0, 14.0, 0.0], [16.0, 16.0, 16.0])
            .prop("mode", ["normal", "supported"])
            .on_neighbor(|change: &mut BlockEvent| {
                let below = change.pos().below();
                let block_below = change.world().block(below);

                if CATWALK_SCAFFOLDING_TAG.on_block(block_below) {
                    change.world().prop_set(change.pos(), "mode", "supported");
                } else {
                    change.world().prop_set(change.pos(), "mode", "normal");
                }
            })
            .states(|p, s: State| {
                let mode = p.get("mode");
                if mode == "normal" {
                    s.model_file("catwalk_supported")
                } else if mode == "supported" {
                    s.model_file("catwalk_supported_scaffhold")
                } else {
                    s
                }
            });
    } else {
        b = b
            .model_box([0.0, 15.0, 0.0], [16.0, 16.0, 16.0])
            .hitbox([0.0, 15.0, 0.0], [16.0, 16.0, 16.0]);
    }

    define_catwalk_placement(b, is_supported);
}

pub fn define_catwalk_stair(b: BlockBuilder) {
    b.tag("catwalk_stair")
        .sound_group("metal")
        .shares_cell_with("#water")
        .tag("catwalk_stair_placeable")
        .signal_blocker()
        .tab(&BUILDING)
        .target_outline()
        .outline([0.0, 0.0, 0.0], [16.0, 8.0, 16.0])
        .outline([0.0, 8.0, 8.0], [16.0, 16.0, 16.0])
        .model_file("catwalk_stairs_unsupported")
        .facing(Facings::HORIZONTAL, Toward::Player)
        .tag("non_full_block")
        .prop("mode", ["top", "top_catwalk", "normal", "normal_support"])
        .prop("support", ["unsupported", "supported"])
        .states(|p, s: State| {
            let mode = p.get("mode");
            let supported = p.get("support");

            let s = if mode == "normal" || mode == "normal_support" {
                if mode == "normal" {
                    s.model_file(&format!("catwalk_stairs_{supported}"))
                } else {
                    s.model_file(&format!("catwalk_stairs_{supported}_scaffhold"))
                }
                .hitbox([0.0, 9.0, 5.0], [16.0, 10.0, 11.0])
                .hitbox([0.0, 14.0, 10.0], [16.0, 15.0, 16.0])
                .hitbox([0.0, 4.0, 0.0], [16.0, 5.0, 6.0])
            } else if mode == "top" || mode == "top_catwalk" {
                if mode == "top" {
                    s.model_file(&format!("catwalk_stairs_{supported}_top"))
                } else {
                    s.model_file(&format!("catwalk_stairs_{supported}_top_catwalk"))
                }
                .hitbox([0.0, 9.0, 4.0], [16.0, 10.0, 10.0])
                .hitbox([0.0, 4.0, 0.0], [16.0, 5.0, 6.0])
                .hitbox([0.0, 15.0, 10.0], [16.0, 16.0, 16.0])
            } else {
                s
            };
            s
        })
        .on_neighbor(|change: &mut BlockEvent| {
            process_stair_state(&change.world(), change.pos(), true);
        })
        .preview_placement(|_state: u32, stack: ItemStack, face: u8, sneaking: bool| {
            sneaking
                || face != Dir::Up.face() as u8
                || !(CATWALK_PLACEABLE_TAG.on_item(stack.item) || CATWALK_STAIR_PLACEABLE_TAG.on_item(stack.item))
        })
        .on_use(|u: &mut Use| -> bool {
            let w = u.world();

            let facing = w.prop(u.pos(), "facing").unwrap();
            if u.face() == Dir::Up || u.face() == Dir::from_name(facing).unwrap() {
                // Check if the player is holding the same block as this type is
                let player = u.player();

                let (inv, held_slot) = (w.inventory(player), w.selected_slot(player));
                let held = inv.get(held_slot);

                let places = item_info(held.item).and_then(|i| i.block).unwrap_or(0);

                if places == 0 {
                    return false;
                }

                let places_on_same_level;
                let can_place;
                let mut rotates_on_place = false;

                if CATWALK_PLACEABLE_TAG.on_block(places) {
                    places_on_same_level = true;
                    can_place = true;
                } else if CATWALK_STAIR_PLACEABLE_TAG.on_block(places) {
                    places_on_same_level = false;
                    can_place = true;
                    rotates_on_place = true;
                } else {
                    places_on_same_level = false;
                    can_place = false;
                }

                if can_place {
                    // Player is holding the stair block. Now what direction are they facing?
                    let player_entity: EntityState = w.entity(player).unwrap();
                    let direction = lion_lib_api::math::get_direction_string_from_yaw(player_entity.yaw).to_string();

                    // Place a new stair
                    let consume;

                    if direction == facing {
                        consume = extend_stair(&w, u.pos(), rotates_on_place, places_on_same_level, 2, places);
                    } else if direction == Dir::from_name(facing).unwrap().opposite().name() {
                        consume = extend_stair(&w, u.pos(), rotates_on_place, places_on_same_level, 0, places);
                    } else {
                        consume = false
                    }

                    if consume {
                        w.play_sound(&Sound::named("block.metal.place"), u.pos().center(), 1.0);
                    }
                    if consume && !w.outside_survival(player) {
                        w.inventory(player).set(held_slot, consume_one(held));
                    }
                    return consume;
                }
            }
            false
        })
        .on_place(|w: &World, change: &BlockChange| {
            process_stair_state(w, change.pos, true);
        })
        .on_break(|w: &World, change: &BlockChange| process_near_stair_state(w, change.pos))
        .cutout()
        .cull_same();
}

pub fn extend_catwalk_rotated(w: &World, pos: BlockPos, block: u32, direction: &str) -> bool {
    if w.block_flags(pos) & block_flags::REPLACEABLE != 0 || w.block(pos) == 0 {
        let state_to_place = Block::generated(block_name(block).to_string()).with(&[("facing", direction)]);
        w.set_block(pos, state_to_place);
        w.play_sound(&Sound::named("block.metal.place"), Vec3::new(pos.x as f64, pos.y as f64, pos.z as f64), 1.0);
        return true;
    }
    false
}

pub fn extend_catwalk(w: &World, pos: BlockPos, block: u32) -> bool {
    if w.block_flags(pos) & block_flags::REPLACEABLE != 0 || w.block(pos) == 0 {
        w.set_block(pos, block);
        w.play_sound(&Sound::named("block.metal.place"), Vec3::new(pos.x as f64, pos.y as f64, pos.z as f64), 1.0);
        return true;
    }
    false
}

pub fn extend_stair(w: &World, pos: BlockPos, rotates_on_place: bool, places_on_same_level: bool, turned: u8, block: u32) -> bool {
    // Get the "down" and "up" location, which is based on its facing direction
    let mut target: BlockPos;
    let mut facing = w.prop(pos, "facing").unwrap();

    if turned == 1 {
        facing = Dir::from_name(facing).unwrap().clockwise().name();
    } else if turned == 2 {
        facing = Dir::from_name(facing).unwrap().opposite().name();
    } else if turned == 3 {
        facing = Dir::from_name(facing).unwrap().counter_clockwise().name();
    }

    match facing {
        "north" => {
            target = pos.offset(0, 0, 1);
        }
        "south" => {
            target = pos.offset(0, 0, -1);
        }
        "east" => {
            target = pos.offset(-1, 0, 0);
        }
        _ => {
            target = pos.offset(1, 0, 0);
        }
    };

    if places_on_same_level {
        if turned == 2 {
            target = target.below();
        }
    } else {
        if turned == 0 {
            target = target.above();
        } else if turned == 2 {
            target = target.below();
        }
    }

    if w.block(target) == 0 {
        if rotates_on_place {
            let state_to_place = Block::generated(block_name(block).to_string()).with(&[("facing", w.prop(pos, "facing").unwrap())]);
            w.set_block(target, state_to_place);
        } else {
            w.set_block(target, block);
        }
        w.play_sound(&Sound::named("block.metal.place"), Vec3::new(pos.x as f64, pos.y as f64, pos.z as f64), 1.0);
        return true;
    }
    false
}

pub fn process_near_stair_state(w: &World, pos: BlockPos) {
    for dx in -1..1 {
        for dy in -1..1 {
            for dz in -1..1 {
                let offset = pos.offset(dx, dy, dz);
                if CATWALK_STAIR_TAG.on_block(w.block(offset)) {
                    process_stair_state(w, offset, false);
                }
            }
        }
    }
}

pub fn process_stair_state(w: &World, pos: BlockPos, recursive: bool) {
    // Get the "down" and "up" location, which is based on its facing direction
    let down: BlockPos;
    let up: BlockPos;
    let facing = w.prop(pos, "facing").unwrap();

    match facing {
        "north" => {
            down = pos.offset(0, -1, -1);
            up = pos.offset(0, 1, 1);
        }
        "south" => {
            down = pos.offset(0, -1, 1);
            up = pos.offset(0, 1, -1);
        }
        "east" => {
            down = pos.offset(1, -1, 0);
            up = pos.offset(-1, 1, 0);
        }
        _ => {
            down = pos.offset(-1, -1, 0);
            up = pos.offset(1, 1, 0);
        }
    };

    if recursive {
        if CATWALK_STAIR_TAG.on_block(w.block(down)) {
            process_stair_state(w, down, false);
        }
        if CATWALK_STAIR_TAG.on_block(w.block(up)) {
            process_stair_state(w, up, false);
        }
    }

    let behind = up.below();
    let behind_block = w.block(behind);

    if CATWALK_UNSUPPORTED_TAG.on_block(behind_block) {
        w.prop_set(pos, "mode", "top_catwalk");
    } else if CATWALK_SCAFFOLDING_TAG.on_block(behind_block) {
        w.prop_set(pos, "mode", "normal_support");
    } else {
        if CATWALK_STAIR_TAG.on_block(w.block(up)) {
            // This is a stair above it, check that it is facing the same direction as this one.
            let other_facing = w.prop(up, "facing");
            if (!other_facing.is_none()) && other_facing.unwrap() == facing {
                w.prop_set(pos, "mode", "normal");
            } else {
                w.prop_set(pos, "mode", "top");
            }
        } else {
            w.prop_set(pos, "mode", "top");
        }
    }

    if CATWALK_SCAFFOLDING_TAG.on_block(w.block(pos.below())) {
        w.prop_set(pos, "support", "supported");
    } else {
        w.prop_set(pos, "support", "unsupported");
    }
}
