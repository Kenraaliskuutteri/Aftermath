use signal_hook::{SigId, flag, low_level::unregister};
use std::io::{self, Write};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

const IN: i32 = libc::STDIN_FILENO;
const OUT: i32 = libc::STDERR_FILENO;

pub(super) fn dimensions() -> io::Result<(usize, usize)> {
    // SAFETY: TIOCGWINSZ writes a winsize into the supplied storage on success.
    unsafe {
        let mut ws = std::mem::zeroed::<libc::winsize>();
        if libc::ioctl(OUT, libc::TIOCGWINSZ, &mut ws) < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok((ws.ws_col as usize, ws.ws_row as usize))
    }
}

pub(super) struct Terminal {
    original: libc::termios,
    stop: Arc<AtomicBool>,
    signals: Vec<SigId>,
}

impl Terminal {
    pub(super) fn enter() -> io::Result<Self> {
        // SAFETY: tcgetattr initializes original on success. Only operate in the foreground.
        let original = unsafe {
            if libc::tcgetpgrp(IN) != libc::getpgrp() || libc::tcgetpgrp(OUT) != libc::getpgrp() {
                return Err(io::Error::other("background terminal"));
            }
            let mut original = std::mem::zeroed::<libc::termios>();
            if libc::tcgetattr(IN, &mut original) < 0 {
                return Err(io::Error::last_os_error());
            }
            original
        };
        let mut term = Self {
            original,
            stop: Arc::default(),
            signals: vec![],
        };
        for sig in [
            libc::SIGINT,
            libc::SIGTERM,
            libc::SIGHUP,
            libc::SIGQUIT,
            libc::SIGTSTP,
        ] {
            term.signals.push(flag::register(sig, term.stop.clone())?);
        }
        let mut mode = original;
        mode.c_lflag &= !(libc::ICANON | libc::ECHO);
        mode.c_cc[libc::VMIN] = 1;
        mode.c_cc[libc::VTIME] = 0;
        // SAFETY: mode is a copy of the input terminal's valid settings.
        if unsafe { libc::tcsetattr(IN, libc::TCSANOW, &mode) } < 0 {
            return Err(io::Error::last_os_error());
        }
        io::stderr().write_all(b"\x1b[?1049h\x1b[?25l")?;
        Ok(term)
    }

    pub(super) fn input(&self, buf: &mut [u8]) -> io::Result<usize> {
        if self.stop.load(Ordering::Relaxed) {
            return Ok(0);
        }
        let mut fd = libc::pollfd {
            fd: IN,
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: one valid descriptor and a writable slice of exactly buf.len() bytes.
        let n = unsafe {
            match libc::poll(&mut fd, 1, 160) {
                0 => return Ok(0),
                -1 => return Err(io::Error::last_os_error()),
                _ => libc::read(IN, buf.as_mut_ptr().cast(), buf.len()),
            }
        };
        if n < 0 {
            return Err(io::Error::last_os_error());
        }
        if n == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ok(n as usize)
    }

    pub(super) fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        // SAFETY: original was captured from this descriptor at entry.
        unsafe {
            libc::tcsetattr(IN, libc::TCSANOW, &self.original);
        }
        let _ = io::stderr().write_all(b"\x1b[0m\x1b[?25h\x1b[?1049l");
        for id in self.signals.drain(..) {
            unregister(id);
        }
    }
}
