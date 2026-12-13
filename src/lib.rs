//! A simple thread pool implementation in Rust.
//!
//! The thread pool maintains a fixed number of worker threads that receive and execute jobs from a shared message channel.

use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
};

/// A pool of worker threads that execute submitted jobs.
///
/// The thread pool maintains a fixed number of workers that receive and
/// execute jobs from a shared message channel.
pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

/// A job that can be sent to a worker thread and executed once.
type Job = Box<dyn FnOnce() + Send + 'static>;

impl ThreadPool {
    /// Create a new ThreadPool with the specified number of threads.
    ///
    /// # Panics
    ///
    /// The `new` function will panic if the size is zero.
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);

        let (sender, receiver) = mpsc::channel();

        let receiver = Arc::new(Mutex::new(receiver));

        // with_capacity preallocates the size of the vector to optimize performance
        let mut workers = Vec::with_capacity(size);

        for _ in 0..size {
            // generate an id for each worker
            let id = workers.len();

            // create a new worker and push it to the vector
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    /// Sends a job to the thread pool for execution.
    ///
    /// The job is executed by the next available worker thread.    
    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);

        self.sender.as_ref().unwrap().send(job).unwrap();
    }
}

/// Shuts down the thread pool when it goes out of scope.
///
/// Drops the message sender to disconnect the channel, allowing workers
/// to finish their current jobs and exit their receive loops. Then joins
/// each worker thread to ensure they have finished before the pool is dropped.
//
// Note that, because drop can be called when panicking, the unwrap could also panic and cause a double panic,
// which immediately crashes the program and ends any cleanup in progress. This is fine for an example program,
// but it isn’t recommended for production code.
impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());

        for worker in self.workers.drain(..) {
            println!("Shutting down worker {}", worker.id);

            worker.thread.join().unwrap();
        }
    }
}

/// A worker thread responsible for receiving and executing jobs.
struct Worker {
    id: usize,
    thread: thread::JoinHandle<()>,
}

impl Worker {
    /// Creates a new worker and starts its thread.
    ///
    /// The worker waits for jobs on the shared receiver and executes them
    /// as they become available. It exits when the message channel disconnects.
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        // Worker::new spawns a thread and attaches an id to it.
        //
        // # Panics
        //
        // thread::spawn will panic if the thread cannot be created.
        // In production code, you might want to use thread::Builder which returns a Result.
        let thread = thread::spawn(move || {
            // loop { let job = [...]} is used here because let drops the mutex once the job is received.
            // while let, if let, and match would not work because they would hold the mutex lock for the entire block,
            // preventing other threads from accessing the receiver until the job is processed.
            loop {
                let message = receiver
                    .lock()
                    .expect("Worker {id} should be able to lock the receiver.")
                    .recv();

                match message {
                    Ok(job) => {
                        println!("Worker {id} got a job; executing.");

                        job();
                    }
                    Err(_) => {
                        println!("Worker {id} disconnected; shutting down.");
                        break;
                    }
                }
            }
        });

        Worker { id, thread }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    #[test]

    fn test_graceful_shutdown() {
        {
            let _pool = ThreadPool::new(4);
        } // drop executes here

        assert!(true); // meaningless assertion to prove that the code gets to this point
    }

    #[test]
    fn test_worker_count() {
        let pool = ThreadPool::new(10);

        assert_eq!(pool.workers.len(), 10)
    }

    #[test]
    fn test_execute() {
        let pool = ThreadPool::new(1);
        let (tx, rx) = mpsc::channel();

        pool.execute(move || {
            let result = 2 + 2;
            tx.send(result).unwrap();
        });

        assert_eq!(rx.recv().unwrap(), 4);
    }

    #[test]
    fn test_concurrent_executions() {
        let pool = ThreadPool::new(4);
        let (tx, rx) = mpsc::channel();
        let mut received = Vec::new();

        // pass off the jobs which in this case is just to simply announce which job they have.
        //
        // we don't need a reference to thread because the for loop makes the variable fresh in each loop.
        for thread in 0..4 {
            let tx = tx.clone();

            pool.execute(move || {
                tx.send(thread).unwrap();
            });
        }

        // receipt of responses is saved separately because we want to see the jobs actually running concurrently.
        for _ in 0..4 {
            received.push(rx.recv().unwrap());
        }

        // sort is sort of required because threads don't necessarily execute in order.
        received.sort();
        assert_eq!(received, [0, 1, 2, 3]);
    }

    #[test]
    #[should_panic]
    fn test_zero_sized_pool() {
        ThreadPool::new(0);
    }
}
