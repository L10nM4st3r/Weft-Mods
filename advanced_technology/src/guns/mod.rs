use advanced_technology_api::GUNS;
use base_api::tabs::COMBAT;
use std::sync::atomic::{AtomicBool, Ordering};
use weft_sdk::*;

mod logic;

static ARROW: Item = Item::named("base:arrow");
static BULLET_PROJECTILE: EntityKind = EntityKind::named("bullet");
static SCOPE: Shader = Shader::named("blaster_scope");

static GUN_TAG: Tag = Tag::named("adv_tech_gun");

static SOUND_MEDIUM_PISTOL_SHOT: Sound = Sound::named("gun.medium_pistol_shot");

pub fn register(r: &mut Registry) {
    ////////////////////////////////////////////
    // Sounds
    r.sound(&SOUND_MEDIUM_PISTOL_SHOT)
        .files(&["gun/medium_pistol_shot"])
        .category(&GUNS)
        .pitch(0.9, 1.1);

    logic::register(r);

    r.entity(&BULLET_PROJECTILE)
        .no_egg()
        .texture("bullet")
        .size(0.5, 0.5)
        .unpushable()
        .max_health(1.0)
        .walk_speed(0.0)
        .attribute(&attribute::GRAVITY, 0.625)
        .projectile(Projectile::new().damage(0.7).drag(0.99999, 0.8));
    r.set_model(&BULLET_PROJECTILE, "entity/bullet");

    r.modify(&attribute::FOV, &phase::MULTIPLY, |m| {
        let w = m.world();
        let id = m.query().entity;
        if let Some(s) = w.entity(id)
            && GUN_TAG.on_item(s.using)
            && GUN_TAG.on_item(w.inventory(id).get(s.selected).item)
        {
            m.value *= 0.25;
        }
    });
    let scoped = AtomicBool::new(false);
    r.client_frame(move |c| {
        let st = c.state();
        let aiming = st.camera == cameras::FIRST_PERSON.id()
            && GUN_TAG.on_item(c.inventory_slot(st.selected).item)
            && c.key_held(&keys::USE)
            && c.view()
                .player_state()
                .is_some_and(|s| GUN_TAG.on_item(s.using));
        if scoped.swap(aiming, Ordering::Relaxed) != aiming {
            c.post_effect(&SCOPE, if aiming { 1.0 } else { 0.0 });
        }
    });

    for (item) in [("double_barrel_pistol")] {
        r.item(Item::generated(item.to_string()))
            .model_file("item/double_barrel_pistol")
            .max_stack(1)
            .texture("models/double_barrel_pistol")
            .animations("pistol")
            .tag("adv_tech_gun")
            .use_until_released()
            .on_attack(|b: &mut ItemUse| {
                shoot(b);
                false
            })
            .tab(&COMBAT);
        // .on_use(|b: &mut ItemUse| {
        //     info!("use");
        //     false
        // });
    }
    //r.item(item).max_stack(1).animations("pistol");
}

fn shoot(u: &mut ItemUse) -> bool {
    let (w, id) = (u.world(), u.entity());
    let Some(s) = w.entity(id) else { return false };
    let inv = w.inventory(id);
    let ammo = if w.creative(id) {
        None
    } else {
        let Some(slot) = (0..inv.len()).find(|&slot| inv.get(slot).item == ARROW.id()) else { return false };
        Some(slot)
    };
    let velocity = look_dir(s.yaw, s.pitch) * 360.0;
    if w.spawn_with(&BULLET_PROJECTILE, s.eye(), &Spawn::new().owner(id).velocity(velocity).yaw(s.yaw)) == 0 {
        return false;
    }
    w.play_sound(&SOUND_MEDIUM_PISTOL_SHOT, s.pos, 1.0);
    if let Some(slot) = ammo {
        inv.set(slot, consume_one(inv.get(slot)));
    }
    true
}
