use uuid::Uuid;

pub trait Node {
    fn get_id(&self) -> Uuid;
}

#[cfg(test)]
mod hash_map {
    use super::*;

    struct TestNode {
        id: Uuid,
    }

    impl TestNode {
        fn new() -> Self {
            Self { id: Uuid::new_v4() }
        }
    }

    impl Node for TestNode {
        fn get_id(&self) -> Uuid {
            self.id
        }
    }

    #[test]
    fn one_found() {
        let a = TestNode::new();
        let b = TestNode::new();

        // println!("{}", a.get_id());

        assert_ne!(a.get_id(), b.get_id());
    }
}
