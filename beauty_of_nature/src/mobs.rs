use base_api::{recipes::SMELTING, tree_kind::AIR_LIKE};
use weft_sdk::*;

static CROW: EntityKind = EntityKind::named("crow");
static BIRDS: EntityCategory = EntityCategory::named("birds");

static BIRD_TAG: Tag = Tag::named("bird");

value! {
    pub struct BirdBrain {
        pub state: u8,
        /// How many ticks of energy does it have, before getting tired and coming back down to land.
        /// If it's too tired, it can prevent it from escaping mobs/the player.
        pub energy: u16,
        pub energy_cap: u16,
        pub scared: bool,
        pub altitude: u8,
        pub anim_type: u8
    }
}
pub static BIRD_BRAIN_COMPONENT: Component<BirdBrain> = Component::named("bird_brain");

pub fn register(r: &mut Registry) {
    r.entity_component(
        &BIRD_BRAIN_COMPONENT,
        BirdBrain { state: 0, energy: 4000, energy_cap: 6000, scared: false, altitude: 20, anim_type: 0 },
        component_flags::SAVE,
    );
    r.entity_category(&BIRDS, 24, 256.0);
    r.entity(&CROW)
        .tag("bird")
        .tag("entity.no_fall_damage")
        .attach(&BIRD_BRAIN_COMPONENT)
        .category(&BIRDS)
        .size(0.4, 0.4)
        .max_health(4.0)
        .walk_speed(3.5)
        .animations("bird")
        .tag(abi::comp::entity::NO_GRAVITY)
        .brain(ai::Brain::new().timid(5.0))
        // .brain(ai::Brain::new().rule(ai::Rule::action(
        //     "name",
        //     3,
        //     |_c: &mut ai::Context| -> Option<ai::Offer> {
        //         _c.current();
        //         Some(ai::Offer::new(0, 3.0))
        //     },
        //     |_c: &mut ai::Context, _p: ai::Phase, _o: ai::Offer| {},
        // )))
        .on_tick(bird);

    r.loot(&CROW)
        .pool(Pool::new().items("base:feather", 0, 2))
        .pool(Pool::new().entry(Entry::item("base:chicken").count(1, 1).smelted(&SMELTING)));

    r.natural_spawn(&CROW)
        .biome("#animals")
        .ground("#animal_spawn")
        .light(7, 15)
        .pack_size(2, 5)
        .chance(0.025);
    // r.entity(&SENTRY)
    //     .size(0.6, 1.95)
    //     .max_health(20.0)
    //     .walk_speed(2.6)
    //     .hostile()
    //     .texture("base:zombie")
    //     .model(humanoid(true))
    //     .attack_damage(1.0)
    //     .reach(1.3)
    //     .brain(
    //         ai::Brain::new()
    //             .aggressive(5.0)
    //             .rule(ai::melee())
    //             .rule(ai::chase(20.0, 1.0)),
    //     );
}

fn bird(t: &EntityTick) {
    let w = t.world();
    let time = w.game_time();

    //BIRD_TAG.on_entity(kind);

    // let Some(st) = w.entity(id) else { continue };
    // let mut st: EntityState = st;
    // let brain = w.component_mut(id, &BIRD_BRAIN_COMPONENT).unwrap();
    // let pos = st.pos.block();

    fn is_entity_nearby(w: World, pos: BlockPos, radius: i32) -> bool {
        let shape = &Shape::cuboid(pos.offset(-radius, -radius, -radius).center(), pos.offset(radius, radius, radius).center());
        let shape2 = &Shape::cuboid(
            pos.offset(-radius * 2, -radius * 2, -radius * 2).center(),
            pos.offset(radius * 2, radius * 2, radius * 2).center(),
        );

        for e in w.entities_in(shape, EntityFilter::any().targets()) {
            if !BIRD_TAG.on_entity(w.entity(e).unwrap().kind) {
                return true;
            }
        }
        for e in w.entities_in(shape2, EntityFilter::any().targets()) {
            let entity = w.entity(e).unwrap();

            // Will run from players if they are sprinting. Have a reaction speed of a second.
            if entity.sprinting > 20 && !BIRD_TAG.on_entity(entity.kind) {
                return true;
            }
        }
        false
    }

    fn set_anim(w: World, id: u64, brain: &mut BirdBrain, anim: &str, anim_id: u8) {
        if brain.anim_type != anim_id {
            brain.anim_type = anim_id;
            w.action_play(id, anim, true);
        }
    }

    for &id in t.ids() {
        let Some(st) = w.entity(id) else { continue };
        let mut st: EntityState = st;
        let brain = w.component_mut(id, &BIRD_BRAIN_COMPONENT).unwrap();
        let pos = st.block_pos();

        let phase = (id % 140) as u64;
        if (time + phase) % 140 == 0 {
            let a = w.random_below(360) as f32 * std::f32::consts::PI / 180.0;
            st.yaw = a;
        }

        // Fly around in the air, sit on the ground after a while.
        // If a non-bird entity comes close, fly up at high speed, and repeat.

        if time % 20 == 0 {
            brain.scared = is_entity_nearby(w, pos, 13);
        }

        match brain.state {
            // In the flying state. Is flying high in the air. Flying takes energy. Will fly faster to avoid entities.
            0 => {
                if time % 20 == 0 {
                    brain.altitude = 0;

                    for i in 0..29 {
                        let block = w.block(pos.offset(0, -i, 0));
                        if block > 0 && !AIR_LIKE.on_block(block) {
                            break;
                        }
                        brain.altitude = i as u8;
                    }

                    // Randomly decide to land
                    if w.random_below(400) == 0 {
                        brain.state = 2;
                    };
                }

                if brain.altitude < 20 {
                    st.vel.y = (((time as f64 + phase as f64) * 0.1).sin()) + 0.5 * 1.5;
                    set_anim(w, id, brain, "fly", 1);
                } else if brain.altitude >= 28 {
                    st.vel.y = ((time as f64 + phase as f64) * 0.1).sin() - 2.8;
                    set_anim(w, id, brain, "fly", 1);
                } else {
                    st.vel.y = (((time as f64 + phase as f64) * 0.1).sin()) - 1.2;
                    set_anim(w, id, brain, "glide", 2);
                }

                if brain.scared {
                    st.vel.y += 3.0;
                }

                w.entity_modify(id).yaw(st.yaw).velocity(st.vel);
                w.walk(id, weft_sdk::Walk::toward(yaw_dir(st.yaw), if brain.scared { 15.0 } else { 1.0 }));

                if st.vel.y > 0.0 && brain.energy > 500 {
                    brain.energy -= if brain.scared { 10 } else { 2 };
                } else if st.vel.y < 0.0 && brain.energy > 1 {
                    brain.energy -= 1;
                }

                if brain.energy < 4 {
                    // Force a tired landing
                    brain.state = 1;
                } else if brain.energy < 1500 && !brain.scared {
                    // Land if safe
                    brain.state = 2;
                }
            }
            // Bird is forced into a tired landing. Slowly descend.
            1 => {
                // Has the bird landed? If so change state to landed.
                let block = w.block(pos.below());
                if block > 0 && !AIR_LIKE.on_block(block) {
                    brain.state = 3;
                }
                set_anim(w, id, brain, "glide", 2);

                st.vel.y = (((time as f64 + phase as f64) * 0.1).sin()) - 0.8;
                w.entity_modify(id).yaw(st.yaw).velocity(st.vel);
                w.walk(id, weft_sdk::Walk::toward(yaw_dir(st.yaw), 1.0));
            }
            // Bird will attempt to land and rest, but can fly again if it's unsafe. Slowly descend.
            2 => {
                // Has the bird landed? If so change state to landed.
                let block = w.block(pos.below());
                if block > 0 && !AIR_LIKE.on_block(block) {
                    brain.state = 3;
                }
                set_anim(w, id, brain, "glide", 2);

                st.vel.y = (((time as f64 + phase as f64) * 0.1).sin()) - 0.8;
                w.entity_modify(id).yaw(st.yaw).velocity(st.vel);
                w.walk(id, weft_sdk::Walk::toward(yaw_dir(st.yaw), 1.0));

                if time % 20 == 0 {
                    brain.scared = is_entity_nearby(w, pos, 13);
                }
                if brain.scared {
                    brain.state = 0;
                }
            }
            // In the landed state, walking around.
            3 => {
                if time % 2 == 0 {
                    brain.energy = (brain.energy + 1).min(brain.energy_cap);
                }

                if time % 20 == 0 {
                    brain.scared = is_entity_nearby(w, pos, 13);
                }

                // Take off if scared, or has enough energy.
                if brain.scared && brain.energy > 2000 {
                    brain.state = 0;
                } else if brain.energy > 3000 && w.random_below(200) == 0 {
                    brain.state = 0;
                } else if w.random_below(200) == 0 {
                    brain.state = 4;
                };

                set_anim(w, id, brain, "", 0);

                st.vel.y = -1.4; // Simulate gravity
                w.entity_modify(id).yaw(st.yaw).velocity(st.vel);
                w.walk(id, weft_sdk::Walk::toward(yaw_dir(st.yaw), if brain.scared { 1.2 } else { 0.7 }));
            }
            // In the landed state, standing still.
            _ => {
                st.vel.x = 0.0;
                st.vel.y = -1.4; // Simulate gravity
                st.vel.z = 0.0;

                w.entity_modify(id).yaw(st.yaw).velocity(st.vel);
                w.walk(id, weft_sdk::Walk::toward(yaw_dir(st.yaw), if brain.scared { 1.2 } else { 0.7 }));

                if brain.scared && brain.energy > 2000 {
                    brain.state = 0;
                } else if brain.scared || w.random_below(200) == 0 {
                    brain.state = 3;
                } else if brain.energy > 3000 && w.random_below(200) == 0 {
                    brain.state = 0;
                }
            }
        }
    }
}

// /// Monsters chase the player they are after (what `goals` sets them off by) and hit it when in
// /// reach (`ai::melee`, once a second). Otherwise they wander.
// fn hostile(brain: ai::Brain) -> ai::Brain {
//     brain
//         .rule(ai::watch_player(8.0))
//         .rule(ai::melee())
//         .rule(ai::chase(35.0, 1.0))
//         .rule(ai::wander(0.6, 10.0))
// }
//
// fn in_daylight(w: &World, st: &EntityState) -> bool {
//     let feet = [st.pos.x.floor() as i32, (st.pos.y + 0.5).floor() as i32, st.pos.z.floor() as i32];
//     w.daylight() >= 0.5 && w.sky_light(feet) >= 10
// }
