//! Settings consumed by visual presentation only.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum GraphicsProfile {
    #[default]
    Reference,
    Industrial,
}
