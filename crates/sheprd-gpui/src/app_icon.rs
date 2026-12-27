//! Embedded development icon; app bundles use their native Info.plist icon.
//! The same artwork identifies the build in the About box on every platform.
// i18n: migrated
#[cfg(target_os = "macos")]
use objc2_app_kit::NSImage;
use std::path::{Path, PathBuf};

pub(super) const PNG: &[u8] = if env!("HERDR_BUILD_WORKTREE").as_bytes()[0] == b'1' {
    include_bytes!("../../../assets/icons/sheprd-worktree-1024.png")
} else {
    include_bytes!("../../../assets/icons/sheprd-icon.png")
};

/// A host's own icon, as a 1024px PNG and a multi-resolution ICNS, in place of
/// Sheprd's. Set once, before startup.
static HOST: std::sync::OnceLock<(&'static [u8], &'static [u8])> = std::sync::OnceLock::new();

/// Makes `png` and `icns` the app's icon, for the Dock and the About box.
pub(crate) fn set_host(png: &'static [u8], icns: &'static [u8]) {
    let _ = HOST.set((png, icns));
}

/// The About box's image: the host's icon, else Sheprd's.
pub(crate) fn png() -> &'static [u8] {
    HOST.get().map_or(PNG, |(png, _)| png)
}

// AppKit selects a directly rendered representation for the Dock's size and
// backing scale, rather than downsampling the About box's single large PNG.
#[cfg(target_os = "macos")]
const ICNS: &[u8] = if env!("HERDR_BUILD_WORKTREE").as_bytes()[0] == b'1' {
    include_bytes!("../../../assets/icons/Sheprd-worktree.icns") // i18n: data
} else {
    include_bytes!("../../../assets/icons/Sheprd.icns") // i18n: data
};

#[cfg(target_os = "macos")]
pub fn install() {
    use objc2_foundation::{NSBundle, NSProcessInfo, NSString};

    let name = if crate::demo::active() {
        "Sheprd Demo" // i18n: data
    } else {
        "Sheprd" // i18n: data
    };
    NSProcessInfo::processInfo().setProcessName(&NSString::from_str(name));
    // A bundle's own icon stands, except in the demo, which must never
    // look like the person's own app.
    if !crate::demo::active()
        && NSBundle::mainBundle()
            .objectForInfoDictionaryKey(&NSString::from_str("CFBundleIconFile"))
            .is_some()
    {
        return;
    }
    show(HOST.get().map_or(ICNS, |(_, icns)| icns));
}

/// Shows the image file at `new` as the app's icon while it runs, or Sheprd's
/// own once unset, when `old` was another. The demo keeps its own, so it never
/// looks like the person's app.
#[cfg(target_os = "macos")]
pub(crate) fn follow(old: Option<&Path>, new: Option<PathBuf>, cx: &mut gpui::App) {
    if crate::demo::active() || old == new.as_deref() {
        return;
    }
    let Some(path) = new else {
        set(None);
        return install();
    };
    let read = cx
        .background_executor()
        .spawn(async move { std::fs::read(path) });
    cx.spawn(async move |_| match read.await {
        Ok(bytes) => show(&bytes),
        Err(error) => tracing::warn!(%error, "Cannot read app_icon"),
    })
    .detach();
}

#[cfg(target_os = "macos")]
fn show(bytes: &[u8]) {
    use objc2::AnyThread;
    let data = objc2_foundation::NSData::with_bytes(bytes);
    match NSImage::initWithData(NSImage::alloc(), &data) {
        Some(image) => set(Some(&image)),
        None => tracing::error!("Unable to decode the app icon"),
    }
}

/// Sets the Dock's image, or goes back to the bundle's own.
#[cfg(target_os = "macos")]
fn set(image: Option<&NSImage>) {
    let Some(main_thread) = objc2::MainThreadMarker::new() else {
        return;
    };
    // SAFETY: GPUI has initialized AppKit and the main-thread marker gates
    // access. AppKit declares the property null_resettable, so None is valid.
    #[allow(unsafe_code)]
    unsafe {
        objc2_app_kit::NSApplication::sharedApplication(main_thread).setApplicationIconImage(image);
    }
}

#[cfg(not(target_os = "macos"))]
pub fn install() {}

#[cfg(not(target_os = "macos"))]
pub(crate) fn follow(_: Option<&Path>, _: Option<PathBuf>, _: &mut gpui::App) {}

#[cfg(all(target_os = "macos", feature = "integration-test"))]
pub fn verify_native() -> anyhow::Result<()> {
    use anyhow::Context as _;
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;
    let mtm = MainThreadMarker::new().context("icon check must run on the main thread")?;
    let image = NSApplication::sharedApplication(mtm)
        .applicationIconImage()
        .context("NSApplication has no icon")?;
    let size = image.size();
    if !image.isValid() || size.width != 512. || size.height != 512. {
        anyhow::bail!("invalid native icon: {size:?}");
    }
    eprintln!("ICON native PASS: valid NSApplication image, 512x512 points");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::PNG;

    #[cfg(target_os = "macos")]
    #[test]
    #[allow(clippy::expect_used)]
    fn dock_icons_decode_with_all_standard_and_retina_representations() {
        use objc2::AnyThread;
        use objc2_app_kit::NSImage;
        use objc2_foundation::NSData;

        let stable = include_bytes!("../../../assets/icons/Sheprd.icns").as_slice(); // i18n: data
        let worktree = include_bytes!("../../../assets/icons/Sheprd-worktree.icns").as_slice(); // i18n: data
        assert_ne!(stable, worktree);
        assert_eq!(
            super::ICNS,
            if env!("HERDR_BUILD_WORKTREE") == "1" {
                worktree
            } else {
                stable
            }
        );
        for bytes in [stable, worktree] {
            let image = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(bytes))
                .expect("embedded ICNS must decode in AppKit");
            assert!(image.isValid());
            assert_eq!(image.size().width, 512.);
            assert_eq!(image.size().height, 512.);
            let representations = image.representations();
            assert_eq!(representations.len(), 10);
            for points in [16, 32, 128, 256, 512] {
                for scale in [1, 2] {
                    assert!(
                        representations.iter().any(|rep| {
                            rep.pixelsWide() == points * scale
                                && rep.pixelsHigh() == points * scale
                                && rep.size().width == points as f64
                                && rep.size().height == points as f64
                        }),
                        "missing {points}pt @{scale}x representation"
                    );
                }
            }
        }
    }

    #[test]
    fn embedded_icon_is_a_nonempty_1024_square_png() {
        let stable = include_bytes!("../../../assets/icons/sheprd-icon.png").as_slice();
        let worktree = include_bytes!("../../../assets/icons/sheprd-worktree-1024.png").as_slice();
        assert_ne!(stable, worktree);
        for png in [stable, worktree] {
            assert!(png.len() > 33);
            assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
            assert_eq!(&png[12..16], b"IHDR");
            assert_eq!(&png[16..20], &1024_u32.to_be_bytes());
            assert_eq!(&png[20..24], &1024_u32.to_be_bytes());
        }
        assert_eq!(
            PNG,
            if env!("HERDR_BUILD_WORKTREE") == "1" {
                worktree
            } else {
                stable
            }
        );
    }
}
