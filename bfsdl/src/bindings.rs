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
guard=hold
context=hold,mouse:right
crouch=hold,c,left ctrl
sprint=hold,left shift
ads=hold,left alt";

const ACTIONS: [&str; 20] = [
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
    "context",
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
    context_weapon: Option<u8>,
}

impl Bindings {
    pub fn load(overrides: &str) -> Result<Self, String> {
        let mut bindings = Self {
            entries: std::array::from_fn(|_| Binding::default()),
            context_weapon: None,
        };
        bindings.apply(DEFAULTS)?;
        // Pre-Genesis binding files may explicitly assign right-click to Guard.
        if !overrides.lines().any(|line| {
            line.split_once('=')
                .is_some_and(|(key, _)| key.trim() == "context")
        }) && overrides.lines().any(|line| {
            line.split_once('=').is_some_and(|(key, value)| {
                key.trim() == "guard"
                    && value
                        .split(',')
                        .any(|source| source.trim().eq_ignore_ascii_case("mouse:right"))
            })
        }) {
            bindings.entries[19].sources.clear();
        }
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
            if sources.len() > 2 || sources.iter().any(String::is_empty) {
                return Err(format!("expected at most two bindings for {action}"));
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

    pub fn set_context_weapon(
        &mut self,
        weapon: Option<u8>,
        controls: &mut Controls,
        bytes: &mut Vec<u8>,
    ) {
        if weapon != self.context_weapon {
            self.context_weapon = weapon;
            self.refresh_aim_guard(weapon.is_some(), controls, bytes);
        }
    }

    pub fn context_held(&self) -> bool {
        self.context_weapon.is_some() && self.entries[19].active
    }

    fn refresh_aim_guard(&self, spatial: bool, controls: &mut Controls, bytes: &mut Vec<u8>) {
        let context = self.entries[19].active;
        let context_aim = context && self.context_weapon.is_some_and(|slot| slot != 2);
        let guard = self.entries[15].active || (context && !context_aim);
        let aim =
            context_aim || (self.entries[18].active && spatial && self.context_weapon != Some(2));
        controls.aim_guard(aim, guard, bytes);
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
                16 => controls.stance(2, active, bytes),
                17 if native => controls.stance(4, active, bytes),
                15 | 18 | 19 => self.refresh_aim_guard(spatial, controls, bytes),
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
    fn contextual_press_tracks_the_committed_weapon_and_never_sets_both_bits() {
        let mut bindings = Bindings::load("").unwrap();
        let mut controls = Controls::new(true);
        let mut bytes = Vec::new();
        controls.focus(true, &mut bytes);
        bindings.set_context_weapon(Some(0), &mut controls, &mut bytes);
        bindings.event("mouse:right", true, &mut controls, &mut bytes, true, true);
        bindings.event("left alt", true, &mut controls, &mut bytes, true, true);
        assert_eq!(bytes, [137, 8]);
        assert!(bindings.context_held());
        bindings.set_context_weapon(Some(1), &mut controls, &mut bytes);
        bindings.set_context_weapon(Some(2), &mut controls, &mut bytes);
        bindings.set_context_weapon(Some(3), &mut controls, &mut bytes);
        bindings.event("mouse:right", false, &mut controls, &mut bytes, true, true);
        assert_eq!(bytes, [137, 8, 137, 1, 137, 8]);
        bindings.event("left alt", false, &mut controls, &mut bytes, true, true);
        assert_eq!(&bytes[6..], [137, 0]);
    }

    #[test]
    fn contextual_press_releases_on_pause_or_focus_loss() {
        for lose_focus in [false, true] {
            let mut bindings = Bindings::load("").unwrap();
            let mut controls = Controls::new(true);
            let mut bytes = Vec::new();
            controls.focus(true, &mut bytes);
            bindings.set_context_weapon(Some(2), &mut controls, &mut bytes);
            bindings.event("mouse:right", true, &mut controls, &mut bytes, true, true);
            if lose_focus {
                controls.focus(false, &mut bytes);
                controls.focus(true, &mut bytes);
            } else {
                controls.pause(&mut bytes);
            }
            bindings.reset();
            controls.pause(&mut bytes);
            assert!(!bindings.context_held());
            assert!(bytes.windows(2).any(|packet| packet == [137, 0]));
            bytes.clear();
            bindings.set_context_weapon(Some(0), &mut controls, &mut bytes);
            assert!(bytes.is_empty());
        }
    }

    #[test]
    fn historical_and_explicit_guard_bindings_are_preserved() {
        for (config, slot) in [("", None), ("guard=hold,mouse:right", Some(0))] {
            let mut bindings = Bindings::load(config).unwrap();
            let mut controls = Controls::new(true);
            let mut bytes = Vec::new();
            controls.focus(true, &mut bytes);
            bindings.set_context_weapon(slot, &mut controls, &mut bytes);
            bindings.event("mouse:right", true, &mut controls, &mut bytes, true, true);
            assert_eq!(bytes, [137, 1]);
        }
    }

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
