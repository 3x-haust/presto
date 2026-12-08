use std::os::unix::net::UnixStream;
use std::path::PathBuf;

#[cfg(target_os = "macos")]
pub fn pid(stream: &UnixStream) -> Option<i32> {
    use std::os::fd::AsRawFd;
    const SOL_LOCAL: libc::c_int = 0;
    const LOCAL_PEERPID: libc::c_int = 2;
    let mut pid: libc::pid_t = 0;
    let mut len = std::mem::size_of::<libc::pid_t>() as libc::socklen_t;
    let rc = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            SOL_LOCAL,
            LOCAL_PEERPID,
            (&mut pid as *mut libc::pid_t).cast(),
            &mut len,
        )
    };
    (rc == 0 && pid > 0).then_some(pid)
}

#[cfg(not(target_os = "macos"))]
pub fn pid(_stream: &UnixStream) -> Option<i32> {
    None
}

#[cfg(target_os = "macos")]
pub fn exe(pid: i32) -> Option<PathBuf> {
    let mut buf = vec![0u8; 4096];
    let n = unsafe { libc::proc_pidpath(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
    if n <= 0 {
        return None;
    }
    buf.truncate(n as usize);
    String::from_utf8(buf).ok().map(PathBuf::from)
}

#[cfg(not(target_os = "macos"))]
pub fn exe(pid: i32) -> Option<PathBuf> {
    std::fs::read_link(format!("/proc/{pid}/exe")).ok()
}

pub fn exe_of(stream: &UnixStream) -> Option<PathBuf> {
    pid(stream)
        .and_then(exe)
        .and_then(|p| std::fs::canonicalize(p).ok())
}

pub fn parent_exe() -> Option<PathBuf> {
    let ppid = unsafe { libc::getppid() };
    exe(ppid)
}

pub fn is_browser(path: &std::path::Path) -> bool {
    let s = path.to_string_lossy();
    const APPS: [&str; 10] = [
        "Google Chrome",
        "Chromium",
        "Brave Browser",
        "Microsoft Edge",
        "Arc",
        "Vivaldi",
        "Firefox",
        "Opera",
        "Dia",
        "Comet",
    ];
    let in_apps = s.starts_with("/Applications/")
        || dirs_home().is_some_and(|h| s.starts_with(&format!("{h}/Applications/")));
    in_apps
        && s.contains(".app/Contents/")
        && APPS
            .iter()
            .any(|a| s.contains(&format!("/{a}.app/")) || s.contains(&format!("/{a} ")))
}

fn dirs_home() -> Option<String> {
    std::env::var("HOME").ok()
}
