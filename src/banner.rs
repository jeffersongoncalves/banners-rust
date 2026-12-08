//! Banner options, URL building, download and resize: the PHP version's
//! BannerOptions DTO, enums and BannerService.

use serde_json::{Map, Value};
use std::io::Cursor;
use std::path::Path;
use std::time::Duration;

pub const BASE_URL: &str = "https://banners.beyondco.de";

pub const THEMES: &[(&str, &str)] = &[("light", "Light"), ("dark", "Dark")];
pub const STYLES: &[(&str, &str)] = &[("style_1", "Style 1"), ("style_2", "Style 2")];
pub const FILE_TYPES: &[(&str, &str)] = &[("png", "PNG"), ("jpeg", "JPEG")];
pub const PATTERNS: &[(&str, &str)] = &[
    ("jigsaw", "Jigsaw"),
    ("overcast", "Overcast"),
    ("formalInvitation", "Formal Invitation"),
    ("topography", "Topography"),
    ("texture", "Texture"),
    ("jupiter", "Jupiter"),
    ("architect", "Architect"),
    ("cutout", "Cutout"),
    ("hideout", "Hideout"),
    ("graphPaper", "Graph Paper"),
    ("yyy", "YYY"),
    ("squares", "Squares"),
    ("fallingTriangles", "Falling Triangles"),
    ("pianoMan", "Piano Man"),
    ("pieFactory", "Pie Factory"),
    ("dominos", "Dominos"),
    ("hexagons", "Hexagons"),
    ("charlieBrown", "Charlie Brown"),
    ("autumn", "Autumn"),
    ("temple", "Temple"),
    ("stampCollection", "Stamp Collection"),
    ("deathStar", "Death Star"),
    ("churchOnSunday", "Church on Sunday"),
    ("iLikeFood", "I Like Food"),
    ("overlappingHexagons", "Overlapping Hexagons"),
    ("fourPointStars", "Four Point Stars"),
    ("bamboo", "Bamboo"),
    ("bathroomFloor", "Bathroom Floor"),
    ("corkScrew", "Cork Screw"),
    ("happyIntersection", "Happy Intersection"),
    ("kiwi", "Kiwi"),
    ("lisbon", "Lisbon"),
    ("randomShapes", "Random Shapes"),
    ("steelBeams", "Steel Beams"),
    ("tinyCheckers", "Tiny Checkers"),
    ("waterPump", "Water Pump"),
    ("wiggle", "Wiggle"),
    ("bubbles", "Bubbles"),
    ("cage", "Cage"),
    ("connections", "Connections"),
    ("current", "Current"),
    ("diagonalStripes", "Diagonal Stripes"),
    ("flipped", "Flipped"),
    ("floatingCogs", "Floating Cogs"),
    ("glamorous", "Glamorous"),
    ("houndstooth", "Houndstooth"),
    ("leaf", "Leaf"),
    ("linesInMotion", "Lines in Motion"),
    ("lips", "Lips"),
    ("polka", "Polka"),
    ("signal", "Signal"),
    ("slantedStars", "Slanted Stars"),
    ("wallpaper", "Wallpaper"),
    ("anchorsAway", "Anchors Away"),
    ("bevelCircle", "Bevel Circle"),
    ("brickWall", "Brick Wall"),
    ("boxes", "Boxes"),
    ("circuitBoard", "Circuit Board"),
    ("chevrons", "Chevrons"),
    ("endlessClouds", "Endless Clouds"),
    ("eyes", "Eyes"),
    ("floorTile", "Floor Tile"),
    ("groovy", "Groovy"),
    ("intersectingCircles", "Intersecting Circles"),
    ("melt", "Melt"),
    ("overlappingDiamonds", "Overlapping Diamonds"),
    ("parkayFloor", "Parkay Floor"),
    ("pixelDots", "Pixel Dots"),
    ("rails", "Rails"),
    ("rain", "Rain"),
    ("skulls", "Skulls"),
    ("squaresInSquares", "Squares in Squares"),
    ("stripes", "Stripes"),
    ("ticTacToe", "Tic Tac Toe"),
    ("zigZag", "Zig Zag"),
    ("aztec", "Aztec"),
    ("bankNote", "Bank Note"),
    ("circles", "Circles"),
    ("clouds", "Clouds"),
    ("curtain", "Curtain"),
    ("diamonds", "Diamonds"),
    ("dirt", "Dirt"),
    ("fancyRectangles", "Fancy Rectangles"),
    ("food", "Food"),
    ("hexagons2", "Hexagons 2"),
    ("hive", "Hive"),
    ("moroccan", "Moroccan"),
    ("morphingDiamonds", "Morphing Diamonds"),
    ("newspaper", "Newspaper"),
    ("noise", "Noise"),
    ("plus", "Plus"),
    ("squares2", "Squares 2"),
    ("stars", "Stars"),
    ("topography2", "Topography 2"),
    ("volcano", "Volcano"),
    ("waves", "Waves"),
];

#[derive(Debug, PartialEq)]
pub struct Options {
    pub name: String,
    pub theme: String,
    pub style: String,
    pub pattern: String,
    pub font_size: String,
    pub package_manager: String,
    pub package_name: String,
    pub description: String,
    pub md: bool,
    pub show_watermark: bool,
    pub images: Vec<String>,
    pub file_type: String,
    pub width: Option<i64>,
    pub height: Option<i64>,
}

/// PHP `(string)` of a JSON scalar.
pub fn php_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(true) => "1".into(),
        Value::Bool(false) | Value::Null => String::new(),
        Value::Number(n) => n.to_string(),
        Value::Array(_) | Value::Object(_) => "Array".into(),
    }
}

/// PHP `filter_var($v, FILTER_VALIDATE_BOOLEAN)`.
pub fn php_bool(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() == Some(1.0),
        Value::String(s) => matches!(
            s.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "on" | "yes"
        ),
        _ => false,
    }
}

/// PHP `(int)` cast: leading integer, or 0.
pub fn php_int(v: &Value) -> i64 {
    match v {
        Value::Number(n) => n
            .as_i64()
            .unwrap_or_else(|| n.as_f64().unwrap_or(0.0) as i64),
        Value::Bool(b) => i64::from(*b),
        Value::String(s) => {
            let s = s.trim_start();
            let end = s
                .char_indices()
                .find(|&(i, c)| !(c.is_ascii_digit() || (i == 0 && (c == '-' || c == '+'))))
                .map_or(s.len(), |(i, _)| i);
            s[..end].parse().unwrap_or(0)
        }
        _ => 0,
    }
}

/// `Enum::from($value)`: the value must be one of the cases.
fn enum_value(
    data: &Map<String, Value>,
    key: &str,
    cases: &[(&str, &str)],
    enum_name: &str,
    default: &str,
) -> Result<String, String> {
    match data.get(key).filter(|v| !v.is_null()) {
        None => Ok(default.into()),
        Some(v) => {
            let s = php_string(v);
            if cases.iter().any(|(c, _)| *c == s) {
                Ok(s)
            } else {
                Err(format!(
                    "\"{s}\" is not a valid backing value for enum App\\Enums\\{enum_name}"
                ))
            }
        }
    }
}

impl Options {
    /// `BannerOptions::fromArray()`.
    pub fn from_map(data: &Map<String, Value>) -> Result<Self, String> {
        let get = |k: &str| data.get(k).filter(|v| !v.is_null());
        let string = |k: &str, default: &str| get(k).map_or(default.into(), php_string);
        Ok(Self {
            name: string("name", ""),
            theme: enum_value(data, "theme", THEMES, "Theme", "light")?,
            style: enum_value(data, "style", STYLES, "Style", "style_1")?,
            pattern: enum_value(data, "pattern", PATTERNS, "Pattern", "circuitBoard")?,
            font_size: string("fontSize", "96px"),
            package_manager: string("packageManager", ""),
            package_name: string("packageName", ""),
            description: string("description", ""),
            md: get("md").is_some_and(php_bool),
            show_watermark: get("showWatermark").is_some_and(php_bool),
            images: match get("images") {
                None => vec![],
                Some(Value::Array(a)) => a.iter().map(php_string).collect(),
                Some(Value::Object(o)) => o.values().map(php_string).collect(),
                Some(v) => vec![php_string(v)],
            },
            file_type: enum_value(data, "fileType", FILE_TYPES, "FileType", "png")?,
            width: get("width").map(php_int),
            height: get("height").map(php_int),
        })
    }

    /// `http_build_query()` of the banner parameters.
    pub fn query_string(&self) -> String {
        let md = if self.md { "1" } else { "0" };
        let watermark = if self.show_watermark { "1" } else { "0" };
        let mut params = vec![
            ("theme", self.theme.as_str()),
            ("style", &self.style),
            ("pattern", &self.pattern),
            ("fontSize", &self.font_size),
            ("packageManager", &self.package_manager),
            ("packageName", &self.package_name),
            ("description", &self.description),
            ("md", md),
            ("showWatermark", watermark),
        ];
        // The PHP version overwrote the same key in a loop: only the last image is sent.
        if let Some(image) = self.images.last() {
            params.push(("images", image));
        }
        params
            .iter()
            .map(|(k, v)| format!("{k}={}", encode(v, b"-_.", true)))
            .collect::<Vec<_>>()
            .join("&")
    }

    pub fn url(&self, base: &str) -> String {
        format!(
            "{base}/{}.{}?{}",
            encode(&self.name, b"-_.~", false),
            self.file_type,
            self.query_string()
        )
    }

    pub fn needs_resize(&self) -> bool {
        self.width.is_some() || self.height.is_some()
    }
}

/// PHP `urlencode` (`plus = true`, keeps `-_.`) and `rawurlencode` (keeps `-_.~`).
fn encode(s: &str, keep: &[u8], plus: bool) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || keep.contains(&b) {
            out.push(b as char);
        } else if plus && b == b' ' {
            out.push('+');
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// `BannerService::generate()`: download the banner to `output`, then resize.
pub fn generate(options: &Options, url: &str, output: &str) -> Result<(), String> {
    let path = Path::new(output);
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        if !dir.is_dir() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
    }

    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .http_status_as_error(false)
        .build()
        .into();
    let response = agent.get(url).call().map_err(|e| e.to_string())?;
    let status = response.status().as_u16();
    if status != 200 {
        return Err(format!("Failed to generate banner. HTTP status: {status}"));
    }
    let bytes = response
        .into_body()
        .with_config()
        .limit(256 * 1024 * 1024)
        .read_to_vec()
        .map_err(|e| e.to_string())?;
    std::fs::write(path, &bytes).map_err(|e| e.to_string())?;
    if bytes.is_empty() {
        return Err("Failed to save banner image. File is empty or was not created.".into());
    }

    if options.needs_resize() {
        resize(path, &bytes, options)?;
    }
    Ok(())
}

/// GD's `imagecopyresampled` equivalent: scale to width/height, keeping the
/// aspect ratio when only one side is given.
fn resize(path: &Path, bytes: &[u8], options: &Options) -> Result<(), String> {
    let format = if options.file_type == "jpeg" {
        image::ImageFormat::Jpeg
    } else {
        image::ImageFormat::Png
    };
    let source = image::load_from_memory_with_format(bytes, format)
        .map_err(|_| "Failed to read downloaded banner image for resizing.".to_string())?;
    let (sw, sh) = (i64::from(source.width()), i64::from(source.height()));
    let round = |v: f64| v.round() as i64;
    let dw = options
        .width
        .unwrap_or_else(|| round(sw as f64 * (options.height.unwrap_or(0) as f64 / sh as f64)));
    let dh = options
        .height
        .unwrap_or_else(|| round(sh as f64 * (options.width.unwrap_or(0) as f64 / sw as f64)));
    if dw <= 0 || dh <= 0 || dw > i64::from(u32::MAX) || dh > i64::from(u32::MAX) {
        return Err(format!("Invalid resize dimensions: {dw}x{dh}."));
    }
    let resized = source.resize_exact(dw as u32, dh as u32, image::imageops::FilterType::Triangle);

    let mut buf = Cursor::new(Vec::new());
    if format == image::ImageFormat::Jpeg {
        let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, 95);
        resized
            .to_rgb8()
            .write_with_encoder(encoder)
            .map_err(|e| e.to_string())?;
    } else {
        resized
            .write_to(&mut buf, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
    }
    std::fs::write(path, buf.into_inner()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn opts(v: Value) -> Options {
        Options::from_map(v.as_object().unwrap()).unwrap()
    }

    #[test]
    fn defaults() {
        let o = opts(json!({"name": "Test"}));
        assert_eq!(o.theme, "light");
        assert_eq!(o.style, "style_1");
        assert_eq!(o.pattern, "circuitBoard");
        assert_eq!(o.font_size, "96px");
        assert_eq!(o.file_type, "png");
        assert!(!o.md && !o.show_watermark && o.images.is_empty());
        assert!(!o.needs_resize());
    }

    #[test]
    fn from_map_like_php() {
        let o = opts(
            json!({"name": "B", "theme": "dark", "md": "1", "showWatermark": true,
            "images": "heroicon-o-x", "fileType": "jpeg", "width": "600px"}),
        );
        assert_eq!(o.theme, "dark");
        assert!(o.md && o.show_watermark);
        assert_eq!(o.images, vec!["heroicon-o-x"]);
        assert_eq!(o.width, Some(600));
        assert!(o.needs_resize());
    }

    #[test]
    fn rejects_unknown_enum_values() {
        let err = Options::from_map(json!({"theme": "blue"}).as_object().unwrap()).unwrap_err();
        assert_eq!(
            err,
            "\"blue\" is not a valid backing value for enum App\\Enums\\Theme"
        );
    }

    #[test]
    fn builds_the_same_url_as_php() {
        // Captured from banners-cli 1.3.0.
        let o = opts(
            json!({"name": "My Pkg ~é", "theme": "dark", "description": "Hi & bye/ok~",
            "md": true, "images": ["a", "b"]}),
        );
        assert_eq!(
            o.url(BASE_URL),
            "https://banners.beyondco.de/My%20Pkg%20~%C3%A9.png?theme=dark&style=style_1&pattern=circuitBoard&fontSize=96px&packageManager=&packageName=&description=Hi+%26+bye%2Fok%7E&md=1&showWatermark=0&images=b"
        );
    }

    #[test]
    fn php_bool_and_int() {
        assert!(php_bool(&json!("Yes")) && php_bool(&json!("on")) && php_bool(&json!(1)));
        assert!(!php_bool(&json!("no")) && !php_bool(&json!("2")));
        assert_eq!(php_int(&json!("50abc")), 50);
        assert_eq!(php_int(&json!("abc")), 0);
    }
}
