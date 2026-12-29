import Foundation

/// Internal, not private: offPool (both overloads) and offPoolTask, in their own files, share this executor.
final class OffPoolExecutor: TaskExecutor {
    func enqueue(_ job: consuming ExecutorJob) {
        let unownedJob = UnownedJob(job)
        let thread = Thread {
            unownedJob.runSynchronously(on: self.asUnownedTaskExecutor())
        }
        thread.name = offPoolThreadName
        thread.start()
    }
}

let offPoolExecutor = OffPoolExecutor()
