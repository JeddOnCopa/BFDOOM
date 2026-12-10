use bfvm::{
    benchmarking::Profiler,
    compiler::{compile, compile_with_boundaries},
    io::Stream,
    vm::{Stop, Vm},
};
use std::{fs, io::Cursor, time::Instant};

#[test]
#[ignore = "requires a local normalized-span profile bundle"]
fn profile_library() {
    let path = |name| std::env::var_os(name).unwrap();
    let source = fs::read(path("BFVM_PROFILE_SOURCE")).unwrap();
    let input = fs::read(path("BFVM_PROFILE_INPUT")).unwrap();
    let mut profiler =
        Profiler::parse(&fs::read_to_string(path("BFVM_PROFILE_REGIONS")).unwrap()).unwrap();
    let began = Instant::now();
    let annotated = compile_with_boundaries(&source, &profiler.boundaries()).unwrap();
    let compile_ns = began.elapsed().as_nanos();
    let mut profile_vm = Vm::new(30_000).unwrap();
    let mut profiled = Stream {
        input: Cursor::new(&input),
        output: Vec::new(),
    };
    let began = Instant::now();
    assert_eq!(
        profile_vm
            .resume(&annotated, &mut profiled, u64::MAX, &mut profiler)
            .unwrap(),
        Stop::Finished
    );
    let run_ns = began.elapsed().as_nanos();
    let mut base_vm = Vm::new(30_000).unwrap();
    let mut base = Stream {
        input: Cursor::new(&input),
        output: Vec::new(),
    };
    assert_eq!(
        base_vm.run(&compile(&source).unwrap(), &mut base).unwrap(),
        Stop::Finished
    );
    assert_eq!(profiled.output, base.output);
    assert_eq!(profile_vm.tape.bytes(), base_vm.tape.bytes());
    assert_eq!(profile_vm.tape.pointer(), base_vm.tape.pointer());
    assert_eq!(profile_vm.stats.source_steps, base_vm.stats.source_steps);
    println!("profile_run|compile_ns={compile_ns} run_ns={run_ns} ir_ops={} dispatches={} source_steps={} pointer_steps={} cells_touched={}",
             annotated.operation_count(), profile_vm.stats.dispatches, profile_vm.stats.source_steps,
             profile_vm.stats.pointer_steps, profile_vm.stats.highest_cell + 1);
    for (label, sample) in profiler.by_label {
        println!(
            "profile|{label}|{}|{}|{}|{}|{}|{}",
            sample.source_steps,
            sample.dispatches,
            sample.entries,
            sample.nanoseconds,
            sample.touched.iter().filter(|&&visited| visited).count(),
            sample.pointer_steps
        );
    }
}
