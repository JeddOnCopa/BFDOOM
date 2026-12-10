//! Byte transport, wall-clock scheduling and terminal presentation.
use crate::{
    io::{Device, Input},
    ir::Program,
    native_input::NativeInput,
    vm::{Stop, Vm},
};
use std::{
    collections::VecDeque,
    error::Error,
    io::{self, BufRead, Write},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct Clock {
    debt: u128,
    dropped: u128,
}

impl Clock {
    pub fn add(&mut self, elapsed: Duration) -> u8 {
        const SECOND: u128 = 1_000_000_000;
        self.debt += elapsed.as_nanos() * 60;
        let due = self.debt / SECOND;
        let batch = due.min(4);
        // Discard elapsed wall time under overload, never skip an emitted tick.
        self.dropped += due - batch;
        self.debt %= SECOND;
        batch as u8
    }

    pub fn dropped(&self) -> u128 {
        self.dropped
    }
}

#[derive(Default)]
struct Transport {
    input: VecDeque<u8>,
    output: Vec<u8>,
}

impl Device for Transport {
    fn input(&mut self) -> io::Result<Input> {
        Ok(self.input.pop_front().map_or(Input::Pending, Input::Byte))
    }

    fn output(&mut self, byte: u8) -> io::Result<()> {
        self.output.push(byte);
        Ok(())
    }
}

struct Screen<W: Write> {
    sink: W,
    ansi: bool,
}

type TerminalSize = Option<(u16, u16)>;
type InputStamp = io::Result<Option<Instant>>;

#[derive(Default)]
struct Samples {
    recent: VecDeque<u128>,
    max: u128,
}

impl Samples {
    fn record(&mut self, elapsed: Duration) {
        let ns = elapsed.as_nanos();
        if self.recent.len() == 4096 {
            self.recent.pop_front();
        }
        self.recent.push_back(ns);
        self.max = self.max.max(ns);
    }

    fn report(self, label: &str) {
        let mut sorted: Vec<_> = self.recent.into_iter().collect();
        sorted.sort_unstable();
        if !sorted.is_empty() {
            eprintln!(
                "{label}_samples={} {label}_median_ns={} {label}_p95_ns={} {label}_max_ns={}",
                sorted.len(),
                sorted[sorted.len() / 2],
                sorted[(sorted.len() * 95).div_ceil(100) - 1],
                self.max
            );
        }
    }
}

impl<W: Write> Screen<W> {
    fn new(sink: W, ansi: bool) -> io::Result<Self> {
        let mut screen = Self { sink, ansi };
        if ansi {
            screen.sink.write_all(b"\x1b[?1049h\x1b[?25l")?;
            screen.sink.flush()?;
        }
        Ok(screen)
    }

    fn present(&mut self, bytes: &[u8], size: Option<(u16, u16)>) -> io::Result<bool> {
        let mut visible = true;
        if self.ansi {
            let mut frame = Vec::with_capacity(bytes.len() + 8);
            if let Some(start) = bytes.iter().rposition(|byte| *byte == 12) {
                frame.extend_from_slice(b"\x1b[H");
                let lines = [&bytes[start + 1..], &bytes[..start]].concat();
                if let Some((columns, rows)) = size {
                    let lines = lines.strip_suffix(b"\n").unwrap_or(&lines);
                    let fits = lines
                        .split(|byte| *byte == b'\n')
                        .enumerate()
                        .all(|(row, line)| {
                            row < usize::from(rows) && visible_width(line) < usize::from(columns)
                        });
                    if fits {
                        for &byte in lines {
                            if byte == b'\n' {
                                frame.push(b'\r');
                            }
                            frame.push(byte);
                        }
                    } else {
                        visible = false;
                        frame.extend_from_slice(b"\x1b[0m");
                        let message = b"Enlarge terminal to show frame. X exits.";
                        frame.extend_from_slice(
                            &message[..message.len().min(usize::from(columns.saturating_sub(1)))],
                        );
                    }
                } else {
                    frame.extend_from_slice(&lines);
                }
                frame.extend_from_slice(b"\x1b[J");
            } else {
                frame.extend_from_slice(bytes);
            }
            self.sink.write_all(&frame)?;
        } else {
            self.sink.write_all(bytes)?;
        }
        self.sink.flush()?;
        Ok(visible)
    }
}

fn visible_width(line: &[u8]) -> usize {
    let mut escape = false;
    let mut width = 0;
    for &byte in line {
        match byte {
            27 => escape = true,
            b'm' if escape => escape = false,
            _ if !escape => width += 1,
            _ => {}
        }
    }
    width
}

impl<W: Write> Drop for Screen<W> {
    fn drop(&mut self) {
        if self.ansi {
            let _ = self.sink.write_all(b"\x1b[0m\x1b[?25h\x1b[?1049l");
            let _ = self.sink.flush();
        }
    }
}

fn packet(line: &str) -> Option<Vec<u8>> {
    let line = line.trim().to_ascii_lowercase();
    let (command, value) = line.split_once(' ').unwrap_or((&line, ""));
    let mask = |keys: &str| {
        keys.bytes()
            .enumerate()
            .filter(|(_, key)| value.as_bytes().contains(key))
            .fold(0, |mask, (index, _)| mask | (1 << index))
    };
    Some(match command {
        "hold" => vec![129, mask("wsadqe")],
        "act" => vec![132, mask("fro12")],
        "mouse" => {
            let delta = value.parse::<i16>().ok()?.to_le_bytes();
            vec![130, delta[0], delta[1]]
        }
        "button" => vec![131, u8::from(value == "down")],
        "pause" => vec![134],
        "color" => vec![135, u8::from(value == "on")],
        "sensitivity" => vec![136, u8::from(value == "2")],
        "quit" => vec![0],
        _ => return None,
    })
}

pub fn run(
    program: &Program,
    vm: &mut Vm,
    output: impl Write,
    ansi: bool,
    metrics: bool,
) -> Result<(), Box<dyn Error>> {
    let (sender, receiver) = mpsc::sync_channel(64);
    thread::spawn(move || {
        for line in io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if let Some(event) = packet(&line) {
                let quit = event == [0];
                if sender.send((Instant::now(), event)).is_err() || quit {
                    return;
                }
            }
        }
        let _ = sender.send((Instant::now(), vec![0]));
    });
    run_session(program, vm, output, ansi, metrics, channel_input(receiver))
}

pub fn run_native(
    program: &Program,
    vm: &mut Vm,
    output: impl Write,
    metrics: bool,
    mouse: bool,
    sensitivity: u8,
    color: bool,
) -> Result<(), Box<dyn Error>> {
    let mut input = NativeInput::open(mouse)?;
    let mut initial = true;
    run_session(program, vm, output, true, metrics, |bytes, size| {
        if initial {
            bytes.extend([135, u8::from(color), 136, u8::from(sensitivity == 2)]);
            initial = false;
        }
        input.poll(bytes, size)
    })
}

fn channel_input(
    receiver: mpsc::Receiver<(Instant, Vec<u8>)>,
) -> impl FnMut(&mut VecDeque<u8>, &mut TerminalSize) -> InputStamp {
    move |bytes, _| {
        let mut first = None;
        for _ in 0..64 {
            match receiver.try_recv() {
                Ok((stamp, event)) => {
                    first.get_or_insert(stamp);
                    bytes.extend(event);
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    bytes.push_back(0);
                    break;
                }
            }
        }
        Ok(first)
    }
}

fn run_session(
    program: &Program,
    vm: &mut Vm,
    mut output: impl Write,
    ansi: bool,
    metrics: bool,
    mut poll: impl FnMut(&mut VecDeque<u8>, &mut TerminalSize) -> InputStamp,
) -> Result<(), Box<dyn Error>> {
    let mut screen = Screen::new(&mut output, ansi)?;
    let mut clock = Clock::default();
    let mut transport = Transport::default();
    let started = Instant::now();
    let mut last = started;
    let mut steps = 0;
    let mut frames = 0;
    let mut since_frame = 2;
    let mut tick_batch = Samples::default();
    let mut render = Samples::default();
    let mut presentation = Samples::default();
    let mut latency = Samples::default();
    let mut pending_since = None;
    let mut size = None;
    loop {
        let now = Instant::now();
        let due = clock.add(now.duration_since(last));
        last = now;
        if let Some(stamp) = poll(&mut transport.input, &mut size)? {
            pending_since.get_or_insert(stamp);
        }
        if due != 0 {
            transport.input.extend([128, due]);
        }
        if !transport.input.is_empty() {
            let update_start = Instant::now();
            if vm.run(program, &mut transport)? == Stop::Finished {
                break;
            }
            if due != 0 {
                if metrics {
                    tick_batch.record(update_start.elapsed());
                }
                steps += u64::from(due);
                since_frame += due;
            }
        }
        if since_frame >= 2 {
            since_frame %= 2;
            let render_start = Instant::now();
            transport.input.push_back(133);
            let stop = vm.run(program, &mut transport)?;
            if metrics {
                render.record(render_start.elapsed());
            }
            if let Some(end) = transport.output.iter().rposition(|byte| *byte == 30) {
                let present_start = Instant::now();
                let visible = screen.present(&transport.output[..end], size)?;
                transport.output.drain(..=end);
                frames += u64::from(visible);
                if visible && metrics {
                    presentation.record(present_start.elapsed());
                    if let Some(stamp) = pending_since.take() {
                        latency.record(stamp.elapsed());
                    }
                }
            }
            if stop == Stop::Finished {
                break;
            }
        }
        // Non-frame notices are normally followed by a frame within two ticks.
        if transport.output.len() > 64 * 1024 {
            return Err("unframed output exceeds the live transport limit".into());
        }
        thread::sleep(Duration::from_millis(1));
    }
    drop(screen);
    output.write_all(&transport.output)?;
    output.flush()?;
    if metrics {
        eprintln!(
            "live_ticks={steps} live_frames={frames} fps={:.2} dropped_wall_ticks={} source_steps={} retained_bytes={}",
            frames as f64 / started.elapsed().as_secs_f64(),
            clock.dropped,
            vm.stats.source_steps,
            program.retained_bytes() + vm.tape.bytes().len()
        );
        tick_batch.report("tick_batch");
        render.report("render");
        presentation.report("presentation");
        latency.report("input_to_present");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_accumulates_fraction_and_caps_wall_time_debt() {
        let mut clock = Clock::default();
        assert_eq!(clock.add(Duration::from_millis(16)), 0);
        assert_eq!(clock.add(Duration::from_millis(1)), 1);
        assert_eq!(clock.add(Duration::from_secs(1)), 4);
        assert_eq!(clock.dropped, 56);
    }

    #[test]
    fn transport_controls_and_screen_cleanup() {
        assert_eq!(packet("hold wd"), Some(vec![129, 9]));
        assert_eq!(packet("hold"), Some(vec![129, 0]));
        assert_eq!(packet("mouse -257"), Some(vec![130, 255, 254]));
        let mut bytes = Vec::new();
        {
            let mut screen = Screen::new(&mut bytes, true).unwrap();
            screen.present(b"\x0cframe\n", None).unwrap();
            screen.present(b"notice\n\x0cframe\n", None).unwrap();
        }
        assert!(bytes.windows(8).any(|span| span == b"\x1b[Hframe"));
        assert!(bytes.windows(13).any(|span| span == b"frame\nnotice\n"));
        assert!(bytes.ends_with(b"\x1b[0m\x1b[?25h\x1b[?1049l"));
    }

    #[test]
    fn native_screen_respects_bounds_and_ansi_colors() {
        let mut bytes = Vec::new();
        {
            let mut screen = Screen::new(&mut bytes, true).unwrap();
            assert!(!screen.present(b"\x0ctoo long\n", Some((8, 1))).unwrap());
            assert!(screen
                .present(b"\x0c\x1b[31mone\x1b[0m\ntwo\n", Some((4, 2)))
                .unwrap());
        }
        assert!(!bytes.windows(8).any(|part| part == b"too long"));
        assert!(bytes.windows(5).any(|part| part == b"\r\ntwo"));
        assert!(!bytes.windows(5).any(|part| part == b"two\r\n"));
    }

    #[test]
    fn screen_restores_after_a_failed_render_write() {
        #[derive(Default)]
        struct FailFrame {
            calls: usize,
            bytes: Vec<u8>,
        }
        impl Write for FailFrame {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                self.calls += 1;
                if self.calls == 2 {
                    return Err(io::Error::from(io::ErrorKind::BrokenPipe));
                }
                self.bytes.write(bytes)
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let mut writer = FailFrame::default();
        {
            let mut screen = Screen::new(&mut writer, true).unwrap();
            assert!(screen.present(b"\x0cframe\n", None).is_err());
        }
        assert!(writer.bytes.ends_with(b"\x1b[0m\x1b[?25h\x1b[?1049l"));
    }

    #[test]
    #[ignore = "wall-clock benchmark with synthetic input and an in-memory terminal"]
    fn paced_realtime_session() {
        let source =
            std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../realtime.bf"))
                .unwrap();
        let program = crate::compiler::compile(&source).unwrap();
        let mut vm = Vm::new(30_000).unwrap();
        let (sender, receiver) = mpsc::sync_channel(64);
        let producer = thread::spawn(move || {
            for command in ["hold d", "hold qe", "act f", "act r", "hold", "quit"] {
                sender
                    .send((Instant::now(), packet(command).unwrap()))
                    .unwrap();
                if command != "quit" {
                    thread::sleep(Duration::from_millis(600));
                }
            }
        });
        let mut output = Vec::new();
        run_session(
            &program,
            &mut vm,
            &mut output,
            true,
            true,
            channel_input(receiver),
        )
        .unwrap();
        producer.join().unwrap();
        assert!(output.windows(6).any(|window| window == b"BFDOOM"));
        assert!(output.ends_with(b"\x1b[0m\x1b[?25h\x1b[?1049l"));
    }
}
