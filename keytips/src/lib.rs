use base_api::components::{FLAMMABLE, FUEL};
use keytips_api::KeytipsTooltip;
use weft_sdk::{ENERGY, LIGHT, *};

declare_mod!(deps: [], after: ["base", "slow_start"], side: Client, init: init);

static CONDUCTIVE: Tag = Tag::named("conductor");
static HEAT_CONDUCTIVE: Tag = Tag::named("heat_conductive");
static GRAVITY: Tag = Tag::named("gravity");
static EMITS_LIGHT: Tag = Tag::named("emits_light");

pub static REMOVE_PLACEABLE_KEYWORD: Config<bool> = Config::named("remove_placeable_keyword");
pub static ADD_PLACEABLE_KEYWORD_BLOCKS: Config<bool> = Config::named("add_placeable_keyword_blocks");
pub static ADD_PLACEABLE_KEYWORD_ITEMS: Config<bool> = Config::named("add_placeable_keyword_items");
pub static ENABLE_FLAVOR_TEXT: Config<bool> = Config::named("enable_flavor_text");

pub static DISABLED_KEYWORDS: TextConfig = TextConfig::named("disabled_keywords");
pub static DISABLED_STATS: TextConfig = TextConfig::named("disabled_stats");

fn init(r: &mut Registry) {
    r.config(&REMOVE_PLACEABLE_KEYWORD).bool(false);
    r.config(&ADD_PLACEABLE_KEYWORD_BLOCKS).bool(true);
    r.config(&ADD_PLACEABLE_KEYWORD_ITEMS).bool(true);
    r.config(&ENABLE_FLAVOR_TEXT).bool(true);
    r.text_config(&DISABLED_KEYWORDS, "");
    r.text_config(&DISABLED_STATS, "");

    if r.has_mod("base") {
        // Edit base's items
        for block in ["base:chest"] {
            KeytipsTooltip::edit(block)
                .add_keyword("gui")
                .add_keyword("storage")
                .register(r);
        }

        for block in ["base:furnace"] {
            KeytipsTooltip::edit(block)
                .add_keyword("crafter")
                .register(r);
        }

        for block in ["base:crafting_table"] {
            KeytipsTooltip::edit(block)
                .add_keyword("crafter")
                .register(r);
        }

        for block in ["base:woodcutter"] {
            KeytipsTooltip::edit(block)
                .add_keyword("crafter")
                .register(r);
        }
    }

    // Keytips handler
    r.tooltip(|tip: &mut Tooltip| {
        let stack = tip.stack();
        let lines = tip.len();

        let (text, lines_remove) = get_tooltip_for_stack(stack, tip);
        if lines > 1 {
            tip.replace(1, lines_remove, "keytips.tooltip", &[Arg::Template(&text)]);
        } else {
            tip.add("keytips.tooltip", &[Arg::Template(&text)]);
        };
    });
}

pub fn get_tooltip_for_stack(stack: ItemStack, tip: &Tooltip) -> (String, u32) {
    let item_info: ItemInfo = item_info(stack.item).unwrap();
    let block = item_info.block;

    // Is there an existing keytips tooltip?
    return if block.is_none() {
        let item_name = item_name(stack.item);
        let tooltip = KeytipsTooltip::find(item_name).unwrap_or(KeytipsTooltip::new(item_name));
        generate_tooltip_for_kind("item", stack.item, tooltip, tip)
    } else {
        let block_name = block_name(block.unwrap());
        let tooltip = KeytipsTooltip::find(block_name).unwrap_or(KeytipsTooltip::new(block_name));
        generate_tooltip_for_kind("block", block.unwrap(), tooltip, tip)
    };
}

pub fn generate_tooltip_for_kind(kind: &str, state: u32, tooltip: KeytipsTooltip, tip: &Tooltip) -> (String, u32) {
    //let (namespace, id) = item_name.split_once(':').unwrap();
    let mut tooltip = tooltip;

    if kind == "block" {
        if REMOVE_PLACEABLE_KEYWORD.get() {
            tooltip = tooltip.remove_keyword("placeable");
        }
        if ADD_PLACEABLE_KEYWORD_BLOCKS.get() {
            tooltip = tooltip.add_keyword("placeable");
        }

        let block: BlockInfo = block_info(state).unwrap();

        if !block.item.is_none() {
            if !recipes_related(block.item.unwrap(), recipe_query::INPUT | recipe_query::INCLUDE_HIDDEN).is_empty() {
                tooltip = tooltip.add_keyword("material");
            }
        }

        if !FUEL.on_block(state).is_none() {
            let fuel = FUEL.on_block(state).unwrap();
            let items_smelted = (fuel as f32 / 20.0) as i32 as f32 / 10.0;
            tooltip = tooltip.add_stat(&format!("fuel:{}:{}", fuel / 20, items_smelted));
        }
        tooltip = generate_block_tooltip(state, tooltip);
    } else {
        if !FUEL.on_item(state).is_none() {
            let fuel = FUEL.on_item(state).unwrap();
            let items_smelted = (fuel as f32 / 20.0) as i32 as f32 / 10.0;
            tooltip = tooltip
                .add_stat(&format!("fuel:{}:{}", fuel / 20, items_smelted))
                .add_keyword("fuel");
        }
        if !recipes_related(state, recipe_query::INPUT | recipe_query::INCLUDE_HIDDEN).is_empty() {
            tooltip = tooltip.add_keyword("material");
        }
        if REMOVE_PLACEABLE_KEYWORD.get() {
            tooltip = tooltip.remove_keyword("placeable");
        }

        //         let attack_speed = ATTACK_SPEED.on_item(state);
        //         let attack_damage = ATTACK_DAMAGE.on_item(state);
        //
        //         if !attack_damage.is_none() {
        //             tooltip = tooltip.append_bottom_text(&format!("Attack Damage: {}", attack_damage.unwrap()));
        //         }
        //         if !attack_speed.is_none() {
        //             tooltip = tooltip.append_bottom_text(&format!("Attack Speed: {}", attack_speed.unwrap()));
        //         }

        if !weft_sdk::item_block(state).is_none() {
            let block_name = weft_sdk::block_name(weft_sdk::item_block(state).unwrap());
            let block = Block::lookup(block_name);

            if !block.is_none() {
                if ADD_PLACEABLE_KEYWORD_ITEMS.get() {
                    tooltip = tooltip.add_keyword("placeable");
                }

                tooltip = generate_block_tooltip(block.unwrap(), tooltip);
            }
        }
    }

    if !ENABLE_FLAVOR_TEXT.get() {
        tooltip = tooltip.set_flavor_text("");
    }

    tooltip.generate_tooltip_text(tip)
}

fn generate_block_tooltip(block: u32, tooltip: KeytipsTooltip) -> KeytipsTooltip {
    let mut tooltip = tooltip;
    let block_info: BlockInfo = block_info(block).unwrap();

    if !block_info.menu.is_none() {
        tooltip = tooltip.add_keyword("gui");
    }
    if block_info.inventory_slots > 0 {
        tooltip = tooltip.add_keyword("storage");
    }
    if GRAVITY.on_block(block) {
        tooltip = tooltip.add_keyword("gravity");
    }
    if !FLAMMABLE.on_block(block).is_none() {
        tooltip = tooltip.add_keyword("flammable");
    }
    if !ENERGY.on_block(block).is_none() {
        tooltip = tooltip.add_keyword("energy");
    }
    if CONDUCTIVE.on_block(block) {
        tooltip = tooltip.add_keyword("conductive");
    }
    if HEAT_CONDUCTIVE.on_block(block) {
        tooltip = tooltip.add_keyword("heat_conductive");
    }
    if block_info.adhesive_faces.count() > 0 {
        tooltip = tooltip.add_keyword("sticky");
    }
    if EMITS_LIGHT.on_block(block) || !LIGHT.on_block(block).is_none() {
        tooltip = tooltip.add_keyword("light");
    }
    tooltip
}
