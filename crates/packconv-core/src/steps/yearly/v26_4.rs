//! 26.4: a few GUI sprites and language keys were renamed, the jukebox got its own bottom
//! texture, the `block/cube_top` model was removed and the loading logo's `clamp` flag moved
//! from the game code into `mojangstudios.png.mcmeta`. Derived from the 26.3 and 26.4 client jars.

use serde_json::{json, Value};

use super::common::{asset_files, directed, edit_json_files, move_files, Pairs, MINECRAFT};
use crate::error::Result;
use crate::step::{Context, Step};
use crate::util::{read_json, write_json};
use crate::version::Version;
use crate::vfs::Pack;

const SPRITES: &Pairs = &[
    ("friends/button", "friends/tab"),
    ("friends/button_highlighted", "friends/tab_highlighted"),
    ("friends/loading", "widget/loading"),
    ("pause_menu/social_interactions", "pause_menu/feedback"),
];

const LANG_KEYS: &Pairs = &[
    ("gui.friends.button.loading", "gui.loading"),
    ("gui.socialInteractions.tab_blocked", "gui.player_interactions.tab_blocked"),
    ("gui.socialInteractions.search_hint", "gui.player_interactions.search"),
    ("gui.socialInteractions.search_empty", "gui.player_interactions.search.no_results"),
    ("tutorial.socialInteractions.description", "tutorial.other_players.description"),
    ("gui.socialInteractions.shown_in_chat", "gui.player_options.unmute.feedback"),
    ("gui.socialInteractions.hidden_in_chat", "gui.player_options.mute.feedback"),
    ("gui.socialInteractions.report", "gui.player_options.report"),
    ("gui.socialInteractions.tooltip.report.disabled", "gui.player_options.report.tooltip.disabled"),
    ("upgradeWorld.progress.type.region", "upgradeWorld.progress.type.regions"),
];

const JUKEBOX_SIDE: &str = "assets/minecraft/textures/block/jukebox_side.png";
const JUKEBOX_BOTTOM: &str = "assets/minecraft/textures/block/jukebox_bottom.png";
const JUKEBOX_MODEL: &str = "assets/minecraft/models/block/jukebox.json";
const CUBE_TOP: &str = "assets/minecraft/models/block/cube_top.json";
const LOGO: &str = "assets/minecraft/textures/gui/title/mojangstudios.png";

/// The vanilla `block/cube_top` template as shipped up to 26.3.
fn cube_top() -> Value {
    json!({
        "parent": "block/cube",
        "textures": {
            "particle": "#side", "down": "#side", "up": "#top",
            "north": "#side", "east": "#side", "south": "#side", "west": "#side"
        }
    })
}

pub struct SocialSpritesAndJukebox;

fn uses_cube_top(pack: &Pack) -> bool {
    asset_files(pack, "models", &[".json"]).iter().any(|path| {
        read_json(pack, path).and_then(|r| r.ok()).is_some_and(|model| {
            model.get("parent").and_then(Value::as_str).is_some_and(|p| p.trim_start_matches("minecraft:") == "block/cube_top")
        })
    })
}

/// Renames keys in every `lang/*.json`; a key already present under the new name wins.
fn rename_lang_keys(pack: &mut Pack, ctx: &mut Context, up: bool) {
    let pairs = directed(LANG_KEYS, up);
    let files = asset_files(pack, "lang", &[".json"]);
    edit_json_files(pack, ctx, files, |json| {
        let Some(map) = json.as_object_mut() else { return false };
        let mut changed = false;
        for &(from, to) in &pairs {
            if let Some(value) = map.remove(from) {
                map.entry(to).or_insert(value);
                changed = true;
            }
        }
        changed
    });
}

fn convert(pack: &mut Pack, ctx: &mut Context, up: bool) {
    let moves: Vec<_> = directed(SPRITES, up)
        .iter()
        .map(|(from, to)| (format!("textures/gui/sprites/{from}.png"), format!("textures/gui/sprites/{to}.png")))
        .collect();
    move_files(pack, ctx, &moves);
    rename_lang_keys(pack, ctx, up);
}

impl Step for SocialSpritesAndJukebox {
    fn name(&self) -> &'static str {
        "social sprites, language keys and jukebox"
    }

    fn version(&self) -> Version {
        Version::new(26, 4, 0)
    }

    fn upgrade(&self, pack: &mut Pack, ctx: &mut Context) -> Result<()> {
        convert(pack, ctx, true);

        // The bottom of the jukebox used the side texture before.
        if !pack.contains(JUKEBOX_BOTTOM) {
            if let Some(side) = pack.get(JUKEBOX_SIDE).map(<[u8]>::to_vec) {
                pack.insert(JUKEBOX_BOTTOM, side);
                if let Some(meta) = pack.get(&format!("{JUKEBOX_SIDE}.mcmeta")).map(<[u8]>::to_vec) {
                    pack.insert(format!("{JUKEBOX_BOTTOM}.mcmeta"), meta);
                }
            }
        }
        if !pack.contains(CUBE_TOP) && uses_cube_top(pack) {
            write_json(pack, CUBE_TOP, &cube_top());
        }
        let logo_meta = format!("{LOGO}.mcmeta");
        if pack.contains(LOGO) && !pack.contains(&logo_meta) {
            write_json(pack, &logo_meta, &json!({"texture": {"clamp": true}}));
        }
        Ok(())
    }

    fn downgrade(&self, pack: &mut Pack, ctx: &mut Context) -> Result<()> {
        convert(pack, ctx, false);

        // With its own jukebox model the pack decides which textures are used, on any version.
        if !pack.contains(JUKEBOX_MODEL) {
            if let Some(bottom) = pack.get(JUKEBOX_BOTTOM) {
                if pack.get(JUKEBOX_SIDE) == Some(bottom) {
                    pack.remove(JUKEBOX_BOTTOM);
                    pack.remove(&format!("{JUKEBOX_BOTTOM}.mcmeta"));
                } else {
                    ctx.warn(format!(
                        "{MINECRAFT}textures/block/jukebox_bottom.png is not used before 26.4 (the jukebox bottom shows the side texture)"
                    ));
                }
            }
        }
        if read_json(pack, CUBE_TOP).and_then(|r| r.ok()) == Some(cube_top()) {
            pack.remove(CUBE_TOP);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::steps::yearly::common::testing::*;

    fn sample() -> Pack {
        let mut pack = Pack::new();
        pack.insert("assets/minecraft/textures/gui/sprites/friends/button.png", vec![1]);
        pack.insert("assets/minecraft/textures/gui/sprites/friends/button.png.mcmeta", b"{}".to_vec());
        pack.insert("assets/minecraft/textures/gui/sprites/pause_menu/social_interactions.png", vec![2]);
        pack.insert("assets/minecraft/lang/en_us.json", br#"{"gui.socialInteractions.report":"R","a":"b"}"#.to_vec());
        pack.insert(JUKEBOX_SIDE, vec![3]);
        pack.insert("assets/minecraft/models/block/crate.json", br#"{"parent":"minecraft:block/cube_top"}"#.to_vec());
        pack
    }

    #[test]
    fn upgrade_renames_and_fills_what_vanilla_stopped_providing() {
        let mut pack = sample();
        pack.insert(LOGO, vec![4]);
        let mut ctx = context();
        SocialSpritesAndJukebox.upgrade(&mut pack, &mut ctx).unwrap();
        for path in ["friends/tab.png", "friends/tab.png.mcmeta", "pause_menu/feedback.png"] {
            assert!(pack.contains(&format!("assets/minecraft/textures/gui/sprites/{path}")), "{path}");
        }
        assert_eq!(pack.get(JUKEBOX_BOTTOM), Some(&[3][..]));
        assert!(pack.contains(CUBE_TOP));
        assert!(pack.contains(&format!("{LOGO}.mcmeta")));
        let lang = read_json(&pack, "assets/minecraft/lang/en_us.json").unwrap().unwrap();
        assert_eq!(lang, json!({"gui.player_options.report": "R", "a": "b"}));
        assert!(ctx.into_warnings().is_empty());
    }

    #[test]
    fn roundtrip_restores_pack() {
        let original = sample();
        let mut pack = original.clone();
        let mut ctx = context();
        SocialSpritesAndJukebox.upgrade(&mut pack, &mut ctx).unwrap();
        SocialSpritesAndJukebox.downgrade(&mut pack, &mut ctx).unwrap();
        for path in original.paths() {
            let after = pack.get(path).unwrap_or_else(|| panic!("lost {path}"));
            assert!(same_content(original.get(path).unwrap(), after), "{path}");
        }
        assert_eq!(pack.len(), original.len());
        assert!(ctx.into_warnings().is_empty());
    }

    #[test]
    fn downgrade_warns_about_a_distinct_jukebox_bottom() {
        let mut pack = Pack::new();
        pack.insert(JUKEBOX_SIDE, vec![1]);
        pack.insert(JUKEBOX_BOTTOM, vec![2]);
        let mut ctx = context();
        SocialSpritesAndJukebox.downgrade(&mut pack, &mut ctx).unwrap();
        assert!(pack.contains(JUKEBOX_BOTTOM));
        assert_eq!(ctx.into_warnings().len(), 1);
    }
}
