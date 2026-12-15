use advanced_technology_api::*;
use weft_sdk::*;

pub static DRILL: Block = Block::named("drill");

static MINEABLE_PICKAXE: Tag = Tag::named("mineable/pickaxe");
static MINEABLE_SHOVEL: Tag = Tag::named("mineable/shovel");

pub fn register(r: &mut Registry) {
    ////////////////////////////////////////////
    // Drill
    r.instance_component(
        &DRILL_COMPONENT,
        DrillComponent { consumed: 16, mining_speed: 0.1, mining_time: 0.0, mining_level: tool_tier::IRON, active: false },
        component_flags::SAVE,
    );
    r.system(&DRILL_COMPONENT, tick_drill);
    r.block(&DRILL)
        .sound_group("metal")
        .grid_placement()
        .tag("machine")
        .tag("conductor")
        .tag("heat_conductive")
        .texture("machine_level_1_conductive")
        .hardness(3.0)
        .mined_by("pickaxe", 0)
        .prop("active", ["false", "true"])
        .states(|p, s: State| s.model_texture("3", if p.is("active", "true") { "drill_head_active" } else { "drill_head" }))
        .facing(Facings::ALL, Toward::Player)
        .hitbox([0.0, 0.0, 4.0], [16.0, 16.0, 16.0])
        .shares_cell_with("#water")
        .attach_with(
            &DRILL_COMPONENT,
            DrillComponent { consumed: 16, mining_speed: 0.25, mining_time: 0.0, mining_level: tool_tier::IRON, active: false },
        )
        .attach_with(&ENERGY, Energy { stored: 0, capacity: 16, max_in: 16, max_out: 0 });

    r.on_event(&actions::SPAWN, |batch| {
        for spawned in batch.iter() {
            if let Some(drill) = DRILL_COMPONENT.on_entity(spawned.kind) {
                batch
                    .world()
                    .inventory(spawned.entity)
                    .set(0, ItemStack::new(Item::generated(format!("drill_tool_{}", drill.mining_level)).id(), 5));
            }
        }
    });
}

fn drill_mine_block(w: World, pos: BlockPos, drill: &mut DrillComponent) {
    let block = w.block(pos);
    if block == 0 {
        return;
    }

    let hardness = HARDNESS.on_block(block).unwrap_or(1.0);
    if hardness < 0.0 {
        return; // unbreakable
    }

    let mut harvestable = true;
    if let Some(need) = HARVEST_LEVEL.on_block(block) {
        if !((MINEABLE_PICKAXE.on_block(block) && drill.mining_level >= need) || MINEABLE_SHOVEL.on_block(block)) {
            harvestable = false;
        }
    }

    let ticks = 20.0 * hardness * if harvestable { 1.5 } else { 5.0 };

    drill.mining_time += drill.mining_speed;

    if drill.mining_time >= ticks {
        drill.mining_time = 0.0;
        w.break_block(pos, ItemStack::new(Item::generated(format!("drill_tool_{}", drill.mining_level)).id(), 5), 0, true);
    }
}

fn tick_drill(b: &mut SystemBatch<DrillComponent>) {
    let w = b.world();
    for (owner, s, _ticks) in b.iter_mut() {
        let pos = w.block_location(owner.entity).unwrap();

        if let Some(mut e) = w.component(pos, &ENERGY) {
            let was_active = s.active;
            if e.stored >= s.consumed {
                e.stored -= s.consumed;
                w.set_component(pos, &ENERGY, e);

                match w.prop(pos, "facing").unwrap() {
                    "north" => drill_mine_block(w, pos.offset(0, 0, -1), s),
                    "south" => drill_mine_block(w, pos.offset(0, 0, 1), s),
                    "east" => drill_mine_block(w, pos.offset(1, 0, 0), s),
                    "west" => drill_mine_block(w, pos.offset(-1, 0, 0), s),
                    "up" => drill_mine_block(w, pos.above(), s),
                    _ => drill_mine_block(w, pos.below(), s),
                };

                s.active = true;
            } else {
                s.active = false;
            }

            if was_active != s.active {
                w.prop_set(pos, "active", if s.active { "true" } else { "false" });
            }
        }
    }
}
