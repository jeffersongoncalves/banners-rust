![banners-rust](banners/banners-rust.png)

# banners-rust

Generate banner images for your projects with the [banners.beyondco.de](https://banners.beyondco.de/) service from the terminal. Save your default theme, style and pattern once, override anything per banner, and optionally resize the result. One native `banners` binary.

```console
> banners banner:generate "My Project" ./banner.png --theme=dark --description="A great package"
Generating banner...
  URL: https://banners.beyondco.de/My%20Project.png?theme=dark&style=style_1&pattern=circuitBoard&fontSize=96px&packageManager=&packageName=&description=A+great+package&md=0&showWatermark=0

Banner saved to: ./banner.png
```

It replaces [banners-cli](https://github.com/jeffersongoncalves/banners-cli), the PHP version: same command, same config file, no runtime to install (and no `php-gd` needed for resizing).

## Install

**Scoop**

```console
scoop bucket add banners-rust https://github.com/jeffersongoncalves/banners-rust
scoop install banners-rust
```

**winget**

```console
winget install JeffersonGoncalves.BannersRust
```

**Cargo**

```console
cargo install jeffersongoncalves-banners-rust
```

**Download**: grab the archive for your machine from [Releases](https://github.com/jeffersongoncalves/banners-rust/releases) (`x86_64-pc-windows-msvc` for most PCs, `aarch64-pc-windows-msvc` for ARM) and put `banners.exe` in a folder on your `PATH`. Linux (static musl) and macOS builds are there too.

Coming from banners-cli? Run `composer global remove jeffersongoncalves/banners-cli` first so the two `banners` commands don't clash. Your `~/.banners-cli/config.json` keeps working.

## Commands

### `banner:generate`: generate a banner

```console
banners banner:generate "My Project" ./banner.png
banners banner:generate "My Project" ./banner.png \
  --theme=dark \
  --style=style_2 \
  --pattern=texture \
  --fontSize=72px \
  --packageManager="composer require" \
  --packageName="vendor/package" \
  --description="A great PHP package" \
  --md \
  --showWatermark \
  --fileType=png \
  --width=1200
```

| Option | Values | Default |
|--------|--------|---------|
| `--theme` | `light`, `dark` | `light` |
| `--style` | `style_1`, `style_2` | `style_1` |
| `--pattern` | 90+ hero-patterns (e.g. `texture`, `topography`, `circuitBoard`) | `circuitBoard` |
| `--fontSize` | CSS size (e.g. `96px`, `72px`) | `96px` |
| `--packageManager` | any text | _(empty)_ |
| `--packageName` | any text | _(empty)_ |
| `--description` | any text | _(empty)_ |
| `--md` | flag: render markdown | off |
| `--showWatermark` | flag | off |
| `--images` | image URL or heroicon name (repeatable; the service uses the last one) | _(empty)_ |
| `--fileType` | `png`, `jpeg` | `png` |
| `--width` | resize the output to this width in pixels | _(no resize)_ |
| `--height` | resize the output to this height in pixels | _(no resize)_ |

With only `--width` or only `--height` the other side follows the aspect ratio. The output folder is created if it doesn't exist.

### `config:init`: interactive wizard

```console
banners config:init
```

Asks for theme, style, pattern, font size, markdown, watermark and file type. Without a terminal (piped/CI) it saves the defaults.

### `config:set`: set one value

```console
banners config:set theme dark
banners config:set pattern texture
banners config:set fontSize 72px
banners config:set md true
```

Valid keys: `theme`, `style`, `pattern`, `fontSize`, `packageManager`, `packageName`, `description`, `md`, `showWatermark`, `images`, `fileType`, `width`, `height`.

### `config:show`: view the config

```console
banners config:show
```

### `self-update`: update the binary

```console
banners self-update           # download the latest release and replace banners
banners self-update --check   # only check
```

If you installed with Scoop, winget or Cargo, update through them instead so they keep track of the version.

## Configuration

Defaults live in `~/.banners-cli/config.json` (the same file the PHP version used; home is `HOME`, then `USERPROFILE`). Command-line options always override config values.

## Exit codes

| Code | |
|------|--|
| 0 | success |
| 1 | download/save failure, invalid option value or config key, or a usage error |

Colours are on in a terminal; `NO_COLOR=1` turns them off.

## Development

```console
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release      # target/release/banners(.exe)
```

Tests point `BANNERS_BASE_URL` at a local mock server instead of banners.beyondco.de.

Releases: bump `version` in `Cargo.toml`, commit, then push a tag with the same version (`git tag 0.2.0 && git push origin 0.2.0`). The workflow builds every target, publishes the release with all archives, and updates the Scoop manifest.

## License

MIT. See [LICENSE.md](LICENSE.md).
