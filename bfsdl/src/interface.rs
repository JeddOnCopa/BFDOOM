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
        S::Settings(_) | S::Credits | S::LoadError(_) => &[("Back", A::Back)],
        S::Playing(_) | S::Loading(_) => &[],
    }
}

#[derive(Default)]
pub struct Navigation {
    screen: Screen,
    selected: usize,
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
        let previous = self.screen;
        let effect = self.screen.apply(action);
        if self.screen != previous {
            self.selected = 0;
        }
        effect
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
