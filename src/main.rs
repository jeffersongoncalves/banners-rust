mod banner;
mod out;

use banner::{FILE_TYPES, Options, PATTERNS, STYLES, THEMES};
use clap::{Parser, Subcommand};
use out::Out;
use serde_json::{Map, Value};
use std::io::IsTerminal;
use std::process::ExitCode;

const REPO_OWNER: &str = "jeffersongoncalves";
const REPO_NAME: &str = "banners-rust";

const VALID_KEYS: &[&str] = &[
    "theme",
    "style",
    "pattern",
    "fontSize",
    "packageManager",
    "packageName",
    "description",
    "md",
    "showWatermark",
    "images",
    "fileType",
    "width",
    "height",
];

/// Generate banner images using the banners.beyondco.de service.
#[derive(Parser)]
#[command(name = "banners", version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Update the Banners CLI to the latest version
    SelfUpdate {
        /// Only check for updates without installing
        #[arg(long)]
        check: bool,
    },
    /// Generate a banner image
    #[command(name = "banner:generate")]
    Generate(Box<Generate>),
    /// Initialize configuration with interactive wizard
    #[command(name = "config:init")]
    ConfigInit,
    /// Set a configuration value
    #[command(name = "config:set")]
    ConfigSet {
        /// Configuration key to set
        key: String,
        /// Value to set
        value: String,
    },
    /// Show current configuration
    #[command(name = "config:show")]
    ConfigShow,
    /// List commands
    #[command(hide = true)]
    List,
}

#[derive(clap::Args)]
struct Generate {
    /// The banner name/title
    name: String,
    /// Output file path (e.g. ./banner.png)
    output: String,
    /// Theme (light, dark)
    #[arg(long)]
    theme: Option<String>,
    /// Style (style_1, style_2)
    #[arg(long)]
    style: Option<String>,
    /// Background pattern
    #[arg(long)]
    pattern: Option<String>,
    /// Font size (e.g. 96px)
    #[arg(long = "fontSize")]
    font_size: Option<String>,
    /// Package manager text
    #[arg(long = "packageManager")]
    package_manager: Option<String>,
    /// Package name text
    #[arg(long = "packageName")]
    package_name: Option<String>,
    /// Banner description
    #[arg(long)]
    description: Option<String>,
    /// Enable markdown rendering
    #[arg(long)]
    md: bool,
    /// Show watermark
    #[arg(long = "showWatermark")]
    show_watermark: bool,
    /// Image URLs or heroicon names
    #[arg(long)]
    images: Vec<String>,
    /// Output file type (png, jpeg)
    #[arg(long = "fileType")]
    file_type: Option<String>,
    /// Resize output width in pixels (e.g. 2560)
    #[arg(long)]
    width: Option<String>,
    /// Resize output height in pixels (e.g. 1440)
    #[arg(long)]
    height: Option<String>,
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            let _ = e.print();
            // Like Symfony Console: usage errors exit 1, help/version exit 0.
            return ExitCode::from(u8::from(e.use_stderr()));
        }
    };
    let out = Out::new();
    let ok = match cli.command {
        None | Some(Command::List) => {
            summary();
            true
        }
        Some(Command::Generate(args)) => generate(&out, *args),
        Some(Command::ConfigInit) => config_init(&out),
        Some(Command::ConfigSet { key, value }) => config_set(&out, &key, &value),
        Some(Command::ConfigShow) => config_show(&out),
        Some(Command::SelfUpdate { check }) => self_update(&out, check),
    };
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Laravel Zero's command summary.
fn summary() {
    println!(
        "Banners CLI  {}\n\n  USAGE:  <command> [options] [arguments]\n\n  self-update     Update the Banners CLI to the latest version\n\n  banner:generate Generate a banner image\n\n  config:init     Initialize configuration with interactive wizard\n  config:set      Set a configuration value\n  config:show     Show current configuration",
        env!("CARGO_PKG_VERSION")
    );
}

/// Uncaught exception, as Symfony renders it (stderr, red block).
fn exception(message: &str) {
    let width = message.chars().count() + 4;
    let pad = " ".repeat(width);
    let color = std::io::stderr().is_terminal()
        && std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty());
    let paint = |s: &str| {
        if color {
            format!("\x1b[37;41m{s}\x1b[0m")
        } else {
            s.to_string()
        }
    };
    eprintln!(
        "\n{}\n{}\n{}\n",
        paint(&pad),
        paint(&format!("  {message}  ")),
        paint(&pad)
    );
}

// ---- config: ~/.banners-cli/config.json, shared with the PHP version ----

/// The PHP version's home resolution: HOME, USERPROFILE, HOMEDRIVE+HOMEPATH, cwd.
fn config_path() -> String {
    let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let home = var("HOME")
        .or_else(|| var("USERPROFILE"))
        .or_else(|| Some(var("HOMEDRIVE")? + &var("HOMEPATH")?))
        .or_else(|| {
            std::env::current_dir()
                .ok()
                .map(|d| d.display().to_string())
        })
        .unwrap_or_else(|| ".".into());
    let sep = std::path::MAIN_SEPARATOR;
    format!(
        "{}{sep}.banners-cli{sep}config.json",
        home.trim_end_matches(['/', '\\'])
    )
}

fn config_all() -> Map<String, Value> {
    std::fs::read_to_string(config_path())
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .and_then(|v| match v {
            Value::Object(o) => Some(o),
            _ => None,
        })
        .unwrap_or_default()
}

/// PHP `json_encode(..., JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES)`: 4-space indent.
fn pretty(config: &Map<String, Value>) -> String {
    let mut buf = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b"    ");
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, formatter);
    serde::Serialize::serialize(config, &mut ser).expect("JSON map serializes");
    String::from_utf8(buf).expect("JSON is UTF-8")
}

fn config_save(config: &Map<String, Value>, eol: bool) -> std::io::Result<()> {
    let path = config_path();
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut json = pretty(config);
    if eol {
        json.push_str(if cfg!(windows) { "\r\n" } else { "\n" });
    }
    std::fs::write(&path, json)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

// ---- commands ----

fn generate(out: &Out, args: Generate) -> bool {
    let mut data = config_all();
    let cli = [
        ("name", Some(args.name)),
        ("theme", args.theme),
        ("style", args.style),
        ("pattern", args.pattern),
        ("fontSize", args.font_size),
        ("packageManager", args.package_manager),
        ("packageName", args.package_name),
        ("description", args.description),
        ("md", args.md.then(|| "1".into())),
        ("showWatermark", args.show_watermark.then(|| "1".into())),
        ("fileType", args.file_type),
        ("width", args.width),
        ("height", args.height),
    ];
    // array_filter: empty options don't override the saved config.
    for (key, value) in cli {
        if let Some(v) = value.filter(|v| !v.is_empty()) {
            data.insert(key.into(), Value::String(v));
        }
    }
    if !args.images.is_empty() {
        data.insert(
            "images".into(),
            Value::Array(args.images.into_iter().map(Value::String).collect()),
        );
    }

    let options = match Options::from_map(&data) {
        Ok(o) => o,
        Err(e) => {
            exception(&e);
            return false;
        }
    };
    let base = std::env::var("BANNERS_BASE_URL")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| banner::BASE_URL.into());
    let url = options.url(base.trim_end_matches('/'));

    out.info("Generating banner...");
    out.line(&format!("  URL: {url}"));

    match banner::generate(&options, &url, &args.output) {
        Ok(()) => {
            println!();
            out.info(&format!("Banner saved to: {}", args.output));
            true
        }
        Err(e) => {
            out.error(&format!("Failed to generate banner: {e}"));
            false
        }
    }
}

fn config_init(out: &Out) -> bool {
    out.info("Banners CLI Configuration Wizard");
    println!();

    match wizard(std::path::Path::new(&config_path()).exists()) {
        Ok(None) => {
            out.info("Configuration unchanged.");
            true
        }
        Ok(Some(config)) => {
            if let Err(e) = config_save(&config, false) {
                out.error(&format!("Failed to save configuration: {e}"));
                return false;
            }
            println!();
            out.info(&format!("Configuration saved to: {}", config_path()));
            true
        }
        Err(e) => {
            out.error(&e.to_string());
            false
        }
    }
}

/// The prompts. Without a terminal every prompt takes its default, like
/// Laravel Prompts in non-interactive mode.
fn wizard(exists: bool) -> dialoguer::Result<Option<Map<String, Value>>> {
    use dialoguer::{Confirm, Input, Select, theme::ColorfulTheme};
    let tty = std::io::stdin().is_terminal() && std::io::stderr().is_terminal();
    let theme = ColorfulTheme::default();
    let confirm = |label: &str| -> dialoguer::Result<bool> {
        if !tty {
            return Ok(false);
        }
        Confirm::with_theme(&theme)
            .with_prompt(label)
            .default(false)
            .interact()
    };
    let select = |label: &str, options: &[(&str, &str)], default: &str| {
        let index = options.iter().position(|(v, _)| *v == default).unwrap_or(0);
        let chosen = if tty {
            Select::with_theme(&theme)
                .with_prompt(label)
                .items(options.iter().map(|(_, l)| *l))
                .default(index)
                .max_length(10)
                .interact()?
        } else {
            index
        };
        dialoguer::Result::Ok(Value::String(options[chosen].0.into()))
    };

    if exists && !confirm("Configuration already exists. Overwrite?")? {
        return Ok(None);
    }

    let mut config = Map::new();
    config.insert("theme".into(), select("Select theme:", THEMES, "light")?);
    config.insert("style".into(), select("Select style:", STYLES, "style_1")?);
    config.insert(
        "pattern".into(),
        select("Select background pattern:", PATTERNS, "circuitBoard")?,
    );
    let font_size: String = if tty {
        Input::with_theme(&theme)
            .with_prompt("Font size:")
            .default("96px".into())
            .allow_empty(true)
            .interact_text()?
    } else {
        "96px".into()
    };
    if !font_size.is_empty() {
        config.insert("fontSize".into(), Value::String(font_size));
    }
    config.insert(
        "md".into(),
        Value::Bool(confirm("Enable markdown rendering?")?),
    );
    config.insert(
        "showWatermark".into(),
        Value::Bool(confirm("Show watermark?")?),
    );
    config.insert(
        "fileType".into(),
        select("Default file type:", FILE_TYPES, "png")?,
    );
    Ok(Some(config))
}

/// PHP `var_export()` of a string or bool.
fn var_export(value: &Value) -> String {
    match value {
        Value::Bool(b) => b.to_string(),
        v => format!(
            "'{}'",
            banner::php_string(v)
                .replace('\\', "\\\\")
                .replace('\'', "\\'")
        ),
    }
}

fn config_set(out: &Out, key: &str, value: &str) -> bool {
    if !VALID_KEYS.contains(&key) {
        out.error(&format!("Invalid configuration key: {key}"));
        out.line(&format!("Valid keys: {}", VALID_KEYS.join(", ")));
        return false;
    }
    let value = if key == "md" || key == "showWatermark" {
        Value::Bool(banner::php_bool(&Value::String(value.into())))
    } else {
        Value::String(value.into())
    };
    let mut config = config_all();
    config.insert(key.into(), value.clone());
    if let Err(e) = config_save(&config, true) {
        out.error(&format!("Failed to save configuration: {e}"));
        return false;
    }
    out.info(&format!("Set {key} = {}", var_export(&value)));
    true
}

fn config_show(out: &Out) -> bool {
    let path = config_path();
    if !std::path::Path::new(&path).exists() {
        out.warn("No configuration found. Run \"config:init\" to create one.");
        out.line(&format!("  Expected path: {path}"));
        return true;
    }
    let config = config_all();
    let rows: Vec<Vec<String>> = VALID_KEYS
        .iter()
        .map(|key| {
            let display = match config.get(*key) {
                None | Some(Value::Null) => "(not set)".into(),
                Some(Value::Bool(b)) => b.to_string(),
                Some(Value::Array(a)) => {
                    non_empty(a.iter().map(banner::php_string).collect::<Vec<_>>())
                }
                Some(Value::Object(o)) => {
                    non_empty(o.values().map(banner::php_string).collect::<Vec<_>>())
                }
                Some(v) => banner::php_string(v),
            };
            vec![key.to_string(), display]
        })
        .collect();
    out.table(&["Key", "Value"], &rows);
    println!();
    out.line(&format!("Config file: {path}"));
    true
}

/// `implode(', ', $value) ?: '(empty)'`.
fn non_empty(items: Vec<String>) -> String {
    let joined = items.join(", ");
    if joined.is_empty() || joined == "0" {
        "(empty)".into()
    } else {
        joined
    }
}

fn self_update(out: &Out, check: bool) -> bool {
    let current = env!("CARGO_PKG_VERSION");
    out.comp_info(&format!("Current version: <comment>{current}</comment>"));

    let releases = match self_update::backends::github::Update::configure()
        .repo_owner(REPO_OWNER)
        .repo_name(REPO_NAME)
        .bin_name("banners")
        .current_version(current)
        .build()
        .and_then(|u| u.get_latest_release())
    {
        Ok(r) => r,
        Err(e) => {
            out.comp_error(&format!("Failed to fetch latest release from GitHub: {e}"));
            return false;
        }
    };
    let Some(release) = releases.latest() else {
        out.comp_error("Invalid release data from GitHub.");
        return false;
    };
    let latest = release.version().trim_start_matches('v').to_string();

    if !self_update::version::bump_is_greater(current, &latest).unwrap_or(false) {
        out.comp_info("You are already using the latest version.");
        return true;
    }
    out.comp_info(&format!(
        "A new version is available: <comment>{latest}</comment>"
    ));
    if check {
        return true;
    }

    let target = self_update::get_target();
    let ext = if cfg!(windows) { "zip" } else { "tar.gz" };
    let asset_name = format!("{REPO_NAME}-{latest}-{target}.{ext}");
    let Some(asset) = release.assets().iter().find(|a| a.name() == asset_name) else {
        out.comp_error(&format!(
            "Release asset {asset_name} not found in the latest release."
        ));
        return false;
    };

    let result = (|| -> Result<(), String> {
        let tmp = std::env::temp_dir().join(format!("banners_{}", std::process::id()));
        std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
        let archive = tmp.join(&asset_name);
        out.task("Downloading update", || {
            let mut file = std::fs::File::create(&archive).map_err(|e| e.to_string())?;
            self_update::Download::from_url(asset.download_url())
                .request_header("Accept", "application/octet-stream")
                .download_to(&mut file)
                .map_err(|e| format!("Failed to download the update: {e}"))
        })?;
        let bin = format!("banners{}", std::env::consts::EXE_SUFFIX);
        let replaced = out.task("Replacing binary", || {
            self_update::Extract::from_source(&archive)
                .extract_file(&tmp, &bin)
                .map_err(|e| format!("Failed to extract the update: {e}"))?;
            self_replace::self_replace(tmp.join(&bin))
                .map_err(|e| format!("Failed to replace the binary: {e}"))
        });
        let _ = std::fs::remove_dir_all(&tmp);
        replaced
    })();

    if let Err(e) = result {
        out.comp_error(&e);
        return false;
    }
    println!();
    out.comp_info(&format!(
        "Successfully updated to <comment>{latest}</comment>."
    ));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn var_export_like_php() {
        assert_eq!(var_export(&Value::Bool(true)), "true");
        assert_eq!(var_export(&Value::String("it's".into())), "'it\\'s'");
    }

    #[test]
    fn pretty_prints_like_php() {
        let mut m = Map::new();
        m.insert("theme".into(), Value::String("a/b".into()));
        m.insert("md".into(), Value::Bool(true));
        assert_eq!(
            pretty(&m),
            "{\n    \"theme\": \"a/b\",\n    \"md\": true\n}"
        );
    }
}
