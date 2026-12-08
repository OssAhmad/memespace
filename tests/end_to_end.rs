use std::{
    fs,
    io::{BufRead, BufReader},
    path::Path,
    process::{Child, Command, Output, Stdio},
};

const BIN: &str = env!("CARGO_BIN_EXE_memespace");

struct Running(Child);
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn call(args: &[&str], secret: Option<(&str, &str)>) -> Output {
    let mut cmd = Command::new(BIN);
    cmd.args(args)
        .env_remove("MEMESPACE_TOKEN")
        .env_remove("MEMESPACE_INVITE");
    if let Some((key, value)) = secret {
        cmd.env(key, value);
    }
    cmd.output().expect("run CLI")
}
fn passed(out: &Output) -> String {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout.clone())
        .unwrap()
        .trim()
        .to_owned()
}
fn run(data: &str) -> (Running, String) {
    let mut child = Running(
        Command::new(BIN)
            .args(["serve", "--bind", "127.0.0.1:0", "--data", data])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut line = String::new();
    BufReader::new(child.0.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let url = line
        .trim()
        .strip_prefix("MemeSpace listening on ")
        .expect("server startup")
        .to_owned();
    (child, url)
}

#[test]
fn public_folder_history_dedupes_binary_edits_and_survives_restart() {
    let temp = tempfile::tempdir().unwrap();
    let data = temp.path().join("store");
    let source = temp.path().join("source");
    fs::create_dir_all(source.join("empty-dir")).unwrap();
    fs::write(source.join("notes.md"), b"# First\n").unwrap();
    fs::write(source.join("empty.txt"), []).unwrap();
    let mut seed = 0x5a5a1234u32;
    let size = std::env::var("MEMESPACE_TEST_BYTES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8 * 1024 * 1024);
    let mut original: Vec<u8> = (0..size)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed >> 24) as u8
        })
        .collect();
    fs::write(source.join("clip.mp4"), &original).unwrap();
    let data = data.to_str().unwrap();
    let src = source.to_str().unwrap();
    let human_invite = passed(&call(
        &["invite", "--data", data, "--kind", "human", "alice"],
        None,
    ));
    let ai_invite = passed(&call(
        &["invite", "--data", data, "--kind", "ai", "critic"],
        None,
    ));
    let (server, url) = run(data);
    let alice = passed(&call(
        &["login", "--server", &url],
        Some(("MEMESPACE_INVITE", &human_invite)),
    ));
    let critic = passed(&call(
        &["login", "--server", &url],
        Some(("MEMESPACE_INVITE", &ai_invite)),
    ));
    assert!(!call(
        &["login", "--server", &url],
        Some(("MEMESPACE_INVITE", &human_invite))
    )
    .status
    .success());
    assert!(!call(
        &["push", "--server", &url, "demo", src],
        Some(("MEMESPACE_TOKEN", &alice))
    )
    .status
    .success());
    let push = |path, token| {
        call(
            &["push", "--server", &url, "--public", "demo", path],
            Some(("MEMESPACE_TOKEN", token)),
        )
    };
    let first = passed(&push(src, &alice));
    assert!(!push(src, &critic).status.success());
    let old = temp.path().join("older-copy");
    passed(&call(
        &["clone", "--server", &url, "demo", old.to_str().unwrap()],
        None,
    ));
    assert!(old.join("empty-dir").is_dir());
    assert!(fs::read(old.join("empty.txt")).unwrap().is_empty());
    assert_eq!(fs::read(old.join("clip.mp4")).unwrap(), original);
    assert!(!call(
        &["pull", "--server", &url, "demo", old.to_str().unwrap()],
        None
    )
    .status
    .success());

    original.insert(4101, 0x27);
    fs::write(source.join("clip.mp4"), &original).unwrap();
    let second_push = push(src, &alice);
    let second = passed(&second_push);
    let meter = String::from_utf8_lossy(&second_push.stderr);
    let sent: usize = meter.split_whitespace().nth(1).unwrap().parse().unwrap();
    eprintln!(
        "{} byte file after one byte insert: {} new payload bytes",
        original.len(),
        sent
    );
    assert!(sent < original.len() / 4, "{meter}");
    assert_ne!(first, second);
    assert_eq!(
        passed(&push(src, &alice)),
        second,
        "unchanged push must not create another revision"
    );
    fs::write(old.join("notes.md"), b"stale edit").unwrap();
    assert!(!push(old.to_str().unwrap(), &alice).status.success());

    let chunks = Path::new(data).join("repos/demo/chunks");
    let stored: u64 = fs::read_dir(chunks)
        .unwrap()
        .map(|f| f.unwrap().metadata().unwrap().len())
        .sum();
    assert_eq!(
        stored,
        (original.len() - 1 + b"# First\n".len() + sent) as u64
    );
    drop(server);
    passed(&call(&["revoke", "--data", data, "alice"], None));
    let (_server, new_url) = run(data);
    let restore = temp.path().join("restore");
    passed(&call(
        &[
            "pull",
            "--server",
            &new_url,
            "--revision",
            &first,
            "demo",
            restore.to_str().unwrap(),
        ],
        None,
    ));
    original.remove(4101);
    assert_eq!(fs::read(restore.join("clip.mp4")).unwrap(), original);
    let latest = temp.path().join("latest");
    passed(&call(
        &[
            "pull",
            "--server",
            &new_url,
            "demo",
            latest.to_str().unwrap(),
        ],
        None,
    ));
    assert!(!call(
        &[
            "push",
            "--server",
            &new_url,
            "--public",
            "demo",
            latest.to_str().unwrap()
        ],
        Some(("MEMESPACE_TOKEN", &alice))
    )
    .status
    .success());
    original.insert(4101, 0x27);
    assert_eq!(fs::read(latest.join("clip.mp4")).unwrap(), original);
}
