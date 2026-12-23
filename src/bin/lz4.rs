//! `lz4` command-line interface, gated on the `cli` feature.
//!
//! Mirrors the upstream `lz4(1)` CLI for the subset of flags this binary
//! supports: compress/decompress/test, write to stdout, force overwrite,
//! and a numeric compression level (`-l 0..=12`). When neither `-z` nor
//! `-d`/`-t` is given, the mode is inferred from the input filename — a
//! `.lz4` extension selects decompression, anything else selects
//! compression.
//!
//! Frame preferences match the upstream `lz4` CLI defaults (and therefore
//! diverge from this crate's library defaults). The CLI chooses the smallest
//! block size that fits the input, up to 4 MiB. It uses independent blocks,
//! content checksum enabled, block checksum disabled, no content-size
//! field, and a level-to-mode remap where levels `0`, `1`, `2` use fast
//! mode and level `3+` uses HC. See `CLAUDE.md` and
//! `upstream/lz4/programs/lz4.1.md` for full upstream behaviour.

use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use clap::Parser;
use lz4::liblz4::{BlockChecksum, BlockMode, BlockSize, ContentChecksum};

/// Buffer size used when shuttling bytes between reader/encoder and
/// decoder/writer. Sized to match the 4 MiB upstream block size so a full
/// block is handed to `LZ4F_compressUpdate` in one call.
const COPY_BUFFER_SIZE: usize = 4 * 1024 * 1024;

/// Parsed command-line arguments. See the module-level docs for the
/// upstream CLI subset this struct models.
#[derive(Debug, Parser)]
#[command(name = "lz4")]
#[command(about = "Compress or decompress .lz4 files")]
struct Cli {
    /// Decompress input.
    #[arg(short = 'd', long = "decompress", conflicts_with = "compress")]
    decompress: bool,

    /// Compress input.
    #[arg(short = 'z', long = "compress")]
    compress: bool,

    /// Test compressed input integrity without writing decoded output.
    #[arg(short = 't', long = "test", conflicts_with = "compress")]
    test: bool,

    /// Write to standard output.
    #[arg(short = 'c', long = "stdout")]
    stdout: bool,

    /// Overwrite output files.
    #[arg(short = 'f', long = "force")]
    force: bool,

    /// Compression level, 0-12. Levels 3-12 use high compression.
    #[arg(short = 'l', long = "level", default_value_t = 0)]
    level: u32,

    /// Input file, or '-' for standard input.
    input: Option<PathBuf>,

    /// Output file. Use '-' for standard output.
    output: Option<PathBuf>,
}

/// Operating mode selected from the CLI flags and/or input filename.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mode {
    Compress,
    Decompress,
}

/// CLI entry point. Parses arguments, dispatches to [`run`], and exits
/// with status 1 (printing the error to stderr) on failure.
fn main() {
    if let Err(err) = run(Cli::parse()) {
        eprintln!("lz4: {err}");
        std::process::exit(1);
    }
}

/// Validates arguments, opens input/output, and dispatches to [`compress`]
/// or [`decompress_concatenated`] based on the selected [`Mode`].
fn run(cli: Cli) -> io::Result<()> {
    if cli.level > 12 {
        return Err(invalid_input("compression level must be between 0 and 12"));
    }

    let mode = mode(&cli);
    let input = cli.input.as_deref();
    let output = output_path(&cli, mode)?;
    if let (Some(input), Some(output)) = (input, output.as_deref()) {
        if same_file(input, output) {
            return Err(invalid_input("input and output refer to the same file"));
        }
    }

    match mode {
        Mode::Compress => {
            let mut reader = open_input(input)?;
            let mut writer = create_output(output.as_deref(), cli.force)?;
            compress(&mut reader, &mut writer, cli.level)
        }
        Mode::Decompress if cli.test => {
            let mut reader = open_input(input)?;
            decompress_concatenated(&mut reader, &mut io::sink())
        }
        Mode::Decompress => {
            let mut reader = open_input(input)?;
            let mut writer = create_output(output.as_deref(), cli.force)?;
            decompress_concatenated(&mut reader, &mut writer)?;
            writer.flush()
        }
    }
}

/// Chooses [`Mode::Compress`] or [`Mode::Decompress`] from the CLI flags,
/// falling back to a `.lz4`-extension probe of the input filename when
/// neither `-z` nor `-d`/`-t` was supplied.
fn mode(cli: &Cli) -> Mode {
    if cli.compress {
        return Mode::Compress;
    }
    if cli.decompress || cli.test {
        return Mode::Decompress;
    }
    match cli.input.as_deref() {
        Some(path) if path != Path::new("-") && path.extension() == Some(OsStr::new("lz4")) => {
            Mode::Decompress
        }
        _ => Mode::Compress,
    }
}

/// Resolves the output file path. Returns `Ok(None)` to indicate stdout
/// (for `-c`, explicit `-` output, or `-t` test mode) and otherwise infers
/// a path by appending `.lz4` (compress) or stripping it (decompress)
/// when no explicit output was provided.
fn output_path(cli: &Cli, mode: Mode) -> io::Result<Option<PathBuf>> {
    if cli.test {
        return Ok(None);
    }
    if cli.stdout || cli.output.as_deref() == Some(Path::new("-")) {
        return Ok(None);
    }
    if let Some(output) = &cli.output {
        return Ok(Some(output.clone()));
    }

    let Some(input) = &cli.input else {
        return Err(invalid_input("missing output path when reading from stdin"));
    };
    if input == Path::new("-") {
        return Err(invalid_input("missing output path when reading from stdin"));
    }

    match mode {
        Mode::Compress => {
            let mut out = input.as_os_str().to_os_string();
            out.push(".lz4");
            Ok(Some(PathBuf::from(out)))
        }
        Mode::Decompress => strip_lz4_suffix(input).map(Some),
    }
}

/// Strips a trailing `.lz4` extension to produce the implicit
/// decompression output name, or returns an error if the input does not
/// end in `.lz4`.
fn strip_lz4_suffix(input: &Path) -> io::Result<PathBuf> {
    if input.extension() != Some(OsStr::new("lz4")) {
        return Err(invalid_input(
            "cannot infer output name for decompression; pass an output path",
        ));
    }
    Ok(input.with_extension(""))
}

/// Returns `true` when `input` and `output` name the same existing file, so
/// opening the output (which truncates with `-f`) would destroy the input.
fn same_file(input: &Path, output: &Path) -> bool {
    if input == Path::new("-") {
        return false;
    }
    let (Ok(a), Ok(b)) = (std::fs::metadata(input), std::fs::metadata(output)) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        a.dev() == b.dev() && a.ino() == b.ino()
    }
    #[cfg(not(unix))]
    {
        let _ = (a, b);
        match (std::fs::canonicalize(input), std::fs::canonicalize(output)) {
            (Ok(x), Ok(y)) => x == y,
            _ => false,
        }
    }
}

/// Opens the input as a buffered reader, falling back to stdin when the
/// path is `None` or `-`.
fn open_input(path: Option<&Path>) -> io::Result<Box<dyn BufRead>> {
    match path {
        None => Ok(Box::new(BufReader::new(io::stdin()))),
        Some(path) if path == Path::new("-") => Ok(Box::new(BufReader::new(io::stdin()))),
        Some(path) => Ok(Box::new(BufReader::new(File::open(path)?))),
    }
}

/// Opens the output as a buffered writer. When `path` is `None`, returns
/// a writer over stdout. When `force` is `false`, refuses to overwrite an
/// existing file (`create_new`); when `true`, truncates any existing file.
fn create_output(path: Option<&Path>, force: bool) -> io::Result<Box<dyn Write>> {
    match path {
        None => Ok(Box::new(BufWriter::new(io::stdout()))),
        Some(path) => {
            let file = File::options()
                .write(true)
                .create_new(!force)
                .create(force)
                .truncate(force)
                .open(path)?;
            Ok(Box::new(BufWriter::new(file)))
        }
    }
}

/// Choose the smallest supported block size that holds the first read,
/// as upstream does for a single-block frame.
fn cli_block_size(size: usize) -> BlockSize {
    match size {
        0..=65_536 => BlockSize::Max64KB,
        65_537..=262_144 => BlockSize::Max256KB,
        262_145..=1_048_576 => BlockSize::Max1MB,
        _ => BlockSize::Max4MB,
    }
}

/// Compress a single frame, using the same first-block probe for files and pipes.
fn compress(reader: &mut dyn Read, writer: &mut dyn Write, level: u32) -> io::Result<()> {
    let mut buffer = vec![0u8; COPY_BUFFER_SIZE];
    let mut used = 0;
    while used < buffer.len() {
        let n = read_retry(reader, &mut buffer[used..])?;
        if n == 0 {
            break;
        }
        used += n;
    }

    // Match the system lz4 1.9.4 CLI's fast-mode mapping at levels 0 through 2.
    let effective_level = if level < 3 { 0 } else { level };
    let mut builder = lz4::EncoderBuilder::new();
    builder
        .level(effective_level)
        .block_size(cli_block_size(used))
        .block_mode(BlockMode::Independent)
        .block_checksum(BlockChecksum::NoBlockChecksum)
        .checksum(ContentChecksum::ChecksumEnabled);
    let mut encoder = builder.build(writer)?;
    encoder.write_all(&buffer[..used])?;
    if used == buffer.len() {
        copy_large(reader, &mut encoder, &mut buffer)?;
    }
    let (writer, result) = encoder.finish();
    result?;
    writer.flush()
}

/// Decompresses one or more concatenated `.lz4` frames from `reader`,
/// emitting the decompressed bytes to `writer`. Stops cleanly when the
/// reader reports EOF between frames.
fn decompress_concatenated(reader: &mut dyn BufRead, writer: &mut dyn Write) -> io::Result<()> {
    let mut buffer = vec![0u8; COPY_BUFFER_SIZE];
    loop {
        match reader.fill_buf() {
            Ok([]) => return Ok(()),
            Ok(_) => {}
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(err),
        }
        let mut decoder = lz4::Decoder::new(&mut *reader)?;
        copy_large(&mut decoder, writer, &mut buffer)?;
        let (_, result) = decoder.finish();
        result?;
    }
}

fn read_retry(reader: &mut dyn Read, buffer: &mut [u8]) -> io::Result<usize> {
    loop {
        match reader.read(buffer) {
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            result => return result,
        }
    }
}

/// Reuse the initial staging buffer across blocks and concatenated frames.
fn copy_large(reader: &mut dyn Read, writer: &mut dyn Write, buffer: &mut [u8]) -> io::Result<()> {
    loop {
        let n = read_retry(reader, buffer)?;
        if n == 0 {
            return Ok(());
        }
        writer.write_all(&buffer[..n])?;
    }
}

/// Builds an [`io::ErrorKind::InvalidInput`] error with a static message.
fn invalid_input(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct ShortReads<'a> {
        bytes: &'a [u8],
        interrupt: bool,
    }

    impl Read for ShortReads<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.interrupt = !self.interrupt;
            if self.interrupt {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let n = buf.len().min(4093);
            self.bytes.read(&mut buf[..n])
        }
    }

    #[test]
    fn short_reads_select_upstream_block_sizes() {
        for (len, bd) in [
            (0, 0x40),
            (65_536, 0x40),
            (65_537, 0x50),
            (262_144, 0x50),
            (262_145, 0x60),
            (1_048_576, 0x60),
            (1_048_577, 0x70),
            (COPY_BUFFER_SIZE + 1, 0x70),
        ] {
            let input = vec![b'a'; len];
            let mut reader = ShortReads {
                bytes: &input,
                interrupt: false,
            };
            let mut frame = Vec::new();
            compress(&mut reader, &mut frame, 1).unwrap();
            assert_eq!(frame[5], bd, "input length {len}");
            let mut output = Vec::new();
            decompress_concatenated(&mut frame.as_slice(), &mut output).unwrap();
            assert_eq!(output, input);
        }
    }

    #[test]
    fn interrupted_reads_resume_between_and_within_frames() {
        let mut frames = Vec::new();
        compress(&mut &b"first"[..], &mut frames, 1).unwrap();
        compress(&mut &b"second"[..], &mut frames, 1).unwrap();
        let mut reader = BufReader::with_capacity(
            2,
            ShortReads {
                bytes: &frames,
                interrupt: false,
            },
        );
        let mut output = Vec::new();
        decompress_concatenated(&mut reader, &mut output).unwrap();
        assert_eq!(output, b"firstsecond");
    }

    #[cfg(unix)]
    #[test]
    fn implicit_output_preserves_non_utf8_filename() {
        use std::os::unix::ffi::OsStrExt;
        let input = Path::new(OsStr::from_bytes(b"data-\xff.lz4"));
        assert_eq!(
            strip_lz4_suffix(input).unwrap().as_os_str().as_bytes(),
            b"data-\xff"
        );
    }

    #[test]
    fn force_preserves_input_when_output_is_the_same_file() {
        let path = std::env::temp_dir().join(format!("lz4-cli-{}", std::process::id()));
        let mut file = File::create_new(&path).unwrap();
        file.write_all(b"preserve me").unwrap();
        drop(file);
        let check = |output: &Path| {
            let cli = Cli::parse_from([
                OsStr::new("lz4"),
                OsStr::new("-f"),
                path.as_os_str(),
                output.as_os_str(),
            ]);
            assert_eq!(run(cli).unwrap_err().kind(), io::ErrorKind::InvalidInput);
            assert_eq!(std::fs::read(&path).unwrap(), b"preserve me");
        };
        check(&path);
        #[cfg(unix)]
        {
            let alias = path.with_extension("alias");
            std::fs::hard_link(&path, &alias).unwrap();
            check(&alias);
            std::fs::remove_file(alias).unwrap();
        }
        std::fs::remove_file(path).unwrap();
    }
}
