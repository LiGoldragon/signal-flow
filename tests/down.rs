#![cfg(feature = "datom")]

use datom_codec::{Actualizing, Budget, Datomizable, Potential};
use protos::{Compactable, Protosizable, ReaderBudget};
use signal_flow::{Address, Aspect, Model, Output, Topic};

#[test]
fn down_is_an_address_and_not_an_admission_receipt() {
    let down = Output::Down(Address {
        aspect: Aspect::Field,
        topic: Topic("holdTest".into()),
        model: Model::Luna,
    });
    let text = "Down.{ Field holdTest Luna }";
    assert_eq!(down.datomize(vec![]).protosize().compact(), text);
    let mut budget = Budget {
        remaining: 4096,
        reader: ReaderBudget::try_from(4096).unwrap(),
        depth: 0,
        maximum_depth: 1024,
    };
    assert_eq!(
        Potential::<Output>::from(text)
            .actualize(&mut budget)
            .unwrap(),
        down
    );
    let archive = rkyv::to_bytes::<rkyv::rancor::Error>(&down).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Output, rkyv::rancor::Error>(&archive).unwrap(),
        down
    );
}
