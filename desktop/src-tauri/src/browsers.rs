use serde::Serialize;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Browser {
    pub id: String,
    pub name: String,
    pub kind: &'static str,
    pub icon: Option<String>,
    pub running: bool,
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
struct Known {
    id: &'static str,
    bundle: &'static str,
    kind: &'static str,
    page: Option<&'static str>,
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const KNOWN: [Known; 11] = [
    Known {
        id: "chrome",
        bundle: "com.google.Chrome",
        kind: "chromium",
        page: Some("chrome://password-manager/settings"),
    },
    Known {
        id: "arc",
        bundle: "company.thebrowser.Browser",
        kind: "chromium",
        page: Some("chrome://password-manager/settings"),
    },
    Known {
        id: "brave",
        bundle: "com.brave.Browser",
        kind: "chromium",
        page: Some("brave://password-manager/settings"),
    },
    Known {
        id: "edge",
        bundle: "com.microsoft.edgemac",
        kind: "chromium",
        page: Some("edge://settings/passwords"),
    },
    Known {
        id: "vivaldi",
        bundle: "com.vivaldi.Vivaldi",
        kind: "chromium",
        page: Some("chrome://password-manager/settings"),
    },
    Known {
        id: "chromium",
        bundle: "org.chromium.Chromium",
        kind: "chromium",
        page: Some("chrome://password-manager/settings"),
    },
    Known {
        id: "firefox",
        bundle: "org.mozilla.firefox",
        kind: "firefox",
        page: Some("about:logins"),
    },
    Known {
        id: "safari",
        bundle: "com.apple.Safari",
        kind: "safari",
        page: None,
    },
    Known {
        id: "1password",
        bundle: "com.1password.1password",
        kind: "manager",
        page: None,
    },
    Known {
        id: "bitwarden",
        bundle: "com.bitwarden.desktop",
        kind: "manager",
        page: None,
    },
    Known {
        id: "passwords",
        bundle: "com.apple.Passwords",
        kind: "manager",
        page: None,
    },
];

pub fn bundle_of(id: &str) -> Option<&'static str> {
    KNOWN.iter().find(|k| k.id == id).map(|k| k.bundle)
}

#[cfg(target_os = "macos")]
mod mac {
    use std::path::PathBuf;
    use std::process::Command;

    use base64::Engine;
    use objc2::AnyThread;
    use objc2::rc::autoreleasepool;
    use objc2_app_kit::{
        NSBitmapImageFileType, NSBitmapImageRep, NSDeviceRGBColorSpace, NSGraphicsContext,
        NSRunningApplication, NSWorkspace,
    };
    use objc2_foundation::{NSDictionary, NSFileManager, NSPoint, NSRect, NSSize, NSString};

    use super::{Browser, KNOWN, Known};

    const ICON: isize = 64;
    const PASSWORDS_SETTINGS: &str =
        "x-apple.systempreferences:com.apple.Passwords-Settings.extension";

    fn locate(bundle: &str) -> Option<PathBuf> {
        let url = NSWorkspace::sharedWorkspace()
            .URLForApplicationWithBundleIdentifier(&NSString::from_str(bundle))?;
        Some(PathBuf::from(url.path()?.to_string()))
    }

    fn display_name(path: &str) -> String {
        let name = NSFileManager::defaultManager()
            .displayNameAtPath(&NSString::from_str(path))
            .to_string();
        name.strip_suffix(".app").map(str::to_owned).unwrap_or(name)
    }

    fn running(bundle: &str) -> bool {
        !NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(bundle))
            .is_empty()
    }

    fn icon_png(path: &str) -> Option<Vec<u8>> {
        let image = NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(path));
        let rep = unsafe {
            NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(),
                std::ptr::null_mut(),
                ICON,
                ICON,
                8,
                4,
                true,
                false,
                NSDeviceRGBColorSpace,
                0,
                0,
            )
        }?;
        let ctx = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
        NSGraphicsContext::saveGraphicsState_class();
        NSGraphicsContext::setCurrentContext(Some(&ctx));
        let side = ICON as f64;
        image.drawInRect(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(side, side)));
        ctx.flushGraphics();
        NSGraphicsContext::restoreGraphicsState_class();
        let data = unsafe {
            rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
        }?;
        Some(data.to_vec())
    }

    fn icon_url(path: &str) -> Option<String> {
        let png = icon_png(path)?;
        Some(format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(png)
        ))
    }

    pub fn installed() -> Vec<Browser> {
        autoreleasepool(|_| {
            let mut found: Vec<Browser> = KNOWN
                .iter()
                .filter_map(|k| {
                    let path = locate(k.bundle)?;
                    let path = path.to_string_lossy();
                    Some(Browser {
                        id: k.id.to_owned(),
                        name: display_name(&path),
                        kind: k.kind,
                        icon: icon_url(&path),
                        running: running(k.bundle),
                    })
                })
                .collect();
            found.sort_by_key(|b| !b.running);
            found
        })
    }

    fn open(args: &[&str]) -> Result<(), String> {
        let out = Command::new("/usr/bin/open")
            .args(args)
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_owned())
        }
    }

    fn open_app(path: &str) -> Result<(), String> {
        open(&["-a", path])
    }

    fn passwords_app() -> Result<(), String> {
        match autoreleasepool(|_| locate("com.apple.Passwords")) {
            Some(path) => open_app(&path.to_string_lossy()),
            None => open(&[PASSWORDS_SETTINGS]),
        }
    }

    pub fn open_in_browser(known: Option<&Known>, url: &str) -> Result<(), String> {
        let path = known
            .filter(|k| k.kind != "manager")
            .and_then(|k| autoreleasepool(|_| locate(k.bundle)));
        match path {
            Some(path) => open(&["-a", &path.to_string_lossy(), url]).or_else(|_| open(&[url])),
            None => open(&[url]),
        }
    }

    pub fn open_export_page(known: &Known) -> Result<(), String> {
        if known.kind == "safari" || known.id == "passwords" {
            return passwords_app();
        }
        let path = autoreleasepool(|_| locate(known.bundle))
            .ok_or_else(|| format!("{} is not installed", known.id))?;
        let path = path.to_string_lossy();
        match known.page {
            Some(page) => open(&["-a", &path, page]).or_else(|_| open_app(&path)),
            None => open_app(&path),
        }
    }
}

pub fn installed() -> Vec<Browser> {
    #[cfg(target_os = "macos")]
    return mac::installed();
    #[cfg(not(target_os = "macos"))]
    Vec::new()
}

pub fn open_export_page(id: &str) -> Result<(), String> {
    let known = KNOWN
        .iter()
        .find(|k| k.id == id)
        .ok_or_else(|| format!("unknown browser {id}"))?;
    #[cfg(target_os = "macos")]
    return mac::open_export_page(known);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = known;
        Err("not supported on this platform".to_owned())
    }
}

pub fn open_in_browser(id: &str, url: &str) -> Result<(), String> {
    let parsed = tauri::Url::parse(url).map_err(|e| e.to_string())?;
    if parsed.scheme() != "https" || parsed.host_str().is_none_or(str::is_empty) {
        return Err("only https links can be opened".to_owned());
    }
    let url = parsed.as_str();
    let known = KNOWN.iter().find(|k| k.id == id);
    #[cfg(target_os = "macos")]
    return mac::open_in_browser(known, url);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = known;
        tauri_plugin_opener::open_url(url, None::<&str>).map_err(|e| e.to_string())
    }
}
