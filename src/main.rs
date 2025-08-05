// Got to understand the "Multithrreading" in rust.

use std::sync::{Arc, Mutex};
use std::thread;
use crossbeam::channel;

const NUM_WORKERS: usize = 4;
const NUM_JOBS: usize = 10000;

fn main() {
    // Shared counter across all jobs
    let counter = Arc::new(Mutex::new(0));

    // Create channel for job queue
    let (sender, receiver) = channel::unbounded::<()>();

    // Arc the receiver so threads can clone it
    let receiver = Arc::new(receiver);

    // Spawn worker threads
    let mut handles = vec![];

    for id in 0..NUM_WORKERS {
        let rx = Arc::clone(&receiver);
        let counter = Arc::clone(&counter);

        let handle = thread::spawn(move || {
            while let Ok(_) = rx.recv() {
                let mut num = counter.lock().unwrap();
                *num += 1;

                // Optional: simulate work
                // std::thread::sleep(std::time::Duration::from_micros(10));
            }

            println!("Worker {id} done.");
        });

        handles.push(handle);
    }

    // Send jobs to the workers
    for _ in 0..NUM_JOBS {
        sender.send(()).unwrap(); // simple job — increment counter
    }

    // Drop sender to signal workers to stop
    drop(sender);

    // Wait for all threads to complete
    for handle in handles {
        handle.join().unwrap();
    }

    // Print the final counter value
    println!("Final counter: {}", *counter.lock().unwrap());
}

