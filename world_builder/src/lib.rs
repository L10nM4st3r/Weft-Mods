use base_api::tabs::TOOLS;
use lion_lib_api::math::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use weft_sdk::*;

mod wand_usage;

declare_mod!(deps: ["base"], init: init);

static STACK_WAND: Item = Item::named("stack_wand");
static MIRROR_WAND: Item = Item::named("mirror_wand");
static SELECT_WAND: Item = Item::named("select_wand");

const MAX_SET_BLOCKS: i64 = 1 << 18;
const MAX_UNDO_STEPS: usize = 32;

static MIRROR_CATEGORY: EntityCategory = EntityCategory::named("mirror");
static MIRROR: EntityKind = EntityKind::named("mirror");
static MAX_FORCED_CUBES: Config<u32> = Config::named("core:max_forced_cubes");

#[derive(Clone)]
pub struct UndoEntry {
    dimension: u32,
    blocks: Vec<(BlockPos, u32)>,
    selection: Option<Selection>,
}
impl UndoEntry {
    pub fn new(w: &World) -> UndoEntry {
        UndoEntry { dimension: w.dimension(), blocks: vec![], selection: None }
    }

    /// What selection to restore when this undo entry is undone to.
    pub fn selection(mut self, selection: Selection) -> UndoEntry {
        self.selection = Some(selection);
        self
    }
    pub fn history(mut self, blocks: Vec<(BlockPos, u32)>) -> UndoEntry {
        self.blocks = blocks;
        self
    }
    pub fn add_to_player(self, player_uuid: String) {
        if !self.blocks.is_empty() {
            let mut history = UNDO_HISTORY.lock().unwrap_or_else(|e| e.into_inner());
            let player_history = history.entry(player_uuid).or_default();
            player_history.push(self);
            if player_history.len() > MAX_UNDO_STEPS {
                player_history.remove(0);
            }
        }
    }
}

static UNDO_HISTORY: LazyLock<Mutex<HashMap<String, Vec<UndoEntry>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

value! {
    pub struct Selection {
        pub start_x: i32,
        pub start_y: i32,
        pub start_z: i32,
        pub end_x: i32,
        pub end_y: i32,
        pub end_z: i32,
        pub dimension: u32
    }
}
pub static SELECTION: Component<Selection> = Component::named("selection");
pub static MIRROR_OWNER: Component<u64> = Component::named("mirror_owner");
pub static MIRROR_DIR: Component<u8> = Component::named("mirror_dir");
impl Selection {
    pub fn copy(&mut self) -> Selection {
        return Selection {
            start_x: self.start_x,
            start_y: self.start_y,
            start_z: self.start_z,
            end_x: self.end_x,
            end_y: self.end_y,
            end_z: self.end_z,
            dimension: self.dimension,
        };
    }
    pub fn set_start(&mut self, pos: BlockPos) {
        self.start_x = pos.x;
        self.start_y = pos.y;
        self.start_z = pos.z;
    }
    pub fn set_end(&mut self, pos: BlockPos) {
        self.end_x = pos.x;
        self.end_y = pos.y;
        self.end_z = pos.z;
    }
    pub fn start(self) -> BlockPos {
        BlockPos::new(self.start_x, self.start_y, self.start_z)
    }
    pub fn end(self) -> BlockPos {
        BlockPos::new(self.end_x, self.end_y, self.end_z)
    }
    pub fn bounds(self) -> (Vec3, Vec3) {
        let start = self.start();
        let end = self.end();

        let min = Vec3::new(start.x.min(end.x) as f64, start.y.min(end.y) as f64, start.z.min(end.z) as f64);
        let max = Vec3::new(start.x.max(end.x) as f64 + 1.0, start.y.max(end.y) as f64 + 1.0, start.z.max(end.z) as f64 + 1.0);

        (min, max)
    }
    pub fn block_bounds(self) -> (BlockPos, BlockPos) {
        let start = self.start();
        let end = self.end();

        let min = BlockPos::new(start.x.min(end.x), start.y.min(end.y), start.z.min(end.z));
        let max = BlockPos::new(start.x.max(end.x), start.y.max(end.y), start.z.max(end.z));

        (min, max)
    }
    pub fn size(self) -> BlockPos {
        let start = self.start();
        let end = self.end();

        let min = BlockPos::new(start.x.min(end.x), start.y.min(end.y), start.z.min(end.z));
        let max = BlockPos::new(start.x.max(end.x), start.y.max(end.y), start.z.max(end.z));

        BlockPos::new(max.x - min.x, max.y - min.y, max.z - min.z)
    }
}

fn init(r: &mut Registry) {
    r.entity_category(&MIRROR_CATEGORY, 0, 128.0);
    r.entity_component(&MIRROR_OWNER, 0, component_flags::SAVE);
    r.entity_component(&MIRROR_DIR, 0, 0);

    r.entity(&MIRROR)
        .no_egg()
        .attach(&MIRROR_OWNER)
        .attach(&MIRROR_DIR)
        .category(&MIRROR_CATEGORY)
        .size(0.0, 0.0)
        .invulnerable()
        .tag("builders_mirror")
        .on_tick(mirror_entity_tick)
        .tag(abi::comp::entity::NO_GRAVITY)
        .tag(abi::comp::entity::UNPUSHABLE);

    r.entity_component(
        &SELECTION,
        Selection { start_x: 0, start_y: 0, start_z: 0, end_x: 0, end_y: 0, end_z: 0, dimension: u32::MAX },
        component_flags::KEEP_ON_RESPAWN,
    );
    r.edit::<kind::Entity>(&PLAYER).attach(&SELECTION);

    r.item(&STACK_WAND)
        .handheld()
        .tab(&TOOLS)
        .on_use(wand_usage::stack_wand_use)
        .use_priority(i32::MAX);

    r.item(&MIRROR_WAND)
        .handheld()
        .tab(&TOOLS)
        .on_use(wand_usage::mirror_wand_use)
        .use_priority(i32::MAX);

    r.item(&SELECT_WAND)
        .handheld()
        .tab(&TOOLS)
        .on_use(wand_usage::select_wand_use)
        .on_attack(wand_usage::select_wand_attack)
        .use_priority(i32::MAX);
    r.world_tick(tick_players);

    r.on_event(&actions::BREAK_BLOCK, |b: &EventBatch<BlockChange>| wand_usage::mirror_want_activated(b, true));
    r.on_event(&actions::PLACE_BLOCK, |b: &EventBatch<BlockChange>| wand_usage::mirror_want_activated(b, false));

    r.command("/area", "", |cmd: &mut ServerCommand| {
        let w = cmd.world();
        let Some(selection) = w.component_mut(cmd.player(), &SELECTION) else {
            return;
        };

        let (lo, hi) = selection.block_bounds();
        let (sx, sy, sz) = (hi.x as i64 - lo.x as i64 + 1, hi.y as i64 - lo.y as i64 + 1, hi.z as i64 - lo.z as i64 + 1);

        selection.dimension = w.dimension();
        if selection.dimension != w.dimension() {
            cmd.reply("command.world_builder.set.no_selection", &[]);
            return;
        }
        let Some(volume) = sx.checked_mul(sy).and_then(|n| n.checked_mul(sz)) else {
            cmd.reply("command.world_builder.set.too_large", &[]);
            return;
        };

        cmd.reply(
            "command.world_builder.area.explain",
            &[
                Arg::Int(lo.x as i64),
                Arg::Int(lo.y as i64),
                Arg::Int(lo.z as i64),
                Arg::Int(hi.x as i64),
                Arg::Int(hi.y as i64),
                Arg::Int(hi.z as i64),
                Arg::Int(volume as i64),
                Arg::Int(sx as i64),
                Arg::Int(sy as i64),
                Arg::Int(sz as i64),
            ],
        );
    });

    r.command("/shrink", "[x:int] [y:int] [z:int]", |cmd: &mut ServerCommand| {
        let x = cmd.int("x").unwrap_or(1);
        let y = cmd.int("y").unwrap_or(x);
        let z = cmd.int("z").unwrap_or(x);
        if (x < 1 || y < 1 || z < 1) || (cmd.int("z").is_none() && !cmd.int("y").is_none()) {
            cmd.reply("command.world_builder.shrink.invalid_input", &[]);
            return;
        };

        let w = cmd.world();
        let Some(selection) = w.component_mut(cmd.player(), &SELECTION) else {
            return;
        };
        if selection.dimension != w.dimension() {
            cmd.reply("command.world_builder.set.no_selection", &[]);
            return;
        }

        shrink_axis(&mut selection.start_x, &mut selection.end_x, x as i32);
        shrink_axis(&mut selection.start_y, &mut selection.end_y, y as i32);
        shrink_axis(&mut selection.start_z, &mut selection.end_z, z as i32);
    });
    r.command("/grow", "[x:int] [y:int] [z:int]", |cmd: &mut ServerCommand| {
        let x = cmd.int("x").unwrap_or(1);
        let y = cmd.int("y").unwrap_or(x);
        let z = cmd.int("z").unwrap_or(x);
        if (x < 1 || y < 1 || z < 1) || (cmd.int("z").is_none() && !cmd.int("y").is_none()) {
            cmd.reply("command.world_builder.shrink.invalid_input", &[]);
            return;
        };

        let w = cmd.world();
        let Some(selection) = w.component_mut(cmd.player(), &SELECTION) else {
            return;
        };
        if selection.dimension != w.dimension() {
            cmd.reply("command.world_builder.set.no_selection", &[]);
            return;
        }

        grow_axis(&mut selection.start_x, &mut selection.end_x, x as i32);
        grow_axis(&mut selection.start_y, &mut selection.end_y, y as i32);
        grow_axis(&mut selection.start_z, &mut selection.end_z, z as i32);
    });

    r.command("/select", "<start:pos> <end:pos>", select_command);
    r.command("/sel", "<start:pos> <end:pos>", select_command);
    r.command("/unsel", "", unselect_command);
    r.command("/unselect", "", unselect_command);

    r.command("/set", "[block:block]", |cmd: &mut ServerCommand| {
        let (w, player) = (cmd.world(), cmd.player());

        let Some(selection) = w.component(player, &SELECTION) else {
            return;
        };
        if selection.dimension != w.dimension() {
            cmd.reply("command.world_builder.set.no_selection", &[]);
            return;
        }
        let Some(state) = cmd.id("block") else {
            let (inv, held_slot) = (w.inventory(player), w.selected_slot(player));
            let held = inv.get(held_slot);
            if held.item == 0 {
                cmd.reply("command.world_builder.set.no_block_chosen", &[]);
                return;
            }

            let place_block = item_info(held.item).unwrap().block;

            if !place_block.is_none() {
                fill_selection(selection, cmd, place_block.unwrap());
                return;
            }

            cmd.reply("command.world_builder.set.no_block_chosen", &[]);
            return;
        };
        fill_selection(selection, cmd, state);
    });

    r.command("/air", "", |cmd: &mut ServerCommand| {
        let w = cmd.world();
        let Some(selection) = w.component(cmd.player(), &SELECTION) else {
            return;
        };
        if selection.dimension != w.dimension() {
            cmd.reply("command.world_builder.set.no_selection", &[]);
            return;
        }
        fill_selection(selection, cmd, 0);
    });

    // r.command("/describe_block", "<start:pos>", |cmd: &mut ServerCommand| {
    //     let w = cmd.world();
    //     let start = cmd.pos("start").unwrap();
    //     info!("{}", describe_block(&w, block_pos_of(start)));
    // });

    r.command("/move", "<blocks:int>", |cmd: &mut ServerCommand| move_command(cmd, true));
    r.command("/clone", "<blocks:int>", |cmd: &mut ServerCommand| move_command(cmd, false));
    r.command("/stack", "[amount:int] [seperation:int]", stack_command);

    r.command("/undo", "", |cmd: &mut ServerCommand| {
        let w = cmd.world();
        let player = w.player_key(cmd.player()).unwrap();

        let entry = {
            let history = UNDO_HISTORY.lock().unwrap_or_else(|e| e.into_inner());
            let Some(entry) = history.get(&player).and_then(|entries| entries.last()) else {
                cmd.reply("command.world_builder.undo.empty", &[]);
                return;
            };

            if entry.dimension != w.dimension() {
                cmd.reply("command.world_builder.undo.wrong_dimension", &[]);
                return;
            }

            entry.clone()
        };

        if entry
            .blocks
            .iter()
            .any(|(p, _)| w.block_loaded(*p).is_none())
        {
            cmd.reply("command.world_builder.undo.unloaded", &[]);
            return;
        }

        // Keep the current states so a failed undo can be rolled back.
        let current: Vec<_> = entry
            .blocks
            .iter()
            .map(|(p, _)| (*p, w.block(*p)))
            .collect();

        let mut applied = 0;
        for &(p, old_state) in &entry.blocks {
            if !w.set_block(p, old_state) {
                for &(done, state) in current[..applied].iter().rev() {
                    let _ = w.set_block(done, state);
                }
                cmd.reply("command.world_builder.undo.failed", &[]);
                return;
            }
            applied += 1;
        }

        if !entry.selection.is_none() {
            w.set_component(cmd.player(), &SELECTION, entry.selection.unwrap());
        }

        let mut history = UNDO_HISTORY.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(entries) = history.get_mut(&player) {
            entries.pop();
            if entries.is_empty() {
                history.remove(&player);
            }
        }

        cmd.reply("command.world_builder.undo.done", &[Arg::Int(entry.blocks.len() as i64)]);
    });
}

// pub fn describe_block(w: &World, pos: BlockPos) -> String {
//     if w.block_loaded(pos).is_none() {
//         return "".to_string();
//     }
//
//     let parts = w.parts(pos);
//     if parts.is_empty() {
//         return format!("{pos:?}:0");
//     }
//
//     let mut lines = Vec::new();
//
//     for state in parts {
//         let mut line = format!("{}:{}", pos.x, state);
//         lines.push(line);
//     }
//
//     lines.join("|")
// }

fn grow_axis(start: &mut i32, end: &mut i32, amount: i32) {
    if *start < *end {
        *start -= amount;
        *end += amount;
    } else {
        *start += amount;
        *end -= amount;
    }
}

fn shrink_axis(start: &mut i32, end: &mut i32, amount: i32) {
    let gap = (*start as i64 - *end as i64).abs();
    let shrink = i64::from(amount.max(0));

    // Inclusive thickness is gap + 1. Keep at least one block.
    if gap <= 2 * shrink {
        let midpoint = (*start as i64 + *end as i64) / 2;
        *start = midpoint as i32;
        *end = midpoint as i32;
    } else if *start < *end {
        *start += amount;
        *end -= amount;
    } else {
        *start -= amount;
        *end += amount;
    }
}

fn stack_command(cmd: &mut ServerCommand) {
    let w = cmd.world();
    let Some(selection) = w.component_mut(cmd.player(), &SELECTION) else {
        return;
    };
    if selection.dimension != w.dimension() {
        cmd.reply("command.world_builder.set.no_selection", &[]);
        return;
    }

    let stack_amount = cmd.int("amount").unwrap_or(1) as i32;
    let gap = cmd.int("seperation").unwrap_or(0) as i32;

    let player = w.entity(cmd.player()).unwrap();
    let look = look_dir(player.yaw, player.pitch);
    let dir = Dir::nearest([look.x as f32, look.y as f32, look.z as f32], Facings::ALL).offset();

    let (lo, hi) = selection.block_bounds();
    let volume = checked_volume(lo, hi);
    if volume.map_or(true, |v| v > MAX_SET_BLOCKS) {
        cmd.reply("command.world_builder.set.too_large", &[Arg::Int(volume.unwrap_or(i64::MAX))]);
        return;
    }

    let step = step_offset(dir, selection.size(), gap);

    // Read everything first so a missing chunk aborts without partial changes.
    let mut undo = UndoEntry::new(&w);
    let mut changes = Vec::new();
    for stack in 1..=stack_amount {
        let offset = scale(step, stack);
        for p in positions(lo, hi) {
            let to = pos_translate(p, offset);
            let (Some(paste), Some(old)) = (w.block_loaded(p), w.block_loaded(to)) else {
                cmd.reply("command.world_builder.set.unloaded", &[]);
                return;
            };
            undo.blocks.push((to, old));
            changes.push((to, paste));
        }
    }

    for (p, block) in changes {
        w.set_block(p, block);
    }

    let player_uuid = w.player_key(cmd.player()).unwrap();
    undo.selection(selection.copy()).add_to_player(player_uuid);

    let shift = scale(step, stack_amount);
    selection.start_x += shift.x;
    selection.end_x += shift.x;
    selection.start_y += shift.y;
    selection.end_y += shift.y;
    selection.start_z += shift.z;
    selection.end_z += shift.z;
}

fn move_command(cmd: &mut ServerCommand, remove_old: bool) {
    let w = cmd.world();
    let Some(selection) = w.component_mut(cmd.player(), &SELECTION) else {
        return;
    };
    if selection.dimension != w.dimension() {
        cmd.reply("command.world_builder.set.no_selection", &[]);
        return;
    }

    let distance = cmd.int("blocks").unwrap_or(1) as i32;

    let player = w.entity(cmd.player()).unwrap();
    let look = look_dir(player.yaw, player.pitch);
    let dir = Dir::nearest([look.x as f32, look.y as f32, look.z as f32], Facings::ALL).offset();
    let move_offset = BlockPos::new(dir.x * distance, dir.y * distance, dir.z * distance);

    let (lo, hi) = selection.block_bounds();
    let volume = checked_volume(lo, hi);
    if volume.map_or(true, |v| v > MAX_SET_BLOCKS) {
        cmd.reply("command.world_builder.set.too_large", &[Arg::Int(volume.unwrap_or(i64::MAX))]);
        return;
    }

    // Read every block before writing anything, so a missing chunk aborts cleanly.
    let mut sources = Vec::new();
    let mut dest_undo = Vec::new();
    let mut dest_changes = Vec::new();
    for p in positions(lo, hi) {
        let to = pos_translate(p, move_offset);
        let (Some(paste), Some(old)) = (w.block_loaded(p), w.block_loaded(to)) else {
            cmd.reply("command.world_builder.set.unloaded", &[]);
            return;
        };
        sources.push((p, paste));
        dest_undo.push((to, old));
        dest_changes.push((to, paste));
    }

    let mut undo = UndoEntry::new(&w);
    if remove_old {
        for &(p, _) in &sources {
            w.set_block(p, 0);
        }
        undo.blocks.extend(sources.iter().copied());
    }
    undo.blocks.extend(dest_undo);
    for (p, block) in dest_changes {
        w.set_block(p, block);
    }

    let player_uuid = w.player_key(cmd.player()).unwrap();
    undo.selection(selection.copy()).add_to_player(player_uuid);

    selection.start_x += move_offset.x;
    selection.end_x += move_offset.x;
    selection.start_y += move_offset.y;
    selection.end_y += move_offset.y;
    selection.start_z += move_offset.z;
    selection.end_z += move_offset.z;
}

fn mirror_entity_tick(t: &EntityTick) {
    let w = t.world();
    if MAX_FORCED_CUBES.get() < 24_000_000 {
        MAX_FORCED_CUBES.set(24_000_000);
    }

    for id in t.ids() {
        let id = *id;
        let Some(owner) = w.component(id, &MIRROR_OWNER) else {
            w.despawn(id);
            return;
        };

        if w.entity(owner).is_none() {
            w.despawn(id);
            return;
        }
        let entity = w.entity(id).unwrap();

        // Make sure everything inside the mirror's location is loaded.
        w.keep_loaded(
            id,
            block_pos_of(entity.pos).offset(-128, -128, -128),
            block_pos_of(entity.pos).offset(128, 128, 128),
            Loading::All,
            5,
        );
    }
}

fn unselect_command(cmd: &mut ServerCommand) {
    let w = cmd.world();
    let Some(selection) = w.component_mut(cmd.player(), &SELECTION) else {
        return;
    };
    if selection.dimension == w.dimension() {
        cmd.reply("system.world_builder.selection_wand_cleared", &[]);
    }
    selection.dimension = u32::MAX;
}

fn select_command(cmd: &mut ServerCommand) {
    let start = cmd.pos("start").unwrap();
    let end = cmd.pos("end").unwrap();

    let w = cmd.world();
    let Some(selection) = w.component_mut(cmd.player(), &SELECTION) else {
        return;
    };

    selection.dimension = w.dimension();
    selection.set_start(block_pos_of(start));
    selection.set_end(block_pos_of(end));
}

fn fill_selection(selection: Selection, cmd: &mut ServerCommand, block: u32) {
    let w = cmd.world();
    fill_area(selection, &w, cmd.player(), Some(cmd), block);
}

fn fill_area(selection: Selection, w: &World, player: u64, mut cmd: Option<&mut ServerCommand>, block: u32) {
    fn reply(cmd: &mut Option<&mut ServerCommand>, key: &str, args: &[Arg]) {
        if let Some(c) = cmd.as_deref_mut() {
            c.reply(key, args);
        }
    }

    let (lo, hi) = selection.block_bounds();

    let Some(volume) = checked_volume(lo, hi).filter(|&v| v <= MAX_SET_BLOCKS) else {
        let reported = checked_volume(lo, hi).unwrap_or(i64::MAX);
        reply(&mut cmd, "command.world_builder.set.too_large", &[Arg::Int(reported)]);
        return;
    };

    // Snapshot first. Abort if any block is unloaded, so the undo data is complete.
    let mut changes = Vec::with_capacity(volume as usize);
    for p in positions(lo, hi) {
        let Some(old_state) = w.block_loaded(p) else {
            reply(&mut cmd, "command.world_builder.set.unloaded", &[]);
            return;
        };
        if old_state != block {
            changes.push((p, old_state));
        }
    }

    for &(p, _) in &changes {
        w.set_block(p, block);
    }

    let changed = changes.len() as i64;
    let player_uuid = w.player_key(player).unwrap();
    UndoEntry::new(w)
        .history(changes)
        .add_to_player(player_uuid);

    reply(&mut cmd, "command.base.fill", &[Arg::Int(changed)]);
}

fn tick_players(w: &World) {
    if w.game_time() % 2 > 0 {
        return;
    }

    for id in w.players() {
        let Some(selection) = w.component_mut(id, &SELECTION) else { continue };
        if w.dimension() == selection.dimension {
            let (start, end) = selection.bounds();
            w.draw_box(None, start, end, 0xaebdef).to(id).ticks(2);
        }
    }
}

// Add a direction's offset without overflowing the block coordinates.
fn offset(pos: BlockPos, dir: Dir) -> Option<BlockPos> {
    let d = dir.offset();
    Some(BlockPos { x: pos.x.checked_add(d.x)?, y: pos.y.checked_add(d.y)?, z: pos.z.checked_add(d.z)? })
}
