//! Reads a tier password from the controlling terminal, echo off.
//!
//! Kept whole, over 150 lines: one `pub(crate)` function plus the private Unix
//! and Windows terminal helpers only it uses; split out, they would have to be shared.

use std::io;
use std::io::Write as _;

/// Read a tier password from the controlling terminal, with echo off.
///
/// A tier password is read only from a terminal, never from
/// stdin. The terminal is opened by name (`/dev/tty` on Unix, `CONIN$` on
/// Windows), so a piped or redirected stdin is neither read nor consumed.
/// When no terminal can be opened the read refuses, and it prints nothing:
/// a prompt with no terminal behind it would ask for a password that is
/// never read.
///
/// Once the terminal is open, `prompt` is printed to stderr and one line is
/// read with echo off. The terminal's settings are restored on every return
/// path, including a failed read, and a newline is printed to stderr after the
/// hidden input so the next output starts on its own line. A terminal whose
/// echo cannot be switched off is refused rather than read with echo on. End
/// of input before any byte arrives is an error, not an empty password.
///
/// What this does not cover: no signal or console-control handler is
/// installed, so a process killed mid-read (Ctrl-C, or Ctrl-Z then kill)
/// exits with echo still off on that terminal or console until the shell or
/// `stty echo` resets it. On Windows the bytes arrive in the console's input
/// code page; a non-ASCII password that is not valid UTF-8 there is refused,
/// so set and verify agree only while that code page is unchanged.
pub(crate) fn read_password_line(prompt: &str) -> io::Result<String> {
    // Open and check the terminal before anything is printed, so a refusal
    // leaves no prompt behind.
    let mut tty = open_terminal()?;
    let saved = echo_off(&tty)?;
    // The prompt is written with `write!`, not `eprint!`: echo is already off
    // here, and `eprint!` panics when stderr is closed, which would exit with
    // echo still off. A prompt that cannot be shown is not a reason to fail.
    let mut err = io::stderr();
    let _ = write!(err, "{prompt}");
    let _ = err.flush();
    let line = read_terminal_line(&mut tty);
    // Restore the terminal before reporting the read's result, so a failed
    // read cannot leave echo off.
    let restored = echo_restore(&tty, &saved);
    let _ = writeln!(err);
    let line = line?;
    restored?;
    Ok(line)
}

/// The refusal every tier-password read gives when no terminal can be
/// opened. The wording is what the CLI reports and what its tests look for,
/// so it is defined once here.
fn no_terminal() -> io::Error {
    io::Error::new(
        io::ErrorKind::Other,
        "a tier password is read only from a terminal; no controlling terminal is available",
    )
}

/// Open the controlling terminal for reading and writing. A process with no
/// controlling terminal (a daemon, a service, a job started without a tty)
/// gets the refusal, not the process's stdin.
#[cfg(unix)]
fn open_terminal() -> io::Result<std::fs::File> {
    // `OpenOptions` opens with O_CLOEXEC, so the handle is not inherited by
    // a child process.
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/tty")
        .map_err(|_| no_terminal())
}

/// Clear echo on the terminal and return the settings it had, so
/// `echo_restore` can put them back.
///
/// Refuses when the settings cannot be read: a read then would run with echo
/// on, and echo is the thing this path exists to prevent.
#[cfg(unix)]
fn echo_off(tty: &std::fs::File) -> io::Result<libc::termios> {
    use std::os::unix::io::AsRawFd;
    let fd = tty.as_raw_fd();
    let mut saved: libc::termios = unsafe { std::mem::zeroed() };
    if unsafe { libc::tcgetattr(fd, &mut saved) } != 0 {
        return Err(no_terminal());
    }
    let mut quiet = saved;
    // ECHO: echo typed characters (POSIX.1-2017 §11.2.3). ECHONL: echo a
    // newline even when ECHO is off, which would reveal that Enter was
    // pressed in some terminal configurations. Both are cleared.
    quiet.c_lflag &= !((libc::ECHO as libc::tcflag_t) | (libc::ECHONL as libc::tcflag_t));
    // TCSAFLUSH also discards input typed before the prompt, so a stray
    // keypress is not taken as the start of the password.
    if unsafe { libc::tcsetattr(fd, libc::TCSAFLUSH, &quiet) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(saved)
}

/// Put back the terminal settings `echo_off` saved.
#[cfg(unix)]
fn echo_restore(tty: &std::fs::File, saved: &libc::termios) -> io::Result<()> {
    use std::os::unix::io::AsRawFd;
    if unsafe { libc::tcsetattr(tty.as_raw_fd(), libc::TCSAFLUSH, saved) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Open the console input buffer for reading and writing. `CONIN$` names the
/// console whatever stdin is redirected to. With no console attached the open
/// fails, and that is the refusal.
#[cfg(windows)]
fn open_terminal() -> io::Result<std::fs::File> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("CONIN$")
        .map_err(|_| no_terminal())
}

/// Clear `ENABLE_ECHO_INPUT` on the console and return the input mode it had.
/// Refuses when the mode cannot be read, for the same reason as the Unix
/// path: a read then would run with echo on.
#[cfg(windows)]
fn echo_off(tty: &std::fs::File) -> io::Result<u32> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::Console::{GetConsoleMode, SetConsoleMode, ENABLE_ECHO_INPUT};
    let handle = tty.as_raw_handle();
    let mut saved: u32 = 0;
    if unsafe { GetConsoleMode(handle, &mut saved) } == 0 {
        return Err(no_terminal());
    }
    if unsafe { SetConsoleMode(handle, saved & !ENABLE_ECHO_INPUT) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(saved)
}

/// Put back the console input mode `echo_off` saved.
#[cfg(windows)]
fn echo_restore(tty: &std::fs::File, saved: &u32) -> io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::Console::SetConsoleMode;
    if unsafe { SetConsoleMode(tty.as_raw_handle(), *saved) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// Read bytes from the terminal up to a newline and return the line without
/// its terminator.
///
/// End of input before any byte is an error, not an empty password: a closed
/// terminal (Ctrl-D on an empty line) would otherwise look like an entry of
/// the empty string, which `set-password` refuses and `unlock` would hash
/// and compare.
fn read_terminal_line(tty: &mut std::fs::File) -> io::Result<String> {
    use std::io::Read as _;
    let mut bytes = Vec::new();
    let mut one = [0u8; 1];
    loop {
        match tty.read(&mut one) {
            Ok(0) if bytes.is_empty() => {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "no password was entered; the terminal reached end of input",
                ));
            }
            Ok(0) => break,
            Ok(_) if one[0] == b'\n' => break,
            Ok(_) => bytes.push(one[0]),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    let line = String::from_utf8(bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "the password is not valid UTF-8"))?;
    Ok(line.trim_end_matches('\r').to_string())
}
