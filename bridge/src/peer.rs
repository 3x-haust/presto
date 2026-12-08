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

pub const TEAM_ID: Option<&str> = option_env!("PRESTO_TEAM_ID");

#[cfg(target_os = "macos")]
fn audit_token(stream: &UnixStream) -> Option<[u8; 32]> {
    use std::os::fd::AsRawFd;
    const SOL_LOCAL: libc::c_int = 0;
    const LOCAL_PEERTOKEN: libc::c_int = 6;
    let mut token = [0u8; 32];
    let mut len = token.len() as libc::socklen_t;
    let rc = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            SOL_LOCAL,
            LOCAL_PEERTOKEN,
            token.as_mut_ptr().cast(),
            &mut len,
        )
    };
    (rc == 0 && len == 32).then_some(token)
}

pub fn signed_by(stream: &UnixStream, team: &str) -> bool {
    team.chars().all(|c| c.is_ascii_alphanumeric())
        && meets(
            stream,
            &format!("anchor apple generic and certificate leaf[subject.OU] = \"{team}\""),
        )
}

#[cfg(target_os = "macos")]
pub fn meets(stream: &UnixStream, requirement: &str) -> bool {
    use core_foundation::base::TCFType;
    use core_foundation::data::CFData;
    use security_framework::os::macos::code_signing::{
        Flags, GuestAttributes, SecCode, SecRequirement,
    };
    let Some(token) = audit_token(stream) else {
        return false;
    };
    let data = CFData::from_buffer(&token);
    let mut attrs = GuestAttributes::new();
    attrs.set_audit_token(data.as_concrete_TypeRef());
    let Ok(code) = SecCode::copy_guest_with_attribues(None, &attrs, Flags::NONE) else {
        return false;
    };
    let Ok(req) = requirement.parse::<SecRequirement>() else {
        return false;
    };
    code.check_validity(Flags::NONE, &req).is_ok()
}

#[cfg(not(target_os = "macos"))]
pub fn meets(_stream: &UnixStream, _requirement: &str) -> bool {
    false
}

pub fn signature_ok(stream: &UnixStream) -> bool {
    match TEAM_ID {
        Some(team) if !team.is_empty() => signed_by(stream, team),
        _ => true,
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    #[test]
    fn apple_signed_peer_passes_and_unsigned_fails() {
        let dir = std::env::temp_dir().join(format!("presto-peer-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("s");
        let _ = std::fs::remove_file(&path);
        let l = UnixListener::bind(&path).unwrap();
        let mut child = std::process::Command::new("/usr/bin/nc")
            .arg("-U")
            .arg(&path)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let (s, _) = l.accept().unwrap();
        assert!(meets(&s, "anchor apple"));
        assert!(!signed_by(&s, "ABCDE12345"));
        assert_eq!(
            exe_of(&s).as_deref(),
            Some(std::path::Path::new("/usr/bin/nc"))
        );
        let _ = child.kill();
        let _ = child.wait();
        let own = UnixStream::connect(&path).unwrap();
        let (s2, _) = l.accept().unwrap();
        assert!(!meets(&s2, "anchor apple"));
        drop(own);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
