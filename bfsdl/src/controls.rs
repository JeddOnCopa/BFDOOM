//! Translate host events into bytes. Brainfuck interprets the packets.

#[derive(Default)]
pub struct Controls {
    pub focused: bool,
    pub paused: bool,
    motion: u8,
    actions: u8,
    combat_input: bool,
    stance: u8,
    mouse_down: bool,
    fraction: f64,
}

impl Controls {
    pub fn new(combat_input: bool) -> Self {
        Self {
            combat_input,
            ..Self::default()
        }
    }

    pub fn key(&mut self, key: char, down: bool, bytes: &mut Vec<u8>) {
        if !self.focused || self.paused {
            return;
        }
        if let Some(index) = "wsadqe".find(key) {
            let mask = 1 << index;
            let next = if down {
                self.motion | mask
            } else {
                self.motion & !mask
            };
            if next != self.motion {
                self.motion = next;
                bytes.extend([129, next]);
            }
        } else if let Some(index) = (if self.combat_input {
            "fro123 "
        } else {
            "fro12"
        })
        .find(key)
        {
            let mask = 1 << index;
            if down && self.actions & mask == 0 {
                self.actions |= mask;
                bytes.extend([132, mask]);
            } else if !down {
                self.actions &= !mask;
            }
        }
    }

    pub fn stance(&mut self, bit: u8, down: bool, bytes: &mut Vec<u8>) {
        if !self.combat_input || !self.focused || self.paused {
            return;
        }
        let next = if down {
            self.stance | bit
        } else {
            self.stance & !bit
        };
        if next != self.stance {
            self.stance = next;
            bytes.extend([137, next]);
        }
    }

    pub fn relative(&mut self, dx: f32, bytes: &mut Vec<u8>) {
        if !self.focused || self.paused || !dx.is_finite() {
            return;
        }
        let distance = self.fraction + f64::from(dx);
        self.fraction = distance.fract();
        // A full 16-bit transport revolution has no effect on the 8-bit heading.
        let value = (distance.trunc() % 65536.0) as i32 as i16;
        if value != 0 {
            let [lo, hi] = value.to_le_bytes();
            bytes.extend([130, lo, hi]);
        }
    }

    pub fn mouse(&mut self, down: bool, bytes: &mut Vec<u8>) {
        if !self.focused || self.paused || self.mouse_down == down {
            return;
        }
        self.mouse_down = down;
        if down {
            bytes.extend([132, 1]);
        }
        bytes.extend([131, u8::from(down)]);
    }

    fn release(&mut self, bytes: &mut Vec<u8>) {
        self.motion = 0;
        self.actions = 0;
        self.fraction = 0.0;
        self.mouse_down = false;
        bytes.extend([129, 0, 131, 0]);
        if self.stance != 0 {
            self.stance = 0;
            bytes.extend([137, 0]);
        }
    }

    pub fn focus(&mut self, focused: bool, bytes: &mut Vec<u8>) {
        self.focused = focused;
        if !focused && !self.paused {
            self.pause(bytes);
        }
    }

    pub fn pause(&mut self, bytes: &mut Vec<u8>) {
        self.release(bytes);
        self.paused = !self.paused;
        bytes.push(134);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combat_edges_and_stances_clear_on_focus_loss() {
        let mut controls = Controls::new(true);
        let mut bytes = Vec::new();
        controls.focus(true, &mut bytes);
        controls.key('3', true, &mut bytes);
        controls.key(' ', true, &mut bytes);
        controls.key(' ', true, &mut bytes);
        controls.stance(1, true, &mut bytes);
        controls.stance(2, true, &mut bytes);
        controls.stance(1, false, &mut bytes);
        controls.focus(false, &mut bytes);
        assert_eq!(
            bytes,
            [132, 32, 132, 64, 137, 1, 137, 3, 137, 2, 129, 0, 131, 0, 137, 0, 134]
        );
        let mut legacy = Controls::default();
        let mut bytes = Vec::new();
        legacy.focus(true, &mut bytes);
        legacy.key('3', true, &mut bytes);
        legacy.stance(1, true, &mut bytes);
        assert!(bytes.is_empty());
    }

    #[test]
    fn concurrent_motion_click_focus_and_resume() {
        let mut input = Controls::default();
        let mut stream = Vec::new();
        input.focus(true, &mut stream);
        input.key('w', true, &mut stream);
        input.key('d', true, &mut stream);
        input.relative(257.5, &mut stream);
        input.relative(0.5, &mut stream);
        input.mouse(true, &mut stream);
        input.mouse(false, &mut stream);
        input.focus(false, &mut stream);
        input.relative(99.0, &mut stream);
        input.focus(true, &mut stream);
        input.key('q', true, &mut stream);
        input.pause(&mut stream);
        input.key('q', true, &mut stream);
        assert_eq!(
            stream,
            [
                129, 1, 129, 9, 130, 1, 1, 130, 1, 0, 132, 1, 131, 1, 131, 0, 129, 0, 131, 0, 134,
                129, 0, 131, 0, 134, 129, 16
            ]
        );
    }
}
