use weft_sdk::*;

/// Saves a file at the specified path, with the given content. Returns whether or not the file was saved.
pub fn save_file(w: World, filename: &str, content: String) -> bool {
    false
}

/// Loads a file at the specified path. Returns the file content.
pub fn load_file(w: World, filename: &str) -> Option<String> {
    w.session();

    //w.
    None
}
