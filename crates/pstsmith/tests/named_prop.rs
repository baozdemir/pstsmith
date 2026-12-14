use std::collections::BTreeSet;

use pstsmith::{messaging::named_prop::NamedPropertyId, open_store};

#[test]
fn stream_string_reads_every_name() {
    // Every name the entry stream of Empty.pst points at is in stream_string(), in offset order.
    let store = open_store(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/Empty.pst")).unwrap();
    let map = store.named_property_map().unwrap();
    let properties = map.properties();
    let offsets: BTreeSet<u32> = properties
        .stream_entry()
        .unwrap()
        .iter()
        .filter_map(|entry| match entry.id() {
            NamedPropertyId::StringOffset(offset) => Some(offset),
            NamedPropertyId::Number(_) => None,
        })
        .collect();
    let expected: Vec<String> = offsets
        .iter()
        .map(|offset| properties.lookup_string(*offset).unwrap().to_string())
        .collect();
    let names: Vec<String> = properties
        .stream_string()
        .unwrap()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(expected.len() > 1, "Empty.pst holds several string names");
    assert_eq!(names, expected);
}
