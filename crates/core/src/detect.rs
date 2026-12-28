//! Smart detection of running games from executable names and install paths.

use crate::model::{CustomRule, Launcher};

/// A detected game candidate from a running process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectedGame {
    pub exe_name: String,
    pub exe_path: String,
    pub title: String,
    pub launcher: Launcher,
    pub category: String,
}

/// Executables that are never games (launchers, helpers, crash reporters, redistributables).
const IGNORED_EXES: &[&str] = &[
    "steam.exe",
    "steamservice.exe",
    "steamwebhelper.exe",
    "steamerrorreporter.exe",
    "steamerrorreporter64.exe",
    "gameoverlayui.exe",
    "epicgameslauncher.exe",
    "epicwebhelper.exe",
    "unrealcefsubprocess.exe",
    "crashreportclient.exe",
    "crashhandler.exe",
    "crashhandler64.exe",
    "unitycrashhandler32.exe",
    "unitycrashhandler64.exe",
    "galaxyclient.exe",
    "galaxyclient helper.exe",
    "gog galaxy notifications renderer.exe",
    "battle.net.exe",
    "agent.exe",
    "blizzarderror.exe",
    "riotclientservices.exe",
    "riotclientux.exe",
    "riotclientuxrender.exe",
    "vgc.exe",
    "vgtray.exe",
    "upc.exe",
    "uplaywebcore.exe",
    "ubisoftconnect.exe",
    "ubisoftgamelauncher.exe",
    "ubisoftgamelauncher64.exe",
    "eadesktop.exe",
    "eabackgroundservice.exe",
    "eacefsubprocess.exe",
    "origin.exe",
    "xboxpcapp.exe",
    "gamingservices.exe",
    "gamingservicesnet.exe",
    "itch.exe",
    "easyanticheat.exe",
    "easyanticheat_eos.exe",
    "beservice.exe",
    "battleye.exe",
    "setup.exe",
    "unins000.exe",
    "uninstall.exe",
    "vc_redist.x64.exe",
    "vc_redist.x86.exe",
    "dxsetup.exe",
    "ue4prereqsetup_x64.exe",
    "dotnetfx.exe",
    "launcher.exe",
    "updater.exe",
    "patcher.exe",
    "kiro.exe",
    "kuro.exe",
];

/// Substrings in executable paths that indicate helper/redistributable binaries rather than games.
const IGNORED_PATH_PARTS: &[&str] = &[
    "\\_commonredist\\",
    "\\__installer\\",
    "\\redist\\",
    "\\directx\\",
    "\\vcredist\\",
    "\\easyanticheat\\",
    "\\battleye\\",
    "\\crashreporter\\",
    "\\prereq\\",
    "\\support\\",
    "\\steamworks shared\\",
    "\\steam controller configs\\",
    "\\wallpapers\\",
    "\\wallpaper_engine\\",
    "\\soundtrack\\",
    "\\blender\\",
    "\\proton ",
    "\\godot\\",
    "\\lossless scaling\\",
];

/// Known standalone games outside standard launcher directories (lowercase exe -> title).
const KNOWN_STANDALONE: &[(&str, &str)] = &[
    ("minecraft.exe", "Minecraft"),
    ("javaw.exe", "Minecraft (Java)"),
    ("wow.exe", "World of Warcraft"),
    ("wowclassic.exe", "World of Warcraft Classic"),
    ("wowb.exe", "World of Warcraft Beta"),
    ("wowt.exe", "World of Warcraft PTR"),
    ("hearthstone.exe", "Hearthstone"),
    ("overwatch.exe", "Overwatch"),
    ("diablo iv.exe", "Diablo IV"),
    ("league of legends.exe", "League of Legends"),
    ("valorant-win64-shipping.exe", "VALORANT"),
    ("valorant.exe", "VALORANT"),
    ("genshinimpact.exe", "Genshin Impact"),
    ("starrail.exe", "Honkai: Star Rail"),
    ("zenlesszonezero.exe", "Zenless Zone Zero"),
    ("fortniteclient-win64-shipping.exe", "Fortnite"),
    ("rocketleague.exe", "Rocket League"),
    ("eldenring.exe", "Elden Ring"),
    ("cyberpunk2077.exe", "Cyberpunk 2077"),
    ("witcher3.exe", "The Witcher 3"),
    ("bg3.exe", "Baldur's Gate 3"),
    ("bg3_dx11.exe", "Baldur's Gate 3"),
    ("hollow_knight.exe", "Hollow Knight"),
    ("hades.exe", "Hades"),
    ("hades2.exe", "Hades II"),
    ("celeste.exe", "Celeste"),
    ("stardew valley.exe", "Stardew Valley"),
    ("terraria.exe", "Terraria"),
    ("factorio.exe", "Factorio"),
    ("balatro.exe", "Balatro"),
    ("slaythespire.exe", "Slay the Spire"),
    ("cs2.exe", "Counter-Strike 2"),
    ("dota2.exe", "Dota 2"),
    ("r5apex.exe", "Apex Legends"),
    ("destiny2.exe", "Destiny 2"),
    ("pathofexile.exe", "Path of Exile"),
    ("pathofexilesteam.exe", "Path of Exile"),
    ("pathofexile2.exe", "Path of Exile 2"),
    ("ffxiv_dx11.exe", "Final Fantasy XIV"),
    ("monsterhunterwilds.exe", "Monster Hunter Wilds"),
    ("sekiro.exe", "Sekiro: Shadows Die Twice"),
    ("darksoulsiii.exe", "Dark Souls III"),
    ("armoredcore6.exe", "Armored Core VI"),
    ("retroarch.exe", "RetroArch"),
    ("dolphin.exe", "Dolphin Emulator"),
    ("pcsx2-qt.exe", "PCSX2"),
    ("rpcs3.exe", "RPCS3"),
    ("ryujinx.exe", "Ryujinx"),
    ("cemu.exe", "Cemu"),
];

/// Evaluate a running process and return a `DetectedGame` if it looks like a game.
pub fn classify_process(
    exe_name: &str,
    exe_path: &str,
    custom_rules: &[CustomRule],
    user_ignored: &[String],
    auto_detect_launchers: bool,
) -> Option<DetectedGame> {
    let name_lower = exe_name.trim().to_ascii_lowercase();
    if name_lower.is_empty() {
        return None;
    }

    if user_ignored.iter().any(|x| x.eq_ignore_ascii_case(&name_lower)) {
        return None;
    }

    // Custom user rules always win.
    if let Some(rule) = custom_rules.iter().find(|r| r.exe_name.eq_ignore_ascii_case(&name_lower)) {
        return Some(DetectedGame {
            exe_name: name_lower,
            exe_path: exe_path.to_owned(),
            title: rule.title.clone(),
            launcher: rule.launcher,
            category: rule.category.clone(),
        });
    }

    if IGNORED_EXES.contains(&name_lower.as_str()) {
        return None;
    }

    let path_norm = exe_path.replace('/', "\\").to_ascii_lowercase();
    if IGNORED_PATH_PARTS.iter().any(|part| path_norm.contains(part)) {
        return None;
    }

    // World of Warcraft stores each edition in a sibling flavor folder (`_retail_`, `_forever_`, …)
    // using the same `Wow.exe` binary name. Distinguish them by parent folder.
    if let Some((flavor_key, flavor_title)) = detect_wow_flavor(&name_lower, &path_norm) {
        let key = format!("{name_lower}#{flavor_key}");
        if user_ignored.iter().any(|x| x.eq_ignore_ascii_case(&key)) {
            return None;
        }
        if let Some(rule) = custom_rules.iter().find(|r| r.exe_name.eq_ignore_ascii_case(&key)) {
            return Some(DetectedGame {
                exe_name: key,
                exe_path: exe_path.to_owned(),
                title: rule.title.clone(),
                launcher: rule.launcher,
                category: rule.category.clone(),
            });
        }
        let launcher = detect_launcher(&path_norm).unwrap_or(Launcher::BattleNet);
        return Some(DetectedGame {
            exe_name: key,
            exe_path: exe_path.to_owned(),
            title: flavor_title,
            launcher,
            category: "MMORPG".to_owned(),
        });
    }

    // Check known standalone exe list first for crisp titles.
    if let Some(&(_, title)) = KNOWN_STANDALONE.iter().find(|(exe, _)| *exe == name_lower) {
        let launcher = detect_launcher(&path_norm).unwrap_or(Launcher::Standalone);
        return Some(DetectedGame {
            exe_name: name_lower,
            exe_path: exe_path.to_owned(),
            title: title.to_owned(),
            launcher,
            category: String::new(),
        });
    }

    if !auto_detect_launchers {
        return None;
    }

    // Auto-detect games installed inside known launcher library directories.
    let (launcher, root_marker) = detect_launcher_with_marker(&path_norm)?;
    let title = extract_title_from_path(exe_path, root_marker).unwrap_or_else(|| prettify_exe(&name_lower));
    Some(DetectedGame {
        exe_name: name_lower,
        exe_path: exe_path.to_owned(),
        title,
        launcher,
        category: String::new(),
    })
}

fn detect_launcher(path_norm: &str) -> Option<Launcher> {
    detect_launcher_with_marker(path_norm).map(|(l, _)| l)
}

/// Detect the World of Warcraft edition from the parent folder of `wow.exe`
/// (e.g. `_retail_`, `_forever_`, `_anniversary_`, `_classic_era_`, `_classic_beta_`, `_ptr_`, `_xptr_`).
fn detect_wow_flavor(exe_name_lower: &str, path_norm: &str) -> Option<(String, String)> {
    const WOW_EXES: &[&str] =
        &["wow.exe", "wowclassic.exe", "wowb.exe", "wowt.exe", "wowclassicb.exe", "wowclassict.exe"];
    if !WOW_EXES.contains(&exe_name_lower) {
        return None;
    }
    let parent = path_norm.rsplit('\\').nth(1)?;
    let inner = parent.strip_prefix('_')?.strip_suffix('_')?;
    if inner.is_empty() {
        return None;
    }
    let label = match inner {
        "retail" => "Retail".to_owned(),
        "forever" => "Forever".to_owned(),
        "anniversary" => "Anniversary".to_owned(),
        "classic" => "Classic".to_owned(),
        "classic_era" => "Classic Era".to_owned(),
        "classic_beta" => "Classic Beta".to_owned(),
        "classic_ptr" => "Classic PTR".to_owned(),
        "ptr" => "PTR".to_owned(),
        "xptr" => "XPTR".to_owned(),
        "beta" => "Beta".to_owned(),
        other => clean_title(&other.replace('_', " ")),
    };
    Some((inner.to_owned(), format!("World of Warcraft: {label}")))
}

fn detect_launcher_with_marker(path_norm: &str) -> Option<(Launcher, &'static str)> {
    const MARKERS: &[(Launcher, &str)] = &[
        (Launcher::Steam, "\\steamapps\\common\\"),
        (Launcher::Epic, "\\epic games\\"),
        (Launcher::Gog, "\\gog galaxy\\games\\"),
        (Launcher::Xbox, "\\xboxgames\\"),
        (Launcher::BattleNet, "\\battle.net\\"),
        (Launcher::Riot, "\\riot games\\"),
        (Launcher::Ubisoft, "\\ubisoft game launcher\\games\\"),
        (Launcher::Ea, "\\ea games\\"),
        (Launcher::Itch, "\\itch\\apps\\"),
    ];
    MARKERS.iter().copied().find(|(_, m)| path_norm.contains(m))
}

fn extract_title_from_path(exe_path: &str, marker: &str) -> Option<String> {
    let norm = exe_path.replace('/', "\\");
    let lower = norm.to_ascii_lowercase();
    let idx = lower.find(marker)?;
    let rest = &norm[idx + marker.len()..];
    let folder = rest.split('\\').next()?.trim();
    if folder.is_empty() || folder.eq_ignore_ascii_case("content") || folder.ends_with(".exe") {
        return None;
    }
    Some(clean_title(folder))
}

pub fn prettify_exe(exe_name: &str) -> String {
    let stem = exe_name.strip_suffix(".exe").or_else(|| exe_name.strip_suffix(".EXE")).unwrap_or(exe_name);
    let cleaned = stem
        .replace("-win64-shipping", "")
        .replace("_win64_shipping", "")
        .replace("-Win64-Shipping", "")
        .replace(['_', '-'], " ");
    clean_title(&cleaned)
}

fn clean_title(raw: &str) -> String {
    raw.split_whitespace()
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => {
                    if w.len() <= 3 && w.chars().all(|c| c.is_ascii_uppercase()) {
                        w.to_owned()
                    } else {
                        first.to_uppercase().collect::<String>() + chars.as_str()
                    }
                }
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_steam_game_from_library_path() {
        let g = classify_process(
            "eldenring.exe",
            r"D:\SteamLibrary\steamapps\common\ELDEN RING\Game\eldenring.exe",
            &[],
            &[],
            true,
        )
        .expect("should detect");
        assert_eq!(g.launcher, Launcher::Steam);
        assert_eq!(g.title, "Elden Ring");
    }

    #[test]
    fn extracts_unknown_steam_game_folder_name() {
        let g = classify_process(
            "game.exe",
            r"C:\Program Files (x86)\Steam\steamapps\common\Tunic\game.exe",
            &[],
            &[],
            true,
        )
        .expect("should detect");
        assert_eq!(g.launcher, Launcher::Steam);
        assert_eq!(g.title, "Tunic");
    }

    #[test]
    fn ignores_launchers_and_redistributables() {
        assert!(classify_process("steam.exe", r"C:\Steam\steam.exe", &[], &[], true).is_none());
        assert!(
            classify_process(
                "vc_redist.x64.exe",
                r"D:\SteamLibrary\steamapps\common\SomeGame\_CommonRedist\vc_redist.x64.exe",
                &[],
                &[],
                true
            )
            .is_none()
        );
        assert!(
            classify_process(
                "custom.exe",
                r"D:\SteamLibrary\steamapps\common\Wallpaper_Engine\custom.exe",
                &[],
                &[],
                true
            )
            .is_none()
        );
    }

    #[test]
    fn custom_rule_and_user_ignore_work() {
        let rules = vec![CustomRule {
            id: 1,
            exe_name: "myindie.exe".into(),
            title: "My Indie Gem".into(),
            launcher: Launcher::Itch,
            category: "Roguelike".into(),
        }];
        let g = classify_process("myindie.exe", r"C:\Games\myindie.exe", &rules, &[], false)
            .expect("rule should match");
        assert_eq!(g.title, "My Indie Gem");
        assert_eq!(g.launcher, Launcher::Itch);
        assert_eq!(g.category, "Roguelike");

        let ignored = vec!["myindie.exe".to_owned()];
        assert!(classify_process("myindie.exe", r"C:\Games\myindie.exe", &rules, &ignored, true).is_none());
    }

    #[test]
    fn distinguishes_wow_flavors_by_parent_folder() {
        let cases = [
            ("_retail_", "wow.exe#retail", "World of Warcraft: Retail"),
            ("_forever_", "wow.exe#forever", "World of Warcraft: Forever"),
            ("_anniversary_", "wow.exe#anniversary", "World of Warcraft: Anniversary"),
            ("_classic_era_", "wow.exe#classic_era", "World of Warcraft: Classic Era"),
            ("_classic_beta_", "wow.exe#classic_beta", "World of Warcraft: Classic Beta"),
            ("_ptr_", "wow.exe#ptr", "World of Warcraft: PTR"),
            ("_xptr_", "wow.exe#xptr", "World of Warcraft: XPTR"),
            ("_remix_", "wow.exe#remix", "World of Warcraft: Remix"),
        ];
        for (folder, expected_key, expected_title) in cases {
            let path = format!(r"C:\Program Files (x86)\World of Warcraft\{folder}\Wow.exe");
            let g = classify_process("Wow.exe", &path, &[], &[], true).expect("should detect wow flavor");
            assert_eq!(g.exe_name, expected_key, "folder {folder}");
            assert_eq!(g.title, expected_title, "folder {folder}");
            assert_eq!(g.launcher, Launcher::BattleNet);
        }

        // Ignoring a specific flavor leaves the others tracked.
        let ignore_ptr = vec!["wow.exe#ptr".to_owned()];
        assert!(
            classify_process("Wow.exe", r"D:\World of Warcraft\_ptr_\Wow.exe", &[], &ignore_ptr, true)
                .is_none()
        );
        assert!(
            classify_process("Wow.exe", r"D:\World of Warcraft\_forever_\Wow.exe", &[], &ignore_ptr, true)
                .is_some()
        );
    }
}
