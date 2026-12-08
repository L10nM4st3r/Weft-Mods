use weft_sdk::*;

pub static NON_FULL_BLOCK: Tag = Tag::named("non_full_block");
pub static FENCES: Tag = Tag::named("fence");
pub static WALLS: Tag = Tag::named("wall");
pub static GLASS_PANES: Tag = Tag::named("glass_pane");

/// Returns whether or not fences can connect to this block.
pub fn can_fences_connect(block: u32) -> bool {
    can_tagged_block_connect(block, &FENCES)
}

/// Returns whether or not walls can connect to this block.
pub fn can_walls_connect(block: u32) -> bool {
    can_tagged_block_connect(block, &WALLS)
}

/// Returns whether or not glass_panes can connect to this block.
pub fn can_glass_panes_connect(block: u32) -> bool {
    can_tagged_block_connect(block, &GLASS_PANES)
}

/// Returns whether or not connectable blocks with a specified tag can connect to this block.
pub fn can_tagged_block_connect(block: u32, tag: &Tag) -> bool {
    tag.on_block(block) || is_block_solid(block)
}

/// Returns whether or not this block is solid.
pub fn is_block_solid(block: u32) -> bool {
    block_info(block).is_some_and(|i| i.solid()) && !NON_FULL_BLOCK.on_block(block)
}

/// Returns the four positions horizontally adjacent to `pos`.
pub fn get_horizontal_pos_offsets(pos: BlockPos) -> [BlockPos; 4] {
    [pos.offset(0, 0, -1), pos.offset(0, 0, 1), pos.offset(-1, 0, 0), pos.offset(1, 0, 0)]
}

/// Returns the four positions horizontally adjacent to `pos`, paired with their directions.
pub fn get_horizontal_dir_offsets(pos: BlockPos) -> [(BlockPos, String); 4] {
    [
        (pos.offset(0, 0, -1), "north".to_string()),
        (pos.offset(0, 0, 1), "south".to_string()),
        (pos.offset(-1, 0, 0), "west".to_string()),
        (pos.offset(1, 0, 0), "east".to_string()),
    ]
}

/// Returns the six positions directly adjacent to `pos` along the cardinal axes.
pub fn get_all_pos_offsets(pos: BlockPos) -> [BlockPos; 6] {
    [pos.above(), pos.below(), pos.offset(0, 0, -1), pos.offset(0, 0, 1), pos.offset(-1, 0, 0), pos.offset(1, 0, 0)]
}

/// Returns the six positions directly adjacent to `pos` along the cardinal axes, paired with their directions.
pub fn get_all_dir_offsets(pos: BlockPos) -> [(BlockPos, String); 6] {
    [
        (pos.above(), "up".to_string()),
        (pos.below(), "down".to_string()),
        (pos.offset(0, 0, -1), "north".to_string()),
        (pos.offset(0, 0, 1), "south".to_string()),
        (pos.offset(-1, 0, 0), "west".to_string()),
        (pos.offset(1, 0, 0), "east".to_string()),
    ]
}

/// Updates the horizontal connection properties of the block affected by `change`. Put this inside a `BlockBuilder.on_neighbor` call.
///
/// Will connect to all horizontally connected blocks. Sets the states for each direction to `yes` or `no`.
pub fn on_neighbor_horizontal_connection(change: &mut BlockEvent, tag: &Tag) {
    let (w, pos) = (change.world(), change.pos());

    for (block_pos, prop) in get_horizontal_dir_offsets(pos) {
        let can_connect = w
            .parts(block_pos)
            .iter()
            .any(|b| can_tagged_block_connect(*b, tag));

        change
            .world()
            .prop_set(change.pos(), &prop, if can_connect { "yes" } else { "no" });
    }
}

pub fn on_neighbor_wall_connections(change: &mut BlockEvent, tag: &Tag) {
    let (w, pos) = (change.world(), change.pos());

    for (block_pos, prop) in get_horizontal_dir_offsets(pos) {
        let can_connect = w
            .parts(block_pos)
            .iter()
            .any(|b| can_tagged_block_connect(*b, tag));

        change
            .world()
            .prop_set(change.pos(), &prop, if can_connect { "yes" } else { "no" });
    }

    // How
    // for dir in Facings::HORIZONTAL.dirs() {
    //     let o = dir.offset();
    //     let want = if can_tagged_block_connect(w.block(pos.offset(o.x, o.y, o.z)), tag) { "yes" } else { "no" };
    //     if w.prop(pos, dir.name()) != Some(want) {
    //         w.prop_set(pos, dir.name(), want);
    //     }
    // }

    let tall = if can_tagged_block_connect(w.block(pos.above()), tag) { "yes" } else { "no" };
    if w.prop(pos, "tall") != Some(tall) {
        w.prop_set(pos, "tall", tall);
    }
}

/// Builds a pane block model with arms for its connected horizontal directions.
///
/// The model always includes a central post. For each of the 4 direction properties set to `"yes"`,
/// adds an arm extending toward that direction. `thickness_radius` controls the half-width of the
/// arms around the center of the block.
pub fn states_pane_block_connection<'a>(p: &Props, s: State<'a>, half_width: f32) -> State<'a> {
    let mut s = s.model_box([7.0, 0.0, 7.0], [9.0, 16.0, 9.0]);

    for (prop, start, end) in [
        ("north", [8.0 - half_width, 0.0, 0.0], [8.0 + half_width, 16.0, 8.0 - half_width]),
        ("south", [8.0 - half_width, 0.0, 8.0 + half_width], [8.0 + half_width, 16.0, 16.0]),
        ("east", [8.0 + half_width, 0.0, 8.0 - half_width], [16.0, 16.0, 8.0 + half_width]),
        ("west", [0.0, 0.0, 8.0 - half_width], [8.0 - half_width, 16.0, 8.0 + half_width]),
    ] {
        if p.is(prop, "yes") {
            s = s.model_box(start, end);
        }
    }
    s
}

pub fn states_wall_block_connection<'a>(p: &Props, s: State<'a>, half_width: f32) -> State<'a> {
    let straight = (p.is("north", "yes") && p.is("south", "yes") && !p.is("east", "yes") && !p.is("west", "yes"))
        || (p.is("east", "yes") && p.is("west", "yes") && !p.is("north", "yes") && !p.is("south", "yes"));
    let top = if p.is("tall", "yes") { 16.0 } else { 14.0 };
    let post = ([half_width, 0.0, half_width], [16.0 - half_width, 16.0, 16.0 - half_width]);
    let mut s = if straight { s } else { s.model_box(post.0, post.1) };
    for d in Facings::HORIZONTAL.dirs().filter(|d| p.is(d.name(), "yes")) {
        let o = d.offset().to_array().map(|v| v as f32);
        let lo = [0usize, 2].map(|a| {
            if o[a] < 0.0 {
                0.0
            } else if o[a] > 0.0 {
                8.0
            } else {
                half_width
            }
        });
        let hi = [0usize, 2].map(|a| {
            if o[a] < 0.0 {
                8.0
            } else if o[a] > 0.0 {
                16.0
            } else {
                16.0 - half_width
            }
        });
        s = s.model_box([lo[0], 0.0, lo[1]], [hi[0], top, hi[1]]);
    }
    s
}

/// Updates all the connection properties of the block affected by `change`. Put this inside a `BlockBuilder.on_neighbor` call.
///
/// Will connect to all horizontally connected blocks. Sets the states for each direction to `yes` or `no`.
pub fn on_neighbor_all_connection(change: &mut BlockEvent, tag: &Tag) {
    let (w, pos) = (change.world(), change.pos());

    for (block_pos, prop) in get_all_dir_offsets(pos) {
        let can_connect = w
            .parts(block_pos)
            .iter()
            .any(|b| can_tagged_block_connect(*b, tag));

        change
            .world()
            .prop_set(change.pos(), &prop, if can_connect { "yes" } else { "no" });
    }
}
