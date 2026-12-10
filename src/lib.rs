use std::{thread, 
    sync::{mpsc, Arc, Mutex},
};

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

type Job = Box<dyn FnOnce() + Send + 'static>;

impl ThreadPool {
    /// Create a new ThreadPool.
    ///
    /// The size is the number of threads in the pool.
    ///
    /// Alternatively, you could use a build function to return a Result, 
    /// but for this example, we'll keep it simple and just panic if the size is zero.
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

        ThreadPool { workers, sender: Some(sender) }
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);

        self.sender.as_ref().unwrap().send(job).unwrap();
    }
}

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


struct Worker {
    id: usize,
    thread: thread::JoinHandle<()>,
}

impl Worker {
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
                    .lock().expect("Worker {id} should be able to lock the receiver.")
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
