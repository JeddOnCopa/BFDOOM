//! Convert operating-system terminal events to the existing byte protocol.
#[cfg(not(windows))]
use crossterm::event::{
    KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::{
    event::{
        self, DisableFocusChange, DisableMouseCapture, EnableFocusChange, EnableMouseCapture,
        Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
    },
    execute, terminal,
};
use std::{
    collections::VecDeque,
    error::Error,
    io,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);
const MOTION: &str = "wsadqe";
const ACTIONS: &str = "fro12";

#[derive(Default)]
struct Controls {
    held: u8,
    actions: u8,
    paused: bool,
    escape_down: bool,
    focused: bool,
    button: bool,
    mouse_column: Option<u16>,
}

impl Controls {
    fn reset(&mut self, bytes: &mut VecDeque<u8>) {
        self.held = 0;
        self.actions = 0;
        self.button = false;
        self.mouse_column = None;
        bytes.extend([129, 0, 131, 0]);
    }

    fn toggle_pause(&mut self, bytes: &mut VecDeque<u8>) {
        self.reset(bytes);
        self.paused = !self.paused;
        bytes.push_back(134);
    }

    fn event(&mut self, event: Event, bytes: &mut VecDeque<u8>) {
        match event {
            Event::FocusLost => {
                self.focused = false;
                self.escape_down = false;
                if self.paused {
                    self.reset(bytes);
                } else {
                    self.toggle_pause(bytes);
                }
            }
            Event::FocusGained => self.focused = true,
            Event::Resize(_, _) => self.mouse_column = None,
            Event::Key(key) => {
                let pressed = key.kind == KeyEventKind::Press;
                if key.kind == KeyEventKind::Repeat {
                    return;
                }
                if pressed
                    && (matches!(key.code, KeyCode::Char('x' | 'X'))
                        || (matches!(key.code, KeyCode::Char('c' | 'C'))
                            && key.modifiers.contains(KeyModifiers::CONTROL)))
                {
                    bytes.push_back(0);
                    return;
                }
                if !self.focused {
                    return;
                }
                if key.code == KeyCode::Esc {
                    if pressed && !self.escape_down {
                        self.toggle_pause(bytes);
                    }
                    self.escape_down = pressed;
                } else if let KeyCode::Char(character) = key.code {
                    if self.paused {
                        return;
                    }
                    let character = character.to_ascii_lowercase();
                    if let Some(bit) = MOTION.find(character).map(|index| 1 << index) {
                        let held = if pressed {
                            self.held | bit
                        } else {
                            self.held & !bit
                        };
                        if held != self.held {
                            self.held = held;
                            bytes.extend([129, held]);
                        }
                    } else if let Some(bit) = ACTIONS.find(character).map(|index| 1 << index) {
                        if pressed && self.actions & bit == 0 {
                            bytes.extend([132, bit]);
                            self.actions |= bit;
                        } else if !pressed {
                            self.actions &= !bit;
                        }
                    }
                }
            }
            Event::Mouse(mouse) if self.focused && !self.paused => match mouse.kind {
                MouseEventKind::Moved | MouseEventKind::Drag(_) => {
                    if let Some(previous) = self.mouse_column.replace(mouse.column) {
                        let delta = (i32::from(mouse.column) - i32::from(previous))
                            .clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                            as i16;
                        if delta != 0 {
                            let [low, high] = delta.to_le_bytes();
                            bytes.extend([130, low, high]);
                        }
                    }
                }
                MouseEventKind::Down(MouseButton::Left) if !self.button => {
                    self.button = true;
                    // Preserve a click whose press and release both precede the next tick.
                    bytes.extend([132, 1, 131, 1]);
                }
                MouseEventKind::Up(MouseButton::Left) if self.button => {
                    self.button = false;
                    bytes.extend([131, 0]);
                }
                _ => {}
            },
            _ => {}
        }
    }
}

pub(crate) struct NativeInput {
    controls: Controls,
    mouse_enabled: bool,
    mouse_active: bool,
    focus_reporting: bool,
    #[cfg(not(windows))]
    enhanced_keyboard: bool,
    #[cfg(windows)]
    windows_modes: WindowsModes,
    size: (u16, u16),
}

impl NativeInput {
    pub(crate) fn open(mouse_enabled: bool) -> Result<Self, Box<dyn Error>> {
        ctrlc::set_handler(|| INTERRUPTED.store(true, Ordering::Relaxed))?;
        let size = terminal::size()?;
        #[cfg(windows)]
        let windows_modes = WindowsModes::open()?;
        #[cfg(not(windows))]
        terminal::enable_raw_mode()?;
        let mut input = Self {
            controls: Controls {
                focused: true,
                ..Controls::default()
            },
            mouse_enabled,
            mouse_active: false,
            focus_reporting: false,
            #[cfg(not(windows))]
            enhanced_keyboard: false,
            #[cfg(windows)]
            windows_modes,
            size,
        };
        #[cfg(not(windows))]
        {
            if !terminal::supports_keyboard_enhancement()? {
                return Err(io::Error::new(io::ErrorKind::Unsupported,
                    "terminal does not report key releases; use a CSI-u keyboard terminal or --line-input").into());
            }
            input.enhanced_keyboard = true;
            execute!(
                io::stdout(),
                PushKeyboardEnhancementFlags(
                    KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                        | KeyboardEnhancementFlags::REPORT_EVENT_TYPES
                        | KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES
                )
            )?;
        }
        input.focus_reporting = true;
        execute!(io::stdout(), EnableFocusChange)?;
        input.sync_mouse()?;
        Ok(input)
    }

    fn sync_mouse(&mut self) -> io::Result<()> {
        let desired = self.mouse_enabled && self.controls.focused && !self.controls.paused;
        if desired && !self.mouse_active {
            self.mouse_active = true;
            execute!(io::stdout(), EnableMouseCapture)?;
        } else if !desired && self.mouse_active {
            execute!(io::stdout(), DisableMouseCapture)?;
            self.mouse_active = false;
        }
        Ok(())
    }

    pub(crate) fn poll(
        &mut self,
        bytes: &mut VecDeque<u8>,
        size: &mut Option<(u16, u16)>,
    ) -> io::Result<Option<Instant>> {
        *size = Some(self.size);
        if INTERRUPTED.load(Ordering::Relaxed) {
            bytes.push_back(0);
            return Ok(None);
        }
        let mut first = None;
        for _ in 0..64 {
            if !event::poll(Duration::ZERO)? {
                break;
            }
            let event = event::read()?;
            if let Event::Resize(columns, rows) = event {
                // Win32 resize records describe the screen buffer, not the viewport.
                self.size = if cfg!(windows) {
                    terminal::size()?
                } else {
                    (columns, rows)
                };
                *size = Some(self.size);
            }
            if matches!(event, Event::Mouse(_)) && !self.mouse_active {
                continue;
            }
            let before = bytes.len();
            self.controls.event(event, bytes);
            if bytes.len() != before {
                first.get_or_insert_with(Instant::now);
            }
            self.sync_mouse()?;
        }
        Ok(first)
    }
}

impl Drop for NativeInput {
    fn drop(&mut self) {
        let mut output = io::stdout();
        if self.mouse_active {
            let _ = execute!(output, DisableMouseCapture);
        }
        if self.focus_reporting {
            let _ = execute!(output, DisableFocusChange);
        }
        #[cfg(not(windows))]
        if self.enhanced_keyboard {
            let _ = execute!(output, PopKeyboardEnhancementFlags);
        }
        #[cfg(not(windows))]
        let _ = terminal::disable_raw_mode();
        #[cfg(windows)]
        self.windows_modes.restore();
    }
}

#[cfg(windows)]
struct WindowsModes {
    input: (crossterm_winapi::ConsoleMode, u32),
    output: (crossterm_winapi::ConsoleMode, u32),
}

#[cfg(windows)]
impl WindowsModes {
    fn open() -> io::Result<Self> {
        use crossterm_winapi::{ConsoleMode, Handle};
        let input = ConsoleMode::from(Handle::current_in_handle()?);
        let output = ConsoleMode::from(Handle::current_out_handle()?);
        let input_mode = input.mode()?;
        let output_mode = output.mode()?;
        let saved = Self {
            input: (input, input_mode),
            output: (output, output_mode),
        };
        // Console records and resize notifications with cooked input and Quick Edit disabled.
        saved.input.0.set_mode((saved.input.1 & !0x0247) | 0x0088)?;
        // Process ANSI sequences while the alternate screen is active.
        if let Err(error) = saved.output.0.set_mode(saved.output.1 | 0x0005) {
            saved.restore();
            return Err(error);
        }
        Ok(saved)
    }

    fn restore(&self) {
        let _ = self.input.0.set_mode(self.input.1);
        let _ = self.output.0.set_mode(self.output.1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyEvent, MouseEvent};

    fn key(code: KeyCode, kind: KeyEventKind) -> Event {
        Event::Key(KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind))
    }

    fn mouse(kind: MouseEventKind, column: u16) -> Event {
        Event::Mouse(MouseEvent {
            kind,
            column,
            row: 4,
            modifiers: KeyModifiers::NONE,
        })
    }

    fn focused() -> Controls {
        Controls {
            focused: true,
            ..Controls::default()
        }
    }

    #[test]
    fn simultaneous_hold_and_release_do_not_depend_on_repeat() {
        let mut controls = focused();
        let mut bytes = VecDeque::new();
        for (character, kind) in [
            ('w', KeyEventKind::Press),
            ('d', KeyEventKind::Press),
            ('w', KeyEventKind::Repeat),
            ('q', KeyEventKind::Press),
            ('w', KeyEventKind::Release),
            ('d', KeyEventKind::Release),
            ('q', KeyEventKind::Release),
        ] {
            controls.event(key(KeyCode::Char(character), kind), &mut bytes);
        }
        assert_eq!(bytes, [129, 1, 129, 9, 129, 25, 129, 24, 129, 16, 129, 0]);
    }

    #[test]
    fn focus_loss_releases_keys_and_mouse_and_explicit_escape_resumes() {
        let mut controls = focused();
        let mut bytes = VecDeque::new();
        controls.event(key(KeyCode::Char('w'), KeyEventKind::Press), &mut bytes);
        controls.event(
            mouse(MouseEventKind::Down(MouseButton::Left), 10),
            &mut bytes,
        );
        bytes.clear();
        controls.event(Event::FocusLost, &mut bytes);
        controls.event(mouse(MouseEventKind::Moved, 100), &mut bytes);
        controls.event(Event::FocusGained, &mut bytes);
        assert!(controls.paused);
        controls.event(key(KeyCode::Esc, KeyEventKind::Press), &mut bytes);
        controls.event(key(KeyCode::Esc, KeyEventKind::Press), &mut bytes);
        assert!(!controls.paused);
        controls.event(mouse(MouseEventKind::Moved, 100), &mut bytes);
        controls.event(mouse(MouseEventKind::Moved, 99), &mut bytes);
        assert_eq!(
            bytes,
            [129, 0, 131, 0, 134, 129, 0, 131, 0, 134, 130, 255, 255]
        );
    }

    #[test]
    fn action_edges_and_ctrl_c() {
        let mut controls = focused();
        let mut bytes = VecDeque::new();
        for character in ['f', 'r', 'o', '1', '2'] {
            for kind in [
                KeyEventKind::Press,
                KeyEventKind::Press,
                KeyEventKind::Release,
            ] {
                controls.event(key(KeyCode::Char(character), kind), &mut bytes);
            }
        }
        controls.event(
            Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
            &mut bytes,
        );
        assert_eq!(bytes, [132, 1, 132, 2, 132, 4, 132, 8, 132, 16, 0]);
    }

    #[test]
    fn combined_physical_events_drive_brainfuck_and_replay_exactly() {
        use crate::{
            compiler::compile,
            io::Stream,
            vm::{Stop, Vm},
        };
        use std::io::Cursor;
        let source =
            std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../realtime.bf"))
                .unwrap();
        let program = compile(&source).unwrap();
        let mut controls = focused();
        let mut bytes = VecDeque::from([136, 1]);
        controls.event(key(KeyCode::Char('w'), KeyEventKind::Press), &mut bytes);
        controls.event(mouse(MouseEventKind::Moved, 10), &mut bytes);
        controls.event(mouse(MouseEventKind::Moved, 14), &mut bytes);
        controls.event(
            mouse(MouseEventKind::Down(MouseButton::Left), 14),
            &mut bytes,
        );
        controls.event(mouse(MouseEventKind::Up(MouseButton::Left), 14), &mut bytes);
        bytes.extend([128, 30, 133, 0]);
        let reference = [
            136, 1, 129, 1, 130, 4, 0, 132, 1, 131, 1, 131, 0, 128, 30, 133, 0,
        ];
        assert_eq!(bytes, reference);
        let run = |input| {
            let mut stream = Stream {
                input: Cursor::new(input),
                output: Vec::new(),
            };
            let mut vm = Vm::new(30_000).unwrap();
            assert_eq!(vm.run(&program, &mut stream).unwrap(), Stop::Finished);
            (stream.output, vm.tape.bytes().to_vec(), vm.tape.pointer())
        };
        let physical = run(Vec::from(bytes));
        assert_eq!(physical, run(reference.to_vec()));
        let display = String::from_utf8(physical.0).unwrap();
        assert!(display.contains("ANGLE 8"), "{display}");
        assert!(display.contains("MAG 5"), "{display}");
    }
}
