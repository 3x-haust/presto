#[cfg(target_os = "macos")]
mod imp {
    use std::sync::mpsc;
    use std::time::Duration;

    use anyhow::{Result, anyhow};
    use block2::RcBlock;
    use objc2::runtime::Bool;
    use objc2_foundation::{NSError, NSString};
    use objc2_local_authentication::{LAContext, LAError, LAPolicy};

    pub fn available() -> bool {
        let ctx = unsafe { LAContext::new() };
        unsafe { ctx.canEvaluatePolicy_error(LAPolicy::DeviceOwnerAuthenticationWithBiometrics) }
            .is_ok()
    }

    pub fn authenticate_with(reason: &str, allow_password: bool) -> Result<bool> {
        if reason.trim().is_empty() {
            return Err(anyhow!("a reason is required"));
        }
        let policy = if allow_password {
            LAPolicy::DeviceOwnerAuthentication
        } else {
            LAPolicy::DeviceOwnerAuthenticationWithBiometrics
        };
        let ctx = unsafe { LAContext::new() };
        if let Err(e) = unsafe { ctx.canEvaluatePolicy_error(policy) } {
            return Err(anyhow!(
                "Touch ID is not available: {}",
                e.localizedDescription()
            ));
        }
        let (tx, rx) = mpsc::channel::<Result<bool>>();
        let reply = RcBlock::new(move |ok: Bool, err: *mut NSError| {
            let outcome = if ok.as_bool() {
                Ok(true)
            } else {
                let code = unsafe { err.as_ref() }.map(|e| e.code()).unwrap_or(0);
                match LAError(code) {
                    LAError::UserCancel
                    | LAError::UserFallback
                    | LAError::SystemCancel
                    | LAError::AppCancel
                    | LAError::AuthenticationFailed => Ok(false),
                    _ => Err(anyhow!(
                        "Touch ID did not finish: {}",
                        unsafe { err.as_ref() }
                            .map(|e| e.localizedDescription().to_string())
                            .unwrap_or_else(|| format!("error {code}"))
                    )),
                }
            };
            let _ = tx.send(outcome);
        });
        let text = NSString::from_str(reason);
        unsafe { ctx.evaluatePolicy_localizedReason_reply(policy, &text, &reply) };
        let outcome = rx
            .recv_timeout(Duration::from_secs(120))
            .unwrap_or_else(|_| Ok(false));
        drop(ctx);
        outcome
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use anyhow::{Result, bail};

    pub fn available() -> bool {
        false
    }

    pub fn authenticate_with(_reason: &str, _allow_password: bool) -> Result<bool> {
        bail!("biometric unlock is not supported on this platform yet")
    }
}

pub fn available() -> bool {
    match crate::platform::get() {
        Some(p) => p.biometrics_available(),
        None => imp::available(),
    }
}

pub fn authenticate(reason: &str) -> anyhow::Result<bool> {
    match crate::platform::get() {
        Some(p) => p.authenticate(reason, false),
        None => imp::authenticate_with(reason, false),
    }
}

pub fn authenticate_or_password(reason: &str) -> anyhow::Result<bool> {
    match crate::platform::get() {
        Some(p) => p.authenticate(reason, true),
        None => imp::authenticate_with(reason, true),
    }
}
