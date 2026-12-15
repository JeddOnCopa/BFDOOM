//! Platform-independent session navigation. The frontend owns the VM and SDL resources.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Scenario {
    Nightfall,
    Genesis450,
    Genesis550,
    Genesis650,
}

impl Scenario {
    pub const ALL: [Self; 4] = [
        Self::Nightfall,
        Self::Genesis550,
        Self::Genesis450,
        Self::Genesis650,
    ];

    pub fn filename(self) -> &'static str {
        match self {
            Self::Nightfall => "kinetic-spatial-continuous-campaign.bf",
            Self::Genesis450 => "genesis-lab-450.bf",
            Self::Genesis550 => "genesis-lab-550.bf",
            Self::Genesis650 => "genesis-lab-650.bf",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Departure {
    Restart,
    Main,
    Exit,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Screen {
    #[default]
    Main,
    Scenarios,
    Loading(Scenario),
    Playing(Scenario),
    Paused(Scenario),
    Confirm(Scenario, Departure),
    Ended(Scenario, bool),
    LoadError(Scenario),
    Settings(Option<Scenario>),
    Credits,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Setting {
    Resolution,
    FrameLimit,
    Effects,
    Pistol,
    Reset,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Preferences {
    resolution: usize,
    frame_limit: usize,
    pub reduced_effects: bool,
    pub layered_viewmodel: bool,
}

impl Preferences {
    const SIZES: [(usize, usize); 3] = [(320, 200), (640, 360), (960, 540)];
    const FPS: [u64; 3] = [60, 30, 120];

    pub fn size(self) -> (usize, usize) {
        Self::SIZES[self.resolution]
    }

    pub fn fps(self) -> u64 {
        Self::FPS[self.frame_limit]
    }

    fn cycle(&mut self, setting: Setting) {
        match setting {
            Setting::Resolution => self.resolution = (self.resolution + 1) % Self::SIZES.len(),
            Setting::FrameLimit => self.frame_limit = (self.frame_limit + 1) % Self::FPS.len(),
            Setting::Effects => self.reduced_effects = !self.reduced_effects,
            Setting::Pistol => self.layered_viewmodel = !self.layered_viewmodel,
            Setting::Reset => *self = Self::default(),
        }
    }

    pub fn encode(self) -> String {
        format!(
            "1 {} {} {} {}\n",
            self.resolution,
            self.frame_limit,
            u8::from(self.reduced_effects),
            u8::from(self.layered_viewmodel)
        )
    }

    pub fn decode(text: &str) -> Option<Self> {
        let mut fields = text.split_ascii_whitespace();
        if fields.next()? != "1" {
            return None;
        }
        let resolution = fields.next()?.parse().ok()?;
        let frame_limit = fields.next()?.parse().ok()?;
        let boolean = |field| match field {
            "0" => Some(false),
            "1" => Some(true),
            _ => None,
        };
        let reduced_effects = boolean(fields.next()?)?;
        let layered_viewmodel = boolean(fields.next()?)?;
        if resolution >= Self::SIZES.len()
            || frame_limit >= Self::FPS.len()
            || fields.next().is_some()
        {
            return None;
        }
        Some(Self {
            resolution,
            frame_limit,
            reduced_effects,
            layered_viewmodel,
        })
    }

    /// Write a new file completely before replacing the previous preferences.
    pub fn save(self, path: &std::path::Path) -> std::io::Result<()> {
        use std::{fs, io::Write};
        let staged = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&staged)?;
        let result = file
            .write_all(self.encode().as_bytes())
            .and_then(|()| file.sync_all());
        drop(file);
        let result = result.and_then(|()| fs::rename(&staged, path));
        if result.is_err() {
            let _ = fs::remove_file(staged);
        }
        result
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Action {
    Play,
    Select(Scenario),
    Loaded,
    LoadFailed,
    Pause,
    Resume,
    End(bool),
    Depart(Departure),
    Confirm,
    Back,
    Settings,
    Credits,
    Change(Setting),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Effect {
    None,
    Load(Scenario),
    StopInput,
    ResumeInput,
    DropSession,
    Exit,
}

impl Screen {
    pub fn apply(&mut self, action: Action) -> Effect {
        use Action as A;
        use Effect as E;
        use Screen as S;

        let (next, effect) = match (*self, action) {
            (S::Main, A::Play) => (S::Scenarios, E::None),
            (S::Main, A::Credits) => (S::Credits, E::None),
            (S::Main, A::Settings) => (S::Settings(None), E::None),
            (S::Main, A::Depart(Departure::Exit)) => (S::Main, E::Exit),
            (S::Scenarios, A::Select(s)) => (S::Loading(s), E::Load(s)),
            (S::Loading(s), A::Loaded) => (S::Playing(s), E::ResumeInput),
            (S::Loading(s), A::LoadFailed) => (S::LoadError(s), E::DropSession),
            (S::Playing(s), A::Pause) => (S::Paused(s), E::StopInput),
            (S::Playing(s), A::End(won)) => (S::Ended(s, won), E::StopInput),
            (S::Paused(s), A::Resume | A::Back) => (S::Playing(s), E::ResumeInput),
            (S::Paused(s), A::Settings) => (S::Settings(Some(s)), E::None),
            (S::Paused(s), A::Depart(d)) => (S::Confirm(s, d), E::None),
            (S::Settings(Some(s)) | S::Confirm(s, _), A::Back) => (S::Paused(s), E::None),
            (S::Confirm(s, Departure::Restart), A::Confirm)
            | (S::Ended(s, _), A::Depart(Departure::Restart)) => (S::Loading(s), E::Load(s)),
            (S::Confirm(_, Departure::Main), A::Confirm)
            | (S::Ended(_, _), A::Depart(Departure::Main) | A::Back) => (S::Main, E::DropSession),
            (S::Confirm(_, Departure::Exit), A::Confirm)
            | (S::Ended(_, _), A::Depart(Departure::Exit)) => (S::Main, E::Exit),
            (S::LoadError(_), A::Back) => (S::Scenarios, E::None),
            (S::Credits | S::Scenarios | S::Settings(None), A::Back) => (S::Main, E::None),
            _ => return E::None,
        };
        *self = next;
        effect
    }
}

/// The presentation adapter renders this ordered list and passes row hits back
/// to Navigation. Disabled and hidden screens expose no selectable rows.
pub fn entries(screen: Screen) -> &'static [(&'static str, Action)] {
    use Action as A;
    use Departure as D;
    use Screen as S;
    match screen {
        S::Main => &[
            ("Play", A::Play),
            ("Settings", A::Settings),
            ("Credits", A::Credits),
            ("Exit", A::Depart(D::Exit)),
        ],
        S::Scenarios => &[
            ("Nightfall campaign", A::Select(Scenario::Nightfall)),
            (
                "Genesis Lab 550 ms (experimental)",
                A::Select(Scenario::Genesis550),
            ),
            (
                "Genesis Lab 450 ms (experimental)",
                A::Select(Scenario::Genesis450),
            ),
            (
                "Genesis Lab 650 ms (experimental)",
                A::Select(Scenario::Genesis650),
            ),
            ("Back", A::Back),
        ],
        S::Paused(_) => &[
            ("Resume", A::Resume),
            ("Settings", A::Settings),
            ("Restart", A::Depart(D::Restart)),
            ("Main Menu", A::Depart(D::Main)),
            ("Exit", A::Depart(D::Exit)),
        ],
        S::Confirm(_, _) => &[("Cancel", A::Back), ("Confirm", A::Confirm)],
        S::Ended(_, _) => &[
            ("Main Menu", A::Depart(D::Main)),
            ("Restart", A::Depart(D::Restart)),
            ("Exit", A::Depart(D::Exit)),
        ],
        S::Settings(_) => &[
            ("Resolution", A::Change(Setting::Resolution)),
            ("FPS limit", A::Change(Setting::FrameLimit)),
            ("Effects", A::Change(Setting::Effects)),
            ("Weapon viewmodels", A::Change(Setting::Pistol)),
            ("Restore defaults", A::Change(Setting::Reset)),
            ("Back", A::Back),
        ],
        S::Credits | S::LoadError(_) => &[("Back", A::Back)],
        S::Playing(_) | S::Loading(_) => &[],
    }
}

#[derive(Default)]
pub struct Navigation {
    screen: Screen,
    selected: usize,
    pub preferences: Preferences,
}

impl Navigation {
    pub fn screen(&self) -> Screen {
        self.screen
    }

    pub fn selected(&self) -> Option<usize> {
        let rows = entries(self.screen);
        (!rows.is_empty()).then_some(self.selected)
    }

    pub fn move_focus(&mut self, step: i8) {
        let count = entries(self.screen).len();
        if count != 0 {
            self.selected =
                (self.selected as isize + isize::from(step)).rem_euclid(count as isize) as usize;
        }
    }

    pub fn select_row(&mut self, row: usize) -> Effect {
        let Some(&(_, action)) = entries(self.screen).get(row) else {
            return Effect::None;
        };
        self.selected = row;
        self.dispatch(action)
    }

    pub fn activate(&mut self) -> Effect {
        self.select_row(self.selected)
    }

    pub fn dispatch(&mut self, action: Action) -> Effect {
        if let (Screen::Settings(_), Action::Change(setting)) = (self.screen, action) {
            self.preferences.cycle(setting);
            return Effect::None;
        }
        let previous = self.screen;
        let effect = self.screen.apply(action);
        if self.screen != previous {
            self.selected = 0;
        }
        effect
    }
}

/// Fixed character grid fitted by the same renderer used for hit testing.
pub const MENU_WIDTH: usize = 46;
pub const FIRST_OPTION: usize = 7;
pub fn menu_rows(
    nav: &Navigation,
    message: &str,
    pressed: Option<usize>,
) -> Vec<Vec<crate::frame::Cell>> {
    use crate::frame::Cell;
    let title = match nav.screen() {
        Screen::Main => "MAIN MENU",
        Screen::Scenarios => "SELECT SCENARIO",
        Screen::Paused(_) => "PAUSED",
        Screen::Confirm(_, _) => "DISCARD THIS SESSION?",
        Screen::Ended(_, true) => "VICTORY",
        Screen::Ended(_, false) => "DEFEAT",
        Screen::Loading(_) => "LOADING",
        Screen::LoadError(_) => "SCENARIO COULD NOT START",
        Screen::Settings(_) => "SETTINGS",
        Screen::Credits => "CREDITS",
        Screen::Playing(_) => "",
    };
    let mut rows = vec![vec![Cell { byte: b' ', ink: 7 }; MENU_WIDTH]; 16];
    let mut line = |y: usize, text: &str, ink| {
        for (cell, byte) in rows[y].iter_mut().skip(2).zip(text.bytes()) {
            *cell = Cell {
                byte: if byte.is_ascii_graphic() { byte } else { b' ' },
                ink,
            };
        }
    };
    line(1, "ARITHMETIC WARFARE", 14);
    line(2, "Eight Instructions Studios", 7);
    line(4, title, 15);
    for (index, (label, action)) in entries(nav.screen()).iter().enumerate() {
        let preferences = nav.preferences;
        let detail = match action {
            Action::Change(Setting::Resolution) => {
                let (w, h) = preferences.size();
                format!("  {w}x{h}{}", if w == 960 { " experimental" } else { "" })
            }
            Action::Change(Setting::FrameLimit) => format!(
                "  {}{}",
                preferences.fps(),
                if preferences.fps() == 120 {
                    " experimental"
                } else {
                    ""
                }
            ),
            Action::Change(Setting::Effects) => if preferences.reduced_effects {
                "  Reduced"
            } else {
                "  Standard"
            }
            .into(),
            Action::Change(Setting::Pistol) => if preferences.layered_viewmodel {
                "  Layered"
            } else {
                "  3D experimental"
            }
            .into(),
            _ => String::new(),
        };
        let selected = nav.selected() == Some(index);
        let color = if pressed == Some(index) {
            11
        } else if selected {
            14
        } else {
            7
        };
        line(
            FIRST_OPTION + index,
            &format!("{} {label}{detail}", if selected { ">" } else { " " }),
            color,
        );
    }
    if matches!(nav.screen(), Screen::Settings(Some(_))) {
        line(13, "Changes apply to the next session.", 11);
    }
    if nav.screen() == Screen::Credits {
        line(9, "Engineered differently. Naturally designed.", 14);
    }
    for (y, part) in message
        .as_bytes()
        .chunks(MENU_WIDTH - 2)
        .take(2)
        .enumerate()
    {
        line(13 + y, &String::from_utf8_lossy(part), 11);
    }
    rows
}

pub fn menu_hit(
    rows: &[Vec<crate::frame::Cell>],
    screen: Screen,
    window: (u32, u32),
    point: (f32, f32),
) -> Option<usize> {
    let fit = crate::frame::fit(rows, window)?;
    let x = (point.0 - fit.left) / fit.scale;
    let y = (point.1 - fit.top) / fit.scale;
    if !(0.0..(MENU_WIDTH * 8) as f32).contains(&x) || y < 0.0 || !y.is_finite() {
        return None;
    }
    let row = (y as usize / 9).checked_sub(FIRST_OPTION)?;
    (row < entries(screen).len()).then_some(row)
}

impl Navigation {
    pub fn hover(&mut self, row: usize) {
        if row < entries(self.screen).len() {
            self.selected = row;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn result_menu_displays_supplied_statistics_for_both_outcomes() {
        for won in [false, true] {
            let mut navigation = Navigation::default();
            navigation.dispatch(Action::Play);
            navigation.dispatch(Action::Select(Scenario::Genesis550));
            navigation.dispatch(Action::Loaded);
            navigation.dispatch(Action::Pause);
            assert_eq!(navigation.dispatch(Action::Resume), Effect::ResumeInput);
            navigation.dispatch(Action::End(won));
            let rows = menu_rows(&navigation, "Turns 7  Shots 5  Kills 2", None);
            let line = |row: usize| {
                String::from_utf8(rows[row].iter().map(|cell| cell.byte).collect()).unwrap()
            };
            assert_eq!(line(4).trim(), if won { "VICTORY" } else { "DEFEAT" });
            assert_eq!(line(13).trim(), "Turns 7  Shots 5  Kills 2");
            assert_eq!(
                navigation.dispatch(Action::Depart(Departure::Restart)),
                Effect::Load(Scenario::Genesis550)
            );
        }
    }

    #[test]
    fn preference_write_preserves_previous_data_if_staging_fails() {
        let dir = std::env::temp_dir().join(format!(
            "arithmetic-warfare-preferences-{}",
            std::process::id()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("preferences.txt");
        let original = Preferences::default();
        original.save(&path).unwrap();
        let mut changed = original;
        changed.cycle(Setting::Pistol);
        let staged = path.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::write(&staged, "incomplete").unwrap();
        assert!(changed.save(&path).is_err());
        assert_eq!(
            Preferences::decode(&std::fs::read_to_string(&path).unwrap()),
            Some(original)
        );
        std::fs::remove_file(staged).unwrap();
        changed.save(&path).unwrap();
        assert_eq!(
            Preferences::decode(&std::fs::read_to_string(&path).unwrap()),
            Some(changed)
        );
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn repeated_sessions_start_at_fresh_focus() {
        let mut nav = Navigation::default();
        for scenario in Scenario::ALL.into_iter().cycle().take(32) {
            assert_eq!(nav.selected(), Some(0));
            nav.activate();
            nav.dispatch(Action::Select(scenario));
            nav.dispatch(Action::Loaded);
            nav.dispatch(Action::Pause);
            nav.select_row(2);
            assert_eq!(nav.select_row(1), Effect::Load(scenario));
            nav.dispatch(Action::Loaded);
            nav.dispatch(Action::End(true));
            assert_eq!(nav.activate(), Effect::DropSession);
            assert_eq!(nav.screen(), Screen::Main);
        }
    }

    #[test]
    fn settings_validate_and_round_trip() {
        let mut nav = Navigation::default();
        nav.dispatch(Action::Settings);
        nav.dispatch(Action::Change(Setting::Resolution));
        nav.dispatch(Action::Change(Setting::Effects));
        assert_eq!(nav.preferences.size(), (640, 360));
        assert!(nav.preferences.reduced_effects);
        assert_eq!(
            Preferences::decode(&nav.preferences.encode()),
            Some(nav.preferences)
        );
        for invalid in ["", "2 0 0 0 0", "1 3 0 0 0", "1 0 0 4 0", "1 0 0 0 0 extra"] {
            assert_eq!(Preferences::decode(invalid), None, "{invalid}");
        }
        nav.dispatch(Action::Change(Setting::Reset));
        assert_eq!(nav.preferences, Preferences::default());
    }

    #[test]
    fn hit_test_tracks_letterbox_and_hover_does_not_activate() {
        let mut nav = Navigation::default();
        let rows = menu_rows(&nav, "", None);
        let fit = crate::frame::fit(&rows, (1000, 580)).unwrap();
        let y = fit.top + (FIRST_OPTION + 1) as f32 * 9.0 * fit.scale + 1.0;
        assert_eq!(
            menu_hit(&rows, nav.screen(), (1000, 580), (fit.left - 1.0, y)),
            None
        );
        let hit = menu_hit(&rows, nav.screen(), (1000, 580), (fit.left + 1.0, y));
        assert_eq!(hit, Some(1));
        nav.hover(hit.unwrap());
        assert_eq!(nav.screen(), Screen::Main);
        nav.activate();
        assert_eq!(nav.screen(), Screen::Settings(None));
    }

    #[test]
    fn keyboard_and_pointer_share_order_and_confirmation_defaults_to_cancel() {
        let mut navigation = Navigation::default();
        navigation.move_focus(-1);
        assert_eq!(navigation.activate(), Effect::Exit);
        navigation.move_focus(1);
        assert_eq!(navigation.activate(), Effect::None);
        assert_eq!(navigation.screen(), Screen::Scenarios);
        assert_eq!(navigation.select_row(usize::MAX), Effect::None);
        assert_eq!(navigation.select_row(1), Effect::Load(Scenario::Genesis550));
        assert_eq!(navigation.selected(), None);
        assert_eq!(navigation.dispatch(Action::Loaded), Effect::ResumeInput);
        assert_eq!(navigation.dispatch(Action::Pause), Effect::StopInput);
        assert_eq!(navigation.select_row(3), Effect::None);
        assert_eq!(navigation.activate(), Effect::None);
        assert_eq!(navigation.screen(), Screen::Paused(Scenario::Genesis550));
    }

    #[test]
    fn pause_confirmation_and_restart_preserve_the_session_until_confirmed() {
        let s = Scenario::Genesis550;
        let mut screen = Screen::Main;
        assert_eq!(screen.apply(Action::Play), Effect::None);
        assert_eq!(screen.apply(Action::Select(s)), Effect::Load(s));
        assert_eq!(screen.apply(Action::Loaded), Effect::ResumeInput);
        assert_eq!(screen.apply(Action::Pause), Effect::StopInput);
        assert_eq!(
            screen.apply(Action::Depart(Departure::Restart)),
            Effect::None
        );
        assert_eq!(screen.apply(Action::Resume), Effect::None);
        assert_eq!(screen.apply(Action::Back), Effect::None);
        assert_eq!(screen, Screen::Paused(s));
        assert_eq!(screen.apply(Action::Resume), Effect::ResumeInput);
        screen.apply(Action::Pause);
        screen.apply(Action::Depart(Departure::Restart));
        assert_eq!(screen.apply(Action::Confirm), Effect::Load(s));
        assert_eq!(screen, Screen::Loading(s));
    }

    #[test]
    fn missing_content_returns_to_selection_and_ending_returns_to_main() {
        let s = Scenario::Nightfall;
        let mut screen = Screen::Scenarios;
        screen.apply(Action::Select(s));
        assert_eq!(screen.apply(Action::LoadFailed), Effect::DropSession);
        assert_eq!(screen, Screen::LoadError(s));
        screen.apply(Action::Back);
        screen.apply(Action::Select(s));
        screen.apply(Action::Loaded);
        assert_eq!(screen.apply(Action::End(false)), Effect::StopInput);
        assert_eq!(screen.apply(Action::Back), Effect::DropSession);
        assert_eq!(screen, Screen::Main);
    }
}
