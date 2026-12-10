use bfvm::{
    compiler::compile,
    diagnostics::Error,
    io::{Device, Input, Stream},
    vm::{Stop, Vm},
};
use std::io::{self, Cursor};

#[test]
fn nested_loops_and_input_contract() {
    let program = compile(b"a comment ++[>+++[>++<-]<-]>>.,.+.,.").unwrap();
    let mut device = Stream {
        input: Cursor::new([255]),
        output: Vec::new(),
    };
    let mut vm = Vm::new(8).unwrap();
    assert_eq!(vm.run(&program, &mut device).unwrap(), Stop::Finished);
    assert_eq!(device.output, [12, 255, 0, 0]);
    assert_eq!(vm.tape.pointer(), 2);
    assert_eq!(&vm.tape.bytes()[..3], &[0, 0, 0]);
}

#[test]
fn odd_loop_inverse_and_modular_transfer() {
    for delta in (1..=255u8).step_by(2) {
        let mut source = b",[>++<".to_vec();
        source.extend(std::iter::repeat(b'+').take(usize::from(delta)));
        source.extend(b"]>.");
        let program = compile(&source).unwrap();
        for initial in [0u8, 1, 127, 128, 255] {
            let mut remaining = initial;
            let mut turns = 0u64;
            while remaining != 0 {
                turns += 1;
                remaining = remaining.wrapping_add(delta);
            }
            let mut device = Stream {
                input: Cursor::new([initial]),
                output: Vec::new(),
            };
            let mut vm = Vm::new(2).unwrap();
            vm.run(&program, &mut device).unwrap();
            assert_eq!(device.output, [(2 * turns) as u8]);
            assert_eq!(vm.tape.bytes(), &[0, (2 * turns) as u8]);
            assert_eq!(vm.stats.source_steps, 4 + turns * (5 + u64::from(delta)));
        }
    }
}

#[test]
fn bounds_faults_preserve_mutations_and_failing_offsets() {
    for (source, cells, offset, pointer, expected) in [
        (&b"+++<>-"[..], 4, 3, 0, vec![3, 0, 0, 0]),
        (&b"+[->>+<<]"[..], 2, 4, 1, vec![0, 0]),
        (&b"+>+<[>]"[..], 2, 5, 1, vec![1, 1]),
    ] {
        let mut device = Stream {
            input: Cursor::new([]),
            output: Vec::new(),
        };
        let mut vm = Vm::new(cells).unwrap();
        let result = vm.run(&compile(source).unwrap(), &mut device);
        assert!(
            matches!(result, Err(Error::Bounds { offset: at, pointer: pos }) if at == offset && pos == pointer)
        );
        assert_eq!(vm.tape.bytes(), expected);
    }
}

#[test]
fn skipped_loop_does_not_touch_invalid_addresses() {
    let mut device = Stream {
        input: Cursor::new([]),
        output: Vec::new(),
    };
    let mut vm = Vm::new(1).unwrap();
    vm.run(&compile(b"[->>+<<][<].").unwrap(), &mut device)
        .unwrap();
    assert_eq!(device.output, [0]);
    assert_eq!(vm.stats.source_steps, 3);
}

#[test]
fn malformed_source_reports_normalized_locations() {
    assert!(matches!(
        compile(b"comments [ [+]"),
        Err(Error::Unmatched {
            opcode: b'[',
            offset: 0
        })
    ));
    assert!(matches!(
        compile(b"[+] words ]"),
        Err(Error::Unmatched {
            opcode: b']',
            offset: 3
        })
    ));
    assert!(matches!(Vm::new(0), Err(Error::EmptyTape)));
}

#[test]
fn nonterminating_even_delta_is_not_folded() {
    let mut device = Stream {
        input: Cursor::new([]),
        output: Vec::new(),
    };
    let mut vm = Vm::new(1).unwrap();
    let stop = vm
        .resume(&compile(b"+[++]").unwrap(), &mut device, 31, &mut ())
        .unwrap();
    assert_eq!(stop, Stop::QuantumExpired);
    assert_ne!(vm.tape.current(), 0);
}

#[test]
fn pending_input_and_quanta_are_resumable() {
    struct Queue {
        next: Input,
        output: Vec<u8>,
    }
    impl Device for Queue {
        fn input(&mut self) -> io::Result<Input> {
            Ok(self.next)
        }
        fn output(&mut self, byte: u8) -> io::Result<()> {
            self.output.push(byte);
            Ok(())
        }
    }
    let mut vm = Vm::new(1).unwrap();
    let mut queue = Queue {
        next: Input::Pending,
        output: Vec::new(),
    };
    let program = compile(b"+,.").unwrap();
    assert_eq!(vm.run(&program, &mut queue).unwrap(), Stop::WaitingForInput);
    assert_eq!(vm.tape.current(), 1);
    queue.next = Input::Byte(255);
    assert_eq!(
        vm.resume(&program, &mut queue, 1, &mut ()).unwrap(),
        Stop::QuantumExpired
    );
    assert_eq!(vm.run(&program, &mut queue).unwrap(), Stop::Finished);
    assert_eq!(queue.output, [255]);
    assert_eq!(vm.stats.dispatches, 3);
}

#[test]
fn cancelling_moves_and_edits_keep_footprint() {
    let mut device = Stream {
        input: Cursor::new([]),
        output: Vec::new(),
    };
    let mut vm = Vm::new(2).unwrap();
    vm.run(&compile(b"+->+-<.").unwrap(), &mut device).unwrap();
    assert_eq!(vm.stats.highest_cell, 1);
    assert_eq!(vm.stats.pointer_steps, 2);
    assert_eq!(vm.stats.source_steps, 7);
    assert_eq!(device.output, [0]);
}
