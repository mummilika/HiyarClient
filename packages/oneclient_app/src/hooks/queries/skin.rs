use bytes::Bytes;
use freya::prelude::*;

use crate::AppAssets;

/// The default skin the game itself would pick. Skins live on Mojang's servers and these
/// accounts do not, so nothing is looked up
pub fn use_player_skin(uuid: String) -> (Bytes, bool) {
    let steve = use_memo(|| AppAssets::get_bytes("steve.png").unwrap_or_default());
    let alex = use_memo(|| AppAssets::get_bytes("alex.png").unwrap_or_default());

    if (java_string_hash(&uuid) & 1) == 1 {
        (alex.read().clone(), true)
    } else {
        (steve.read().clone(), false)
    }
}

fn java_string_hash(s: &str) -> i32 {
    let mut h: i32 = 0;
    for c in s.encode_utf16() {
        h = h.wrapping_mul(31).wrapping_add(c as i32);
    }
    h
}
