pub use crate::system::process::ProcessService;

#[cfg(any(test, feature = "test-support"))]
#[path = "process_test_support.rs"]
mod process_test_support;

#[cfg(test)]
mod tests {
    use super::ProcessService;

    #[test]
    fn creates_a_command_for_the_requested_program() {
        let command = ProcessService::create_command("krr-test-command");
        assert_eq!(command.get_program(), "krr-test-command");
    }
}
