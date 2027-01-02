use budgy::{
    table::{Table, TableKind},
    types::BudgyError,
};
use wasm_bindgen_test::*;

const BUDGET_BYTES: &[u8] = include_bytes!("../../tests/fixtures/budget.csv");
const STATEMENT_BYTES: &[u8] = include_bytes!("../../tests/fixtures/statement.csv");
const SUMMARY_BYTES: &[u8] = include_bytes!("../../tests/fixtures/summary.csv");

#[wasm_bindgen_test]
fn budget_import() -> Result<(), BudgyError> {
    let name = "budget.csv".to_owned();
    let table = Table::from_import_file(name.clone(), BUDGET_BYTES.to_vec())?;

    assert_eq!(table.name, name, "Table name does not match");
    assert_eq!(table.kind, TableKind::Budget, "Table parsed incorrectly");

    Ok(())
}

#[wasm_bindgen_test]
fn statement_import() -> Result<(), BudgyError> {
    let name = "statement.csv".to_owned();
    let table = Table::from_import_file(name.clone(), STATEMENT_BYTES.to_vec())?;

    assert_eq!(table.name, name, "Table name does not match");
    assert_eq!(table.kind, TableKind::Statement, "Table parsed incorrectly");

    Ok(())
}

#[wasm_bindgen_test]
fn summary_import() -> Result<(), BudgyError> {
    let name = "summary.csv".to_owned();
    let table = Table::from_import_file(name.clone(), SUMMARY_BYTES.to_vec())?;

    assert_eq!(table.name, name, "Table name does not match");
    assert_eq!(table.kind, TableKind::Summary, "Table parsed incorrectly");

    Ok(())
}
