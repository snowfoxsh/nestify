mod definitions {
    use nestify::nest;

    nest! {
        pub struct NamedOuter {
            pub inner: pub struct NamedInner {
                pub value: i32,
            },
        }
    }

    nest! {
        pub struct TupleOuter(pub struct TupleInner)
    }
}

mod consumer {
    use super::definitions::{NamedInner, NamedOuter, TupleInner, TupleOuter};

    #[test]
    fn constructs_and_reads_public_named_and_tuple_fields() {
        let named = NamedOuter {
            inner: NamedInner { value: 42 },
        };
        assert_eq!(named.inner.value, 42);

        let tuple = TupleOuter(TupleInner);
        let TupleInner = tuple.0;
    }
}
