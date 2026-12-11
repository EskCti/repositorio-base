use async_trait::async_trait;

use crate::DomainResult;

#[async_trait]
pub trait UseCase<I, O> {
    async fn execute(&self, input: I) -> DomainResult<O>;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct EchoUseCase;

    #[async_trait]
    impl UseCase<i32, i32> for EchoUseCase {
        async fn execute(&self, input: i32) -> DomainResult<i32> {
            Ok(input + 1)
        }
    }

    #[tokio::test]
    async fn use_case_executes_async() {
        let output = EchoUseCase.execute(41).await.unwrap();
        assert_eq!(output, 42);
    }
}
