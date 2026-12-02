//! `spectra-theming electron`: adds the Electron loader (electron)
//! to an app's app.asar at build time (Signal, Element). The archive keeps
//! every file where it was; the loader, a new main and the changed
//! package.json are appended and the header points at them, so the app's
//! unpacked files (`app.asar.unpacked`) stay valid. Asar: a pickled JSON
//! header (`u32 4`, `u32` header size, `u32` payload size, `u32` string
//! length, the JSON padded to 4 bytes), then the files' bytes.

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub const LOADER: &str = include_str!("../../../electron/loader.js");
/// Each file is CommonJS (.cjs) whatever the app's package type.
const LOADER_FILE: &str = "spectra-theming.cjs";
const START: &str = "spectra-theming-start.cjs";
/// The new main: ESM for an ESM app (`"type": "module"`, Element), so
/// the app's main is imported as before; CommonJS otherwise (Signal).
const MAIN_CJS: &str = "spectra-theming-main.cjs";
const MAIN_ESM: &str = "spectra-theming-main.mjs";
const BLOCK: usize = 4 << 20;

fn u32_at(b: &[u8], i: usize) -> Result<usize, String> {
    let s = b.get(i..i + 4).ok_or("not an asar archive (too short)")?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as usize)
}

/// The header and where the files' bytes start.
pub fn header(asar: &[u8]) -> Result<(Value, usize), String> {
    if u32_at(asar, 0)? != 4 {
        return Err("not an asar archive".into());
    }
    let size = u32_at(asar, 4)?;
    let len = u32_at(asar, 12)?;
    let text = asar
        .get(16..16 + len)
        .ok_or("not an asar archive (header cut off)")?;
    let v = serde_json::from_slice(text).map_err(|e| format!("asar header: {e}"))?;
    Ok((v, 8 + size))
}

/// A file's bytes, by its path in the archive.
pub fn file<'a>(asar: &'a [u8], path: &str) -> Result<&'a [u8], String> {
    let (h, start) = header(asar)?;
    let e = entry(&h, path).ok_or_else(|| format!("{path}: not in the archive"))?;
    if e.get("unpacked").and_then(Value::as_bool) == Some(true) {
        return Err(format!("{path}: unpacked"));
    }
    let off: usize = e["offset"]
        .as_str()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| format!("{path}: no offset"))?;
    let size = e["size"]
        .as_u64()
        .ok_or_else(|| format!("{path}: no size"))? as usize;
    asar.get(start + off..start + off + size)
        .ok_or_else(|| format!("{path}: outside the archive"))
}

fn entry<'a>(h: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('/')
        .try_fold(h, |dir, part| dir.get("files")?.get(part))
}

fn integrity(data: &[u8]) -> Value {
    let hex = |d: &[u8]| -> String {
        Sha256::digest(d)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let blocks: Vec<String> = if data.is_empty() {
        vec![hex(data)]
    } else {
        data.chunks(BLOCK).map(hex).collect()
    };
    json!({ "algorithm": "SHA256", "hash": hex(data), "blockSize": BLOCK, "blocks": blocks })
}

fn q(s: &str) -> String {
    Value::from(s).to_string()
}

/// Runs the loader for `target` (an error only logged: the app starts
/// anyway), then the `also` scripts.
pub fn start(target: &str, also: &[String]) -> String {
    let mut out = format!(
        "// Spectra theming: this app's colours from Spectra's file.\n\
         try {{ require({})({}); }} catch (e) {{ console.error(\"spectra-theming:\", e); }}\n",
        q(&format!("./{LOADER_FILE}")),
        q(target)
    );
    for a in also {
        out.push_str(&format!("require({});\n", q(&format!("./{a}"))));
    }
    out
}

/// The new main: the start script, then the app's own main, both loaded
/// the way the app's main was (statically, before Electron's ready).
pub fn main(app_main: &str, esm: bool) -> String {
    let rel = format!("./{}", app_main.trim_start_matches("./"));
    let start = format!("./{START}");
    if esm {
        format!("import {};\nimport {};\n", q(&start), q(&rel))
    } else {
        format!("require({});\nrequire({});\n", q(&start), q(&rel))
    }
}

fn valid_target(t: &str) -> bool {
    !t.is_empty()
        && t.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// `asar` with the loader for `target` (its file is `<target>.css`) and
/// `also` (name, script: CommonJS scripts run after the loader; the
/// tests' probe).
pub fn with_loader(
    asar: &[u8],
    target: &str,
    also: &[(String, String)],
) -> Result<Vec<u8>, String> {
    if !valid_target(target) {
        return Err(format!(
            "{target:?}: a target is lowercase letters, digits and -"
        ));
    }
    let (mut h, start_at) = header(asar)?;
    let mut pkg: Value = serde_json::from_slice(file(asar, "package.json")?)
        .map_err(|e| format!("package.json: {e}"))?;
    let app_main = pkg
        .get("main")
        .and_then(Value::as_str)
        .unwrap_or("index.js")
        .to_string();
    if app_main == MAIN_CJS || app_main == MAIN_ESM {
        return Err("the archive has the loader already".into());
    }
    let esm = pkg.get("type").and_then(Value::as_str) == Some("module");
    let new_main = if esm { MAIN_ESM } else { MAIN_CJS };
    pkg["main"] = new_main.into();
    let names: Vec<String> = also.iter().map(|(n, _)| n.clone()).collect();
    let mut add: Vec<(String, Vec<u8>)> = vec![
        (
            "package.json".into(),
            serde_json::to_vec_pretty(&pkg).map_err(|e| e.to_string())?,
        ),
        (LOADER_FILE.into(), LOADER.as_bytes().to_vec()),
        (START.into(), start(target, &names).into_bytes()),
        (new_main.into(), main(&app_main, esm).into_bytes()),
    ];
    for (n, s) in also {
        if n.contains('/') || !n.ends_with(".cjs") || entry(&h, n).is_some() {
            return Err(format!("{n}: a new .cjs file name at the archive's top"));
        }
        add.push((n.clone(), s.as_bytes().to_vec()));
    }
    let mut data = asar[start_at..].to_vec();
    let files = h
        .get_mut("files")
        .and_then(Value::as_object_mut)
        .ok_or("asar header: no files")?;
    for (name, bytes) in add {
        files.insert(
            name,
            json!({ "size": bytes.len(), "offset": data.len().to_string(), "integrity": integrity(&bytes) }),
        );
        data.extend_from_slice(&bytes);
    }
    Ok(pack(&h, &data))
}

/// An archive from a header and the files' bytes.
pub fn pack(h: &Value, data: &[u8]) -> Vec<u8> {
    let text = h.to_string().into_bytes();
    let pad = (4 - text.len() % 4) % 4;
    let payload = 4 + text.len() + pad;
    let mut out = Vec::with_capacity(16 + payload + data.len());
    for n in [4, payload + 4, payload, text.len()] {
        out.extend_from_slice(&(n as u32).to_le_bytes());
    }
    out.extend_from_slice(&text);
    out.extend(std::iter::repeat_n(0u8, pad));
    out.extend_from_slice(data);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small archive like asar makes: one packed file per entry, one unpacked.
    fn archive(files: &[(&str, &str)]) -> Vec<u8> {
        let mut data = Vec::new();
        let mut h = json!({ "files": {} });
        for (path, text) in files {
            let mut dir = &mut h;
            let parts: Vec<&str> = path.split('/').collect();
            for p in &parts[..parts.len() - 1] {
                dir = dir["files"]
                    .as_object_mut()
                    .unwrap()
                    .entry(p.to_string())
                    .or_insert(json!({ "files": {} }));
            }
            dir["files"][parts[parts.len() - 1]] = json!({
                "size": text.len(), "offset": data.len().to_string(), "integrity": integrity(text.as_bytes())
            });
            data.extend_from_slice(text.as_bytes());
        }
        h["files"]["native.node"] = json!({ "size": 3, "unpacked": true });
        pack(&h, &data)
    }

    #[test]
    fn reads_what_asar_wrote() {
        let a = archive(&[("package.json", "{}"), ("lib/main.js", "main();")]);
        assert_eq!(file(&a, "lib/main.js").unwrap(), b"main();");
        assert!(file(&a, "native.node").unwrap_err().contains("unpacked"));
        assert!(file(&a, "nope.js").is_err());
        assert!(header(b"junk").is_err());
        // The layout asar uses: payload = string length + 4, padded.
        let (_, start) = header(&a).unwrap();
        assert_eq!((start - 8 - 4 - 4) % 4, 0);
    }

    #[test]
    fn adds_the_loader_and_keeps_every_file() {
        let pkg = r#"{"name":"signal-desktop","productName":"Signal","main":"bundles/main.js"}"#;
        let a = archive(&[
            ("package.json", pkg),
            ("bundles/main.js", "app();"),
            ("x/y.css", "a{}"),
        ]);
        let b = with_loader(&a, "signal", &[("probe.cjs".into(), "probe();".into())]).unwrap();
        let p: Value = serde_json::from_slice(file(&b, "package.json").unwrap()).unwrap();
        assert_eq!(p["main"], MAIN_CJS);
        assert_eq!(
            p["name"], "signal-desktop",
            "same app name: same profile folder"
        );
        assert_eq!(file(&b, "bundles/main.js").unwrap(), b"app();");
        assert_eq!(file(&b, "x/y.css").unwrap(), b"a{}");
        assert_eq!(file(&b, LOADER_FILE).unwrap(), LOADER.as_bytes());
        let text = |f: &str| String::from_utf8(file(&b, f).unwrap().to_vec()).unwrap();
        assert_eq!(
            text(MAIN_CJS),
            "require(\"./spectra-theming-start.cjs\");\nrequire(\"./bundles/main.js\");\n"
        );
        let start = text(START);
        let order = [
            "require(\"./spectra-theming.cjs\")(\"signal\")",
            "require(\"./probe.cjs\")",
        ];
        let at: Vec<usize> = order.iter().map(|s| start.find(s).expect(s)).collect();
        assert!(at[0] < at[1], "{start}");
        let (h, _) = header(&b).unwrap();
        assert_eq!(h["files"]["native.node"]["unpacked"], true);
        let i = &h["files"][LOADER_FILE]["integrity"];
        assert_eq!(i["hash"], integrity(LOADER.as_bytes())["hash"]);
        assert_eq!(i["blocks"].as_array().unwrap().len(), 1);
        assert!(
            with_loader(&b, "signal", &[])
                .unwrap_err()
                .contains("already")
        );
    }

    /// Element's package is ESM: its main is imported, as Electron did.
    #[test]
    fn an_esm_app_gets_an_esm_main() {
        let pkg = r#"{"name":"element-desktop","type":"module","main":"lib/electron-main.js"}"#;
        let a = archive(&[("package.json", pkg), ("lib/electron-main.js", "")]);
        let b = with_loader(&a, "element", &[]).unwrap();
        let p: Value = serde_json::from_slice(file(&b, "package.json").unwrap()).unwrap();
        assert_eq!(p["main"], MAIN_ESM);
        assert_eq!(p["type"], "module");
        assert_eq!(
            file(&b, MAIN_ESM).unwrap(),
            b"import \"./spectra-theming-start.cjs\";\nimport \"./lib/electron-main.js\";\n"
        );
        assert!(with_loader(&b, "element", &[]).is_err());
    }

    #[test]
    fn refuses_odd_targets_and_names() {
        let a = archive(&[("package.json", r#"{"main":"m.js"}"#), ("m.js", "")]);
        assert!(with_loader(&a, "../x", &[]).is_err());
        assert!(with_loader(&a, "", &[]).is_err());
        assert!(with_loader(&a, "e", &[("p.js".into(), String::new())]).is_err());
        assert!(with_loader(&a, "e", &[("a/b.cjs".into(), String::new())]).is_err());
        let b = with_loader(&a, "element", &[]).unwrap();
        let main = String::from_utf8(file(&b, MAIN_CJS).unwrap().to_vec()).unwrap();
        assert!(main.contains("require(\"./m.js\")"));
    }

    #[test]
    fn integrity_blocks_are_4_mib() {
        let big = vec![7u8; BLOCK + 1];
        assert_eq!(integrity(&big)["blocks"].as_array().unwrap().len(), 2);
    }
}
