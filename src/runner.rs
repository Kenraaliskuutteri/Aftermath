use crate::cli::Options;
use std::os::unix::process::ExitStatusExt;
use std::{
    io,
    process::{self, Command},
    time::{Duration, Instant},
};

pub struct Usage {
    pub code: i32,
    pub elapsed: Duration,
    pub peak: Option<i64>,
    pub user: Duration,
    pub system: Duration,
}

fn timeval(t: libc::timeval) -> Duration {
    Duration::from_secs(t.tv_sec as u64) + Duration::from_micros(t.tv_usec as u64)
}

pub fn execute(options: &Options) -> io::Result<Usage> {
    let start = Instant::now();
    let child = Command::new(&options.program).args(&options.args).spawn()?;
    let (status, usage) = wait_for(&child)?;
    #[cfg(target_pointer_width = "64")]
    let peak_kib = usage.ru_maxrss;
    #[cfg(target_pointer_width = "32")]
    let peak_kib = usage.ru_maxrss as i64;
    Ok(Usage {
        elapsed: start.elapsed(),
        code: status
            .code()
            .unwrap_or_else(|| 128 + status.signal().unwrap_or(0)),
        peak: (peak_kib > 0).then(|| peak_kib * 1024),
        user: timeval(usage.ru_utime),
        system: timeval(usage.ru_stime),
    })
}

// Wait for this PID only. A shell can exec us with previous child usage already accumulated.
fn wait_for(child: &process::Child) -> io::Result<(process::ExitStatus, libc::rusage)> {
    let pid = child.id() as libc::pid_t;
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::uninit();
    let mut raw = 0;
    loop {
        // SAFETY: both output pointers are writable and wait4 initializes them on success.
        let result = unsafe { libc::wait4(pid, &mut raw, 0, usage.as_mut_ptr()) };
        if result == pid {
            let status = process::ExitStatus::from_raw(raw);
            if status.stopped_signal().is_some() {
                continue;
            }
            // SAFETY: wait4 returned the requested child PID.
            let usage = unsafe { usage.assume_init() };
            return Ok((status, usage));
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
}
