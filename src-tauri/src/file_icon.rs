//! Native file-type icon for download notices.
//!
//! `request` resolves the default application icon of a downloaded file on a
//! lazily started worker thread and hands it to `deliver` as a 64 px PNG data
//! URL (`data:image/png;base64,...`). Every failure — unsupported platform,
//! missing file, no icon, oversized payload, dead worker — is reported as
//! `None`, so callers never branch and the page keeps its built-in SVG icon.
//!
//! Windows reads the shell image of the path through `IShellItemImageFactory`
//! (straight 32 bpp BGRA, no HICON mask reconstruction); macOS asks
//! `NSWorkspace` for the file icon (or the `UTType` content-type icon once the
//! file is gone) and renders it into a 64×64 bitmap on the main thread. Both
//! platforms share the cache, the PNG encoder, and the base64 data URL.
#![cfg_attr(not(any(target_os = "windows", target_os = "macos")), allow(dead_code))]

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, OnceLock};

use base64::Engine as _;

/// Edge length of the icon handed to the page, in pixels (drawn at 32–40 CSS px).
const ICON_PX: u32 = 64;
/// PNG payloads above this size are dropped in favour of the SVG fallback.
const MAX_PNG_BYTES: usize = 24 * 1024;
const CACHE_ENTRIES: usize = 64;
const CACHE_BYTES: usize = 512 * 1024;
/// Extensions whose icon is embedded in each file instead of chosen by type;
/// they are cached per path, every other file per lowercase extension.
const PER_FILE_ICON_EXTENSIONS: [&str; 8] =
    ["exe", "lnk", "msi", "app", "dll", "ico", "icns", "scr"];

struct Job {
    path: PathBuf,
    deliver: Box<dyn FnOnce(Option<String>) + Send + 'static>,
    #[cfg(target_os = "macos")]
    app: tauri::AppHandle,
}

/// Look up the native icon for `path` off the caller's thread.
///
/// Never blocks the caller and never panics: `deliver` runs once with the data
/// URL, or with `None` on any failure. It runs on the icon worker thread, or
/// immediately in `request` on unsupported platforms.
pub fn request(
    app: &tauri::AppHandle,
    path: PathBuf,
    deliver: impl FnOnce(Option<String>) + Send + 'static,
) {
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    {
        #[cfg(not(target_os = "macos"))]
        let _ = app;
        let job = Job {
            path,
            deliver: Box::new(deliver),
            #[cfg(target_os = "macos")]
            app: app.clone(),
        };
        if let Err(mpsc::SendError(job)) = worker().send(job) {
            (job.deliver)(None);
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = (app, path);
        deliver(None);
    }
}

fn worker() -> &'static Sender<Job> {
    static WORKER: OnceLock<Sender<Job>> = OnceLock::new();
    WORKER.get_or_init(|| {
        let (sender, receiver) = mpsc::channel::<Job>();
        // A failed spawn drops `receiver`, so later sends report `None`.
        let _ = std::thread::Builder::new()
            .name("file-icon".into())
            .spawn(move || worker_loop(receiver));
        sender
    })
}

fn worker_loop(receiver: Receiver<Job>) {
    // One STA initialization for the worker's lifetime; balanced on exit.
    #[cfg(target_os = "windows")]
    let _com = windows::ComGuard::new();
    while let Ok(job) = receiver.recv() {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| resolve(&job)))
            .unwrap_or(None);
        (job.deliver)(result);
    }
}

/// Cached lookup, then one fresh extraction. Only successes are cached.
fn resolve(job: &Job) -> Option<String> {
    let key = cache_key(&job.path);
    if let Some(hit) = cache_get(&key) {
        return Some(hit);
    }
    let fresh = extract(job)?;
    cache_put(key, fresh.clone());
    Some(fresh)
}

#[cfg(target_os = "windows")]
fn extract(job: &Job) -> Option<String> {
    windows::icon_data_url(&job.path)
}

#[cfg(target_os = "macos")]
fn extract(job: &Job) -> Option<String> {
    macos::icon_data_url(job)
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn extract(_job: &Job) -> Option<String> {
    None
}

/// `ext:<lowercase extension>` for type icons, `path:<path>` for embedded ones.
fn cache_key(path: &Path) -> String {
    let extension = path
        .extension()
        .map(|ext| ext.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if PER_FILE_ICON_EXTENSIONS.contains(&extension.as_str()) {
        format!("path:{}", path.to_string_lossy())
    } else {
        format!("ext:{extension}")
    }
}

struct CacheEntry {
    key: String,
    data_url: String,
}

struct Cache {
    entries: Vec<CacheEntry>,
    bytes: usize,
}

static CACHE: Mutex<Cache> = Mutex::new(Cache {
    entries: Vec::new(),
    bytes: 0,
});

fn cache_get(key: &str) -> Option<String> {
    let cache = CACHE.lock().unwrap_or_else(|err| err.into_inner());
    cache
        .entries
        .iter()
        .find(|entry| entry.key == key)
        .map(|entry| entry.data_url.clone())
}

/// Evicts the oldest entries until the new one fits; oversized values are skipped.
fn cache_put(key: String, data_url: String) {
    if data_url.len() > CACHE_BYTES {
        return;
    }
    let mut cache = CACHE.lock().unwrap_or_else(|err| err.into_inner());
    if cache.entries.iter().any(|entry| entry.key == key) {
        return;
    }
    while !cache.entries.is_empty()
        && (cache.entries.len() >= CACHE_ENTRIES || cache.bytes + data_url.len() > CACHE_BYTES)
    {
        let oldest = cache.entries.remove(0);
        cache.bytes = cache.bytes.saturating_sub(oldest.data_url.len());
    }
    cache.bytes += data_url.len();
    cache.entries.push(CacheEntry { key, data_url });
}

/// Converts 32 bpp BGRA pixels with premultiplied alpha (what
/// `IShellItemImageFactory::GetImage` returns) into straight RGBA for PNG.
#[cfg(any(target_os = "windows", test))]
fn unpremultiply_bgra(bgra: &[u8]) -> Vec<u8> {
    let (pixels, _) = bgra.as_chunks::<4>();
    let mut rgba = Vec::with_capacity(pixels.len() * 4);
    for src in pixels {
        let alpha = u32::from(src[3]);
        // `checked_div` maps transparent pixels (alpha 0) to 0 instead of dividing by zero.
        let straight = |channel: u8| -> u8 {
            (u32::from(channel) * 255 + alpha / 2)
                .checked_div(alpha)
                .map_or(0, |value| value.min(255) as u8)
        };
        rgba.extend_from_slice(&[straight(src[2]), straight(src[1]), straight(src[0]), src[3]]);
    }
    rgba
}

/// Encodes straight RGBA pixels as an 8-bit RGBA PNG.
#[cfg(any(target_os = "windows", test))]
fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    if width == 0 || height == 0 || rgba.len() != width as usize * height as usize * 4 {
        return None;
    }
    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(rgba).ok()?;
    }
    Some(png)
}

/// Wraps PNG bytes as the data URL handed to the page, rejecting oversize payloads.
fn png_data_url(png: &[u8]) -> Option<String> {
    if png.is_empty() || png.len() > MAX_PNG_BYTES {
        return None;
    }
    let mut url = String::from("data:image/png;base64,");
    url.push_str(&base64::engine::general_purpose::STANDARD.encode(png));
    Some(url)
}

#[cfg(target_os = "windows")]
mod windows {
    use std::ffi::c_void;
    use std::path::Path;

    use windows::core::HSTRING;
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HGDIOBJ,
    };
    use windows::Win32::System::Com::{
        CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
    };
    use windows::Win32::UI::Shell::{
        IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
    };

    use super::{encode_png, png_data_url, unpremultiply_bgra, ICON_PX};

    /// Balances one `CoInitializeEx` with `CoUninitialize`; the icon worker holds
    /// it for its whole lifetime so every lookup here runs on an STA thread.
    pub(super) struct ComGuard(bool);

    impl ComGuard {
        pub(super) fn new() -> Self {
            // SAFETY: no reserved pointer; S_OK and S_FALSE both need CoUninitialize.
            let hr =
                unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
            Self(hr.is_ok())
        }
    }

    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                // SAFETY: balances this guard's successful CoInitializeEx call.
                unsafe { CoUninitialize() };
            }
        }
    }

    /// 64 px PNG data URL of the shell icon for `path`, or `None`.
    ///
    /// Must run on a COM-initialized thread (the icon worker or a test holding
    /// `ComGuard`); the path has to exist — `GetImage` fails for missing files.
    pub(super) fn icon_data_url(path: &Path) -> Option<String> {
        let (width, height, rgba) = rgba(path, ICON_PX as i32)?;
        let png = encode_png(width, height, &rgba)?;
        png_data_url(&png)
    }

    fn rgba(path: &Path, px: i32) -> Option<(u32, u32, Vec<u8>)> {
        let wide = HSTRING::from(path.as_os_str());
        // SAFETY: `wide` outlives the call; the returned factory and bitmap are
        // owned COM/GDI handles released below.
        unsafe {
            let factory: IShellItemImageFactory = SHCreateItemFromParsingName(&wide, None).ok()?;
            let hbitmap = factory
                .GetImage(
                    SIZE { cx: px, cy: px },
                    SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
                )
                .ok()?;
            let pixels = dib_pixels(hbitmap);
            // The bitmap belongs to us whatever the pixel copy did.
            let _ = DeleteObject(HGDIOBJ(hbitmap.0));
            pixels
        }
    }

    /// Copies `hbitmap` into a top-down 32 bpp DIB and converts it to straight RGBA.
    ///
    /// # Safety
    ///
    /// `hbitmap` must be a live GDI bitmap handle.
    unsafe fn dib_pixels(hbitmap: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
        let mut bitmap = BITMAP::default();
        let got = GetObjectW(
            HGDIOBJ(hbitmap.0),
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bitmap as *mut _ as *mut c_void),
        );
        if got == 0 || bitmap.bmWidth <= 0 || bitmap.bmHeight <= 0 || bitmap.bmBitsPixel != 32 {
            return None;
        }
        let (width, height) = (bitmap.bmWidth, bitmap.bmHeight);
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height, // negative height requests top-down rows
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bgra = vec![0u8; width as usize * height as usize * 4];
        let dc = CreateCompatibleDC(None);
        let lines = GetDIBits(
            dc,
            hbitmap,
            0,
            height as u32,
            Some(bgra.as_mut_ptr() as *mut c_void),
            &mut info,
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(dc);
        if lines == 0 {
            return None;
        }
        Some((width as u32, height as u32, unpremultiply_bgra(&bgra)))
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use std::ffi::c_void;
    use std::path::Path;
    use std::ptr::NonNull;
    use std::sync::mpsc;
    use std::time::Duration;

    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::AnyThread;
    use objc2_app_kit::{
        NSBitmapImageFileType, NSBitmapImageRep, NSBitmapImageRepPropertyKey,
        NSCompositingOperation, NSDeviceRGBColorSpace, NSGraphicsContext, NSImage, NSWorkspace,
    };
    use objc2_foundation::{NSData, NSDictionary, NSPoint, NSRect, NSSize, NSString};
    use objc2_uniform_type_identifiers::UTType;

    use super::{png_data_url, Job, ICON_PX};

    /// How long the worker waits for the main thread to render the icon.
    const MAIN_THREAD_TIMEOUT: Duration = Duration::from_secs(2);

    /// 64 px PNG data URL of the workspace icon for the job's path, or `None`.
    ///
    /// AppKit work is dispatched to the main thread (like `window_drag.rs`); the
    /// `exists` probe stays on the caller's thread so a slow network volume never
    /// stalls the main thread.
    pub(super) fn icon_data_url(job: &Job) -> Option<String> {
        let path = job.path.clone();
        let exists = path.exists();
        let (sender, receiver) = mpsc::channel();
        job.app
            .run_on_main_thread(move || {
                let _ = sender.send(icon_on_main_thread(&path, exists));
            })
            .ok()?;
        receiver.recv_timeout(MAIN_THREAD_TIMEOUT).ok().flatten()
    }

    /// Must run on the main thread: `NSWorkspace` and `NSImage` drawing are AppKit calls.
    fn icon_on_main_thread(path: &Path, exists: bool) -> Option<String> {
        let workspace = NSWorkspace::sharedWorkspace();
        let icon = if exists {
            workspace.iconForFile(&NSString::from_str(&path.to_string_lossy()))
        } else {
            let extension = path
                .extension()
                .map(|ext| ext.to_string_lossy().into_owned())
                .unwrap_or_default();
            let content_type = UTType::typeWithFilenameExtension(&NSString::from_str(&extension))?;
            workspace.iconForContentType(&content_type)
        };
        let png = icon_png(&icon)?;
        png_data_url(&png)
    }

    /// Renders `icon` into a fresh 64×64 RGBA bitmap and encodes it as PNG.
    /// Workspace icons come as multi-representation images (512 px and up), so
    /// they are redrawn at icon size instead of being re-encoded as-is.
    fn icon_png(icon: &NSImage) -> Option<Vec<u8>> {
        let side = ICON_PX as isize;
        // SAFETY: null planes let AppKit allocate the bitmap; the remaining
        // arguments describe a plain 8-bit RGBA buffer.
        let bitmap = unsafe {
            NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(),
                std::ptr::null_mut(),
                side,
                side,
                8,
                4,
                true,
                false,
                NSDeviceRGBColorSpace,
                0,
                0,
            )
        }?;
        let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&bitmap)?;
        let extent = NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(f64::from(ICON_PX), f64::from(ICON_PX)),
        );
        // NSZeroRect as source rect draws the whole image scaled into `extent`.
        let whole_image = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(0.0, 0.0));
        NSGraphicsContext::saveGraphicsState_class();
        NSGraphicsContext::setCurrentContext(Some(&context));
        icon.drawInRect_fromRect_operation_fraction(
            extent,
            whole_image,
            NSCompositingOperation::Copy,
            1.0,
        );
        NSGraphicsContext::restoreGraphicsState_class();

        let properties: Retained<NSDictionary<NSBitmapImageRepPropertyKey, AnyObject>> =
            NSDictionary::new();
        // SAFETY: `properties` is an empty dictionary of the expected key type.
        let data = unsafe {
            bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &properties)
        }?;
        nsdata_bytes(&data)
    }

    fn nsdata_bytes(data: &NSData) -> Option<Vec<u8>> {
        let length = data.length();
        if length == 0 || length > super::MAX_PNG_BYTES {
            return None;
        }
        let mut bytes = vec![0u8; length];
        let buffer = NonNull::new(bytes.as_mut_ptr().cast::<c_void>())?;
        // SAFETY: `buffer` points at `length` writable bytes owned by `bytes`.
        unsafe { data.getBytes_length(buffer, length) };
        Some(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_keys_follow_extension_except_per_file_icons() {
        assert_eq!(cache_key(Path::new("/tmp/Report.PDF")), "ext:pdf");
        assert_eq!(cache_key(Path::new("C:\\Users\\a\\notes")), "ext:");
        assert_eq!(cache_key(Path::new("Setup.EXE")), "path:Setup.EXE");
        assert_eq!(cache_key(Path::new("Mac/App.icns")), "path:Mac/App.icns");
        assert_ne!(
            cache_key(Path::new("one/Setup.exe")),
            cache_key(Path::new("two/Setup.exe"))
        );
    }

    #[test]
    fn unpremultiplies_bgra_to_straight_rgba() {
        // Premultiplied B=128, G=64, R=0 at 50% alpha.
        assert_eq!(
            unpremultiply_bgra(&[128, 64, 0, 128]),
            vec![0, 128, 255, 128]
        );
        assert_eq!(unpremultiply_bgra(&[0, 0, 0, 0]), vec![0, 0, 0, 0]);
        assert_eq!(
            unpremultiply_bgra(&[10, 20, 30, 255]),
            vec![30, 20, 10, 255]
        );
        // Channels saturate instead of overflowing when the source was not premultiplied.
        assert_eq!(
            unpremultiply_bgra(&[255, 255, 255, 1]),
            vec![255, 255, 255, 1]
        );
        // Trailing bytes that do not fill a pixel are ignored.
        assert_eq!(unpremultiply_bgra(&[1, 2, 3]), Vec::<u8>::new());
    }

    #[test]
    fn encodes_rgba_png_and_rejects_bad_input() {
        let pixels = vec![
            255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 0, 255, 255, 255, 255,
        ];
        let encoded = encode_png(2, 2, &pixels).expect("png");
        let mut reader = png::Decoder::new(std::io::Cursor::new(encoded.as_slice()))
            .read_info()
            .expect("header");
        let info = reader.info();
        assert_eq!((info.width, info.height), (2, 2));
        assert_eq!(info.color_type, png::ColorType::Rgba);
        let size = reader.output_buffer_size().expect("buffer size");
        let mut decoded = vec![0u8; size];
        let frame = reader.next_frame(&mut decoded).expect("frame");
        assert_eq!(&decoded[..frame.buffer_size()], pixels.as_slice());
        assert!(encode_png(2, 2, &pixels[..8]).is_none());
        assert!(encode_png(0, 2, &[]).is_none());
    }

    #[test]
    fn wraps_png_as_data_url_and_refuses_oversized_payloads() {
        let url = png_data_url(b"x").expect("url");
        assert_eq!(url, "data:image/png;base64,eA==");
        assert!(png_data_url(&[]).is_none());
        assert!(png_data_url(&vec![0u8; MAX_PNG_BYTES + 1]).is_none());
    }

    #[cfg(target_os = "windows")]
    mod windows_on_disk {
        use super::*;
        use std::fs;
        use std::time::{SystemTime, UNIX_EPOCH};

        fn temp_file(label: &str, extension: &str) -> PathBuf {
            let mut path = std::env::temp_dir();
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("clock")
                .as_nanos();
            path.push(format!(
                "dsc-icon-{label}-{}-{stamp}.{extension}",
                std::process::id()
            ));
            fs::write(&path, b"x").expect("seed file");
            path
        }

        fn job(path: &Path) -> Job {
            Job {
                path: path.to_path_buf(),
                deliver: Box::new(|_| {}),
            }
        }

        #[test]
        fn resolves_a_real_file_to_a_png_data_url_and_caches_it() {
            let path = temp_file("real", "txt");
            let _com = windows::ComGuard::new();
            let first = resolve(&job(&path)).expect("icon");
            assert!(first.starts_with("data:image/png;base64,"));
            assert!(first.len() <= MAX_PNG_BYTES * 4 / 3 + 64);
            // The second lookup is served from the extension cache.
            assert_eq!(
                cache_get(&cache_key(&path)).as_deref(),
                Some(first.as_str())
            );
            assert_eq!(resolve(&job(&path)).as_deref(), Some(first.as_str()));
            let _ = fs::remove_file(&path);
        }

        #[test]
        fn missing_files_resolve_to_none() {
            let mut path = std::env::temp_dir();
            path.push(format!("dsc-icon-missing-{}.txt", std::process::id()));
            let _ = fs::remove_file(&path);
            let _com = windows::ComGuard::new();
            assert_eq!(resolve(&job(&path)), None);
            assert_eq!(windows::icon_data_url(&path), None);
        }
    }
}
