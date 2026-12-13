pub mod budget;
pub mod settings;
pub mod statement;
pub mod summary;

#[derive(PartialEq, Eq)]
pub enum Tabs {
    Statement,
    Summary,
    Budget,
    Settings,
}
