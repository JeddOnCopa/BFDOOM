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

#[cfg(test)]
mod tests {
    use super::*;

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
