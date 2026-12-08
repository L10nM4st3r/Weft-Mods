use std::time::Instant;
use std::{collections::VecDeque, fs, io, path::PathBuf, sync::Mutex};
use weft_sdk::*;

// value! {
//     /// A player's quest.
//     pub struct PlayerQuests {
//         /// Every quest the player has completed.
//         pub done: [u16; u16::MAX as usize],
//         pub len: u16,
//     }
// }
// pub static QUESTS: Component<PlayerQuests> = Component::named("base:quests");

weft_sdk::abi::data! {
    /// A player's quest.
    pub struct Quest {
        /// The quests identifier.
        pub id: String,
    }
}
impl Quest {
    pub fn new(id: &str) -> Quest {
        let id = if id.contains(':') { id.to_string() } else { format!("{}:{id}", mod_id()) };

        Quest { id }
    }
}

static QUEST_COMPLETED: Channel<String> = Channel::named("quest_completed");
static CHIME: Sound = Sound::named("base:ui.advancement");
pub static QUESTS_SCREEN: Menu = Menu::named("quests");
static OPEN: Key = Key::named("quests");

static USER_DIR: Mutex<PathBuf> = Mutex::new(PathBuf::new());

/// Toasts waiting to be shown, the first one with the moment it appeared.
static TOASTS: Mutex<VecDeque<(u32, Option<Instant>)>> = Mutex::new(VecDeque::new());

pub fn register(r: &mut Registry) {
    r.after_init(|p: &std::path::Path, _dedicated: bool| {
        *USER_DIR.lock().unwrap() = p.to_path_buf();
    });
    r.world_tick(check_players);
    //     Quest::new("test");
    //
    //     r.entity_component(
    //         &QUESTS,
    //         PlayerQuests { done: [0; 65_535], len: 0 },
    //         component_flags::SAVE | component_flags::SYNC_OWNER | component_flags::KEEP_ON_RESPAWN,
    //     );
    //     r.edit(&PLAYER).attach(&QUESTS);
}

/// Check completed quests, once a second.
fn check_players(w: &World) {
    if w.game_time() % 20 != 0 {
        return;
    }

    for id in w.players() {
        let Some(st) = w.entity(id) else { continue };
    }
}
// fn read_quest_data() -> io::Result<String> {
//     let user_dir = USER_DIR.lock().unwrap().clone();
//     let file_path = user_dir.join("quest_data.json");
//     fs::read_to_string(file_path)
// }
