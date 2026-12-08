use base_api::tabs::{BUILDING, COMBAT, TOOLS};
use weft_sdk::*;

use crate::block_state::{NON_FULL_BLOCK, WALLS};

//////////////////////////////////////////////////////////////////////////////////////////////////
// TOOLS
pub struct ToolMaterialBuilder<'a> {
    material_name: &'a str,
    axe_enabled: bool,
    pickaxe_enabled: bool,
    hoe_enabled: bool,
    shovel_enabled: bool,
    sword_enabled: bool,
    knife_enabled: bool,
    club_enabled: bool,
    level: u32,
    damage: f32,
    hoe_speed: f32,
    axe_speed: f32,
    axe_damage: f32,
    hoe_damage: f32,
    mining_speed: f32,
    durability: u32,
}

impl ToolMaterialBuilder<'static> {
    fn create_tool<'a>(self, r: &mut Registry, kind: &str, damage: f32, speed: f32, is_weapon: bool) -> ToolMaterialBuilder<'a> {
        let b = r
            .item(Item::generated(format!("{}_{kind}", self.material_name)))
            .tool(kind, self.level)
            .mining_speed(self.mining_speed)
            .durability(self.durability)
            .attack_damage(damage)
            .attack_speed(speed)
            // Weapons wear by one per hit, tools (made for blocks) by two.
            .set(&WEAR_PER_HIT, if kind == "sword" || kind == "knife" { 1 } else { 2 })
            .tab(if is_weapon { &COMBAT } else { &TOOLS });

        if kind == "knife" {
            b.sweeps()
                .no_creative_break()
                .tag(&format!("knives/{}", self.material_name));
        } else if kind == "sword" {
            b.sweeps()
                .no_creative_break()
                .tag(&format!("swords/{}", self.material_name));
        } else if is_weapon {
            b.no_creative_break()
                .tag(&format!("{kind}s/{}", self.material_name));
        } else {
            b.tag(&format!("{kind}s/{}", self.material_name));
        };
        self
    }

    /// Allows this tool material to create a axe item.
    pub fn add_axe<'a>(mut self, axe_damage: f32, axe_speed: f32) -> ToolMaterialBuilder<'a> {
        self.axe_enabled = true;
        self.axe_damage = axe_damage;
        self.axe_speed = axe_speed;
        self
    }

    /// Allows this tool material to create a pickaxe item.
    pub fn add_pickaxe<'a>(mut self) -> ToolMaterialBuilder<'a> {
        self.pickaxe_enabled = true;
        self
    }

    /// Allows this tool material to create a hoe item. Note: Usually hoes deal 1 damage.
    pub fn add_hoe<'a>(mut self, hoe_damage: f32, hoe_speed: f32) -> ToolMaterialBuilder<'a> {
        self.hoe_enabled = true;
        self.hoe_speed = hoe_speed;
        self.hoe_damage = hoe_damage;
        self
    }

    /// Allows this tool material to create a shovel item.
    pub fn add_shovel<'a>(mut self) -> ToolMaterialBuilder<'a> {
        self.shovel_enabled = true;
        self
    }

    /// Allows this tool material to create all vanilla tools (does not include weapons).
    pub fn add_vanilla_tools<'a>(mut self, hoe_damage: f32, hoe_speed: f32, axe_damage: f32, axe_speed: f32) -> ToolMaterialBuilder<'a> {
        self.shovel_enabled = true;
        self.hoe_enabled = true;
        self.hoe_speed = hoe_speed;
        self.hoe_damage = hoe_damage;
        self.pickaxe_enabled = true;
        self.axe_enabled = true;
        self.axe_damage = axe_damage;
        self.axe_speed = axe_speed;
        self
    }

    /// Allows this tool material to create all vanilla tools and weapons.
    pub fn add_all_vanilla<'a>(self, hoe_damage: f32, hoe_speed: f32, axe_damage: f32, axe_speed: f32) -> ToolMaterialBuilder<'a> {
        let mut s = self.add_vanilla_tools(hoe_damage, hoe_speed, axe_damage, axe_speed);
        s.sword_enabled = true;
        s
    }

    /// Allows this tool material to create all vanilla and modded tools and weapons.
    pub fn add_all<'a>(self, hoe_damage: f32, hoe_speed: f32, axe_damage: f32, axe_speed: f32) -> ToolMaterialBuilder<'a> {
        let mut s = self.add_vanilla_tools(hoe_damage, hoe_speed, axe_damage, axe_speed);
        s.sword_enabled = true;
        s.knife_enabled = true;
        s
    }

    /// Allows this tool material to create a sword item.
    pub fn add_sword<'a>(mut self) -> ToolMaterialBuilder<'a> {
        self.sword_enabled = true;
        self
    }

    /// Allows this tool material to create a knife item.
    pub fn add_knife<'a>(mut self) -> ToolMaterialBuilder<'a> {
        self.knife_enabled = true;
        self
    }

    /// Allows this tool material to create a club item.
    pub fn add_club<'a>(mut self) -> ToolMaterialBuilder<'a> {
        self.club_enabled = true;
        self
    }

    /// Registers every enabled item into the item registry.
    pub fn register(mut self, r: &mut Registry) {
        let (damage, hoe_damage, hoe_speed, axe_damage, axe_speed) =
            (self.damage, self.hoe_damage, self.hoe_speed, self.axe_damage, self.axe_speed);

        if self.axe_enabled {
            self = self.create_tool(r, "axe", axe_damage, axe_speed, false);
        }
        if self.pickaxe_enabled {
            self = self.create_tool(r, "pickaxe", 2.0 + damage, 1.0, false);
        }
        if self.hoe_enabled {
            self = self.create_tool(r, "hoe", hoe_damage, hoe_speed, false);
        }
        if self.shovel_enabled {
            self = self.create_tool(r, "shovel", 2.5 + damage, 1.0, false);
        }
        if self.sword_enabled {
            self = self.create_tool(r, "sword", 4.0 + damage, 1.6, true);
        }
        if self.knife_enabled {
            self = self.create_tool(r, "knife", 1.5 + damage, 2.0, true);
        }
        if self.club_enabled {
            self = self.create_tool(r, "club", axe_damage * 1.5, axe_speed * 0.5, true);
        }
    }
}

/// Creates a tool material helper. Use this when adding new tool material sets.
pub fn create_tool_material<'a>(material: &'a str, level: u32, damage: f32, mining_speed: f32, durability: u32) -> ToolMaterialBuilder<'a> {
    return ToolMaterialBuilder {
        material_name: material,
        axe_enabled: false,
        pickaxe_enabled: false,
        hoe_enabled: false,
        shovel_enabled: false,
        sword_enabled: false,
        knife_enabled: false,
        club_enabled: false,
        level: level,
        damage: damage,
        hoe_damage: 1.0,
        axe_damage: damage,
        axe_speed: 0.0,
        hoe_speed: 0.0,
        mining_speed: mining_speed,
        durability: durability,
    };
}

/// Configures a block as a horizontally connectable pane, such as iron bars, or glass panes.
///
/// Adds the `connected_tag` to the block, allows it to share a cell with water,
/// and defines its connection properties and behaviour automatically.
pub fn connected_pane_block<'a>(b: BlockBuilder<'a>, connected_tag: &Tag, half_width: f32) -> BlockBuilder<'a> {
    let connected_tag = Tag::named(connected_tag.name());
    b.tag(connected_tag.name())
        .shares_cell_with("#water")
        .prop("north", ["no", "yes"])
        .prop("south", ["no", "yes"])
        .prop("east", ["no", "yes"])
        .prop("west", ["no", "yes"])
        .tag("non_full_block")
        .on_neighbor(move |c| crate::block_state::on_neighbor_horizontal_connection(c, &connected_tag))
        .states(move |p, s| crate::block_state::states_pane_block_connection(p, s, half_width))
}

pub fn connected_wall_block<'a>(b: BlockBuilder<'a>, connected_tag: &Tag, half_width: f32) -> BlockBuilder<'a> {
    let connected_tag = Tag::named(connected_tag.name());
    b.tag(connected_tag.name())
        .shares_cell_with("#water")
        .prop("north", ["no", "yes"])
        .prop("south", ["no", "yes"])
        .prop("east", ["no", "yes"])
        .prop("west", ["no", "yes"])
        .prop("tall", ["no", "yes"])
        .on_neighbor(move |c| crate::block_state::on_neighbor_wall_connections(c, &connected_tag))
        .states(move |p, s| crate::block_state::states_wall_block_connection(p, s, half_width))
}

pub fn generate_shapes(r: &mut Registry, block: &'static Block, generate_wall: bool, texture: &str) {
    let name = block.name();
    r.stairs(name)
        .texture(texture)
        .tag(NON_FULL_BLOCK.name())
        .tag(&format!("stairs/{}", block.path()))
        .tab(&BUILDING);
    r.slabs(name)
        .texture(texture)
        .tag(NON_FULL_BLOCK.name())
        .tag(&format!("slab/{}", block.path()))
        .tab(&BUILDING);
    r.vertical_slabs(name)
        .texture(texture)
        .tag(NON_FULL_BLOCK.name())
        .tag(&format!("vertical_slab/{}", block.path()))
        .tab(&BUILDING);
    r.beams(name)
        .texture(texture)
        .tag(NON_FULL_BLOCK.name())
        .tag(&format!("beam/{}", block.path()))
        .tab(&BUILDING);
    r.eighths(name)
        .texture(texture)
        .tag(NON_FULL_BLOCK.name())
        .tag(&format!("eighth/{}", block.path()))
        .tab(&BUILDING);

    if generate_wall {
        register_wall_block(r, name, texture);
    }
}

pub fn register_wall_block<'a>(r: &'a mut Registry, name: &str, texture: &str) -> BlockBuilder<'a> {
    let wall = Block::generated(format!("{name}_wall"));
    r.tag(&format!("wall_of/{}", name), &[name]);

    connected_wall_block(r.block(wall), &WALLS, 4.0)
        .texture(texture)
        .sound_group("base:block.stone")
        .hardness(1.5)
        .mined_by("pickaxe", 0)
        .shares_cell_with("#water")
        .tag(NON_FULL_BLOCK.name())
        .tab(&BUILDING)
}

pub fn stone_blockset(r: &mut Registry, set_name: &str, hardness: f32, density: f32, can_have_ores: bool, natural: bool, crafted: bool) {
    let stone_block = Block::generated(format!("{set_name}"));
    let cobblestone = Block::generated(format!("cobbled_{set_name}"));
    let mossy_cobblestone = Block::generated(format!("mossy_cobbled_{set_name}"));
    let smooth = Block::generated(format!("smooth_{set_name}"));
    let bricks = Block::generated(format!("{set_name}_bricks"));
    let cracked_bricks = Block::generated(format!("cracked_{set_name}_bricks"));
    let mossy_bricks = Block::generated(format!("mossy_{set_name}_bricks"));
    let tiles = Block::generated(format!("{set_name}_tiles"));
    let cracked_tiles = Block::generated(format!("cracked_{set_name}_tiles"));
    let mossy_tiles = Block::generated(format!("mossy_{set_name}_tiles"));
    let pillar = Block::generated(format!("{set_name}_pillar"));

    for (block, drops, kind, tag, shapes, wall, overlay, enabled) in [
        (stone_block, cobblestone, "rock", if can_have_ores { "stone_ore_replaceables" } else { "" }, true, true, "", true),
        (cobblestone, cobblestone, "cobblestone", "materials/stone", true, true, "", true),
        (
            mossy_cobblestone,
            mossy_cobblestone,
            "mossy_cobblestone",
            "materials/mossy_stone",
            true,
            true,
            "mossy_cobblestone_overlay",
            natural,
        ),
        (smooth, smooth, "smooth_rock", "materials/smooth_rock", true, true, "", crafted),
        (bricks, bricks, "bricks", "bricks", true, true, "", crafted),
        (cracked_bricks, cracked_bricks, "cracked_bricks", "cracked_bricks", true, true, "", crafted),
        (mossy_bricks, mossy_bricks, "mossy_bricks", "mossy_bricks", true, true, "mossy_bricks_overlay", crafted),
        (tiles, tiles, "tiles", "tiles", true, true, "", crafted),
        (cracked_tiles, cracked_tiles, "cracked_tiles", "cracked_tiles", true, true, "", crafted),
        (mossy_tiles, mossy_tiles, "mossy_tiles", "mossy_tiles", true, true, "mossy_tiles_overlay", crafted),
        (pillar, pillar, "rock_pillar", "rock_pillar", false, false, "", crafted),
    ] {
        if !enabled {
            continue;
        }

        let texure = &block.name().replace("mossy_", "");
        let b = stone(r, block)
            .tag(kind)
            .texture(texure)
            .hardness(hardness)
            .density(density)
            .tag(&format!("{kind}/{set_name}"))
            .tag(set_name)
            .tag("full_block")
            .drops(drops.name(), 1);

        let b = if !overlay.is_empty() { b.layer(overlay) } else { b };

        drop(if !tag.is_empty() { b.tag(tag) } else { b });

        if shapes {
            generate_shapes(r, &block, wall, texure);
        }
    }
}

pub fn stone<'a>(r: &'a mut Registry, block: &'static Block) -> BlockBuilder<'a> {
    r.block(block)
        .sound_group("base:block.stone")
        .hardness(1.5)
        .mined_by("pickaxe", tool_tier::WOOD)
        .tab(&BUILDING)
}
