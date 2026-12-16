//! Translate host events into bytes. Brainfuck interprets the packets.

#[derive(Default)]
pub struct Controls {
    pub focused: bool,
    pub paused: bool,
    motion: u8,
    actions: u8,
    combat_input: bool,
    stance: u8,
    crouch_sources: u8,
    mouse_down: bool,
    fraction: f64,
    vertical_fraction: f64,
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
            "fro123 4"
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

    /// Both physical bindings feed a single logical hold action.
    pub fn crouch(&mut self, secondary: bool, down: bool, bytes: &mut Vec<u8>) {
        if !self.combat_input || !self.focused || self.paused {
            return;
        }
        let mask = if secondary { 2 } else { 1 };
        if down {
            self.crouch_sources |= mask;
        } else {
            self.crouch_sources &= !mask;
        }
        self.stance(2, self.crouch_sources != 0, bytes);
    }

    pub fn aim_guard(&mut self, aim: bool, guard: bool, bytes: &mut Vec<u8>) {
        self.update_stance(
            9,
            if guard {
                1
            } else if aim {
                8
            } else {
                0
            },
            bytes,
        );
    }

    pub fn stance(&mut self, bit: u8, down: bool, bytes: &mut Vec<u8>) {
        self.update_stance(bit, if down { bit } else { 0 }, bytes);
    }

    fn update_stance(&mut self, mask: u8, value: u8, bytes: &mut Vec<u8>) {
        if !self.combat_input || !self.focused || self.paused {
            return;
        }
        let next = (self.stance & !mask) | value;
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

    /// Send quantized motion, leaving pitch state and limits on the BF tape.
    pub fn vertical(&mut self, dy: f32, bytes: &mut Vec<u8>) {
        if !self.focused || self.paused || !dy.is_finite() {
            return;
        }
        let distance = self.vertical_fraction + f64::from(dy);
        self.vertical_fraction = distance.fract();
        let mut magnitude = distance.abs().trunc().min(16.0) as u8;
        while magnitude != 0 {
            let step = magnitude.min(8);
            bytes.extend([138, if distance < 0.0 { 8 + step } else { step }]);
            magnitude -= step;
        }
    }

    /// Unconsumed mouse motion in the same units as the player's heading and pitch.
    pub fn look_fraction(&self) -> (f64, f64) {
        (self.fraction, -self.vertical_fraction)
    }

    /// At a pitch stop, discard only the fraction pointing beyond that stop.
    pub fn clamp_look_fraction(&mut self, pitch: u8) {
        if (pitch == 0 && self.vertical_fraction > 0.0)
            || (pitch == 16 && self.vertical_fraction < 0.0)
        {
            self.vertical_fraction = 0.0;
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
        self.vertical_fraction = 0.0;
        self.mouse_down = false;
        self.crouch_sources = 0;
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
    fn crouch_bindings_share_one_hold_and_clear_on_focus_loss() {
        let mut controls = Controls::new(true);
        let mut packets = Vec::new();
        controls.focus(true, &mut packets);
        controls.crouch(false, true, &mut packets);
        controls.crouch(true, true, &mut packets);
        controls.crouch(false, false, &mut packets);
        assert_eq!(packets, [137, 2]);
        controls.crouch(true, false, &mut packets);
        assert_eq!(packets, [137, 2, 137, 0]);

        controls.crouch(true, true, &mut packets);
        controls.focus(false, &mut packets);
        controls.focus(true, &mut packets);
        controls.pause(&mut packets);
        packets.clear();
        controls.crouch(false, true, &mut packets);
        controls.crouch(false, false, &mut packets);
        assert_eq!(packets, [137, 2, 137, 0]);
    }

    #[test]
    fn vertical_accumulates_and_focus_discards_fraction() {
        let mut controls = Controls::new(true);
        let mut packets = Vec::new();
        controls.focus(true, &mut packets);
        controls.vertical(-0.5, &mut packets);
        controls.relative(1.0, &mut packets);
        controls.vertical(-0.5, &mut packets);
        controls.vertical(11.0, &mut packets);
        controls.vertical(0.7, &mut packets);
        assert_eq!(packets, [130, 1, 0, 138, 9, 138, 8, 138, 3]);
        controls.focus(false, &mut packets);
        controls.focus(true, &mut packets);
        controls.pause(&mut packets);
        packets.clear();
        controls.vertical(0.5, &mut packets);
        assert!(packets.is_empty());
    }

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
