//! Headless native benchmark and captures from the production rasterizer.
#![forbid(unsafe_code)]

#[path = "../bfvm/src/compiler.rs"]
mod compiler;
#[path = "../bfvm/src/diagnostics.rs"]
mod diagnostics;
#[path = "../bfsdl/src/hybrid.rs"]
mod hybrid;
#[path = "../bfvm/src/io.rs"]
mod io;
#[path = "../bfvm/src/ir.rs"]
mod ir;
#[path = "../bfsdl/src/materials.rs"]
mod materials;
#[path = "../bfvm/src/memory.rs"]
mod memory;
#[path = "../bfvm/src/optimizer.rs"]
mod optimizer;
#[path = "../bfvm/src/parser.rs"]
mod parser;
#[path = "../bfvm/src/vm.rs"]
mod vm;

use font8x8::{UnicodeFonts, BASIC_FONTS};
use std::{collections::VecDeque, error::Error, fs, path::Path, time::Instant};

#[derive(Default)]
struct Pipe {
    input: VecDeque<u8>,
    output: Vec<u8>,
    first_output: Option<Instant>,
}

impl io::Device for Pipe {
    fn input(&mut self) -> std::io::Result<io::Input> {
        Ok(self
            .input
            .pop_front()
            .map_or(io::Input::Pending, io::Input::Byte))
    }

    fn output(&mut self, byte: u8) -> std::io::Result<()> {
        if self.output.is_empty() {
            self.first_output = Some(Instant::now());
        }
        self.output.push(byte);
        Ok(())
    }
}

fn measure(label: &str, values: &mut [u128]) {
    values.sort_unstable();
    let middle = values.len() / 2;
    let median = if values.len() % 2 == 0 {
        (values[middle - 1] + values[middle]) / 2
    } else {
        values[middle]
    };
    println!(
        "{label}_median_ns={median} {label}_p95_ns={} {label}_max_ns={}",
        values[(values.len() * 95).div_ceil(100) - 1],
        values[values.len() - 1]
    );
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().collect();
    if !(5..=6).contains(&args.len()) {
        return Err(
            "usage: visual_benchmark SOURCE classic|160|240|320 FRAMES CAPTURE.ppm|- [REPLAY]"
                .into(),
        );
    }
    let classic = args[2] == "classic";
    let width = match args[2].as_str() {
        "classic" | "160" => 160,
        "240" => 240,
        "320" => 320,
        _ => return Err("unsupported resolution".into()),
    };
    let size = (width, width * 5 / 8);
    let count: usize = args[3].parse()?;
    if count == 0 {
        return Err("FRAMES must be positive".into());
    }
    let code = fs::read(&args[1])?;
    let start = Instant::now();
    let program = compiler::compile(&code)?;
    let compile_ns = start.elapsed().as_nanos();
    let mut vm = vm::Vm::new(30_000)?;
    let mut pipe = Pipe::default();
    pipe.input.extend([135, 1]);
    if let Some(replay) = args.get(5) {
        pipe.input.extend(fs::read(replay)?);
    }
    vm.run(&program, &mut pipe)?;
    let mut buffer = Vec::new();
    let options = hybrid::Options {
        minimap: true,
        effects: true,
        monochrome: false,
    };
    let (mut update, mut render, mut decode, mut raster, mut total) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut payload = 0;
    let (mut projection, mut protocol) = (Vec::new(), Vec::new());
    for _ in 0..count {
        let frame_started = Instant::now();
        pipe.input.extend([128, 2]);
        vm.run(&program, &mut pipe)?;
        update.push(frame_started.elapsed().as_nanos());
        let started = Instant::now();
        pipe.first_output = None;
        pipe.input.push_back(133);
        vm.run(&program, &mut pipe)?;
        let generated = Instant::now();
        render.push(generated.duration_since(started).as_nanos());
        if let Some(first) = pipe.first_output {
            projection.push(first.duration_since(started).as_nanos());
            protocol.push(generated.duration_since(first).as_nanos());
        }
        payload = pipe.output.len();
        if !classic {
            let started = Instant::now();
            let frame = hybrid::decode(&pipe.output)?;
            decode.push(started.elapsed().as_nanos());
            let started = Instant::now();
            hybrid::compose(&frame, size, options, &mut buffer, |ch| BASIC_FONTS.get(ch));
            raster.push(started.elapsed().as_nanos());
        }
        pipe.output.clear();
        total.push(frame_started.elapsed().as_nanos());
    }
    println!("frames={count} compile_ns={compile_ns} source_bytes={} retained_vm_bytes={} payload_bytes={payload}",
             code.len(), program.retained_bytes() + vm.tape.bytes().len());
    measure("simulation", &mut update);
    measure("render_and_protocol", &mut render);
    measure("brainfuck_projection", &mut projection);
    measure("brainfuck_protocol", &mut protocol);
    if !classic {
        measure("decode", &mut decode);
        measure("raster", &mut raster);
        if args[4] != "-" {
            let mut ppm = format!("P6\n{} {}\n255\n", size.0, size.1).into_bytes();
            ppm.extend(buffer);
            fs::write(Path::new(&args[4]), ppm)?;
        }
    }
    measure("total", &mut total);
    Ok(())
}
