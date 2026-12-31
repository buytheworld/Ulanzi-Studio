//! deckd's own settings (`%APPDATA%\deckd\deckd.toml`): only what the Ulanzi profile has no place for.
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Config {
    pub discord: DiscordCfg,
    pub clock: ClockCfg,
    pub twitch: TwitchCfg,
    pub log: LogCfg,
    pub plugins: PluginsCfg,
    pub voice: VoiceCfg,
    pub mcp: McpCfg,
    pub deck: DeckCfg,
    pub update: UpdateCfg,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct UpdateCfg {
    /// Look for newer releases on GitHub (at the start, then every few hours).
    pub check: bool,
    /// The version the user postponed with "Later": not offered again in a window.
    pub later: String,
}

impl Default for UpdateCfg {
    fn default() -> Self {
        UpdateCfg { check: true, later: String::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default)]
pub struct DeckCfg {
    /// Quitting deckd or shutting Windows down turns the deck dark instead of leaving its standby picture.
    pub off_with_pc: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default)]
pub struct McpCfg {
    /// AI assistants may read and change pages and keys (`deckd.exe --mcp`).
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default)]
pub struct VoiceCfg {
    pub enabled: bool,
    /// Windows device id of the real microphone.
    pub microphone: String,
    /// Playback default from before VB-CABLE was installed, until it is given back.
    pub playback_before: String,
    /// A communications microphone and speaker of their own, if Windows had them; given back with the others.
    pub communications: String,
    pub playback_communications_before: String,
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default)]
pub struct PluginsCfg {
    /// Full path of a node.exe for plugins; "" = Node on PATH, else Ulanzi Studio's.
    pub node: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct LogCfg {
    /// "info" (default) or "debug" (detailed logging from the start).
    pub level: String,
}

impl Default for LogCfg {
    fn default() -> Self {
        LogCfg { level: "info".into() }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default)]
pub struct TwitchCfg {
    /// Client ID of the user's own Twitch app (public client); not a secret.
    pub client_id: String,
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default)]
pub struct DiscordCfg {
    /// The Discord "Set Audio Device" key without a device chosen in Ulanzi cycles through these
    /// outputs (parts of the device names as Discord shows them).
    pub output_devices: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct ClockCfg {
    /// Title of the folder key the clock display opens (a second press goes back).
    pub folder: String,
}

impl Default for ClockCfg {
    fn default() -> Self {
        ClockCfg { folder: "Dashboard".into() }
    }
}

/// 0 = English, 1 = German, 2 = Simplified Chinese.
static LANG: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Saved choice, else the Windows UI language when it is Chinese, else English.
pub fn resolve_language(saved: &str) -> &'static str {
    match saved.trim() {
        "de" => "de",
        "zh" | "zh-CN" | "zh_CN" | "zh-Hans" => "zh",
        "en" => "en",
        _ => os_language(),
    }
}

/// Chinese Windows UI → Simplified Chinese; every other UI language stays English.
pub fn os_language() -> &'static str {
    if windows_ui_is_chinese() { "zh" } else { "en" }
}

fn windows_ui_is_chinese() -> bool {
    #[cfg(windows)]
    {
        let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
        id & 0x3ff == 0x04
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// The language of what deckd writes itself (deck, messages, tray).
pub fn set_language(language: &str) {
    let n = match resolve_language(language) {
        "de" => 1,
        "zh" => 2,
        _ => 0,
    };
    LANG.store(n, std::sync::atomic::Ordering::Relaxed);
}

pub fn language() -> &'static str {
    match LANG.load(std::sync::atomic::Ordering::Relaxed) {
        1 => "de",
        2 => "zh",
        _ => "en",
    }
}

/// Language code plugins expect: de, en, or zh_CN.
pub fn plugin_lang() -> &'static str {
    match language() {
        "de" => "de",
        "zh" => "zh_CN",
        _ => "en",
    }
}

// shortcut: the action previews are built once, so they follow a language switch only after a restart.
pub fn tr(de: &'static str, en: &'static str) -> &'static str {
    match LANG.load(std::sync::atomic::Ordering::Relaxed) {
        1 => de,
        2 => zh(en),
        _ => en,
    }
}

/// Chinese for an English string deckd writes itself. Unknown strings stay English.
fn zh(en: &'static str) -> &'static str {
    match en {
        "Device not found" => "未找到设备",
        "No battery" => "无电池",
        "Battery" => "电池",
        " charging" => " 充电中",
        "Volume" => "音量",
        "Muted" => "已静音",
        "Loading…" => "加载中…",
        "Nothing playing" => "没有播放",
        "Sunday Monday Tuesday Wednesday Thursday Friday Saturday" => "星期日 星期一 星期二 星期三 星期四 星期五 星期六",
        "January February March April May June July August September October November December" => "1月 2月 3月 4月 5月 6月 7月 8月 9月 10月 11月 12月",
        "Done" => "完成",
        "No target" => "无目标",
        "Reached" => "已到达",
        "days" => "天",
        "New moon|Waxing crescent|First quarter|Waxing gibbous|Full moon|Waning gibbous|Last quarter|Waning crescent" => {
            "新月|娥眉月|上弦月|盈凸月|满月|亏凸月|下弦月|残月"
        }
        "This plugin is not installed." => "未安装此插件。",
        "Ulanzi Studio does not have this plugin." => "Ulanzi Studio 没有这个插件。",
        "A download is already running." => "已有下载正在进行。",
        "That is not in the catalog." => "目录中没有这一项。",
        "This microphone does not exist (or it is the virtual cable)." => "没有这个麦克风（或它是虚拟音频线）。",
        "Choose a microphone first." => "请先选择麦克风。",
        "VB-CABLE is not installed." => "未安装 VB-CABLE。",
        "Demon" => "恶魔",
        "High voice" => "高音",
        "Robot" => "机器人",
        "Megaphone" => "扩音器",
        "Underwater" => "水下",
        "Stadium" => "体育场",
        "Another installed plugin has the same ID" => "另一个已安装插件使用相同的标识",
        "Remove it first." => "请先移除它。",
        "Sun Mon Tue Wed Thu Fri Sat" => "周日 周一 周二 周三 周四 周五 周六",
        "MUTED" => "静音",
        "ON" => "开",
        "working" => "工作中",
        "waiting" => "等待中",
        "done" => "完成",
        "Allow" => "允许",
        "Deny" => "拒绝",
        "Week" => "周",
        "Mic mute" => "麦克风静音",
        "Hear myself" => "听到自己",
        "Sounds in voice chat" => "声音进入语音聊天",
        "Normal" => "正常",
        _ => en,
    }
}

/// Missing file: defaults. Broken file: defaults plus a warning (deckd must still start).
pub fn load(path: &std::path::Path) -> Config {
    match std::fs::read_to_string(path) {
        Err(_) => Config::default(),
        Ok(text) => {
            let unknown = unknown_keys(&text);
            if !unknown.is_empty() {
                tracing::warn!("{}: unknown settings ignored: {}", path.display(), unknown.join(", "));
            }
            toml::from_str(&text).unwrap_or_else(|e| {
            tracing::warn!("{}: {e}; using defaults", path.display());
            Config::default()
            })
        }
    }
}

/// Like `load`, but a file that exists and does not parse is an error (so nobody overwrites it).
pub fn load_checked(path: &std::path::Path) -> Result<Config, String> {
    match std::fs::read_to_string(path) {
        Err(_) => Ok(Config::default()),
        Ok(text) => toml::from_str(&text).map_err(|e| e.to_string().trim().replace('\n', " ")),
    }
}

/// Keys in the file that deckd does not know ("section.key"), for a warning in the log.
pub fn unknown_keys(text: &str) -> Vec<String> {
    const KNOWN: [&str; 14] = ["update.check", "update.later", "deck.off_with_pc", "mcp.enabled", "discord.output_devices", "clock.folder", "twitch.client_id", "log.level", "plugins.node", "voice.enabled", "voice.microphone", "voice.playback_before", "voice.communications", "voice.playback_communications_before"];
    let Ok(table) = text.parse::<toml::Table>() else { return Vec::new() };
    let mut out = Vec::new();
    for (section, v) in &table {
        match v.as_table() {
            Some(t) => out.extend(t.keys().map(|k| format!("{section}.{k}")).filter(|k| !KNOWN.contains(&k.as_str()))),
            None => out.push(section.clone()),
        }
    }
    out
}

impl Config {
    /// Writes the file with an explanation above every value (the setup page manages it).
    pub fn save(&self, path: &std::path::Path) -> anyhow::Result<()> {
        // toml::Value's Display quotes and escapes, so names with quotes or backslashes stay valid.
        let devices = toml::Value::Array(self.discord.output_devices.iter().cloned().map(toml::Value::String).collect());
        let text = format!(
            "# deckd settings. The setup page (tray icon -> Set up ...) writes this file:\n\
             # values you change here are kept, other comments are not.\n\n\
             [discord]\n\
             # Without a device chosen in Ulanzi Studio, the Discord audio device key cycles Discord's output\n\
             # through these (part of the device name is enough).\n\
             output_devices = {devices}\n\n\
             [clock]\n\
             # Title of the folder key the clock display opens (a second press goes back).\n\
             folder = {}\n\n\
             [twitch]\n\
             # Client ID of your own Twitch app (client type Public), for clips; not a secret.\n\
             client_id = {}\n\n\
             [log]\n\
             # \"info\" or \"debug\" (detailed logging from the start; the tray can switch it until restart).\n\
             level = {}\n\n\
             [plugins]\n\
             # Full path of a node.exe for plugins; empty: Node on PATH, else the one of Ulanzi Studio.\n\
             node = {}\n\n\
             [voice]\n\
             # Voice changer (setup page): on, and the id of the real microphone.\n\
             enabled = {}\n\
             microphone = {}\n\
             # Set while VB-CABLE is installed: the speakers to return to.\n\
             playback_before = {}\n\
             # Communications devices that differ from the main ones.\n\
             communications = {}\n\
             playback_communications_before = {}\n\n\
             [deck]\n\
             # true: the deck goes dark when deckd quits or Windows shuts down (else it keeps its standby picture).\n\
             off_with_pc = {}\n\n\
             [mcp]\n\
             # AI assistants may read and change pages and keys; keys that start programs stay yours.\n\
             enabled = {}\n\n\
             [update]\n\
             # false: deckd never asks GitHub for newer versions.\n\
             check = {}\n\
             # The version you postponed with \"Later\" (set by the window).\n\
             later = {}\n",
            toml::Value::String(self.clock.folder.clone()),
            toml::Value::String(self.twitch.client_id.clone()),
            toml::Value::String(self.log.level.clone()),
            toml::Value::String(self.plugins.node.clone()),
            self.voice.enabled,
            toml::Value::String(self.voice.microphone.clone()),
            toml::Value::String(self.voice.playback_before.clone()),
            toml::Value::String(self.voice.communications.clone()),
            toml::Value::String(self.voice.playback_communications_before.clone()),
            self.deck.off_with_pc,
            self.mcp.enabled,
            self.update.check,
            toml::Value::String(self.update.later.clone()),
        );
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, text)?;
        Ok(())
    }
}

static CONFIG: OnceLock<Config> = OnceLock::new();

pub fn set(c: Config) {
    let _ = CONFIG.set(c);
}

/// The loaded settings; defaults until `set` (tests never call it).
pub fn get() -> &'static Config {
    CONFIG.get_or_init(Config::default)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str, text: Option<&str>) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("deckd-cfg-{name}-{}.toml", std::process::id()));
        if let Some(t) = text {
            std::fs::write(&p, t).unwrap();
        }
        p
    }

    #[test]
    fn voice_config_round_trips() {
        assert!(unknown_keys("[voice]\nenabled = true\nmicrophone = \"x\"").is_empty());
        assert!(!Config::default().voice.enabled);
        let path = std::env::temp_dir().join(format!("deckd-cfg-voice-{}.toml", std::process::id()));
        let c = Config { voice: VoiceCfg { enabled: true, microphone: "{0.0.1.00000000}.{m}".into(), playback_before: "{0.0.0.00000000}.{s}".into(), communications: "{c}".into(), playback_communications_before: "{p}".into() }, ..Default::default() };
        c.save(&path).unwrap();
        assert_eq!(load(&path), c);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn node_path_is_known_and_kept() {
        assert!(unknown_keys("[plugins]\nnode = \"x\"").is_empty());
        let path = std::env::temp_dir().join(format!("deckd-cfg-node-{}.toml", std::process::id()));
        let mut c = Config::default();
        c.plugins.node = r"C:\n\node.exe".into();
        c.save(&path).unwrap();
        assert_eq!(load(&path), c);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn defaults_without_file() {
        let c = load(&tmp("none", None));
        assert_eq!(c, Config::default());
        assert_eq!(c.clock.folder, "Dashboard");
        assert!(c.discord.output_devices.is_empty());
    }

    #[test]
    fn values_from_file_and_partial_file() {
        let p = tmp("ok", Some("[discord]\noutput_devices = [\"Headphones\", \"Speakers\"]\n"));
        let c = load(&p);
        assert_eq!(c.discord.output_devices, ["Headphones", "Speakers"]);
        assert_eq!(c.clock.folder, "Dashboard", "missing section keeps its default");
        std::fs::remove_file(p).unwrap();
    }

    #[test]
    fn saved_file_has_comments_and_loads_back() {
        let p = tmp("save", None);
        let c = Config { plugins: Default::default(), voice: Default::default(), mcp: McpCfg { enabled: true }, deck: DeckCfg { off_with_pc: true }, update: UpdateCfg { check: false, later: "0.9.0".into() },
            discord: DiscordCfg { output_devices: vec!["Kopfhörer (Realtek".into(), "a \"quoted\" name".into()] },
            clock: ClockCfg { folder: "Dash".into() },
            twitch: TwitchCfg { client_id: "abc123".into() },
            log: LogCfg::default(),
        };
        c.save(&p).unwrap();
        let text = std::fs::read_to_string(&p).unwrap();
        for key in ["output_devices", "folder", "client_id"] {
            let line = text.lines().position(|l| l.starts_with(key)).unwrap_or_else(|| panic!("{key} missing:\n{text}"));
            assert!(text.lines().nth(line - 1).unwrap().starts_with('#'), "comment above {key}");
        }
        assert_eq!(load(&p), c);
        std::fs::remove_file(p).unwrap();
    }

    #[test]
    fn update_check_is_on_unless_switched_off() {
        assert!(Config::default().update.check);
        let c: Config = toml::from_str("[update]\ncheck = false\n").unwrap();
        assert!(!c.update.check);
        assert!(unknown_keys("[update]\ncheck = true\nlater = \"1.0.0\"").is_empty());
    }

    #[test]
    fn log_level_from_file() {
        let c: Config = toml::from_str("[log]\nlevel = \"debug\"\n").unwrap();
        assert_eq!(c.log.level, "debug");
        assert_eq!(Config::default().log.level, "info");
        assert!(unknown_keys("[log]\nlevel = \"debug\"\n").is_empty());
    }

    #[test]
    fn save_keeps_log_level() {
        let p = std::env::temp_dir().join(format!("deckd-cfg-log-{}.toml", std::process::id()));
        let mut c = Config::default();
        c.log.level = "debug".into();
        c.save(&p).unwrap();
        assert_eq!(load(&p).log.level, "debug");
        std::fs::remove_file(p).unwrap();
    }

    #[test]
    fn unknown_keys_warned() {
        let t = "[discord]\noutput_devices = []\ncolour = 1\n[extra]\nx = 2\n[clock]\nfolder = \"D\"\n";
        assert_eq!(unknown_keys(t), ["discord.colour", "extra.x"]);
        assert!(unknown_keys("[twitch]\nclient_id = \"x\"").is_empty());
    }

    #[test]
    fn load_checked_reports_errors() {
        assert_eq!(load_checked(&tmp("none2", None)), Ok(Config::default()));
        let p = tmp("bad2", Some("[clock]\nfolder = 3\n"));
        assert!(load_checked(&p).unwrap_err().contains("folder"));
        std::fs::remove_file(p).unwrap();
    }

    #[test]
    fn broken_file_gives_defaults() {
        let p = tmp("bad", Some("[discord\noutput_devices = 3"));
        assert_eq!(load(&p), Config::default());
        std::fs::remove_file(p).unwrap();
    }

    #[test]
    fn chinese_translates_deck_text() {
        set_language("zh");
        assert_eq!(tr("Akku", "Battery"), "电池");
        assert_eq!(plugin_lang(), "zh_CN");
        set_language("en");
        assert_eq!(tr("Akku", "Battery"), "Battery");
        assert_eq!(resolve_language("zh-CN"), "zh");
        assert_eq!(resolve_language("de"), "de");
    }
}
