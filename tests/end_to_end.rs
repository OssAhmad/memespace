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

#[test]
fn web_uploads_publish_one_complete_revision_at_a_time() {
    use serde_json::Value;
    use std::{io::Write, net::TcpStream, time::Duration};

    let temp = tempfile::tempdir().unwrap();
    let data = temp.path().to_str().unwrap();
    let owner_invite = passed(&call(
        &["invite", "--data", data, "--kind", "human", "artist"],
        None,
    ));
    let reader_invite = passed(&call(
        &["invite", "--data", data, "--kind", "ai", "viewer"],
        None,
    ));
    let (_server, url) = run(data);
    let web = reqwest::blocking::Client::builder()
        .no_proxy()
        .build()
        .unwrap();
    let login = |invite: &str| {
        web.post(format!("{url}/v1/login"))
            .json(&serde_json::json!({ "invite": invite }))
            .send()
            .unwrap()
            .error_for_status()
            .unwrap()
            .json::<Value>()
            .unwrap()
    };
    let owner_value = login(&owner_invite);
    let token = owner_value["token"].as_str().unwrap();
    let reader_value = login(&reader_invite);
    let reader = reader_value["token"].as_str().unwrap();
    let me: Value = web
        .get(format!("{url}/v1/me"))
        .bearer_auth(token)
        .send()
        .unwrap()
        .json()
        .unwrap();
    assert_eq!(me["mind"], "artist");
    let site = web
        .get(&url)
        .send()
        .unwrap()
        .error_for_status()
        .unwrap()
        .text()
        .unwrap();
    assert!(site.contains("Build a Meme"));
    let base = format!("{url}/v1/repos");
    web.put(format!("{base}/art"))
        .bearer_auth(token)
        .send()
        .unwrap()
        .error_for_status()
        .unwrap();
    let list: Value = web.get(&base).send().unwrap().json().unwrap();
    assert_eq!(list[0]["name"], "art");
    assert!(list[0]["head"].is_null());
    let upload = |who: &str, path: &str, head: Option<&str>, body: Vec<u8>| {
        let mut req = web
            .put(format!("{base}/art/files"))
            .bearer_auth(who)
            .query(&[("path", path)]);
        if let Some(head) = head {
            req = req.query(&[("parent", head)]);
        }
        req.body(body).send().unwrap()
    };
    assert_eq!(
        upload(reader, "x.bin", None, vec![1]).status().as_u16(),
        403
    );
    assert_eq!(
        upload(token, "../other", None, vec![1]).status().as_u16(),
        400
    );
    let mut broken = TcpStream::connect(url.trim_start_matches("http://")).unwrap();
    write!(broken,
        "PUT /v1/repos/art/files?path=abort.bin HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {token}\r\nContent-Length: 10000\r\n\r\nnot complete"
    ).unwrap();
    broken.shutdown(std::net::Shutdown::Both).unwrap();
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(
        web.get(format!("{base}/art/head"))
            .send()
            .unwrap()
            .status()
            .as_u16(),
        404
    );

    let data = b"<!doctype html><title>This must stay an attachment</title>\x00\xFF";
    let first: Value = upload(token, "folder/demo.html", None, data.to_vec())
        .error_for_status()
        .unwrap()
        .json()
        .unwrap();
    let first_id = first["id"].as_str().unwrap();
    assert_eq!(
        first["manifest"]["files"]["folder/demo.html"]["len"],
        data.len()
    );
    assert_eq!(
        upload(token, "extra.bin", None, vec![1]).status().as_u16(),
        409
    );
    let second: Value = upload(token, "extra.bin", Some(first_id), vec![3; 9])
        .error_for_status()
        .unwrap()
        .json()
        .unwrap();
    let second_id = second["id"].as_str().unwrap();
    assert_eq!(second["parent"], first_id);
    assert_eq!(second["manifest"]["files"].as_object().unwrap().len(), 2);
    let third: Value = upload(
        token,
        "folder/demo.html",
        Some(second_id),
        b"edited".to_vec(),
    )
    .error_for_status()
    .unwrap()
    .json()
    .unwrap();
    let third_id = third["id"].as_str().unwrap();
    let identical: Value = upload(
        token,
        "folder/demo.html",
        Some(third_id),
        b"edited".to_vec(),
    )
    .error_for_status()
    .unwrap()
    .json()
    .unwrap();
    assert_eq!(identical["id"], third_id);
    let file = |id: &str, path: &str| {
        web.get(format!("{base}/art/revisions/{id}/file"))
            .query(&[("path", path)])
            .send()
            .unwrap()
    };
    let downloaded = file(first_id, "folder/demo.html")
        .error_for_status()
        .unwrap();
    assert_eq!(
        downloaded.headers()["content-type"],
        "application/octet-stream"
    );
    assert!(downloaded.headers()["content-disposition"]
        .to_str()
        .unwrap()
        .starts_with("attachment"));
    assert_eq!(&downloaded.bytes().unwrap()[..], data);
    assert_eq!(
        &file(third_id, "folder/demo.html").bytes().unwrap()[..],
        b"edited"
    );
    assert_eq!(&file(third_id, "extra.bin").bytes().unwrap()[..], &[3; 9]);
    assert_eq!(file(first_id, "extra.bin").status().as_u16(), 404);
}
