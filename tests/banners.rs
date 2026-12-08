use mockito::{Matcher, Server};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

fn home() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "banners-rust-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn banners(home: &Path, base: &str, args: &[&str]) -> Run {
    let out = Command::new(env!("CARGO_BIN_EXE_banners"))
        .args(args)
        .env("HOME", home)
        .env("BANNERS_BASE_URL", base)
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    Run {
        code: out.status.code().unwrap(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn config_file(home: &Path) -> PathBuf {
    home.join(".banners-cli").join("config.json")
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let img = image::RgbaImage::new(width, height);
    let mut buf = std::io::Cursor::new(Vec::new());
    img.write_to(&mut buf, image::ImageFormat::Png).unwrap();
    buf.into_inner()
}

#[test]
fn generates_a_banner() {
    let home = home();
    let mut server = Server::new();
    let mock = server
        .mock("GET", "/Test%20Banner.png")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("theme".into(), "light".into()),
            Matcher::UrlEncoded("pattern".into(), "circuitBoard".into()),
            Matcher::UrlEncoded("md".into(), "0".into()),
        ]))
        .with_body("fake-image-data")
        .create();
    let output = home.join("nested").join("banner.png");

    let run = banners(
        &home,
        &server.url(),
        &["banner:generate", "Test Banner", output.to_str().unwrap()],
    );
    mock.assert();
    assert_eq!(run.code, 0, "{}", run.stdout);
    assert!(run.stdout.starts_with("Generating banner...\n  URL: "));
    assert!(
        run.stdout
            .contains(&format!("\nBanner saved to: {}\n", output.display()))
    );
    assert_eq!(std::fs::read(&output).unwrap(), b"fake-image-data");
}

#[test]
fn options_override_the_saved_config() {
    let home = home();
    let mut server = Server::new();
    let mock = server
        .mock("GET", "/My%20Project.jpeg")
        .match_query(Matcher::AllOf(vec![
            Matcher::UrlEncoded("theme".into(), "dark".into()),
            Matcher::UrlEncoded("style".into(), "style_2".into()),
            Matcher::UrlEncoded("fontSize".into(), "72px".into()),
            Matcher::UrlEncoded("packageManager".into(), "composer require".into()),
            Matcher::UrlEncoded("md".into(), "1".into()),
            Matcher::UrlEncoded("showWatermark".into(), "1".into()),
            Matcher::UrlEncoded("images".into(), "b".into()),
        ]))
        .with_body("jpeg")
        .create();
    assert_eq!(banners(&home, "", &["config:set", "theme", "dark"]).code, 0);
    banners(&home, "", &["config:set", "fontSize", "48px"]);
    banners(&home, "", &["config:set", "fileType", "jpeg"]);
    let output = home.join("b.jpeg");

    let run = banners(
        &home,
        &server.url(),
        &[
            "banner:generate",
            "My Project",
            output.to_str().unwrap(),
            "--style=style_2",
            "--fontSize",
            "72px",
            "--packageManager=composer require",
            "--theme=",
            "--md",
            "--showWatermark",
            "--images=a",
            "--images=b",
        ],
    );
    mock.assert();
    assert_eq!(run.code, 0, "{}", run.stdout);
}

#[test]
fn resizes_keeping_the_aspect_ratio() {
    let home = home();
    let mut server = Server::new();
    server
        .mock("GET", Matcher::Any)
        .with_body(png(200, 100))
        .create();
    let output = home.join("r.png");

    let run = banners(
        &home,
        &server.url(),
        &[
            "banner:generate",
            "R",
            output.to_str().unwrap(),
            "--width=50",
        ],
    );
    assert_eq!(run.code, 0, "{}", run.stdout);
    let img = image::open(&output).unwrap();
    assert_eq!((img.width(), img.height()), (50, 25));
}

#[test]
fn reports_http_failures() {
    let home = home();
    let mut server = Server::new();
    server.mock("GET", Matcher::Any).with_status(500).create();

    let run = banners(
        &home,
        &server.url(),
        &[
            "banner:generate",
            "Fail",
            home.join("f.png").to_str().unwrap(),
        ],
    );
    assert_eq!(run.code, 1);
    assert!(
        run.stdout
            .contains("Failed to generate banner: Failed to generate banner. HTTP status: 500"),
        "{}",
        run.stdout
    );
}

#[test]
fn rejects_an_unknown_theme() {
    let home = home();
    let run = banners(
        &home,
        "",
        &["banner:generate", "x", "x.png", "--theme=blue"],
    );
    assert_eq!(run.code, 1);
    assert!(
        run.stderr
            .contains("\"blue\" is not a valid backing value for enum App\\Enums\\Theme")
    );
    assert!(run.stdout.is_empty());
}

#[test]
fn sets_and_shows_config() {
    let home = home();
    let run = banners(&home, "", &["config:show"]);
    assert_eq!(run.code, 0);
    assert!(
        run.stdout
            .starts_with("No configuration found. Run \"config:init\" to create one.\n")
    );

    let run = banners(&home, "", &["config:set", "theme", "dark"]);
    assert_eq!(run.stdout, "Set theme = 'dark'\n");
    let run = banners(&home, "", &["config:set", "md", "yes"]);
    assert_eq!(run.stdout, "Set md = true\n");
    let eol = if cfg!(windows) { "\r\n" } else { "\n" };
    assert_eq!(
        std::fs::read_to_string(config_file(&home)).unwrap(),
        format!("{{\n    \"theme\": \"dark\",\n    \"md\": true\n}}{eol}")
    );

    let run = banners(&home, "", &["config:show"]);
    assert!(
        run.stdout.contains("| theme          | dark      |\n"),
        "{}",
        run.stdout
    );
    assert!(run.stdout.contains("| md             | true      |\n"));
    assert!(run.stdout.contains("| style          | (not set) |\n"));
}

#[test]
fn rejects_an_invalid_config_key() {
    let home = home();
    let run = banners(&home, "", &["config:set", "invalidKey", "x"]);
    assert_eq!(run.code, 1);
    assert_eq!(
        run.stdout,
        "Invalid configuration key: invalidKey\nValid keys: theme, style, pattern, fontSize, packageManager, packageName, description, md, showWatermark, images, fileType, width, height\n"
    );
}

#[test]
fn init_without_a_terminal_saves_the_defaults() {
    let home = home();
    let run = banners(&home, "", &["config:init"]);
    assert_eq!(run.code, 0);
    assert!(run.stdout.starts_with("Banners CLI Configuration Wizard\n"));
    assert_eq!(
        std::fs::read_to_string(config_file(&home)).unwrap(),
        "{\n    \"theme\": \"light\",\n    \"style\": \"style_1\",\n    \"pattern\": \"circuitBoard\",\n    \"fontSize\": \"96px\",\n    \"md\": false,\n    \"showWatermark\": false,\n    \"fileType\": \"png\"\n}"
    );

    let run = banners(&home, "", &["config:init"]);
    assert!(run.stdout.contains("Configuration unchanged."));
}

#[test]
fn lists_every_command() {
    let run = banners(&home(), "", &[]);
    assert_eq!(run.code, 0);
    for cmd in [
        "self-update",
        "banner:generate",
        "config:init",
        "config:set",
        "config:show",
    ] {
        assert!(run.stdout.contains(&format!("  {cmd}")), "{}", run.stdout);
    }
}

#[test]
fn missing_argument_exits_1() {
    assert_eq!(banners(&home(), "", &["banner:generate"]).code, 1);
}
