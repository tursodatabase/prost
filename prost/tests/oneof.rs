#![cfg(feature = "derive")]

use prost::{Message, Oneof};

#[test]
fn merge_raw_variant() {
    #[derive(Oneof, PartialEq)]
    enum Choice {
        #[prost(uint32, tag = "1")]
        #[allow(non_camel_case_types)]
        r#type(u32),
    }

    #[derive(Message, PartialEq)]
    struct Record {
        #[prost(oneof = "Choice", tags = "1")]
        choice: Option<Choice>,
    }

    let record = Record::decode(&[8, 42][..]).unwrap();
    assert_eq!(record.choice, Some(Choice::r#type(42)));
}
