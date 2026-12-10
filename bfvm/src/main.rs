#![forbid(unsafe_code)]

use bfvm::{
    benchmarking::{FrameClock, Profiler},
    compiler::{compile, compile_with_boundaries},
    io::Stream,
    terminal::Terminal,
    vm::{Stop, Vm},
};
use std::{
    env,
    error::Error,
    ffi::OsString,
    fs,
    io::{self, BufReader, BufWriter, IsTerminal, Write},
    path::PathBuf,
    time::Instant,
};

const USAGE: &str = "usage: bfvm [--live [--line-input | --no-mouse --sensitivity 1|2 --color]] [--raw] [--cells N] [--state PATH] [--metrics] [--frame-end HEX] [--profile REGIONS] [--quantum N] SOURCE";

#[derive(Default)]
struct Args {
    source: PathBuf,
    raw: bool,
    live: bool,
    line_input: bool,
    no_mouse: bool,
    sensitivity: Option<u8>,
    color: bool,
    metrics: bool,
    cells: Option<usize>,
    state: Option<PathBuf>,
    profile: Option<PathBuf>,
    frame_end: Vec<u8>,
    quantum: Option<u64>,
}

fn value(args: &mut impl Iterator<Item = OsString>) -> Result<OsString, Box<dyn Error>> {
    args.next().ok_or_else(|| "missing option argument".into())
}

fn number<T: std::str::FromStr>(raw: OsString) -> Result<T, Box<dyn Error>> {
    raw.to_str()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| "invalid numeric option".into())
}

fn frame_bytes(raw: OsString) -> Result<Vec<u8>, Box<dyn Error>> {
    let hex = raw.to_str().ok_or("invalid frame marker")?;
    if hex.is_empty() || hex.len() % 2 != 0 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("frame marker must consist of hexadecimal byte pairs".into());
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| Ok(u8::from_str_radix(&hex[i..i + 2], 16)?))
        .collect()
}

fn options() -> Result<Option<Args>, Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let mut result = Args::default();
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--help" | "-h") => {
                println!("{USAGE}");
                return Ok(None);
            }
            Some("--raw") => result.raw = true,
            Some("--live") => result.live = true,
            Some("--line-input") => result.line_input = true,
            Some("--no-mouse") => result.no_mouse = true,
            Some("--sensitivity") => result.sensitivity = Some(number(value(&mut args)?)?),
            Some("--color") => result.color = true,
            Some("--metrics") => result.metrics = true,
            Some("--cells") => result.cells = Some(number(value(&mut args)?)?),
            Some("--state") => result.state = Some(value(&mut args)?.into()),
            Some("--profile") => result.profile = Some(value(&mut args)?.into()),
            Some("--frame-end") => result.frame_end = frame_bytes(value(&mut args)?)?,
            Some("--quantum") => result.quantum = Some(number(value(&mut args)?)?),
            Some(s) if s.starts_with('-') => return Err(format!("unknown option {s}").into()),
            _ if result.source.as_os_str().is_empty() => result.source = arg.into(),
            _ => return Err(USAGE.into()),
        }
    }
    if result.source.as_os_str().is_empty() {
        return Err(USAGE.into());
    }
    if result
        .sensitivity
        .is_some_and(|sensitivity| !matches!(sensitivity, 1 | 2))
    {
        return Err("--sensitivity must be 1 or 2".into());
    }
    let physical_options = result.no_mouse || result.sensitivity.is_some() || result.color;
    if (!result.live && (result.line_input || physical_options))
        || ((result.line_input || result.raw) && physical_options)
    {
        return Err("keyboard and mouse options require the physical --live adapter".into());
    }
    Ok(Some(result))
}

fn execute() -> Result<(), Box<dyn Error>> {
    let Some(args) = options()? else {
        return Ok(());
    };
    let source = fs::read(args.source)?;
    let mut profile = args
        .profile
        .map(|path| -> Result<Profiler, Box<dyn Error>> {
            Ok(Profiler::parse(&fs::read_to_string(path)?)?)
        })
        .transpose()?;
    let started = Instant::now();
    let program = if let Some(profiler) = &profile {
        compile_with_boundaries(&source, &profiler.boundaries())?
    } else {
        compile(&source)?
    };
    let compile_ns = started.elapsed().as_nanos();
    let started = Instant::now();
    let mut vm = Vm::new(args.cells.unwrap_or(30_000))?;
    let init_ns = started.elapsed().as_nanos();

    let input = io::stdin();
    let output = io::stdout();
    let redraw = !args.raw && input.is_terminal() && output.is_terminal();
    if args.live {
        if args.state.is_some()
            || profile.is_some()
            || args.quantum.is_some()
            || !args.frame_end.is_empty()
        {
            return Err("--live cannot be combined with replay diagnostic options".into());
        }
        if redraw && !args.line_input {
            return bfvm::live::run_native(
                &program,
                &mut vm,
                output.lock(),
                args.metrics,
                !args.no_mouse,
                args.sensitivity.unwrap_or(1),
                args.color,
            );
        }
        if args.no_mouse || args.sensitivity.is_some() || args.color {
            return Err("physical --live options require terminal stdin and stdout".into());
        }
        return bfvm::live::run(&program, &mut vm, output.lock(), redraw, args.metrics);
    }
    let stream = Stream {
        input: BufReader::new(input.lock()),
        output: BufWriter::new(Terminal::new(output.lock(), redraw)),
    };
    let mut clock = FrameClock::new(stream, args.frame_end);
    let started = Instant::now();
    let quantum = args.quantum.unwrap_or(u64::MAX);
    let stop = if let Some(profiler) = &mut profile {
        vm.resume(&program, &mut clock, quantum, profiler)?
    } else {
        vm.resume(&program, &mut clock, quantum, &mut ())?
    };
    clock.device.output.flush()?;
    let run_ns = started.elapsed().as_nanos();
    if stop != Stop::Finished {
        return Err(format!("execution suspended: {stop:?}").into());
    }
    if let Some(path) = args.state {
        let mut out = BufWriter::new(fs::File::create(path)?);
        out.write_all(&(vm.tape.pointer() as u64).to_le_bytes())?;
        out.write_all(vm.tape.bytes())?;
        out.flush()?;
    }
    if args.metrics {
        eprintln!("compile_ns={compile_ns} init_ns={init_ns} run_ns={run_ns} source_bytes={} ir_ops={} dispatches={} source_steps={} pointer_steps={} cells_touched={} retained_bytes={}",
            program.source_len(), program.operation_count(), vm.stats.dispatches, vm.stats.source_steps, vm.stats.pointer_steps, vm.stats.highest_cell + 1, program.retained_bytes() + vm.tape.bytes().len());
        eprintln!(
            "frame_ns={}",
            clock
                .nanoseconds
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(",")
        );
    }
    if let Some(profiler) = profile {
        for (label, stats) in profiler.by_label {
            eprintln!(
                "profile|{label}|{}|{}|{}|{}|{}|{}",
                stats.source_steps,
                stats.dispatches,
                stats.entries,
                stats.nanoseconds,
                stats.touched.iter().filter(|&&visited| visited).count(),
                stats.pointer_steps
            );
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = execute() {
        eprintln!("bfvm: {error}");
        std::process::exit(1);
    }
}
