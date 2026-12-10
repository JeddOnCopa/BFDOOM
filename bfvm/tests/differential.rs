use bfvm::{
    benchmarking::FrameClock,
    compiler::compile,
    io::Stream,
    vm::{Stop, Vm},
};
use std::{
    fs,
    io::{Cursor, Read},
    time::Instant,
};

fn field(reader: &mut Cursor<Vec<u8>>) -> Vec<u8> {
    let mut size = [0; 8];
    reader.read_exact(&mut size).unwrap();
    let mut bytes = vec![0; usize::try_from(u64::from_le_bytes(size)).unwrap()];
    reader.read_exact(&mut bytes).unwrap();
    bytes
}

#[test]
#[ignore = "requires a generated Python reference bundle"]
fn independent_python_reference_bundle() {
    let file = std::env::var_os("BFVM_CASES").expect("BFVM_CASES must name the reference bundle");
    let mut bundle = Cursor::new(fs::read(file).unwrap());
    while bundle.position() < bundle.get_ref().len() as u64 {
        let name = String::from_utf8(field(&mut bundle)).unwrap();
        let source = field(&mut bundle);
        let input = field(&mut bundle);
        let expected_output = field(&mut bundle);
        let expected_state = field(&mut bundle);
        let started = Instant::now();
        let program = compile(&source).unwrap();
        let compile_ns = started.elapsed().as_nanos();
        let started = Instant::now();
        let mut vm = Vm::new(expected_state.len() - 8).unwrap();
        let init_ns = started.elapsed().as_nanos();
        let stream = Stream {
            input: Cursor::new(input),
            output: Vec::new(),
        };
        let marker = std::env::var("BFVM_FRAME_END").map_or_else(
            |_| b"X quit\n".to_vec(),
            |hex| {
                assert_eq!(hex.len() % 2, 0);
                (0..hex.len())
                    .step_by(2)
                    .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap())
                    .collect()
            },
        );
        let mut clock = FrameClock::new(stream, marker);
        let started = Instant::now();
        assert_eq!(vm.run(&program, &mut clock).unwrap(), Stop::Finished);
        let run_ns = started.elapsed().as_nanos();
        assert_eq!(clock.device.output, expected_output, "{name}: output");
        assert_eq!(
            &(vm.tape.pointer() as u64).to_le_bytes(),
            &expected_state[..8],
            "{name}: pointer"
        );
        assert_eq!(vm.tape.bytes(), &expected_state[8..], "{name}: tape");
        println!("native|{name}|compile_ns={compile_ns} init_ns={init_ns} run_ns={run_ns} ir_ops={} dispatches={} source_steps={} pointer_steps={} cells_touched={} retained_bytes={}|{}",
                 program.operation_count(), vm.stats.dispatches, vm.stats.source_steps,
                 vm.stats.pointer_steps, vm.stats.highest_cell + 1, program.retained_bytes() + vm.tape.bytes().len(),
                 clock.nanoseconds.iter().map(ToString::to_string).collect::<Vec<_>>().join(","));
    }
}
