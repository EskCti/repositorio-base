/// Marcador de Value Object: imutável, comparável por valor e debugável.
pub trait ValueObject: Clone + PartialEq + Eq + std::fmt::Debug {}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, PartialEq, Eq, Debug)]
    struct Sample(String);

    impl ValueObject for Sample {}

    #[test]
    fn value_object_is_clone_eq_and_debug() {
        let a = Sample("x".into());
        let b = a.clone();
        assert_eq!(a, b);
        assert_eq!(format!("{a:?}"), "Sample(\"x\")");
    }
}
