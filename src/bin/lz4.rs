//! `lz4` command-line interface, gated on the `cli` feature.
//!
//! Mirrors the upstream `lz4(1)` CLI for the subset of flags this binary
//! supports: compress/decompress/test, write to stdout, force overwrite,
//! worker selection and a numeric compression level (`-l 0..=12`). When neither `-z` nor
//! `-d`/`-t` is given, the mode is inferred from the input filename — a
//! `.lz4` extension selects decompression, anything else selects
//! compression.
//!
//! Frame preferences match the upstream `lz4` CLI defaults (and therefore
//! diverge from this crate's library defaults). The CLI chooses the smallest
//! block size that fits the input, up to 256 KiB. It uses linked blocks for larger inputs,
//! content checksum enabled, block checksum disabled, no content-size
//! field. Levels `0` and `1` use fast mode, level `2` and above use HC. See
//! `upstream/lz4/programs/lz4.1.md` for full upstream behaviour.

use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use clap::Parser;
use lz4::liblz4::{BlockChecksum, BlockMode, BlockSize, ContentChecksum};

/// Buffer size used when shuttling bytes between reader/encoder and
/// decoder/writer. Sized to match the 256 KiB upstream block size so a full
/// block is handed to `LZ4F_compressUpdate` in one call.
const COPY_BUFFER_SIZE: usize = 256 * 1024;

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

    /// Compression level, 0-12. Levels 2-12 use high compression.
    #[arg(short = 'l', long = "level", default_value_t = 0)]
    level: u32,

    /// Disable the frame content checksum, retaining block checksums.
    #[arg(long)]
    no_frame_crc: bool,

    /// Disable both block and frame content checksums.
    #[arg(long)]
    no_crc: bool,

    /// Compression workers (0 selects automatically).
    #[arg(short = 'T', long = "threads", conflicts_with = "single_thread")]
    threads: Option<u32>,

    /// Compress continuously on the caller, without job boundaries.
    #[arg(long)]
    single_thread: bool,

    /// Input file, or '-' for standard input.
    input: Option<PathBuf>,

    /// Output file. Use '-' for standard output.
    output: Option<PathBuf>,
    /// Further input files in integrity test mode.
    #[arg(requires = "test")]
    additional: Vec<PathBuf>,
}

impl Cli {
    fn workers(&self) -> u32 {
        if self.single_thread {
            return 0;
        }
        let requested = self
            .threads
            .or_else(|| std::env::var("LZ4_NBWORKERS").ok()?.parse().ok())
            .unwrap_or_default();
        if requested != 0 {
            return requested;
        }
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        cores.saturating_sub(1 + cores / 4).max(1) as u32
    }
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

    if cli.test {
        let mut failure = None;
        for path in std::iter::once(cli.input.as_deref()).chain(
            cli.output
                .iter()
                .chain(&cli.additional)
                .map(|p| Some(p.as_path())),
        ) {
            let result = open_input(path, cli.force).and_then(|mut reader| {
                decompress_concatenated(&mut reader, &mut io::sink(), cli.no_crc, cli.no_frame_crc)
            });
            if let Err(err) = result {
                eprintln!("{}: {err}", path.unwrap_or(Path::new("-")).display());
                failure = Some(err);
            }
        }
        return failure.map_or(Ok(()), Err);
    }
    let mode = mode(&cli);
    let input = cli.input.as_deref();
    let output = output_path(&cli, mode)?;
    if let Some(output) = output.as_deref() {
        if same_file(input.unwrap_or(Path::new("-")), output) {
            return Err(invalid_input("input and output refer to the same file"));
        }
    }

    match mode {
        Mode::Compress => {
            let mut reader = open_input(input, cli.force)?;
            let mut writer = create_output(output.as_deref(), cli.force)?;
            compress(
                &mut reader,
                &mut writer,
                cli.level,
                cli.workers(),
                !(cli.no_crc || cli.no_frame_crc),
            )
        }
        Mode::Decompress => {
            let mut reader = open_input(input, cli.force)?;
            let mut writer = create_output(output.as_deref(), cli.force)?;
            decompress_concatenated(&mut reader, &mut writer, cli.no_crc, cli.no_frame_crc)?;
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
/// replacing the output would also remove the input.
fn same_file(input: &Path, output: &Path) -> bool {
    #[cfg(unix)]
    let input = if input == Path::new("-") {
        Path::new("/dev/stdin")
    } else {
        input
    };
    #[cfg(not(unix))]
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
fn open_input(path: Option<&Path>, force: bool) -> io::Result<Box<dyn BufRead>> {
    if let Some(path) = path.filter(|path| *path != Path::new("-")) {
        if !force && std::fs::symlink_metadata(path)?.is_symlink() {
            return Err(invalid_input(
                "refusing symbolic link input without --force",
            ));
        }
    }

    match path {
        None => Ok(Box::new(BufReader::new(io::stdin()))),
        Some(path) if path == Path::new("-") => Ok(Box::new(BufReader::new(io::stdin()))),
        Some(path) => Ok(Box::new(BufReader::new(File::open(path)?))),
    }
}

/// Opens the output as a buffered writer. When `path` is `None`, returns
/// a writer over stdout. When `force` is `false`, refuses to overwrite an
/// existing file. Replace regular files and links without modifying their other names.
fn create_output(path: Option<&Path>, force: bool) -> io::Result<Box<dyn Write>> {
    match path {
        None => Ok(Box::new(BufWriter::new(io::stdout()))),
        Some(path) => {
            if force {
                if let Ok(meta) = std::fs::symlink_metadata(path) {
                    if meta.is_file() || meta.is_symlink() {
                        std::fs::remove_file(path)?;
                    } else {
                        return Ok(Box::new(BufWriter::new(
                            File::options().write(true).open(path)?,
                        )));
                    }
                }
            }
            let file = File::options().write(true).create_new(true).open(path)?;
            Ok(Box::new(BufWriter::new(file)))
        }
    }
}

/// Choose the smallest supported block size that holds the first read,
/// as upstream does for a single-block frame.
fn cli_block_size(size: usize) -> BlockSize {
    match size {
        0..=65_536 => BlockSize::Max64KB,
        _ => BlockSize::Max256KB,
    }
}

/// Compress a single frame, using the same first-block probe for files and pipes.
fn compress(
    reader: &mut dyn Read,
    writer: &mut dyn Write,
    level: u32,
    workers: u32,
    checksum: bool,
) -> io::Result<()> {
    let mut buffer = vec![0u8; COPY_BUFFER_SIZE];
    let mut used = 0;
    while used < buffer.len() {
        let n = read_retry(reader, &mut buffer[used..])?;
        if n == 0 {
            break;
        }
        used += n;
    }

    let mut builder = lz4::EncoderBuilder::new();
    builder
        .level(level)
        .block_size(cli_block_size(used))
        .block_mode(if used < COPY_BUFFER_SIZE {
            BlockMode::Independent
        } else {
            BlockMode::Linked
        })
        .workers(if used < COPY_BUFFER_SIZE { 0 } else { workers })
        .block_checksum(BlockChecksum::NoBlockChecksum)
        .checksum(if checksum {
            ContentChecksum::ChecksumEnabled
        } else {
            ContentChecksum::NoChecksum
        });
    if workers == 0 && used == COPY_BUFFER_SIZE {
        // Upstream saves linked history between 4 MiB updates in this mode.
        builder.input_buffer_size(BlockSize::Max4MB);
    }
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
fn decompress_concatenated(
    reader: &mut dyn BufRead,
    writer: &mut dyn Write,
    no_crc: bool,
    no_frame_crc: bool,
) -> io::Result<()> {
    let mut buffer = vec![0u8; COPY_BUFFER_SIZE];
    loop {
        match reader.fill_buf() {
            Ok([]) => return Ok(()),
            Ok(_) => {}
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(err),
        }
        let mut decoder = lz4::Decoder::new(&mut *reader)?;
        decoder.skip_checksums(no_crc, no_crc || no_frame_crc);
        decoder.progressive(true);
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

    #[test]
    fn compression_worker_options() {
        for (flag, count) in [("-T2", 2), ("--threads=4", 4), ("--single-thread", 0)] {
            assert_eq!(Cli::parse_from(["lz4", flag]).workers(), count);
        }
        assert!(Cli::parse_from(["lz4", "-T0"]).workers() > 0);
        assert!(Cli::try_parse_from(["lz4", "-T1", "--single-thread"]).is_err());
    }

    #[test]
    fn single_thread_and_one_worker_match_their_upstream_frames() {
        let input: Vec<_> = (0..4_300_031u64)
            .map(|i| (((i * i) >> 12) ^ (i % 37)) as u8 & 7)
            .collect();
        // FNV-1a of v1.12.0 -1 -c with --single-thread and -T1.
        for (workers, expected) in [(0, 0x4b04cd8a092cb132), (1, 0xf325a2b4b518badf)] {
            let mut reader = ShortReads {
                bytes: &input,
                interrupt: false,
            };
            let mut frame = Vec::new();
            compress(&mut reader, &mut frame, 1, workers, true).unwrap();
            let hash = frame.iter().fold(0xcbf29ce484222325u64, |h, &b| {
                (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
            });
            assert_eq!(hash, expected);
        }
    }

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
            (262_145, 0x50),
            (1_048_576, 0x50),
            (1_048_577, 0x50),
            (524_289, 0x50),
        ] {
            let input = vec![b'a'; len];
            let mut reader = ShortReads {
                bytes: &input,
                interrupt: false,
            };
            let mut frame = Vec::new();
            compress(&mut reader, &mut frame, 1, 2, true).unwrap();
            assert_eq!(frame[5], bd, "input length {len}");
            assert_eq!(frame[4], if len < 262_144 { 0x64 } else { 0x44 });
            let mut output = Vec::new();
            decompress_concatenated(&mut frame.as_slice(), &mut output, false, false).unwrap();
            assert_eq!(output, input);
        }
    }

    #[test]
    fn interrupted_reads_resume_between_and_within_frames() {
        let mut frames = Vec::new();
        compress(&mut &b"first"[..], &mut frames, 1, 2, true).unwrap();
        compress(&mut &b"second"[..], &mut frames, 1, 2, true).unwrap();
        let mut reader = BufReader::with_capacity(
            2,
            ShortReads {
                bytes: &frames,
                interrupt: false,
            },
        );
        let mut output = Vec::new();
        decompress_concatenated(&mut reader, &mut output, false, false).unwrap();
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
    fn test_mode_checks_every_input_and_skips_only_selected_checksums() {
        let path = std::env::temp_dir().join(format!("lz4-test-{}", std::process::id()));
        let bad = path.with_extension("bad");
        let mut frame = Vec::new();
        compress(&mut &b"content"[..], &mut frame, 1, 2, true).unwrap();
        File::create_new(&path).unwrap().write_all(&frame).unwrap();
        *frame.last_mut().unwrap() ^= 1;
        File::create_new(&bad).unwrap().write_all(&frame).unwrap();
        for flag in ["-t", "--no-frame-crc", "--no-crc"] {
            let mut args = vec![OsStr::new("lz4"), OsStr::new("-t")];
            if flag != "-t" {
                args.push(OsStr::new(flag));
            }
            args.extend([path.as_os_str(), path.as_os_str(), bad.as_os_str()]);
            assert_eq!(run(Cli::parse_from(args)).is_ok(), flag != "-t");
        }
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(bad).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn force_replaces_links_without_truncating_their_targets() {
        let path = std::env::temp_dir().join(format!("lz4-target-{}", std::process::id()));
        let alias = path.with_extension("alias");
        File::create_new(&path)
            .unwrap()
            .write_all(b"original")
            .unwrap();
        for symbolic in [true, false] {
            if symbolic {
                std::os::unix::fs::symlink(&path, &alias).unwrap();
                assert!(open_input(Some(&alias), false).is_err());
                assert!(open_input(Some(&alias), true).is_ok());
            } else {
                std::fs::hard_link(&path, &alias).unwrap();
            }
            create_output(Some(&alias), true)
                .unwrap()
                .write_all(b"new")
                .unwrap();
            assert_eq!(std::fs::read(&path).unwrap(), b"original");
            assert_eq!(std::fs::read(&alias).unwrap(), b"new");
            std::fs::remove_file(&alias).unwrap();
        }
        std::fs::remove_file(path).unwrap();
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
