#[cfg(test)]
#[path = "../tests/internal/activity.rs"]
mod activity_tests;
mod agents;
#[cfg(test)]
#[path = "../tests/internal/balance.rs"]
mod balance;
mod bonds;
mod brain;
mod calling;
#[cfg(test)]
#[path = "../tests/internal/callings.rs"]
mod calling_tests;
#[cfg(test)]
mod campaign_tests;
mod care;
mod challenge;
mod climate;
mod cloud;
mod contracts;
mod council;
mod crossing;
mod fair;
mod feelings;
mod field;
mod frontier;
mod grotto;
mod guild;
#[cfg(test)]
#[path = "../tests/internal/guild.rs"]
mod guild_tests;
#[cfg(test)]
#[path = "../tests/internal/harbors.rs"]
mod harbor_tests;
mod harbors;
mod living;
mod mail;
mod pharmacy;
#[cfg(test)]
#[path = "../tests/internal/pledges.rs"]
mod pledge_tests;
mod pledges;
mod recovery;
mod relay;
mod relief;
mod rescue;
mod rounds;
#[cfg(test)]
#[path = "../tests/internal/rounds.rs"]
mod rounds_tests;
mod server;
mod sim;
mod storage;
mod storm;
mod surplus;
#[cfg(test)]
mod tests;
mod voyage;
mod watch;
#[cfg(test)]
#[path = "../tests/internal/watch.rs"]
mod watch_tests;
mod works;
mod world;
use std::{
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::Duration,
};

// A Windows job closes the model even if the console is closed abruptly.
#[cfg(windows)]
fn contain(child: &Child) -> Option<std::os::windows::io::OwnedHandle> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::System::JobObjects::*;
    unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job == 0 {
            return None;
        }
        let handle = OwnedHandle::from_raw_handle(job as _);
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as _,
            std::mem::size_of_val(&info) as u32,
        ) == 0
            || AssignProcessToJobObject(job, child.as_raw_handle() as _) == 0
        {
            return None;
        }
        Some(handle)
    }
}
struct Model(
    Child,
    u16,
    #[cfg(windows)] Option<std::os::windows::io::OwnedHandle>,
);
impl Drop for Model {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn start_model(root: &std::path::Path) -> Option<Model> {
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .ok()?
        .local_addr()
        .ok()?
        .port();
    let mut cmd = Command::new(root.join("runtime/llama/llama-server.exe"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let child = cmd
        .arg("-m")
        .arg(root.join("runtime/qwen.gguf"))
        .args([
            "-t",
            "4",
            "-c",
            "4096",
            "-np",
            "1",
            "--host",
            "127.0.0.1",
            "--port",
            &port.to_string(),
            "--no-ui",
            "--no-warmup",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    #[cfg(windows)]
    let job = contain(&child);
    let mut model = Model(
        child,
        port,
        #[cfg(windows)]
        job,
    );
    for _ in 0..100 {
        if model.0.try_wait().ok()?.is_some() {
            return None;
        }
        if std::net::TcpStream::connect_timeout(
            &([127, 0, 0, 1], port).into(),
            Duration::from_millis(80),
        )
        .is_ok()
        {
            std::thread::sleep(Duration::from_secs(2));
            return Some(model);
        }
        std::thread::sleep(Duration::from_millis(120))
    }
    None
}
fn steam_account() -> Option<u32> {
    std::env::var("SOULWILD_STEAM_ACCOUNT")
        .ok()?
        .parse::<u32>()
        .ok()
        .filter(|&n| n > 0)
}

// The desktop host completes interrupted folder swaps before launch. A direct
// Engine.exe invocation must not create fresh saves between the two renames.
fn desktop_ready(local: &std::path::Path, account: Option<u32>) -> bool {
    use std::io::ErrorKind;
    fn folder(path: &std::path::Path) -> bool {
        match std::fs::symlink_metadata(path) {
            Ok(meta) => {
                #[cfg(windows)]
                if std::os::windows::fs::MetadataExt::file_attributes(&meta) & 0x400 != 0 {
                    return false;
                }
                meta.is_dir()
            }
            Err(e) => e.kind() == ErrorKind::NotFound,
        }
    }
    let clear = |path| matches!(std::fs::symlink_metadata(path), Err(e) if e.kind() == ErrorKind::NotFound);
    if !local.is_absolute() || !folder(local) { return false; }
    let mut home = local.join("Soulwild");
    if !folder(&home) || !clear(home.join("restore.pending")) { return false; }
    if let Some(id) = account {
        home.push("steam");
        if !folder(&home) { return false; }
        home.push(id.to_string());
        if !folder(&home) { return false; }
    }
    clear(home.join("snapshot.pending")) && folder(&home.join("saves"))
}

#[tokio::main]
async fn main() {
    let root = std::env::current_exe()
        .ok()
        .and_then(|exe| {
            exe.ancestors()
                .skip(1)
                .take(5)
                .find(|p| p.join("runtime").is_dir() || p.join("Cargo.toml").is_file())
                .map(PathBuf::from)
        })
        .unwrap_or_else(|| {
            std::env::current_exe()
                .unwrap()
                .parent()
                .unwrap()
                .to_owned()
        });
    let qa = std::env::args().any(|a| a == "--test-world");
    let soak = qa && std::env::args().any(|a| a == "--soak");
    let desktop = std::env::args().any(|a| a == "--desktop");
    let preview = std::env::args().any(|a| a == "--preview");
    let port = if soak && std::env::args().any(|a| a == "--promise-test") {
        4399
    } else if soak && std::env::args().any(|a| a == "--quest-test") {
        4396
    } else if soak && std::env::args().any(|a| a == "--plan-test") {
        4395
    } else if soak && std::env::args().any(|a| a == "--stock-test") {
        4394
    } else if soak && std::env::args().any(|a| a == "--rescue-test") {
        4393
    } else if soak && std::env::args().any(|a| a == "--package-test") {
        4392
    } else if soak {
        4391
    } else if desktop {
        4390
    } else if preview {
        4389
    } else if qa {
        4388
    } else {
        4387
    };
    if std::net::TcpStream::connect_timeout(
        &([127, 0, 0, 1], port).into(),
        Duration::from_millis(200),
    )
    .is_ok()
    {
        println!("Port in use. Check http://127.0.0.1:{port}/");
        return;
    }
    println!("Starting Soulwild. Once ready, open http://127.0.0.1:{port}/");
    let root = if desktop {
        let local = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default());
        if !desktop_ready(&local, steam_account()) {
            eprintln!("Check the save folder or resume recovery with the launcher.");
            std::process::exit(2);
        }
        let local = local.join("Soulwild");
        match steam_account() {
            Some(id) => local.join("steam").join(id.to_string()),
            None => local,
        }
    } else {
        root
    };
    std::fs::create_dir_all(root.join("saves")).unwrap();
    let mut file = root.join(if preview {
        "saves/preview.json"
    } else if qa {
        "saves/check.json"
    } else {
        "saves/world.json"
    });
    if desktop {
        std::env::remove_var("OPENROUTER_API_KEY");
        tokio::task::spawn_blocking(|| {
            let mut input = String::new();
            let _ = std::io::stdin().read_line(&mut input);
            std::process::exit(0);
        });
    }
    if qa {
        if let Some(test_dir) = std::env::var_os("SOULWILD_TEST_DIR") {
            file = PathBuf::from(test_dir).join("check.json");
        }
    }
    let model = if std::env::args().any(|a| a == "--local")
        && !std::env::args().any(|a| a == "--openrouter")
    {
        start_model(&root)
    } else {
        None
    };
    println!("Local model: {}", model.is_some());
    server::run(port, file, model.as_ref().map(|m| m.1)).await
}
