//! Tests: the sheet of the module loads and registers in the object host (the rig of the host kit), with its five kinds and no generic
//! write word.
//!
//! Pattern: Rig rows - the real host over the real sheet, an in-memory store.

use std::path::{Path, PathBuf};

use fs_core_objects_kit::{Rig, load_sheet};
use fs_core_value::CheckedName;
use fs_module_repositories_natives::{KINDS, MODULE};

const NOW: i64 = 1_794_823_200_000;

fn sheet_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sheet")
}

fn standins_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/base_standins")
}

#[test]
fn the_sheet_reads_and_names_the_module_and_its_five_kinds() {
    let sheet = load_sheet(&sheet_dir()).expect("the sheet reads");
    assert_eq!(sheet.module.as_str(), MODULE);
    let keys: Vec<&str> = sheet.kinds.iter().map(|k| k.key.as_str()).collect();
    assert_eq!(keys, KINDS);
}

#[tokio::test]
async fn the_sheet_registers_in_the_host() {
    let rig = Rig::open_with(&sheet_dir(), &[&standins_dir()], 1 << 20, NOW)
        .await
        .expect("the host takes the kinds of the sheet");
    assert_eq!(rig.sheet.kinds.len(), KINDS.len());
}
