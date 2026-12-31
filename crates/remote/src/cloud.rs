//! macOS cloud accounts. Only the bundled rclone talks to providers. It opens the
//! system browser for OAuth, owns token refresh and uses one encrypted config per
//! account. Neither tokens nor passwords are put in URLs, arguments or logs.
use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

use crate::{NoProgress, RemoteError as Error, RemoteResult as Result, TransferSink};
use arke_core::{
    Entry, EntryKind,
    remote::{RemoteUrl, Scheme},
};
use ring::rand::{SecureRandom, SystemRandom};
use security_framework::passwords;
use serde_json::Value;

const SERVICE: &str = "io.github.HapochkaV.Folio.cloud";
const PROVIDERS: [(&str, &str); 3] = [
    ("Google Drive", "drive"),
    ("OneDrive", "onedrive"),
    ("Dropbox", "dropbox"),
];

fn random() -> Result<String> {
    let mut bytes = [0; 32];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| Error::Denied)?;
    Ok(arke_core::format::hex(&bytes))
}

/// Check the full opaque account identifier before using it in a path or Keychain lookup.
pub fn provider(url: &RemoteUrl) -> Option<&'static str> {
    if url.scheme != Scheme::Cloud || url.user.is_some() || url.port != 0 {
        return None;
    }
    let (backend, id) = url.host.split_once('-')?;
    if id.len() != 16 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    PROVIDERS
        .iter()
        .find(|(_, name)| *name == backend)
        .map(|(label, _)| *label)
}

fn config(url: &RemoteUrl) -> Result<PathBuf> {
    provider(url).ok_or(Error::Denied)?;
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|v| v.is_absolute())
        .ok_or(Error::Denied)?;
    Ok(home
        .join("Library/Application Support/Folio/Cloud")
        .join(&url.host)
        .join("account.conf"))
}

fn binary() -> Result<PathBuf> {
    let exe = std::env::current_exe()?;
    let helper = exe
        .parent()
        .and_then(Path::parent)
        .ok_or(Error::Unsupported)?
        .join("Helpers/rclone");
    if !helper.is_file() {
        return Err(Error::Unsupported);
    }
    Ok(helper)
}

struct Account {
    helper: PathBuf,
    config: PathBuf,
    password: String,
}

fn account(url: &RemoteUrl) -> Result<Account> {
    let path = config(url)?;
    if !path.is_file() {
        return Err(Error::Denied);
    }
    let bytes = passwords::get_generic_password(SERVICE, &url.host).map_err(|_| Error::Denied)?;
    Ok(Account {
        helper: binary()?,
        config: path,
        password: String::from_utf8(bytes).map_err(|_| Error::Denied)?,
    })
}

impl Account {
    fn command(&self, action: &str) -> Command {
        let mut c = Command::new(&self.helper);
        // No inherited RCLONE_* options, custom remotes or debug destinations.
        c.env_clear().env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin");
        for key in ["HOME", "TMPDIR", "LANG", "__CF_USER_TEXT_ENCODING"] {
            if let Some(v) = std::env::var_os(key) {
                c.env(key, v);
            }
        }
        c.env("RCLONE_CONFIG_PASS", &self.password)
            .args(["--config"])
            .arg(&self.config)
            .args([
                "--ask-password=false",
                "--retries",
                "1",
                "--low-level-retries",
                "2",
                "--contimeout",
                "15s",
                "--timeout",
                "60s",
                "--log-level",
                "ERROR",
            ])
            .arg(action)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        c
    }

    fn initialize(&self, backend: &str, options: &[&str], cancel: &AtomicBool) -> Result<()> {
        let mut encryption = self.command("config");
        encryption.args([
            "encryption",
            "set",
            "--password-command",
            "/usr/bin/printenv RCLONE_CONFIG_PASS",
        ]);
        status(encryption.status()?)?;
        status(
            self.command("config")
                .args(["encryption", "check"])
                .status()?,
        )?;
        let mut c = self.command("config");
        c.args(["create", "folio", backend, "--no-output"])
            .args(options);
        run(
            &mut c,
            || cancel.load(Ordering::Relaxed),
            Duration::from_secs(300),
        )?;
        status(
            self.command("config")
                .args(["encryption", "check"])
                .status()?,
        )?;
        Ok(())
    }

    fn json(&self, url: &RemoteUrl, stat: bool) -> Result<Value> {
        let mut c = self.command("lsjson");
        if stat {
            c.arg("--stat");
        }
        let data = c
            .arg(location(url)?)
            .arg("--no-mimetype")
            .stdout(Stdio::piped())
            .output()?;
        status(data.status)?;
        serde_json::from_slice(&data.stdout).map_err(|_| Error::Incomplete)
    }

    fn stream(
        &self,
        url: &RemoteUrl,
        len: Option<u64>,
        out: &mut dyn Write,
        sink: &dyn TransferSink,
    ) -> Result<()> {
        if url.is_root() {
            return Err(Error::Denied);
        }
        if len == Some(0) {
            return Ok(());
        }
        let mut c = self.command("cat");
        c.arg(location(url)?);
        if let Some(n) = len {
            c.arg("--count").arg(n.to_string());
        }
        let mut child = c.stdout(Stdio::piped()).spawn()?;
        let result = transfer(
            &mut child.stdout.take().ok_or(Error::Lost)?,
            out,
            sink,
            len.unwrap_or(u64::MAX),
        );
        if result.is_err() {
            let _ = child.kill();
        }
        let exited = child.wait()?;
        result?;
        status(exited)
    }

    fn put(
        &self,
        url: &RemoteUrl,
        input: &mut dyn Read,
        len: u64,
        sink: &dyn TransferSink,
    ) -> Result<()> {
        self.vacant(url)?;
        // Stage before uploading. An interrupted reader must never publish a partial object.
        let mut stage = tempfile::NamedTempFile::new()?;
        if transfer(input, stage.as_file_mut(), sink, len)? != len {
            return Err(Error::Incomplete);
        }
        let mut c = self.command("copyto");
        c.arg(stage.path())
            .arg(location(url)?)
            .args(["--immutable", "--no-traverse"]);
        run(&mut c, || sink.cancelled(), Duration::from_secs(86400))?;
        let written = entry(&self.json(url, true)?, url.name())?;
        if written.kind != EntryKind::File || written.size != len {
            return Err(Error::Incomplete);
        }
        Ok(())
    }

    fn vacant(&self, url: &RemoteUrl) -> Result<()> {
        if url.is_root() {
            return Err(Error::Denied);
        }
        match self.json(url, true) {
            Ok(_) => Err(Error::Exists),
            Err(Error::NotFound) => Ok(()),
            Err(e) => Err(e),
        }
    }
}

fn run(c: &mut Command, cancel: impl Fn() -> bool, timeout: Duration) -> Result<()> {
    if cancel() {
        return Err(Error::Cancelled);
    }
    let mut child = c.spawn()?;
    let start = Instant::now();
    loop {
        if let Some(exit) = child.try_wait()? {
            return status(exit);
        }
        if cancel() || start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(if cancel() {
                Error::Cancelled
            } else {
                Error::Timeout
            });
        }
        std::thread::sleep(Duration::from_millis(120));
    }
}

fn status(s: ExitStatus) -> Result<()> {
    match s.code() {
        Some(0) => Ok(()),
        Some(3 | 4) => Err(Error::NotFound),
        Some(5) => Err(Error::Lost),
        Some(10) => Err(Error::Timeout),
        _ => Err(Error::Server("rclone".into())),
    }
}

/// Open the provider's authorization page. A failed or cancelled sign-in never replaces an account.
pub fn connect(label: &str, cancel: &AtomicBool) -> Result<PathBuf> {
    let (_, backend) = PROVIDERS
        .iter()
        .find(|(name, _)| *name == label)
        .ok_or(Error::Unsupported)?;
    let url = RemoteUrl::parse_input(&format!("cloud://{backend}-{}", &random()?[..16]))
        .ok_or(Error::Denied)?;
    let account = Account {
        helper: binary()?,
        config: config(&url)?,
        password: random()?,
    };
    let dir = account.config.parent().ok_or(Error::Denied)?;
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir.parent().ok_or(Error::Denied)?)?;
    fs::DirBuilder::new().mode(0o700).create(dir)?;
    let result = (|| {
        let options: &[&str] = match *backend {
            "drive" => &["scope=drive", "config_is_local=true"],
            "onedrive" => &[
                "access_scopes=Files.ReadWrite offline_access User.Read",
                "config_is_local=true",
            ],
            _ => &["config_is_local=true"],
        };
        account.initialize(backend, options, cancel)?;
        // A successful CLI exit alone doesn't guarantee a usable drive.
        let mut probe = account.command("lsf");
        probe.args(["folio:", "--max-depth", "1", "--format", "p"]);
        run(
            &mut probe,
            || cancel.load(Ordering::Relaxed),
            Duration::from_secs(120),
        )?;
        if cancel.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        passwords::set_generic_password(SERVICE, &url.host, account.password.as_bytes())
            .map_err(|_| Error::Denied)?;
        Ok(url.to_path())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(dir);
    }
    result
}

/// Forget the local authorization only. Provider files are never removed on disconnect.
pub fn disconnect(url: &RemoteUrl) -> Result<()> {
    let conf = config(url)?;
    if !url.is_root() {
        return Err(Error::Denied);
    }
    if let Err(e) = passwords::delete_generic_password(SERVICE, &url.host)
        && e.code() != -25300
    {
        return Err(Error::Denied);
    }
    if let Some(dir) = conf.parent()
        && dir.is_dir()
    {
        fs::remove_dir_all(dir)?;
    }
    Ok(())
}

fn location(url: &RemoteUrl) -> Result<String> {
    if provider(url).is_none()
        || url
            .path
            .split('/')
            .any(|s| matches!(s, "." | "..") || s.contains(['\0', '\\']))
    {
        return Err(Error::Denied);
    }
    Ok(format!("folio:{}", url.path.trim_start_matches('/')))
}

fn entry(j: &Value, name: Option<&str>) -> Result<Entry> {
    let name = name
        .or_else(|| j["Name"].as_str())
        .ok_or(Error::Incomplete)?;
    let dir = j["IsDir"].as_bool().ok_or(Error::Incomplete)?;
    let modified = j["ModTime"]
        .as_str()
        .and_then(|s| s.parse::<jiff::Timestamp>().ok())
        .map(SystemTime::from);
    Ok(Entry::new(
        name,
        if dir { EntryKind::Dir } else { EntryKind::File },
        j["Size"].as_u64().unwrap_or(0),
        modified,
        0,
    ))
}

fn transfer(
    input: &mut dyn Read,
    out: &mut dyn Write,
    sink: &dyn TransferSink,
    max: u64,
) -> Result<u64> {
    let mut buf = vec![0; 128 * 1024];
    let mut done = 0;
    while done < max {
        if sink.cancelled() {
            return Err(Error::Cancelled);
        }
        let limit = (max - done).min(buf.len() as u64) as usize;
        let n = input.read(&mut buf[..limit])?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])?;
        done += n as u64;
        sink.add_bytes(n as u64);
    }
    Ok(done)
}

pub(super) fn list(url: &RemoteUrl) -> Result<Vec<Entry>> {
    let rows = account(url)?.json(url, false)?;
    rows.as_array()
        .ok_or(Error::Incomplete)?
        .iter()
        .map(|v| entry(v, None))
        .collect()
}
pub(super) fn stat(url: &RemoteUrl) -> Result<Entry> {
    let a = account(url)?;
    if url.is_root() {
        return Ok(Entry::new(
            provider(url).ok_or(Error::Denied)?,
            EntryKind::Dir,
            0,
            None,
            0,
        ));
    }
    entry(&a.json(url, true)?, url.name())
}
pub(super) fn read_head(url: &RemoteUrl, len: u64) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    account(url)?.stream(url, Some(len), &mut out, &NoProgress)?;
    Ok(out)
}
pub(super) fn download(
    url: &RemoteUrl,
    out: &mut dyn Write,
    sink: &dyn TransferSink,
) -> Result<()> {
    account(url)?.stream(url, None, out, sink)
}
pub(super) fn upload(
    url: &RemoteUrl,
    reader: &mut dyn Read,
    len: u64,
    sink: &dyn TransferSink,
) -> Result<()> {
    account(url)?.put(url, reader, len, sink)
}
pub(super) fn mkdir(url: &RemoteUrl) -> Result<()> {
    let a = account(url)?;
    a.vacant(url)?;
    status(a.command("mkdir").arg(location(url)?).status()?)
}
pub(super) fn rename(from: &RemoteUrl, to: &RemoteUrl) -> Result<()> {
    if from.is_root() || from.origin() != to.origin() {
        return Err(Error::Denied);
    }
    let a = account(from)?;
    a.vacant(to)?;
    status(
        a.command("moveto")
            .arg(location(from)?)
            .arg(location(to)?)
            .arg("--immutable")
            .status()?,
    )
}
pub(super) fn delete(url: &RemoteUrl, sink: &dyn TransferSink) -> Result<()> {
    if url.is_root() {
        return Err(Error::Denied);
    }
    // Never issue a recursive purge. rmdir only succeeds for an empty folder.
    let cmd = if stat(url)?.is_dir_like() {
        "rmdir"
    } else {
        "deletefile"
    };
    run(
        account(url)?.command(cmd).arg(location(url)?),
        || sink.cancelled(),
        Duration::from_secs(120),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mac_cloud_paths_can_only_select_a_known_account() {
        let root = RemoteUrl::parse_input("cloud://drive-0123456789abcdef").unwrap();
        assert_eq!(provider(&root), Some("Google Drive"));
        let child = root.join("Проект 1").join("отчёт.txt");
        assert_eq!(location(&child).unwrap(), "folio:Проект 1/отчёт.txt");
        assert_eq!(child.parent().unwrap().parent(), Some(root));
        for url in [
            "cloud://drive-notanid",
            "cloud://local-0123456789abcdef",
            "cloud://user@drive-0123456789abcdef",
            "cloud://drive-0123456789abcdef:80",
        ] {
            assert!(
                RemoteUrl::parse_input(url)
                    .and_then(|u| provider(&u))
                    .is_none()
            );
        }
    }

    #[test]
    #[ignore = "requires the official helper, no cloud credentials or network used"]
    fn mac_cloud_fixture() {
        let temp = tempfile::tempdir().unwrap();
        let store = temp.path().join("Store");
        fs::create_dir(&store).unwrap();
        let helper = PathBuf::from(std::env::var_os("FOLIO_TEST_HELPER").unwrap());
        let account = Account {
            helper,
            config: temp.path().join("account.conf"),
            password: random().unwrap(),
        };
        let root = RemoteUrl::parse_input("cloud://drive-0123456789abcdef").unwrap();
        let dest = root.join("Демо 1.txt");
        account
            .initialize(
                "alias",
                &[&format!("remote={}", store.display())],
                &AtomicBool::new(false),
            )
            .unwrap();
        assert!(
            fs::read_to_string(&account.config)
                .unwrap()
                .contains("RCLONE_ENCRYPT_V")
        );
        account
            .put(&dest, &mut &b"example"[..], 7, &NoProgress)
            .unwrap();
        let listing = account.json(&root, false).unwrap();
        let item = entry(&listing[0], None).unwrap();
        assert_eq!(&*item.name, "Демо 1.txt");
        assert_eq!(item.size, 7);
        assert!(matches!(
            account.put(&dest, &mut &b"new"[..], 3, &NoProgress),
            Err(Error::Exists)
        ));
        let mut prefix = Vec::new();
        account
            .stream(&dest, Some(3), &mut prefix, &NoProgress)
            .unwrap();
        assert_eq!(prefix, b"exa");
        let mut file = Vec::new();
        account.stream(&dest, None, &mut file, &NoProgress).unwrap();
        assert_eq!(file, b"example");
        assert!(matches!(
            account.put(&root.join("incomplete"), &mut &b"hi"[..], 7, &NoProgress),
            Err(Error::Incomplete)
        ));
        assert!(!store.join("incomplete").exists());
    }
}
