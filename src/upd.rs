use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub const REPO: &str = "matthanmotorsportsupply/spintech";
pub const VER: &str = env!("CARGO_PKG_VERSION");
const UA: &str = concat!("SpinTech/", env!("CARGO_PKG_VERSION"));

#[derive(Clone, Debug)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

#[derive(Clone, Debug)]
pub struct Rel {
    pub ver: String,
    pub notes: String,
    pub page: String,
    pub asset: Option<Asset>,
    pub sums: Option<String>,
}

#[derive(Clone, Debug)]
pub enum St {
    Idle,
    Checking,
    Latest,
    Avail(Rel),
    Down(Rel, u64, u64),
    Ready(PathBuf),
    Fail(String, String),
}

#[derive(Clone)]
pub struct Upd {
    st: Arc<Mutex<St>>,
    loud: Arc<AtomicBool>,
}

fn pkg() -> &'static str {
    if cfg!(windows) {
        "SpinTech-Setup-x64.exe"
    } else if cfg!(target_os = "macos") {
        "spintech-macos-universal.zip"
    } else if std::env::var_os("APPIMAGE").is_some() {
        "SpinTech-x86_64.AppImage"
    } else {
        "spintech-linux-x64.tar.gz"
    }
}

pub fn newer(tag: &str, cur: &str) -> bool {
    let v = |s: &str| -> Vec<u64> {
        s.trim_start_matches(['v', 'V']).split(['.', '-']).map_while(|p| p.parse().ok()).collect()
    };
    v(tag) > v(cur)
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn agent() -> ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig};
    ureq::Agent::config_builder()
        .tls_config(TlsConfig::builder().root_certs(RootCerts::PlatformVerifier).build())
        .build()
        .new_agent()
}

fn get(url: &str) -> Result<String, String> {
    agent()
        .get(url)
        .header("User-Agent", UA)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(err)?
        .body_mut()
        .read_to_string()
        .map_err(err)
}

fn latest() -> Result<Option<Rel>, String> {
    let s = get(&format!("https://api.github.com/repos/{REPO}/releases/latest"))?;
    let j: serde_json::Value = serde_json::from_str(&s).map_err(err)?;
    let tag = j["tag_name"].as_str().unwrap_or_default().to_string();
    if !newer(&tag, VER) {
        return Ok(None);
    }
    let assets = j["assets"].as_array().cloned().unwrap_or_default();
    let find = |n: &str| assets.iter().find(|a| a["name"].as_str() == Some(n)).cloned();
    let asset = find(pkg()).map(|a| Asset {
        name: a["name"].as_str().unwrap_or_default().into(),
        url: a["browser_download_url"].as_str().unwrap_or_default().into(),
        size: a["size"].as_u64().unwrap_or(0),
    });
    Ok(Some(Rel {
        ver: tag.trim_start_matches('v').into(),
        notes: j["body"].as_str().unwrap_or_default().replace("\r\n", "\n"),
        page: j["html_url"].as_str().unwrap_or_default().into(),
        asset,
        sums: find("SHA256SUMS.txt").and_then(|a| a["browser_download_url"].as_str().map(String::from)),
    }))
}

impl Upd {
    pub fn new() -> Self {
        Self { st: Arc::new(Mutex::new(St::Idle)), loud: Arc::new(AtomicBool::new(false)) }
    }

    pub fn get(&self) -> St {
        self.st.lock().unwrap().clone()
    }

    pub fn set(&self, s: St) {
        *self.st.lock().unwrap() = s;
    }

    pub fn loud(&self) -> bool {
        self.loud.load(Ordering::Relaxed)
    }

    pub fn busy(&self) -> bool {
        matches!(self.get(), St::Checking | St::Down(..) | St::Ready(..))
    }

    pub fn check(&self, ctx: &eframe::egui::Context, loud: bool) {
        if self.busy() {
            return;
        }
        self.loud.store(loud, Ordering::Relaxed);
        self.set(St::Checking);
        let (me, ctx) = (self.clone(), ctx.clone());
        std::thread::spawn(move || {
            me.set(match latest() {
                Ok(Some(r)) => St::Avail(r),
                Ok(None) => St::Latest,
                Err(e) => St::Fail(format!("Couldn't reach GitHub. {e}"), format!("https://github.com/{REPO}/releases")),
            });
            ctx.request_repaint();
        });
    }

    pub fn fetch(&self, r: Rel, ctx: &eframe::egui::Context) {
        self.loud.store(true, Ordering::Relaxed);
        let (me, ctx) = (self.clone(), ctx.clone());
        self.set(St::Down(r.clone(), 0, r.asset.as_ref().map(|a| a.size).unwrap_or(0)));
        std::thread::spawn(move || {
            let page = r.page.clone();
            me.set(match me.pull(&r, &ctx) {
                Ok(p) => St::Ready(p),
                Err(e) => St::Fail(e, page),
            });
            ctx.request_repaint();
        });
    }

    fn pull(&self, r: &Rel, ctx: &eframe::egui::Context) -> Result<PathBuf, String> {
        let a = r.asset.as_ref().ok_or("This release has no build for your system yet.")?;
        let sums = r.sums.as_ref().ok_or("This release is missing its checksum file.")?;
        let want = get(sums)?
            .lines()
            .find_map(|l| {
                let mut it = l.split_whitespace();
                let (h, n) = (it.next()?, it.next()?);
                (n.trim_start_matches('*') == a.name).then(|| h.to_lowercase())
            })
            .ok_or("No checksum listed for this download.")?;

        let dir = std::env::temp_dir().join("spintech-update");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).map_err(err)?;
        let path = dir.join(&a.name);

        let mut res = agent().get(&a.url).header("User-Agent", UA).call().map_err(err)?;
        let total = res.body().content_length().unwrap_or(a.size);
        let mut rd = res.body_mut().with_config().limit(4 << 30).reader();
        let mut f = std::fs::File::create(&path).map_err(err)?;
        let mut h = Sha256::new();
        let mut buf = vec![0u8; 1 << 16];
        let (mut got, mut tick) = (0u64, Instant::now());
        loop {
            let n = rd.read(&mut buf).map_err(err)?;
            if n == 0 {
                break;
            }
            f.write_all(&buf[..n]).map_err(err)?;
            h.update(&buf[..n]);
            got += n as u64;
            if tick.elapsed().as_millis() > 80 {
                self.set(St::Down(r.clone(), got, total));
                ctx.request_repaint();
                tick = Instant::now();
            }
        }
        f.flush().map_err(err)?;
        drop(f);

        let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if hex != want {
            let _ = std::fs::remove_file(&path);
            return Err("The download didn't match its checksum, so it wasn't installed.".into());
        }
        unpack(&path, &dir)
    }
}

fn unpack(p: &Path, dir: &Path) -> Result<PathBuf, String> {
    let name = p.file_name().unwrap_or_default().to_string_lossy().to_string();
    if name.ends_with(".zip") {
        let out = dir.join("new");
        let ok = Command::new("ditto").arg("-x").arg("-k").arg(p).arg(&out).status().map_err(err)?.success();
        if !ok {
            return Err("Couldn't unpack the update.".into());
        }
        let app = out.join("SpinTech.app");
        return if app.exists() { Ok(app) } else { Err("The update package is missing SpinTech.app.".into()) };
    }
    if name.ends_with(".tar.gz") {
        let f = std::fs::File::open(p).map_err(err)?;
        let out = dir.join("new");
        tar::Archive::new(flate2::read::GzDecoder::new(f)).unpack(&out).map_err(err)?;
        let bin = out.join("spintech");
        return if bin.exists() { Ok(bin) } else { Err("The update package is missing the app.".into()) };
    }
    Ok(p.to_path_buf())
}

// starts the installer or swap, the caller closes the window right after
pub fn install(p: &Path) -> Result<(), String> {
    let pid = std::process::id().to_string();
    if cfg!(windows) {
        Command::new(p)
            .args(["/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CLOSEAPPLICATIONS"])
            .spawn()
            .map_err(err)?;
        return Ok(());
    }
    let exe = std::env::current_exe().map_err(err)?;
    if cfg!(target_os = "macos") {
        let app = exe
            .ancestors()
            .nth(3)
            .filter(|a| a.extension().is_some_and(|e| e == "app"))
            .ok_or("SpinTech isn't running from an app bundle.")?;
        Command::new("/bin/sh")
            .arg("-c")
            .arg(r#"while kill -0 "$0" 2>/dev/null; do sleep 0.2; done; rm -rf "$1" && ditto "$2" "$1" && open "$1""#)
            .args([pid.as_str(), &app.to_string_lossy(), &p.to_string_lossy()])
            .spawn()
            .map_err(err)?;
        return Ok(());
    }
    let target = std::env::var_os("APPIMAGE").map(PathBuf::from).unwrap_or(exe);
    let tmp = target.with_file_name(".spintech-new");
    std::fs::copy(p, &tmp).map_err(|e| format!("Couldn't write next to {}: {e}", target.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755)).map_err(err)?;
    }
    std::fs::rename(&tmp, &target).map_err(err)?;
    Command::new("/bin/sh")
        .arg("-c")
        .arg(r#"while kill -0 "$0" 2>/dev/null; do sleep 0.2; done; exec "$1""#)
        .args([pid.as_str(), &target.to_string_lossy()])
        .spawn()
        .map_err(err)?;
    Ok(())
}

pub fn open_url(u: &str) {
    let _ = if cfg!(windows) {
        Command::new("cmd").args(["/C", "start", "", u]).spawn()
    } else if cfg!(target_os = "macos") {
        Command::new("open").arg(u).spawn()
    } else {
        Command::new("xdg-open").arg(u).spawn()
    };
}
