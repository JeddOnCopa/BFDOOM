//! Local action bindings. The logical action codes stay independent of SDL.

use crate::controls::Controls;
use std::collections::HashSet;

const DEFAULTS: &str = "forward=hold,w
backward=hold,s
strafe-left=hold,a
strafe-right=hold,d
turn-left=hold,q
turn-right=hold,e
fire=edge,f
automatic-fire=hold,mouse:left
reload=edge,r
interact=edge,o
pistol=edge,1
shotgun=edge,2
knife=edge,3
rifle=edge,4
jump=edge,space
guard=hold,mouse:right
crouch=hold,c,left ctrl
sprint=hold,left shift
ads=hold,left alt";

const ACTIONS: [&str; 19] = [
    "forward",
    "backward",
    "strafe-left",
    "strafe-right",
    "turn-left",
    "turn-right",
    "fire",
    "automatic-fire",
    "reload",
    "interact",
    "pistol",
    "shotgun",
    "knife",
    "rifle",
    "jump",
    "guard",
    "crouch",
    "sprint",
    "ads",
];

#[derive(Default)]
struct Binding {
    sources: Vec<String>,
    held: u8,
    toggle: bool,
    active: bool,
}

pub struct Bindings {
    entries: [Binding; ACTIONS.len()],
}

impl Bindings {
    pub fn load(overrides: &str) -> Result<Self, String> {
        let mut bindings = Self {
            entries: std::array::from_fn(|_| Binding::default()),
        };
        bindings.apply(DEFAULTS)?;
        bindings.apply(overrides)?;
        let mut seen = HashSet::new();
        for binding in &bindings.entries {
            for source in &binding.sources {
                if !seen.insert(source) {
                    return Err(format!("conflicting input binding {source}"));
                }
            }
        }
        Ok(bindings)
    }

    fn apply(&mut self, text: &str) -> Result<(), String> {
        let mut seen = HashSet::new();
        for line in text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
        {
            let (action, values) = line
                .split_once('=')
                .ok_or_else(|| format!("invalid binding {line}"))?;
            let action = action.trim();
            let index = ACTIONS
                .iter()
                .position(|item| *item == action)
                .ok_or_else(|| format!("unknown action {action}"))?;
            if !seen.insert(index) {
                return Err(format!("duplicate action {action}"));
            }
            let mut values = values.split(',').map(str::trim);
            let edge = index == 6 || (8..=14).contains(&index);
            let mode = values.next();
            let toggle = match (edge, mode) {
                (true, Some("edge")) | (false, Some("hold")) => false,
                (false, Some("toggle")) => true,
                _ => return Err(format!("invalid binding mode for {action}")),
            };
            let sources: Vec<_> = values.map(str::to_ascii_lowercase).collect();
            if !(1..=2).contains(&sources.len()) || sources.iter().any(String::is_empty) {
                return Err(format!("expected one or two bindings for {action}"));
            }
            self.entries[index] = Binding {
                sources,
                toggle,
                ..Binding::default()
            };
        }
        Ok(())
    }

    pub fn reset(&mut self) {
        for binding in &mut self.entries {
            binding.held = 0;
            binding.active = false;
        }
    }

    pub fn validate_sources(&self, is_key: impl Fn(&str) -> bool) -> Result<(), String> {
        for binding in &self.entries {
            for source in &binding.sources {
                if !matches!(
                    source.as_str(),
                    "mouse:left" | "mouse:right" | "mouse:middle"
                ) && !is_key(source)
                {
                    return Err(format!("unsupported input binding {source}"));
                }
            }
        }
        Ok(())
    }

    pub fn event(
        &mut self,
        source: &str,
        down: bool,
        controls: &mut Controls,
        bytes: &mut Vec<u8>,
        native: bool,
        spatial: bool,
    ) {
        if !controls.focused || controls.paused {
            return;
        }
        for (action, binding) in self.entries.iter_mut().enumerate() {
            let Some(index) = binding
                .sources
                .iter()
                .position(|value| value.eq_ignore_ascii_case(source))
            else {
                continue;
            };
            let bit = 1 << index;
            let previous = binding.held;
            binding.held = if down {
                previous | bit
            } else {
                previous & !bit
            };
            let active = if binding.toggle {
                binding.active ^ (previous == 0 && binding.held != 0)
            } else {
                binding.held != 0
            };
            if active == binding.active {
                return;
            }
            binding.active = active;
            match action {
                0..=6 => controls.key(b"wsadqef"[action] as char, active, bytes),
                7 => controls.mouse(active, bytes),
                8..=14 => controls.key(b"ro1234 "[action - 8] as char, active, bytes),
                15..=16 => controls.stance(1 << (action - 15), active, bytes),
                17 if native => controls.stance(4, active, bytes),
                18 if spatial => controls.stance(8, active, bytes),
                _ => {}
            }
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_look_example_preserves_crouch_slide_packet() {
        let example = include_str!("../../docs/genesis-bindings.example.txt");
        let mut bindings = Bindings::load(example).unwrap();
        let mut controls = Controls::new(true);
        let mut bytes = Vec::new();
        controls.focus(true, &mut bytes);
        for (key, down) in [
            ("left shift", true),
            ("c", true),
            ("left ctrl", true),
            ("c", false),
            ("left ctrl", false),
        ] {
            bindings.event(key, down, &mut controls, &mut bytes, true, true);
        }
        assert_eq!(bytes, [137, 4, 137, 6, 137, 4]);
    }

    #[test]
    fn alternate_toggle_bindings_and_conflicts() {
        assert!(Bindings::load("crouch=hold,w").is_err());
        assert!(Bindings::load("jump=toggle,space").is_err());
        let mut bindings = Bindings::load("crouch=toggle,c,mouse:middle").unwrap();
        let mut controls = Controls::new(true);
        let mut bytes = Vec::new();
        controls.focus(true, &mut bytes);
        for (key, down) in [
            ("C", true),
            ("C", true),
            ("C", false),
            ("mouse:middle", true),
        ] {
            bindings.event(key, down, &mut controls, &mut bytes, true, true);
        }
        assert_eq!(bytes, [137, 2, 137, 0]);
    }
}
