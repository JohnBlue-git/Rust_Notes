//! Runnable companion code for the ch05 networking README.
//! Each module maps to one row group in that README's mapping tables.

pub mod io_uring_event_loop;
#[cfg(unix)]
pub mod ipc;
pub mod manual_event_loop;
pub mod thread_per_connection;
pub mod tokio_event_loop;

#[cfg(test)]
mod test_support;
