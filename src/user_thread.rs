
pub mod thread_test;

pub fn create_user_thread() -> thread_test::UserThread {
    thread_test::UserThread::new()
}