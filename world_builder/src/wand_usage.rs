use std::collections::VecDeque;
use weft_sdk::*;

pub fn select_wand_use(u: &mut ItemUse) -> bool {
    let w = u.world();
    let Some(selection) = w.component_mut(u.entity(), &crate::SELECTION) else {
        return false;
    };

    if w.entity(u.entity()).unwrap().crouching() {
        if selection.dimension == w.dimension() {
            w.chat("system.world_builder.selection_wand_cleared", &[]);
        }
        selection.dimension = u32::MAX;
        return true;
    }

    let Some((pos, _)) = u.target_block() else {
        return false;
    };

    selection.set_start(pos);

    if selection.dimension != w.dimension() {
        selection.dimension = w.dimension();
        selection.set_end(pos);
    }
    w.chat("system.world_builder.selection_wand_start", &[]);

    true
}

pub fn select_wand_attack(u: &mut ItemUse) -> bool {
    let w = u.world();
    let Some(selection) = w.component_mut(u.entity(), &crate::SELECTION) else {
        return false;
    };

    if w.entity(u.entity()).unwrap().crouching() {
        if selection.dimension == w.dimension() {
            w.chat("system.world_builder.selection_wand_cleared", &[]);
        }
        selection.dimension = u32::MAX;
        return true;
    }

    // Get the block player is looking at
    let Some(ray_hit) = w.looked_at(u.entity(), 6.0, Ray::blocks()) else {
        return false;
    };
    //let ray_hit: RayHit = ray_hit;

    selection.set_end(ray_hit.pos);

    if selection.dimension != w.dimension() {
        selection.dimension = w.dimension();
        selection.set_start(ray_hit.pos);
    }
    w.chat("system.world_builder.selection_wand_end", &[]);

    false
}

pub fn stack_wand_use(u: &mut ItemUse) -> bool {
    let w = u.world();
    let mut undo = crate::UndoEntry::new(&w);
    let entity = w.entity(u.entity()).unwrap();

    if entity.kind != PLAYER.id() {
        return false;
    }

    let Some((pos, face)) = u.target_block() else {
        return false;
    };

    let face_dir = Dir::from_face(face);
    let to_face_dir = Dir::from_face(face).opposite().offset();
    let target_block = w.block(pos);
    let Some(start) = crate::offset(pos, face_dir) else {
        return false;
    };
    let start: BlockPos = start;

    let mut positions = Vec::<BlockPos>::new();
    let mut pending = VecDeque::from([start]);

    while let Some(p) = pending.pop_front() {
        // Only matching blocks are added and expanded, so this also avoids revisiting them.
        if positions.contains(&p) || w.block(p.offset(to_face_dir.x, to_face_dir.y, to_face_dir.z)) != target_block {
            continue;
        }

        undo.blocks.push((p, w.block(p)));
        w.set_block(p, target_block);
        positions.push(p);

        // Stay in the plane of the clicked face: exclude its normal and opposite.
        let d = p.center() - start.center();
        if d.x.max(-d.x) > 32.0 || d.y.max(-d.y) > 32.0 || d.z.max(-d.z) > 32.0 {
            continue;
        }

        for dir in Facings::ALL.dirs() {
            if dir == face_dir || dir == face_dir.opposite() {
                continue;
            }

            if let Some(next) = crate::offset(p, dir) {
                if w.block(next) == 0 {
                    pending.push_back(next);
                }
            }
        }
    }

    let player_uuid = w.player_key(u.entity()).unwrap();
    undo.add_to_player(player_uuid);
    !positions.is_empty()
}

pub fn mirror_wand_use(u: &mut ItemUse) -> bool {
    let w = u.world();
    let entity = w.entity(u.entity()).unwrap();

    if entity.kind != PLAYER.id() {
        return false;
    }
    if entity.crouching() {
        for mirror in w
            .entities_near(entity.pos, 160.0, Some(&crate::MIRROR))
            .iter()
        {
            let owner = w.component(*mirror, &crate::MIRROR_OWNER);
            if owner.is_none() || owner.unwrap() == u.entity() {
                w.despawn(*mirror);
            }
        }
        return true;
    }

    let Some((pos, face)) = u.target_block() else {
        return false;
    };

    let place_offset = Dir::from_face(face).offset();

    for mirror in w
        .entities_near(entity.pos, 160.0, Some(&crate::MIRROR))
        .iter()
    {
        let owner = w.component(*mirror, &crate::MIRROR_OWNER);
        if owner.is_none() || owner.unwrap() == u.entity() {
            w.despawn(*mirror);
        }
    }

    let player_dir = crate::get_direction_from_yaw(entity.yaw);
    let spawn_dir = if player_dir == Dir::East || player_dir == Dir::West { 1 } else { 0 };

    let mirror = w.spawn_with(
        &crate::MIRROR,
        pos.offset(place_offset.x, place_offset.y, place_offset.z)
            .center(),
        &Spawn::new().yaw(2.445 * spawn_dir as f32),
    );

    w.set_component(mirror, &crate::MIRROR_OWNER, u.entity());
    w.set_component(mirror, &crate::MIRROR_DIR, spawn_dir);

    true
}

pub fn mirror_want_activated(b: &EventBatch<BlockChange>, broken: bool) {
    let w = b.world();
    for e in b.iter() {
        // Find the player's mirror
        let mut has_mirror = false;
        let inv = w.inventory(e.player);

        // Make sure player has a mirror in their hotbar
        for slot in 0..9 {
            if inv.get(slot).item == crate::MIRROR_WAND.id() {
                has_mirror = true;
            }
        }

        if !has_mirror {
            continue;
        }

        let mut is_first = false;
        for mirror in w
            .entities_near(e.pos.center(), 130.0, Some(&crate::MIRROR))
            .iter()
        {
            let Some(owner) = w.component(*mirror, &crate::MIRROR_OWNER) else {
                w.despawn(*mirror);
                continue;
            };
            let Some(mirror_dir) = w.component(*mirror, &crate::MIRROR_DIR) else {
                w.despawn(*mirror);
                continue;
            };

            if owner == e.player {
                if is_first {
                    // Just in case...
                    w.despawn(*mirror);
                    continue;
                }
                is_first = true;
                let entity = w.entity(*mirror).unwrap();

                // In what direction is it mirrored?
                let mirror_pos = block_pos_of(entity.pos);

                let mirrored_pos = if mirror_dir == 0 {
                    let offset = mirror_pos.z - e.pos.z;
                    BlockPos::new(e.pos.x, e.pos.y, mirror_pos.z + offset)
                } else {
                    let offset = mirror_pos.x - e.pos.x;
                    BlockPos::new(mirror_pos.x + offset, e.pos.y, e.pos.z)
                };

                if broken {
                    w.break_block(mirrored_pos, ItemStack::EMPTY, e.player, false);
                } else {
                    w.set_block(mirrored_pos, e.state);
                }
            }
        }
    }
}
