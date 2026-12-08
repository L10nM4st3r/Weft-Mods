use weft_sdk::*;

pub fn register(r: &mut Registry) {
    edit_log(r.edit::<kind::Block>(&Block::generated("base:oak_log".into())));
    edit_log(r.edit::<kind::Block>(&Block::generated("base:birch_log".into())));
    edit_log(r.edit::<kind::Block>(&Block::generated("base:spruce_log".into())));

    //r.edit_pattern::<kind::Block>("#logs")
}

fn edit_log(b: BlockBuilder) {
    b.prop("natural", ["true", "false"])
        .on_break(|w: &World, b: &BlockChange| {
            w.set_block(b.pos, b.state);

            if w.prop(b.pos, "natural").unwrap() == "true" {
                // Check adjacent blocks if they are in a small joined area, then assemble them.
                let body = w.body_from_blocks([0, 0, 0], &[b.pos.above(), b.pos.above().above()]);
                w.body_dynamics(body);
            }
            w.set_block(b.pos, 0);
        });
}

// fn get_connected_blocks(w: &World, b: &BlockPos) -> [BlockPos] {
//     let mut all_blocks: [BlockPos] = [];
// }
