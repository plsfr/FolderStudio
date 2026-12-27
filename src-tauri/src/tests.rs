use super::*;
use std::fs;
use std::path::PathBuf;
struct Sandbox(PathBuf);
impl Sandbox {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "FolderStudio-{}-{}-{}",
            std::process::id(),
            name,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
pub(crate) fn sample() -> Style {
    Style {
        template: "windows".into(),
        color: "#749aff".into(),
        symbol: "0:star".into(),
        contrast: -42,
        tint: None,
        size: 76,
        x: 0,
        y: 0,
        opacity: 100,
        whole: false,
        original: false,
    }
}
#[test]
fn ico() {
    let root = Sandbox::new("ico");
    let store = Store::open(root.0.join("data")).unwrap();
    let r = Renderer::new(&store, sample()).unwrap();
    let ico = r.ico().unwrap();
    assert_eq!(ico, r.ico().unwrap());
    assert_eq!(&ico[..6], &[0, 0, 1, 0, 10, 0]);
    for (i, n) in render::SIZES.into_iter().enumerate() {
        let offset = 6 + 16 * i;
        let num = |idx| u32::from_le_bytes(ico[idx..idx + 4].try_into().unwrap()) as usize;
        let start = num(offset + 12);
        let png = &ico[start..start + num(offset + 8)];
        let decoded = image::load_from_memory(png).unwrap().to_rgba8();
        assert_eq!(decoded.dimensions(), (n, n));
        assert_eq!(png, r.png(n).unwrap());
        assert!(decoded.pixels().any(|p| p[3] == 0));
    }
    assert_eq!(image::load_from_memory(&ico).unwrap().width(), 256);
    let mut cls = sample();
    cls.template = "classic".into();
    assert_eq!(Renderer::new(&store, cls).unwrap().ico().unwrap(), ico);
}
#[test]
fn windows_batch() {
    let root = Sandbox::new("test");
    let a = root.0.join("Папка 1");
    let b = root.0.join("Папка 2");
    let c = root.0.join("missing");
    let ini = a.join("desktop.ini");
    let original =
        b"[.ShellClassInfo]\r\nIconFile=abc.ico\r\nInfoTip=Hello\r\n[ViewState]\r\nMode=1\r\n";
    fs::create_dir_all(a.join("nested")).unwrap();
    fs::create_dir(&b).unwrap();
    fs::write(&ini, original).unwrap();
    let attrs = win::attrs(&ini).unwrap();
    let folder_attrs = win::attrs(&a).unwrap();
    let path = |p: &std::path::Path| win::display(p);
    let paths = vec![path(&a), path(&b), path(&c)];
    let s = Store::open(root.0.join("data")).unwrap();
    let report = s
        .batch(paths.clone(), Action::Apply(sample()), |_| {})
        .unwrap();
    assert!(
        report[0].error.is_none() && report[1].error.is_none() && report[2].error.is_some(),
        "{}",
        serde_json::to_string(&report).unwrap()
    );
    assert_eq!(win::attrs(&a).unwrap() & 1, 1);
    assert_eq!(win::attrs(&ini).unwrap() & 6, 6);
    assert!(!a.join("nested/desktop.ini").exists());
    let bytes = fs::read(&ini).unwrap();
    let b_bytes = fs::read(b.join("desktop.ini")).unwrap();
    let as_text = |raw: &[u8]| {
        String::from_utf16_lossy(
            &raw.chunks_exact(2)
                .map(|p| u16::from_le_bytes([p[0], p[1]]))
                .collect::<Vec<_>>(),
        )
    };
    assert_eq!(
        as_text(&bytes)
            .lines()
            .find(|l| l.starts_with("IconResource")),
        as_text(&b_bytes)
            .lines()
            .find(|l| l.starts_with("IconResource"))
    );
    assert_eq!(fs::read_dir(s.home.join("generated")).unwrap().count(), 1);
    let mut alt = sample();
    alt.color = "#d85619".into();
    s.batch(vec![path(&a)], Action::Apply(alt), |_| {}).unwrap();
    s.batch(vec![path(&a)], Action::Undo, |_| {}).unwrap();
    assert_eq!(fs::read(&ini).unwrap(), bytes);
    drop(s);
    let s = Store::open(root.0.join("data")).unwrap();
    let moved = root.0.join("moved");
    fs::rename(&b, &moved).unwrap();
    assert!(s
        .batch(vec![path(&moved)], Action::Restore, |_| {})
        .unwrap()[0]
        .error
        .is_none());
    assert!(!moved.join("desktop.ini").exists());
    let report = s.batch(vec![path(&a)], Action::Restore, |_| {}).unwrap();
    assert!(report[0].error.is_none());
    assert_eq!(fs::read(&ini).unwrap(), original);
    assert_eq!(win::attrs(&ini).unwrap(), attrs);
    assert_eq!(win::attrs(&a).unwrap(), folder_attrs);
    let result = s
        .batch(
            vec![path(&a), path(&moved)],
            Action::Apply(sample()),
            |_| s.cancel.store(true, Ordering::Release),
        )
        .unwrap();
    assert_eq!(result.len(), 1);
    fs::write(&ini, b"external").unwrap();
    assert!(s.batch(vec![path(&a)], Action::Restore, |_| {}).unwrap()[0]
        .error
        .is_some());
    assert_eq!(fs::read(&ini).unwrap(), b"external");
    assert!(win::target(&std::env::var("SystemRoot").unwrap(), &s.home).is_ok());
    assert!(win::target("..\\folder", &s.home).is_err());
    assert!(win::target(r"\\host\share", &s.home).is_err());
}

#[test]
fn repeat_without_reselecting() {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::*;
    let hr = unsafe {
        windows_sys::Win32::System::Com::CoInitializeEx(
            std::ptr::null(),
            windows_sys::Win32::System::Com::COINIT_APARTMENTTHREADED as u32,
        )
    };
    assert!(hr >= 0);
    let root = Sandbox::new("reapply");
    let folder = root.0.join("Папка с пробелами");
    fs::create_dir(&folder).unwrap();
    let paths = vec![win::display(&folder)];
    let store = Store::open(root.0.join("data")).unwrap();
    let mut previous = String::new();
    let mut references = Vec::new();
    let shell_icon = || {
        let path = folder
            .as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<_>>();
        let mut info = SHFILEINFOW::default();
        let ok = unsafe {
            SHGetFileInfoW(
                path.as_ptr(),
                0,
                &mut info,
                std::mem::size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICONLOCATION,
            )
        };
        assert_ne!(ok, 0);
        let resolved = String::from_utf16_lossy(&info.szDisplayName)
            .trim_end_matches('\0')
            .to_string();
        resolved
    };
    let original = shell_icon();
    for (color, symbol) in [
        ("#ABD97B", "0:minus"),
        ("#8EA3FA", "4:hand-point-left"),
        ("#E77476", "0:heart"),
        ("#8EA3FA", "4:hand-point-left"),
    ] {
        let style = Style {
            color: color.into(),
            symbol: symbol.into(),
            ..sample()
        };
        let result = store
            .batch(paths.clone(), Action::Apply(style), |_| {})
            .unwrap();
        assert_eq!(result[0].error, None);
        let bytes = fs::read(folder.join("desktop.ini")).unwrap();
        let text = String::from_utf16_lossy(
            &bytes[2..]
                .chunks_exact(2)
                .map(|p| u16::from_le_bytes([p[0], p[1]]))
                .collect::<Vec<_>>(),
        );
        let reference = text
            .lines()
            .find_map(|s| s.strip_prefix("IconResource="))
            .unwrap()
            .strip_suffix(",0")
            .unwrap();
        assert_ne!(reference, previous);
        assert!(PathBuf::from(reference).exists());
        previous = reference.to_string();
        references.push(previous.clone());

        assert_eq!(shell_icon().to_lowercase(), reference.to_lowercase());
    }
    assert_eq!(
        store.batch(paths.clone(), Action::Undo, |_| {}).unwrap()[0].error,
        None
    );
    assert_eq!(shell_icon(), references[2]);
    assert_eq!(
        store.batch(paths, Action::Restore, |_| {}).unwrap()[0].error,
        None
    );
    assert!(!folder.join("desktop.ini").exists());
    assert_eq!(shell_icon(), original);
    unsafe {
        windows_sys::Win32::System::Com::CoUninitialize();
    }
}

#[test]
fn expanded_catalog_symbols_render() {
    let root = Sandbox::new("catalog-v2");
    let store = Store::open(root.0.join("data")).unwrap();
    let mut hashes = std::collections::HashSet::new();
    for symbol in [
        "6:windows-11",
        "6:1000",
        "6:tech-x64",
        "6:tech-x86",
        "6:Я",
        "6:あ",
        "6:ア",
        "6:山",
    ] {
        let style = Style {
            symbol: symbol.into(),
            ..sample()
        };
        let renderer = Renderer::new(&store, style).unwrap();
        let png = renderer.png(128).unwrap();
        assert!(
            hashes.insert(render::hash(&png)),
            "Distinct symbols must render differently"
        );
    }
}

#[test]
fn older_settings_receive_default_font() {
    let mut value = serde_json::json!({
        "centered":true, "style":sample(), "theme":"dark", "density":50,
        "colors":[], "recent":[], "favorites":[], "saved":[], "presets":[], "library":-1
    });
    let old: Settings = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(old.font, "nunito");
    old.validate().unwrap();
    for font in ["nunito", "rubik", "manrope"] {
        value["font"] = font.into();
        let settings: Settings = serde_json::from_value(value.clone()).unwrap();
        settings.validate().unwrap();
        let roundtrip: Settings =
            serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
        assert_eq!(roundtrip.font, font);
    }
    value["font"] = "unknown".into();
    assert!(serde_json::from_value::<Settings>(value)
        .unwrap()
        .validate()
        .is_err());
}

#[test]
fn language_defaults_and_roundtrips() {
    let mut value = serde_json::json!({
        "centered":true, "style":sample(), "theme":"dark", "density":50,
        "colors":[], "recent":[], "favorites":[], "saved":[], "presets":[], "library":-1
    });
    let old: Settings = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(old.language, "en");
    for language in ["en", "ru"] {
        value["language"] = language.into();
        let settings: Settings = serde_json::from_value(value.clone()).unwrap();
        settings.validate().unwrap();
        let roundtrip: Settings =
            serde_json::from_slice(&serde_json::to_vec(&settings).unwrap()).unwrap();
        assert_eq!(roundtrip.language, language);
    }
    value["language"] = "invalid".into();
    assert!(serde_json::from_value::<Settings>(value)
        .unwrap()
        .validate()
        .is_err());
}

#[test]
fn system_attributes_and_readonly_ini_restore() {
    use windows_sys::Win32::Storage::FileSystem::*;
    let root = Sandbox::new("system-attributes");
    let folder = root.0.join("Windows");
    fs::create_dir(&folder).unwrap();
    let ini = folder.join("desktop.ini");
    let original = b"[.ShellClassInfo]\r\nInfoTip=Original\r\n[ViewState]\r\nMode=1\r\n";
    fs::write(&ini, original).unwrap();
    win::set_attrs(&folder, FILE_ATTRIBUTE_SYSTEM | FILE_ATTRIBUTE_READONLY).unwrap();
    win::set_attrs(
        &ini,
        FILE_ATTRIBUTE_READONLY | FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM,
    )
    .unwrap();
    let folder_attributes = win::attrs(&folder).unwrap();
    let file_attributes = win::attrs(&ini).unwrap();
    let file_identity = win::identity(&ini).unwrap();
    let store = Store::open(root.0.join("data")).unwrap();
    let paths = vec![win::display(&folder)];
    assert!(win::target(&paths[0], &store.home).is_ok());
    for symbol in ["6:tech-x64", "6:tech-x86"] {
        let style = Style {
            symbol: symbol.into(),
            ..sample()
        };
        let reports = store
            .batch(paths.clone(), Action::Apply(style), |_| {})
            .unwrap();
        assert_eq!(reports[0].error, None);
        assert_eq!(win::attrs(&ini).unwrap() & 7, file_attributes & 7);
        assert_eq!(win::identity(&ini).unwrap(), file_identity);
    }
    assert_eq!(
        store.batch(paths, Action::Restore, |_| {}).unwrap()[0].error,
        None
    );
    assert_eq!(fs::read(&ini).unwrap(), original);
    assert_eq!(win::identity(&ini).unwrap(), file_identity);
    assert_eq!(win::attrs(&ini).unwrap() & 7, file_attributes & 7);
    assert_eq!(win::attrs(&folder).unwrap(), folder_attributes);
    win::set_attrs(&ini, FILE_ATTRIBUTE_NORMAL).unwrap();
    win::set_attrs(&folder, FILE_ATTRIBUTE_NORMAL).unwrap();
}

#[test]
fn store_lock_and_stale_instances() {
    let root = Sandbox::new("concurrency");
    let folder = root.0.join("folder");
    fs::create_dir(&folder).unwrap();
    let home = root.0.join("data");
    let first = Store::open(home.clone()).unwrap();
    let second = Store::open(home.clone()).unwrap();
    let paths = vec![win::display(&folder)];
    {
        let _lock = win::operation_lock(&home).unwrap();
        assert!(second
            .batch(paths.clone(), Action::Apply(sample()), |_| {})
            .is_err());
    }
    assert_eq!(
        first
            .batch(paths.clone(), Action::Apply(sample()), |_| {})
            .unwrap()[0]
            .error,
        None
    );
    assert_eq!(
        second
            .batch(paths.clone(), Action::Restore, |_| {})
            .unwrap()[0]
            .error,
        None
    );
    assert!(!folder.join("desktop.ini").exists());
    assert!(win::target(&win::display(&home), &home).is_err());
    assert!(win::target("C:\\", &home).is_err());
}

#[test]
fn single_folder_picker_remembers_parent_and_survives_missing_directory() {
    let root = Sandbox::new("picker");
    let store = Store::open(root.0.join("data")).unwrap();
    let parent = root.0.join("Work");
    let archive = parent.join("Archive");
    let other = root.0.join("Other");
    fs::create_dir_all(&archive).unwrap();
    fs::create_dir(&other).unwrap();
    assert!(picker::directory(&store.home).is_none());
    let selected =
        picker::select(&store.home, &[win::display(&archive), win::display(&other)]).unwrap();
    assert_eq!(
        selected,
        vec![win::display(&fs::canonicalize(&archive).unwrap())]
    );
    assert_eq!(
        picker::directory(&store.home),
        Some(fs::canonicalize(&parent).unwrap())
    );
    drop(store);
    let reopened = Store::open(root.0.join("data")).unwrap();
    assert_eq!(
        picker::directory(&reopened.home),
        Some(fs::canonicalize(&parent).unwrap())
    );
    assert!(picker::select(&reopened.home, &[]).unwrap().is_empty());
    assert!(picker::select(&reopened.home, &[win::display(&parent.join("Missing"))]).is_err());
    assert_eq!(
        picker::directory(&reopened.home),
        Some(fs::canonicalize(&parent).unwrap())
    );
    fs::remove_dir(&archive).unwrap();
    fs::remove_dir(&parent).unwrap();
    assert_eq!(
        picker::directory(&reopened.home),
        Some(fs::canonicalize(&root.0).unwrap())
    );
}
