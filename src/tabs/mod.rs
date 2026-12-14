pub mod budget;
pub mod settings;
pub mod statement;
pub mod summary;

#[derive(serde::Serialize, serde::Deserialize, smart_default::SmartDefault, PartialEq, Eq)]
pub enum Tabs {
    #[default]
    Statement,
    Summary,
    Budget,
    Settings,
}
