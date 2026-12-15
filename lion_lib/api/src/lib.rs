use base_api::tabs::NATURAL;
use weft_sdk::*;

/// Inventory helper functions. Functions in this module work even without the user installing the lion_lib mod.
pub mod inventory;

/// Registry helper functions. Functions in this module work even without the user installing the lion_lib mod.
pub mod registry;

/// Block and block state helper functions. Functions in this module work even without the user installing the lion_lib mod.
pub mod block_state;

/// Helps to process machines. Functions in this module work even without the user installing the lion_lib mod.
pub mod machines;

/// Math functions. Also has useful things for block positions, etc. Functions in this module work even without the user installing the lion_lib mod.
pub mod math;

// /// Helper functions to save or load files. Functions in this module work even without the user installing the lion_lib mod.
// pub mod persistance;

//////////////////////////////////////////////////////////////////////////////////////////////////
//////////////////////////////////////////////////////////////////////////////////////////////////
// ORES
weft_sdk::abi::data! {
    pub struct OreDefinition {
        /// The type of the ore. This is used to ensure no duplicate ore types are defined.
        /// You will be good as long as you always check for `#ores/<ore>` instead of the block id.
        id: String,
        /// The texture overlay used for this ore. Please always use a namespace.
        texture: String,
        /// The tool level required to mine ores. It will use whichever is higher from the ore or stone.
        tool_level: u32,
        /// The hardness of the ore.
        hardness: f32,

        drops: String,
        drops_count: u8,

        max_spawn_height: i32,
        min_spawn_height: i32,
    }
}

/// Used to define new ores.
impl OreDefinition {
    /// Creates a new ore definition. `texture` should always use a namespace, and `id` should never use a namespace.
    pub fn new(id: &str, texture: &str) -> OreDefinition {
        OreDefinition {
            id: id.to_string(),
            texture: texture.to_string(),
            tool_level: 0,
            hardness: 0.0,
            drops: "".to_string(),
            drops_count: 1,
            max_spawn_height: 0,
            min_spawn_height: i32::MIN,
        }
    }

    /// Sets the tool level required to mine ores using this stone. It will use whichever is higher from the ore or stone.
    pub fn set_tool_level(mut self, value: u32) -> OreDefinition {
        self.tool_level = value;
        self
    }

    /// Set what this ore drops.
    pub fn drops(mut self, item: &str, count: u8) -> OreDefinition {
        self.drops = item.to_string();
        self.drops_count = count;
        self
    }

    /// Set the height that this ore spawns at.
    pub fn spawns(mut self, min: i32, max: i32) -> OreDefinition {
        self.max_spawn_height = max;
        self.min_spawn_height = min;
        self
    }

    /// Register this ore into the game, and creates all its stone types automatically.
    pub fn register(self, r: &mut Registry) {
        register_ore_type(r, self);
    }
}

pub fn register_ore_type(r: &mut Registry, ore: OreDefinition) {
    register_tagged_ore_type(r, ore, "#stone_ore_replaceables");
}

pub fn register_tagged_ore_type(r: &mut Registry, ore: OreDefinition, replace_tag: &str) {
    r.shapes_of(&format!("{}_ore", ore.id), replace_tag, &format!("_{}_ore", ore.id))
        .tag(&format!("ores/{}", ore.id))
        .tag(&format!("ores/{}/{{source.name}}", ore.id))
        .layer(&ore.texture)
        .drops(&ore.drops, ore.drops_count as u32)
        .tab(&NATURAL)
        .mined_by("pickaxe", ore.tool_level);
}

pub fn register_vanilla_ores_for_stone(r: &mut Registry, stone_kind: &str, texture: &str, hardness: f32, density: f32) {
    register_vanilla_ores_for_stone_configurable(r, stone_kind, texture, hardness, density, "base:block.stone");
}

pub fn register_vanilla_ores_for_stone_configurable(
    r: &mut Registry,
    stone_kind: &str,
    texture: &str,
    hardness: f32,
    density: f32,
    sound: &str,
) {
    for (ore_kind, tier, (drops, drop_count)) in [
        ("coal", tool_tier::WOOD, ("base:coal", 1)),
        ("iron", tool_tier::STONE, ("base:raw_iron", 1)),
        ("gold", tool_tier::IRON, ("base:raw_gold", 1)),
        ("diamond", tool_tier::IRON, ("base:diamond", 1)),
        ("redstone", tool_tier::IRON, ("base:redstone", 4)),
        ("copper", tool_tier::STONE, ("base:raw_copper", 1)),
    ] {
        r.block(&Block::generated(format!("{stone_kind}_{ore_kind}_ore")))
            .sound_group(sound)
            .tab(&NATURAL)
            .mined_by("pickaxe", tier)
            .drops(drops, drop_count)
            .hardness(hardness)
            .density(density)
            .texture(texture)
            .layer(&format!("base:{ore_kind}_ore"))
            .tag(&format!("ores/{ore_kind}"))
            .tag(&format!("ores/{ore_kind}/{stone_kind}"))
            .tag("ores");
    }
}
