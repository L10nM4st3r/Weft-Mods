use base_api::tabs::TOOLS;
use weft_sdk::*;

pub static WRENCHABLE_BLOCK_CONVERT: Component<BlockRef> = Component::named("advanced_technology:wrenchable_block_convert");
/// If unset or 0, it will not copy facing direction. If 1, will copy facing. If 2 will copy horizontal facing, or face north it facing vertically.
pub static WRENCHABLE_BLOCK_COPY_FACING: Component<u8> = Component::named("advanced_technology:wrenchable_block_copy_facing");

pub fn register(r: &mut Registry) {
    r.instance_component(&WRENCHABLE_BLOCK_CONVERT, BlockRef(0), 0);
    r.instance_component(&WRENCHABLE_BLOCK_COPY_FACING, 0, 0);

    r.item(Item::generated("iron_wire_cutters".into()))
        .durability(128)
        .tool("wire_cutter", tool_tier::IRON)
        .tab(&TOOLS);

    r.item(Item::generated("iron_hammer".into()))
        .durability(128)
        .tool("hammer", tool_tier::IRON)
        .tab(&TOOLS);

    r.item(Item::generated("iron_wrench".into()))
        .tool("wrench", tool_tier::IRON)
        .tab(&TOOLS)
        .on_use(|u: &mut ItemUse| {
            let w = u.world();
            let entity = w.entity(u.entity()).unwrap();

            if entity.kind != PLAYER.id() {
                return false;
            }

            let Some((pos, _)) = u.target_block() else {
                return false;
            };

            wrench_target_block(&w, pos)
        });
}

// TODO: Make wrench behaviour done block-side.
// Then make crouch clicking block with wrench change from "input/output" mode (make a component so it persists the normal transporter), and regular clicking cycle between up/down.
fn wrench_target_block(w: &World, pos: BlockPos) -> bool {
    let block = w.block(pos);
    if !WRENCHABLE_BLOCK_CONVERT.on_block(block).is_none() {
        let convert_to_state: BlockRef = WRENCHABLE_BLOCK_CONVERT.on_block(block).unwrap();
        let facing = w.prop(pos, "facing");
        let extension = w.prop(pos, "extension").unwrap_or("");

        w.set_block(pos, convert_to_state.0);
        if !facing.is_none() {
            if let Some(facing_setting) = WRENCHABLE_BLOCK_COPY_FACING.on_block(block) {
                let facing = facing.unwrap();

                if facing_setting == 1 {
                    w.prop_set(pos, "facing", facing);
                } else if facing_setting == 2 {
                    if facing == "up" || facing == "down" {
                        w.prop_set(pos, "facing", "north");
                    } else {
                        w.prop_set(pos, "facing", facing);
                    }
                }
            }
        }

        if !extension.is_empty() {
            w.prop_set(pos, "extension", extension);
        }
        return true;
    }
    false
}
