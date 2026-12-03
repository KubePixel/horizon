//! Per-item answers of item parts that the engine reads where no `Game` is at hand: the mobs'
//! gaze check (`IItemExtension.isGazeDisguise`) and their powder snow check
//! (`canWalkOnPowderedSnow`). The game asks each item's parts once when its parts install (world
//! open and `/reload`, with the item's default stack) and stores the answers that differ from
//! vanilla's here, as `primary_items` does for `isPrimaryItemFor`. With none stored a read is one
//! atomic load; the world closing retires them.
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError, RwLock};

/// Per item id, the answer a part gave where it differs from vanilla's.
pub type Answers = HashMap<Arc<str>, bool>;

struct Table {
    answers: RwLock<Option<Answers>>,
    any: AtomicBool,
}

impl Table {
    const fn new() -> Self {
        Self {
            answers: RwLock::new(None),
            any: AtomicBool::new(false),
        }
    }
    fn install(&self, answers: Answers) {
        let any = !answers.is_empty();
        *self.answers.write().unwrap_or_else(PoisonError::into_inner) = Some(answers);
        self.any.store(any, Ordering::Release);
    }
    fn get(&self, item: &str) -> Option<bool> {
        if !self.any.load(Ordering::Acquire) {
            return None;
        }
        let answers = self.answers.read().unwrap_or_else(PoisonError::into_inner);
        answers.as_ref()?.get(item).copied()
    }
}

static GAZE: Table = Table::new();
static POWDER_SNOW: Table = Table::new();

/// Store the items whose parts changed the gaze disguise answer, and the answer.
pub fn install_gaze_disguise(answers: Answers) {
    GAZE.install(answers);
}

/// Store the items whose parts changed the powder snow answer, and the answer.
pub fn install_powder_snow(answers: Answers) {
    POWDER_SNOW.install(answers);
}

/// Retire every stored answer: vanilla's again.
pub fn clear() {
    GAZE.install(Answers::new());
    POWDER_SNOW.install(Answers::new());
}

/// A part's answer to `isGazeDisguise` for `item`, when it differs from the tag's.
pub fn gaze_disguise(item: &str) -> Option<bool> {
    GAZE.get(item)
}

/// Whether boots `item` on a mob's feet let it stand on powder snow
/// (`canWalkOnPowderedSnow`): vanilla's leather boots, unless a part says otherwise.
pub fn walks_on_powder_snow(item: &str) -> bool {
    POWDER_SNOW
        .get(item)
        .unwrap_or(item == "minecraft:leather_boots")
}
