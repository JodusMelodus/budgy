pub mod budget;
pub mod settings;
pub mod statement;
pub mod summary;

#[derive(
    serde::Serialize,
    serde::Deserialize,
    smart_default::SmartDefault,
    PartialEq,
    Eq,
    derive_more::Debug,
    strum::EnumIter,
    strum::Display,
)]
pub enum Tabs {
    #[default]
    #[debug("Statement")]
    #[strum(to_string = "📄")]
    Statement,
    #[debug("Budget")]
    #[strum(to_string = "💳")]
    Budget,
    #[debug("Summary")]
    #[strum(to_string = "📨")]
    Summary,
    #[debug("Settings")]
    #[strum(to_string = "⚙️")]
    Settings,
}
