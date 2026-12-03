pub mod budget;
pub mod dashboard;
pub mod settings;
pub mod statement;
pub mod summary;

#[derive(PartialEq, Eq)]
pub enum Tabs {
    Dashboard,
    Statement,
    Summary,
    Budget,
    Settings,
}
