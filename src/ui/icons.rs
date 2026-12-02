//! Phosphor icons (assets/fonts/Phosphor*.ttf, subset by scripts/icons.py).
//! Draw them as text; the filled star needs `theme::icons_fill()`.

pub const STAR: &str = "\u{e46a}";
pub const GEAR: &str = "\u{e272}";
pub const RETRY: &str = "\u{e036}";
pub const PAUSE: &str = "\u{e39e}";
pub const PLAY: &str = "\u{e3d0}";
pub const CLOSE: &str = "\u{e4f6}";
pub const FOLDER: &str = "\u{e256}";
pub const CHECK: &str = "\u{e182}";
pub const TRASH: &str = "\u{e4a6}";

pub const ALL: [&str; 9] = [STAR, GEAR, RETRY, PAUSE, PLAY, CLOSE, FOLDER, CHECK, TRASH];
