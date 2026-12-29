use std::sync::mpsc;
use std::thread;

use mootx01_cli::test_support::community::transfer::{ThreadJobRunner, TransferJobRunner};

#[test]
fn runs_the_job_on_another_thread() {
    let (sender, receiver) = mpsc::channel();
    ThreadJobRunner.run(Box::new(move || sender.send(thread::current().id()).unwrap()));
    assert_ne!(receiver.recv().unwrap(), thread::current().id());
}
